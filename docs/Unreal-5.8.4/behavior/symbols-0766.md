# Записи 765001–766000

[По модулям](README.md) · [Предыдущий том](symbols-0765.md) · [Следующий том](symbols-0767.md)

<a id="sym-765001"></a>

## Vt_ValueFromPythonRegistry::Vt_ValueFromPythonRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueFromPython.h, строка 59 · function

```
Vt_ValueFromPythonRegistry::Vt_ValueFromPythonRegistry()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-765002"></a>

## Vt_ValueFromPythonRegistry::~Vt_ValueFromPythonRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueFromPython.h, строка 60 · prototype

```
VT_API Vt_ValueFromPythonRegistry::~Vt_ValueFromPythonRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-765003"></a>

## Vt_ValueFromPythonRegistry::_Extractor::_ExtractLValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueFromPython.h, строка 72 · prototype

```
VtValue Vt_ValueFromPythonRegistry::_Extractor::_ExtractLValue(PyObject *)
```

[Разбор связанной реализации](symbols-0766.md#sym-765013)

Комментарий исходника

```
_ExtractLValue will attempt to obtain an l-value T from the python
object it's passed.  This effectively disallows type conversions
(other than things like derived-to-base type conversions).
```

<a id="sym-765004"></a>

## Vt_ValueFromPythonRegistry::_Extractor::_ExtractRValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueFromPython.h, строка 78 · prototype

```
VtValue Vt_ValueFromPythonRegistry::_Extractor::_ExtractRValue(PyObject *)
```

[Разбор связанной реализации](symbols-0766.md#sym-765014)

Комментарий исходника

```
_ExtractRValue will attempt to obtain an r-value T from the python
object it's passed.  This allows boost.python to invoke type
conversions to produce the T.
```

<a id="sym-765005"></a>

## Vt_ValueFromPythonRegistry::_Extractor::MakeLValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueFromPython.h, строка 83 · function

```
_Extractor Vt_ValueFromPythonRegistry::_Extractor::MakeLValue()
```

Возвращает результат _Extractor с аргументами &_ExtractLValue<T>. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–85

```
84 Возвращает _Extractor(&_ExtractLValue<T>)
```

<a id="sym-765006"></a>

## Vt_ValueFromPythonRegistry::_Extractor::MakeRValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueFromPython.h, строка 88 · function

```
_Extractor Vt_ValueFromPythonRegistry::_Extractor::MakeRValue()
```

Возвращает результат _Extractor с аргументами &_ExtractRValue<T>. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–90

```
89 Возвращает _Extractor(&_ExtractRValue<T>)
```

<a id="sym-765007"></a>

## Vt_ValueFromPythonRegistry::_Extractor::Invoke

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueFromPython.h, строка 92 · function

```
VtValue Vt_ValueFromPythonRegistry::_Extractor::Invoke(PyObject * obj) const
```

Возвращает результат _extract с аргументами obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–94

```
93 Возвращает _extract(obj)
```

<a id="sym-765008"></a>

## Vt_ValueFromPythonRegistry::_Extractor::_Extractor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueFromPython.h, строка 97 · function

```
Vt_ValueFromPythonRegistry::_Extractor::_Extractor(_ExtractFunc extract)
```

AST · строки 97–97

```
97 Инициализирует — : _extract(extract)
97 Пустое тело функции.
```

<a id="sym-765009"></a>

## Vt_ValueFromPythonRegistry::_GetInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueFromPython.h, строка 102 · function

```
VT_API Vt_ValueFromPythonRegistry & Vt_ValueFromPythonRegistry::_GetInstance()
```

Границы Ctags · строки 102–104

```
103 Возвращает TfSingleton<Vt_ValueFromPythonRegistry>::GetInstance()
```

<a id="sym-765010"></a>

## Vt_ValueFromPythonRegistry::_RegisterLValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueFromPython.h, строка 106 · prototype

```
VT_API void Vt_ValueFromPythonRegistry::_RegisterLValue(_Extractor const & e)
```

Реализация для этой записи пока не установлена.

<a id="sym-765011"></a>

## Vt_ValueFromPythonRegistry::_RegisterRValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueFromPython.h, строка 107 · prototype

```
VT_API void Vt_ValueFromPythonRegistry::_RegisterRValue(_Extractor const & e)
```

Реализация для этой записи пока не установлена.

<a id="sym-765012"></a>

## VT_API_TEMPLATE_CLASS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueFromPython.h, строка 117 · prototype

```
VT_API_TEMPLATE_CLASS(TfSingleton<Vt_ValueFromPythonRegistry>)
```

[Одноимённые определения макроса](macros.md#macro-2024)

<a id="sym-765013"></a>

## Vt_ValueFromPythonRegistry::_Extractor::_ExtractLValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueFromPython.h, строка 121 · function

```
VtValue Vt_ValueFromPythonRegistry::_Extractor::_ExtractLValue(PyObject * obj)
```

AST · строки 121–126

```
122 Объявляет — pxr_boost::python::extract<T &> x(obj);
123 Если (x.check())
124   Возвращает VtValue(x())
125 Возвращает VtValue()
```

<a id="sym-765014"></a>

## Vt_ValueFromPythonRegistry::_Extractor::_ExtractRValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueFromPython.h, строка 130 · function

```
VtValue Vt_ValueFromPythonRegistry::_Extractor::_ExtractRValue(PyObject * obj)
```

AST · строки 130–135

```
131 Объявляет — pxr_boost::python::extract<T> x(obj);
132 Если (x.check())
133   Возвращает VtValue(x())
134 Возвращает VtValue()
```

<a id="sym-765015"></a>

## VtValueFromPython

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueFromPython.h, строка 138 · function

```
void VtValueFromPython()
```

AST · строки 138–140

```
139 Вызывает Vt_ValueFromPythonRegistry::Register<T>(/* registerRvalue = */ true)
```

<a id="sym-765016"></a>

## VtValueFromPythonLValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueFromPython.h, строка 143 · function

```
void VtValueFromPythonLValue()
```

AST · строки 143–145

```
144 Вызывает Vt_ValueFromPythonRegistry::Register<T>(/* registerRvalue = */ false)
```

<a id="sym-765017"></a>

## VtStreamOut

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 47 · prototype

```
VT_API std::ostream & VtStreamOut(std::vector<VtValueRef> const & val,std::ostream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-765018"></a>

## VtValueRef::_TypeInfo::_TypeInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 92 · function

```
VtValueRef::_TypeInfo::_TypeInfo(const std::type_info & ti,const std::type_info & elementTi,int knownTypeIndex,bool isArray,bool isHashable,bool canComposeOver,bool canTransform,bool isMutable,_CanHashFunc canHash,_HashFunc hash,_EqualFunc equal,_GetPyObjFunc getPyObj,_GetVtValueFunc getVtValue,_StreamOutFunc streamOut,_IsArrayValuedFunc isArrayValued,_GetNumElementsFunc getNumElements)
```

AST · строки 92–125

```
108 Инициализирует — : typeInfo(ti) , elementTypeInfo(elementTi) , knownTypeIndex(knownTypeIndex) , isArray(isArray) , isHashable(isHashable) , canComposeOver(canComposeOver) , canTransform(canTransform) , isMutable(isMutable) // Function table , _canHash(canHash) , _hash(hash) , _equal(equal) , _getPyObj(getPyObj) , _getVtValue(getVtValue) , _streamOut(streamOut) , _isArrayValued(isArrayValued) , _getNumElements(getNumElements)
125 Пустое тело функции.
```

<a id="sym-765019"></a>

## VtValueRef::_TypeInfo::CanHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 128 · function

```
bool VtValueRef::_TypeInfo::CanHash(_RefdObjPtr storage) const
```

Возвращает результат _canHash с аргументами storage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–130

```
129 Возвращает _canHash(storage)
```

<a id="sym-765020"></a>

## VtValueRef::_TypeInfo::Hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 131 · function

```
size_t VtValueRef::_TypeInfo::Hash(_RefdObjPtr storage) const
```

Возвращает результат _hash с аргументами storage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–133

```
132 Возвращает _hash(storage)
```

<a id="sym-765021"></a>

## VtValueRef::_TypeInfo::Equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 134 · function

```
bool VtValueRef::_TypeInfo::Equal(_RefdObjPtr lhs,_RefdObjPtr rhs) const
```

Возвращает результат _equal с аргументами lhs, rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–136

```
135 Возвращает _equal(lhs, rhs)
```

<a id="sym-765022"></a>

## VtValueRef::_TypeInfo::GetPyObj

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 137 · function

```
TfPyObjWrapper VtValueRef::_TypeInfo::GetPyObj(_RefdObjPtr storage) const
```

Возвращает результат _getPyObj с аргументами storage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–139

```
138 Возвращает _getPyObj(storage)
```

<a id="sym-765023"></a>

## VtValueRef::_TypeInfo::GetVtValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 141 · prototype

```
VtValue VtValueRef::_TypeInfo::GetVtValue(_RefdObjPtr storage) const
```

Комментарий исходника

```
Defined below due to circular VtValue <-> VtValueRef includes.
```

<a id="sym-765024"></a>

## VtValueRef::_TypeInfo::StreamOut

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 142 · function

```
std::ostream & VtValueRef::_TypeInfo::StreamOut(_RefdObjPtr storage,std::ostream & out) const
```

Возвращает результат _streamOut с аргументами storage, out. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 142–145

```
144 Возвращает _streamOut(storage, out)
```

<a id="sym-765025"></a>

## VtValueRef::_TypeInfo::IsArrayValued

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 146 · function

```
bool VtValueRef::_TypeInfo::IsArrayValued(_RefdObjPtr storage) const
```

Возвращает результат _isArrayValued с аргументами storage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–148

```
147 Возвращает _isArrayValued(storage)
```

<a id="sym-765026"></a>

## VtValueRef::_TypeInfo::GetNumElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 149 · function

```
size_t VtValueRef::_TypeInfo::GetNumElements(_RefdObjPtr storage) const
```

Возвращает результат _getNumElements с аргументами storage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–151

```
150 Возвращает _getNumElements(storage)
```

<a id="sym-765027"></a>

## VtValueRef::_NonArrayHelper::GetNumElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 181 · function

```
size_t VtValueRef::_NonArrayHelper::GetNumElements(U &&)
```

AST · строки 181–181

```
181 Возвращает 0
```

<a id="sym-765028"></a>

## VtValueRef::_NonArrayHelper::GetElementTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 182 · function

```
std::type_info const & VtValueRef::_NonArrayHelper::GetElementTypeid()
```

Возвращает результат typeid с аргументами void. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags с фрагментами · строки 182–184

```
183 Возвращает typeid(void)
```

<a id="sym-765029"></a>

## VtValueRef::_IsArrayHelper::GetNumElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 190 · function

```
size_t VtValueRef::_IsArrayHelper::GetNumElements(Array const & obj)
```

Возвращает результат obj.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–192

```
191 Возвращает obj.size()
```

<a id="sym-765030"></a>

## VtValueRef::_IsArrayHelper::GetElementTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 193 · function

```
std::type_info const & VtValueRef::_IsArrayHelper::GetElementTypeid()
```

Возвращает результат typeid с аргументами typename Array::ElementType. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags с фрагментами · строки 193–195

```
194 Возвращает typeid(typename Array::ElementType)
```

<a id="sym-765031"></a>

## VtValueRef::_IsArrayEditHelper::GetElementTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 202 · function

```
std::type_info const & VtValueRef::_IsArrayEditHelper::GetElementTypeid()
```

Возвращает результат typeid с аргументами typename ArrayEdit::ElementType. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags с фрагментами · строки 202–204

```
203 Возвращает typeid(typename ArrayEdit::ElementType)
```

<a id="sym-765032"></a>

## VtValueRef::_TypeInfoImpl::_TypeInfoImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 244 · function

```
VtValueRef::_TypeInfoImpl::_TypeInfoImpl()
```

AST · строки 244–264

```
245 Инициализирует — : _TypeInfo(typeid(T), _ArrayHelper<T>::GetElementTypeid(), Vt_KnownValueTypeDetail::GetIndex<T>(), VtIsArray<T>::value, VtIsHashable<T>(), VtValueTypeCanCompose<T>::value, VtValueTypeCanTransform<T>::value, IsMutable, &This::_CanHash, &This::_Hash, &This::_Equal, &This::_GetPyObj, &This::_GetVtValue, &This::_StreamOut, // Array support. &This::_IsArrayValued, &This::_GetNumElements)
264 Пустое тело функции.
```

<a id="sym-765033"></a>

## VtValueRef::_TypeInfoImpl::GetObj

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 269 · function

```
GetObjResultType VtValueRef::_TypeInfoImpl::GetObj(_RefdObjPtr const & storage)
```

AST · строки 269–279

```
270 Если (IsFunctionPointer)
271   Возвращает reinterpret_cast<GetObjResultType>(storage.fnPtr)
273 Иначе
273   Если (IsPointer)
274     Возвращает reinterpret_cast<GetObjResultType>(storage.objPtr)
276   Иначе
277     Возвращает *static_cast<ConstType *>(storage.objPtr)
```

<a id="sym-765034"></a>

## VtValueRef::_TypeInfoImpl::GetMutableObj

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 282 · function

```
GetMutableObjResultType VtValueRef::_TypeInfoImpl::GetMutableObj(_RefdObjPtr & storage)
```

AST · строки 282–295

```
285 Если (IsFunctionPointer)
286   Возвращает reinterpret_cast<GetMutableObjResultType>(storage.fnPtr)
288 Иначе
288   Если (IsPointer)
289     Возвращает reinterpret_cast< GetMutableObjResultType>(storage.objPtr)
292   Иначе
293     Возвращает *static_cast<Type *>(const_cast<void *>(storage.objPtr))
```

<a id="sym-765035"></a>

## VtValueRef::_TypeInfoImpl::SetObj

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 297 · function

```
void VtValueRef::_TypeInfoImpl::SetObj(T const & obj,_RefdObjPtr & storage)
```

AST · строки 297–307

```
298 Если (IsFunctionPointer)
299   Записывает в storage.fnPtr значение reinterpret_cast<void (*)()>(obj)
301 Иначе
301   Если (IsPointer)
302     Записывает в storage.objPtr значение static_cast<void const *>(obj)
304   Иначе
305     Записывает в storage.objPtr значение static_cast<void const *>(std::addressof(obj))
```

<a id="sym-765036"></a>

## VtValueRef::_TypeInfoImpl::_CanHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 310 · function

```
bool VtValueRef::_TypeInfoImpl::_CanHash(_RefdObjPtr)
```

AST · строки 310–312

```
311 Возвращает VtIsHashable<T>()
```

<a id="sym-765037"></a>

## VtValueRef::_TypeInfoImpl::_Hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 314 · function

```
size_t VtValueRef::_TypeInfoImpl::_Hash(_RefdObjPtr ptr)
```

AST · строки 314–316

```
315 Возвращает VtHashValue(GetObj(ptr))
```

<a id="sym-765038"></a>

## VtValueRef::_TypeInfoImpl::_Equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 318 · function

```
bool VtValueRef::_TypeInfoImpl::_Equal(_RefdObjPtr lhs,_RefdObjPtr rhs)
```

AST · строки 318–320

```
319 Возвращает GetObj(lhs) == GetObj(rhs)
```

<a id="sym-765039"></a>

## VtValueRef::_TypeInfoImpl::_GetPyObj

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 322 · function

```
TfPyObjWrapper VtValueRef::_TypeInfoImpl::_GetPyObj(_RefdObjPtr storage)
```

AST · строки 322–329

```
323 Ветка препроцессора — #ifdef PXR_PYTHON_SUPPORT_ENABLED
324   Объявляет — TfPyLock lock;
325   Возвращает pxr_boost::python::api::object(GetObj(storage))
326   Ветка препроцессора — #else
327     Возвращает {}
```

<a id="sym-765040"></a>

## VtValueRef::_TypeInfoImpl::_GetVtValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 332 · prototype

```
VtValue VtValueRef::_TypeInfoImpl::_GetVtValue(_RefdObjPtr storage)
```

[Разбор связанной реализации](symbols-0766.md#sym-765099)

Комментарий исходника

```
Defined below.
```

<a id="sym-765041"></a>

## VtValueRef::_TypeInfoImpl::_StreamOut

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 334 · function

```
std::ostream & VtValueRef::_TypeInfoImpl::_StreamOut(_RefdObjPtr storage,std::ostream & out)
```

Границы Ctags · строки 334–337

```
336 Возвращает VtStreamOut(GetObj(storage), out)
```

<a id="sym-765042"></a>

## VtValueRef::_TypeInfoImpl::_IsArrayValued

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 339 · function

```
bool VtValueRef::_TypeInfoImpl::_IsArrayValued(_RefdObjPtr storage)
```

AST · строки 339–341

```
340 Возвращает VtIsArray<T>::value
```

<a id="sym-765043"></a>

## VtValueRef::_TypeInfoImpl::_GetElementTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 344 · function

```
std::type_info const & VtValueRef::_TypeInfoImpl::_GetElementTypeid(_RefdObjPtr ptr)
```

AST · строки 344–346

```
345 Возвращает _ArrayHelper<T>::GetElementTypeid()
```

<a id="sym-765044"></a>

## VtValueRef::_TypeInfoImpl::_GetNumElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 348 · function

```
size_t VtValueRef::_TypeInfoImpl::_GetNumElements(_RefdObjPtr ptr)
```

AST · строки 348–350

```
349 Возвращает _ArrayHelper<T>::GetNumElements(GetObj(ptr))
```

<a id="sym-765045"></a>

## VtValueRef::VtValueRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 366 · function

```
VtValueRef::VtValueRef()
```

AST · строки 366–366

```
366 Инициализирует — : _info(nullptr)
366 Пустое тело функции.
```

<a id="sym-765046"></a>

## VtValueRef::VtValueRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 368 · prototype

```
VtValueRef::VtValueRef(VtValueRef const &)
```

Явное объявление · строки 368–368

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-765047"></a>

## VtValueRef::VtValueRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 369 · prototype

```
VtValueRef::VtValueRef(VtValueRef &&)
```

Явное объявление · строки 369–369

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-765048"></a>

## VtValueRef::VtValueRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 374 · function

```
VtValueRef::VtValueRef(T && obj,std::enable_if_t<!std::is_same_v<std::decay_t<T>,VtValueRef> &&!std::is_same_v<std::decay_t<T>,VtValue>> * =0)
```

AST · строки 374–384

```
377 Операция — using TypeInfo = _TypeInfoFor<T>;
378 Операция — using TypeInfoType = typename TypeInfo::Type;
379 Операция — static_assert(!VtIsValueProxy<TypeInfoType>::value, "VtValueRef does not support proxies");
381 Объявляет — static const TypeInfo ti;
382 Вызывает ti.SetObj(obj, _ptr)
383 Записывает в _info значение std::addressof(ti)
```

<a id="sym-765049"></a>

## VtValueRef::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 387 · prototype

```
VtValueRef & VtValueRef::operator =(VtValueRef const & ref)
```

Явное объявление · строки 387–387

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-765050"></a>

## VtValueRef::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 388 · prototype

```
VtValueRef & VtValueRef::operator =(VtValueRef && ref)
```

Явное объявление · строки 388–388

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-765051"></a>

## VtValueRef::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 392 · prototype

```
VtValueRef & VtValueRef::operator =(T &&)
```

Явное объявление · строки 392–392

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-765052"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 395 · function

```
void swap(VtValueRef & lhs,VtValueRef & rhs)
```

AST · строки 395–398

```
396 Вызывает std::swap(lhs._ptr, rhs._ptr)
397 Вызывает std::swap(lhs._info, rhs._info)
```

<a id="sym-765053"></a>

## VtValueRef::IsHolding

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 403 · function

```
bool VtValueRef::IsHolding() const
```

AST · строки 403–405

```
404 Возвращает _info && _TypeIs<T>()
```

<a id="sym-765054"></a>

## VtValueRef::IsRValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 409 · function

```
bool VtValueRef::IsRValue() const
```

AST · строки 409–411

```
410 Возвращает _info && _info->isMutable
```

<a id="sym-765055"></a>

## VtValueRef::IsArrayValued

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 414 · prototype

```
VT_API bool VtValueRef::IsArrayValued() const
```

Комментарий исходника

```
Return true if this views a VtArray instance, false otherwise.
```

<a id="sym-765056"></a>

## VtValueRef::IsArrayEditValued

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 417 · prototype

```
VT_API bool VtValueRef::IsArrayEditValued() const
```

Комментарий исходника

```
Return true if this views a VtArrayEdit instance, false otherwise.
```

<a id="sym-765057"></a>

## VtValueRef::GetArraySize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 421 · function

```
size_t VtValueRef::GetArraySize() const
```

Возвращает результат _GetNumElements без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–421

```
421 Возвращает _GetNumElements()
```

<a id="sym-765058"></a>

## VtValueRef::GetTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 424 · function

```
std::type_info const & VtValueRef::GetTypeid() const
```

Границы Ctags с фрагментами · строки 424–426

```
425 Возвращает _info ? _info->typeInfo : typeid(void)
```

<a id="sym-765059"></a>

## VtValueRef::GetElementTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 431 · function

```
std::type_info const & VtValueRef::GetElementTypeid() const
```

Границы Ctags с фрагментами · строки 431–433

```
432 Возвращает _info ? _info->elementTypeInfo : typeid(void)
```

<a id="sym-765060"></a>

## VtValueRef::GetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 436 · prototype

```
VT_API TfType VtValueRef::GetType() const
```

Комментарий исходника

```
Returns the TfType of the type viewed by this value.
```

<a id="sym-765061"></a>

## VtValueRef::GetTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 439 · prototype

```
VT_API std::string VtValueRef::GetTypeName() const
```

Комментарий исходника

```
Return the type name of the viewed typeid.
```

<a id="sym-765062"></a>

## VtValueRef::GetKnownValueTypeIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 443 · function

```
int VtValueRef::GetKnownValueTypeIndex() const
```

Выбирает возвращаемое выражение по условию _info. При истинном условии вычисляется _info->knownTypeIndex, при ложном — -1.

AST · строки 443–445

```
444 Возвращает _info ? _info->knownTypeIndex : -1
```

<a id="sym-765063"></a>

## VtValueRef::UncheckedGet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 452 · function

```
_TypeInfoFor<T>::GetObjResultType VtValueRef::UncheckedGet() const
```

AST · строки 452–452

```
452 Возвращает _Get<T>()
```

<a id="sym-765064"></a>

## VtValueRef::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 464 · function

```
_TypeInfoFor<T>::GetObjResultType VtValueRef::Get() const
```

AST · строки 464–475

```
465 Операция — using Factory = Vt_DefaultValueFactory<T>;
469 Если (ARCH_UNLIKELY(!IsHolding<T>()))
470   Возвращает *(static_cast<T const *>( _FailGet(Factory::Invoke, typeid(T))))
474 Возвращает _Get<T>()
```

<a id="sym-765065"></a>

## VtValueRef::GetWithDefault

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 482 · function

```
T VtValueRef::GetWithDefault(T const & def=T ()) const
```

AST · строки 482–484

```
483 Возвращает IsHolding<T>() ? UncheckedGet<T>() : def
```

<a id="sym-765066"></a>

## VtValueRef::Remove

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 492 · function

```
T VtValueRef::Remove()
```

AST · строки 492–500

```
493 Если (IsHolding<T>())
494   Возвращает UncheckedRemove<T>()
496 Иначе
497   Вызывает _FailRemove(typeid(T))
499 Возвращает {}
```

<a id="sym-765067"></a>

## VtValueRef::UncheckedRemove

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 507 · function

```
T VtValueRef::UncheckedRemove()
```

AST · строки 507–512

```
508 Если (IsRValue())
509   Возвращает std::move(_GetMutable<T>())
511 Возвращает _Get<T>()
```

<a id="sym-765068"></a>

## VtValueRef::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 515 · function

```
bool VtValueRef::IsEmpty() const
```

Возвращает результат применения оператора ! к _info.

AST · строки 515–515

```
515 Возвращает !_info
```

<a id="sym-765069"></a>

## VtValueRef::operator VtValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 518 · prototype

```
VT_API VtValueRef::operator VtValue() const
```

Комментарий исходника

```
Implicitly convert to a VtValue by copying the viewed object.
```

<a id="sym-765070"></a>

## VtValueRef::CanHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 521 · prototype

```
VT_API bool VtValueRef::CanHash() const
```

Комментарий исходника

```
Return true if the viewed object provides a hash implementation.
```

<a id="sym-765071"></a>

## VtValueRef::GetHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 524 · prototype

```
VT_API size_t VtValueRef::GetHash() const
```

Комментарий исходника

```
Return a hash code for the viewed object by calling VtHashValue() on it.
```

<a id="sym-765072"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 526 · function

```
size_t hash_value(VtValueRef const & val)
```

Возвращает результат val.GetHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 526–528

```
527 Возвращает val.GetHash()
```

<a id="sym-765073"></a>

## VtValueRef::CanComposeOver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 535 · function

```
bool VtValueRef::CanComposeOver() const
```

AST · строки 535–537

```
536 Возвращает !_info || _info->canComposeOver
```

<a id="sym-765074"></a>

## VtValueRef::CanTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 544 · function

```
bool VtValueRef::CanTransform() const
```

AST · строки 544–546

```
545 Возвращает _info && _info->canTransform
```

<a id="sym-765075"></a>

## VtValueRef::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 549 · function

```
bool VtValueRef::operator ==(const VtValueRef & rhs) const
```

AST · строки 549–560

```
550 Объявляет — bool empty = IsEmpty(), rhsEmpty = rhs.IsEmpty();
551 Если (empty || rhsEmpty)
553   Возвращает empty == rhsEmpty
555 Если (_info == rhs._info)
557   Возвращает _info->Equal(_ptr, rhs._ptr)
559 Возвращает false
```

<a id="sym-765076"></a>

## VtValueRef::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 561 · function

```
bool VtValueRef::operator !=(const VtValueRef & rhs) const
```

AST · строки 561–561

```
561 Возвращает !(*this == rhs)
```

<a id="sym-765077"></a>

## VtValueRef::_GetNumElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 568 · prototype

```
VT_API size_t VtValueRef::_GetNumElements() const
```

Реализация для этой записи пока не установлена.

<a id="sym-765078"></a>

## VtValueRef::_TypeIs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 572 · function

```
bool VtValueRef::_TypeIs() const
```

AST · строки 572–580

```
573 Если (VtIsKnownValueType_Workaround<T>::value)
574   Возвращает _info->knownTypeIndex == VtGetKnownValueTypeIndex<T>()
576 Иначе
577   Объявляет — std::type_info const &t = typeid(T);
578   Возвращает TfSafeTypeCompare(_info->typeInfo, t)
```

<a id="sym-765079"></a>

## VtValueRef::_GetMutable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 584 · function

```
_TypeInfoFor<T>::GetMutableObjResultType VtValueRef::_GetMutable()
```

AST · строки 584–587

```
585 Операция — using TypeInfo = _TypeInfoFor<T>;
586 Возвращает TypeInfo::GetMutableObj(_ptr)
```

<a id="sym-765080"></a>

## VtValueRef::_Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 591 · function

```
_TypeInfoFor<T>::GetObjResultType VtValueRef::_Get() const
```

AST · строки 591–594

```
592 Операция — using TypeInfo = _TypeInfoFor<T>;
593 Возвращает TypeInfo::GetObj(_ptr)
```

<a id="sym-765081"></a>

## VtValueRef::_FailGet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 599 · prototype

```
VT_API void const * VtValueRef::_FailGet(Vt_DefaultValueHolder (* factory)(),std::type_info const & queryType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765082"></a>

## VtValueRef::_FailRemove

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 602 · prototype

```
VT_API void VtValueRef::_FailRemove(std::type_info const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-765083"></a>

## VtValueRef::_GetPythonObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 611 · prototype

```
VT_API TfPyObjWrapper VtValueRef::_GetPythonObject() const
```

Реализация для этой записи пока не установлена.

<a id="sym-765084"></a>

## VtValueRef::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 626 · function

```
VtValueRef const & VtValueRef::Get() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 626–628

```
627 Возвращает *this
```

<a id="sym-765085"></a>

## VtValueRef::UncheckedGet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 632 · function

```
VtValueRef const & VtValueRef::UncheckedGet() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 632–634

```
633 Возвращает *this
```

<a id="sym-765086"></a>

## VtValueRef::IsHolding

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 638 · function

```
bool VtValueRef::IsHolding() const
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 638–640

```
639 Возвращает true
```

<a id="sym-765087"></a>

## VtValueRef::IsHolding

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 645 · function

```
bool VtValueRef::IsHolding() const
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 645–647

```
646 Возвращает false
```

<a id="sym-765088"></a>

## VtMutableValueRef::VtMutableValueRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 665 · prototype

```
VtMutableValueRef::VtMutableValueRef()
```

Явное объявление · строки 665–665

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-765089"></a>

## VtMutableValueRef::VtMutableValueRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 668 · function

```
VtMutableValueRef::VtMutableValueRef(T & obj)
```

AST · строки 668–668

```
668 Инициализирует — : VtValueRef(obj)
668 Пустое тело функции.
```

<a id="sym-765090"></a>

## VtMutableValueRef::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 672 · function

```
VtMutableValueRef & VtMutableValueRef::operator =(T && obj)
```

Границы Ctags · строки 672–683

```
673 Операция — static_assert(std::is_same_v<T, typename Vt_ValueGetStored<T>::Type>, "Can only assign to VtMutableValueRef with a type T " "that stores as T");
676 Если (IsHolding<T>())
677   Записывает в _GetMutable<T>() значение std::forward<T>(obj)
679 Иначе
680   Вызывает _FailAssign(typeid(T))
682 Возвращает *this
```

<a id="sym-765091"></a>

## VtMutableValueRef::UncheckedAssign

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 686 · function

```
VtMutableValueRef & VtMutableValueRef::UncheckedAssign(T && obj)
```

Границы Ctags · строки 686–692

```
687 Операция — static_assert(std::is_same_v<T, typename Vt_ValueGetStored<T>::Type>, "Can only assign to VtMutableValueRef with a type T " "that stores as T");
690 Записывает в _GetMutable<T>() значение std::forward<T>(obj)
691 Возвращает *this
```

<a id="sym-765092"></a>

## VtMutableValueRef::Swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 700 · function

```
void VtMutableValueRef::Swap(T & rhs)
```

AST · строки 700–710

```
701 Операция — static_assert(std::is_same_v<T, typename Vt_ValueGetStored<T>::Type>, "Can only VtValueRef::Swap with a type T " "that stores as T");
704 Если (IsHolding<T>())
705   Вызывает UncheckedSwap(rhs)
707 Иначе
708   Вызывает _FailSwap(typeid(T))
```

<a id="sym-765093"></a>

## VtMutableValueRef::UncheckedSwap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 718 · function

```
void VtMutableValueRef::UncheckedSwap(T & rhs)
```

AST · строки 718–724

```
719 Операция — static_assert(std::is_same_v<T, typename Vt_ValueGetStored<T>::Type>, "Can only VtValueRef::Swap with a type T " "that stores as T");
722 Объявляет — using std::swap;
723 Вызывает swap(_GetMutable<T>(), rhs)
```

<a id="sym-765094"></a>

## VtMutableValueRef::Mutate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 731 · function

```
bool VtMutableValueRef::Mutate(Fn && mutateFn)
```

AST · строки 731–739

```
732 Операция — static_assert(std::is_same_v<T, typename Vt_ValueGetStored<T>::Type>, "Can only VtValueRef::Mutate a type T that stores as T");
734 Если (!IsHolding<T>())
735   Возвращает false
737 Вызывает UncheckedMutate<T>(std::forward<Fn>(mutateFn))
738 Возвращает true
```

<a id="sym-765095"></a>

## VtMutableValueRef::UncheckedMutate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 746 · function

```
void VtMutableValueRef::UncheckedMutate(Fn && mutateFn)
```

AST · строки 746–756

```
747 Операция — static_assert(std::is_same_v<T, typename Vt_ValueGetStored<T>::Type>, "Can only VtValueRef::Mutate a type T that stores as T");
752 Объявляет — T &stored = _GetMutable<T>();
753 Объявляет — T tmp = std::move(stored);
754 Вызывает std::forward<Fn>(mutateFn)(tmp)
755 Записывает в stored значение std::move(tmp)
```

<a id="sym-765096"></a>

## VtMutableValueRef::_FailAssign

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 759 · prototype

```
VT_API void VtMutableValueRef::_FailAssign(std::type_info const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-765097"></a>

## VtMutableValueRef::_FailSwap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 760 · prototype

```
VT_API void VtMutableValueRef::_FailSwap(std::type_info const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-765098"></a>

## VtValueRef::_TypeInfo::GetVtValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 780 · function

```
PXR_NAMESPACE_CLOSE_SCOPE PXR_NAMESPACE_OPEN_SCOPE VtValue VtValueRef::_TypeInfo::GetVtValue(_RefdObjPtr storage) const
```

Возвращает результат _getVtValue с аргументами storage. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 780–782

```
781 Возвращает _getVtValue(storage)
```

<a id="sym-765099"></a>

## VtValueRef::_TypeInfoImpl::_GetVtValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 786 · function

```
VtValue VtValueRef::_TypeInfoImpl::_GetVtValue(_RefdObjPtr storage)
```

Границы Ctags · строки 786–788

```
787 Возвращает VtValue { GetObj(storage) }
```

<a id="sym-765100"></a>

## PXR_BOOST_NAMESPACE::python::converter::arg_rvalue_from_python::arg_rvalue_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 814 · prototype

```
VT_API PXR_BOOST_NAMESPACE::python::converter::arg_rvalue_from_python::arg_rvalue_from_python(PyObject * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-765101"></a>

## PXR_BOOST_NAMESPACE::python::converter::arg_rvalue_from_python::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueRef.h, строка 816 · prototype

```
VT_API result_type PXR_BOOST_NAMESPACE::python::converter::arg_rvalue_from_python::operator ()()
```

Реализация для этой записи пока не установлена.

<a id="sym-765102"></a>

## Vt_TransformImpl::Can

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueTransform.h, строка 35 · prototype

```
VT_API bool Vt_TransformImpl::Can(VtValueRef obj,std::type_info const & xfType)
```

Реализация для этой записи пока не установлена.

<a id="sym-765103"></a>

## Vt_TransformImpl::Try

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueTransform.h, строка 39 · prototype

```
VT_API VtValue Vt_TransformImpl::Try(VtValueRef x,std::type_info const & xfType,void const * xfObj,TfFunctionRef<VtValue (VtValueRef)>)
```

Реализация для этой записи пока не установлена.

<a id="sym-765104"></a>

## VtValueCanTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueTransform.h, строка 51 · function

```
bool VtValueCanTransform(VtValueRef obj,Xf const & xfObj)
```

AST · строки 51–57

```
53 Если (obj.IsEmpty() || !obj.CanTransform())
54   Возвращает false
56 Возвращает Vt_TransformImpl::Can(obj, typeid(xfObj))
```

<a id="sym-765105"></a>

## VtValueTryTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueTransform.h, строка 64 · function

```
VtValue VtValueTryTransform(VtValueRef obj,Xf const & xfObj)
```

AST · строки 64–76

```
66 Если (obj.IsEmpty() || !obj.CanTransform())
67   Возвращает {}
70 Объявляет — auto erasedXf = [&xfObj](VtValueRef in) -> VtValue { return VtValueTryTransform(in, xfObj); };
73 Возвращает Vt_TransformImpl ::Try(obj, typeid(xfObj), static_cast<void const *>(std::addressof(xfObj)), erasedXf)
```

<a id="sym-765106"></a>

## VtValueTryTransform::__anon5c246a500102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueTransform.h, строка 70 · function

```
VtValue VtValueTryTransform::__anon5c246a500102(VtValueRef in)
```

Лямбда AST · строки 70–72

```
70 Захват лямбды — [&xfObj]
71 Возвращает VtValueTryTransform(in, xfObj)
```

<a id="sym-765107"></a>

## Vt_RegisterTypedTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueTransform.h, строка 80 · prototype

```
VT_API void Vt_RegisterTypedTransform(std::type_info const & objType,std::type_info const & xfType,void (* voidFn)(),VtValue (* xform)(VtValueRef,void const *,void (*)()))
```

Реализация для этой записи пока не установлена.

<a id="sym-765108"></a>

## Vt_RegisterTransformImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueTransform.h, строка 88 · function

```
void Vt_RegisterTransformImpl(T (* fn)(T const & obj,Xf const & xform))
```

AST · строки 88–148

```
90 Операция — static_assert(!VtIsKnownValueType<T>(), "Unexpected transform registration for one of the " "known value types");
94 Операция — static_assert(VtValueTypeCanTransform<T>::value, "Use VT_VALUE_TYPE_CAN_TRANSFORM or directly specialize " "VtValueTypeCanTransform<> before registering transform " "functionality");
99 Операция — using TypedFn = T (*)(T const &, Xf const &);
100 Операция — using VoidFn = void (*)();
102 Объявляет — VoidFn voidFn = reinterpret_cast<VoidFn>(fn);
103 Вызывает Vt_RegisterTypedTransform( typeid(T), typeid(Xf), voidFn, [](VtValueRef obj, void const *xf, void (*vFn)()) { TypedFn tFn = reinterpret_cast<TypedFn>(vFn); TF_DEV_AXIOM(obj.IsHolding<T>()); return VtValue { tFn(obj.UncheckedGet<T>(), *static_cast<Xf const *>(xf)) }; })
114 Если (RegisterForArrays)
116   Вызывает Vt_RegisterTypedTransform( typeid(VtArray<T>), typeid(Xf), voidFn, [](VtValueRef obj, void const *xf, void (*vFn)()) { TypedFn tFn = reinterpret_cast<TypedFn>(vFn); TF_DEV_AXIOM(obj.IsHolding<VtArray<T>>()); VtArray<T> const &src = obj.UncheckedGet<VtArray<T>>(); VtArray<T> xformed; T const *srcPtr = src.cdata(); Xf const &xform = *static_cast<Xf const *>(xf); xformed.resize(src.size(), [&](T *first, T *last) { while (first != last) { new (first++) T { tFn(*srcPtr++, xform) }; } }); return VtValue::Take(xformed); })
134   Вызывает Vt_RegisterTypedTransform( typeid(VtArrayEdit<T>), typeid(Xf), voidFn, [](VtValueRef obj, void const *xf, void (*vFn)()) { TypedFn tFn = reinterpret_cast<TypedFn>(vFn); TF_DEV_AXIOM(obj.IsHolding<VtArrayEdit<T>>()); VtArrayEdit<T> const &src = obj.UncheckedGet<VtArrayEdit<T>>(); VtArrayEdit<T> xformed = src; Xf const &xform = *static_cast<Xf const *>(xf); for (T &elem: xformed.GetMutableLiterals()) { elem = tFn(elem, xform); } return VtValue::Take(xformed); })
```

<a id="sym-765109"></a>

## Vt_RegisterTransformImpl::__anon5c246a500202

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueTransform.h, строка 105 · function

```
Vt_RegisterTransformImpl::__anon5c246a500202(VtValueRef obj, void const *xf, void (*vFn)())
```

Лямбда AST · строки 105–111

```
105 Захват лямбды — []
106 Объявляет — TypedFn tFn = reinterpret_cast<TypedFn>(vFn);
107 Вызывает TF_DEV_AXIOM(obj.IsHolding<T>())
108 Возвращает VtValue { tFn(obj.UncheckedGet<T>(), *static_cast<Xf const *>(xf)) }
```

<a id="sym-765110"></a>

## Vt_RegisterTransformImpl::__anon5c246a500302

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueTransform.h, строка 118 · function

```
Vt_RegisterTransformImpl::__anon5c246a500302(VtValueRef obj, void const *xf, void (*vFn)())
```

Лямбда AST · строки 118–131

```
118 Захват лямбды — []
119 Объявляет — TypedFn tFn = reinterpret_cast<TypedFn>(vFn);
120 Вызывает TF_DEV_AXIOM(obj.IsHolding<VtArray<T>>())
121 Объявляет — VtArray<T> const &src = obj.UncheckedGet<VtArray<T>>();
122 Объявляет — VtArray<T> xformed;
123 Объявляет — T const *srcPtr = src.cdata();
124 Объявляет — Xf const &xform = *static_cast<Xf const *>(xf);
125 Вызывает xformed.resize(src.size(), [&](T *first, T *last) { while (first != last) { new (first++) T { tFn(*srcPtr++, xform) }; } })
130 Возвращает VtValue::Take(xformed)
```

<a id="sym-765111"></a>

## Vt_RegisterTransformImpl::__anon5c246a500302::__anon5c246a500402

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueTransform.h, строка 125 · function

```
Vt_RegisterTransformImpl::__anon5c246a500302::__anon5c246a500402(T *first, T *last)
```

Лямбда AST · строки 125–129

```
125 Захват лямбды — [&]
126 Цикл с условием — while (first != last)
127   Операция — new (first++) T { tFn(*srcPtr++, xform) }
```

<a id="sym-765112"></a>

## Vt_RegisterTransformImpl::__anon5c246a500502

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueTransform.h, строка 136 · function

```
Vt_RegisterTransformImpl::__anon5c246a500502(VtValueRef obj, void const *xf, void (*vFn)())
```

Лямбда AST · строки 136–146

```
136 Захват лямбды — []
137 Объявляет — TypedFn tFn = reinterpret_cast<TypedFn>(vFn);
138 Вызывает TF_DEV_AXIOM(obj.IsHolding<VtArrayEdit<T>>())
139 Объявляет — VtArrayEdit<T> const &src = obj.UncheckedGet<VtArrayEdit<T>>();
140 Объявляет — VtArrayEdit<T> xformed = src;
141 Объявляет — Xf const &xform = *static_cast<Xf const *>(xf);
142 Перебор — for (T &elem: xformed.GetMutableLiterals())
143   Записывает в elem значение tFn(elem, xform)
145 Возвращает VtValue::Take(xformed)
```

<a id="sym-765113"></a>

## VtRegisterTransformNoArrays

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueTransform.h, строка 155 · function

```
void VtRegisterTransformNoArrays(T (* fn)(T const & obj,Xf const & xform))
```

AST · строки 155–158

```
157 Вызывает Vt_RegisterTransformImpl</*RegisterForArrays=*/false>(fn)
```

<a id="sym-765114"></a>

## VtRegisterTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueTransform.h, строка 166 · function

```
void VtRegisterTransform(T (* fn)(T const & obj,Xf const & xform))
```

AST · строки 166–169

```
168 Вызывает Vt_RegisterTransformImpl</*RegisterForArrays=*/true>(fn)
```

<a id="sym-765115"></a>

## Vt_RegisterErasedTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueTransform.h, строка 172 · prototype

```
VT_API void Vt_RegisterErasedTransform(std::type_info const & objType,void (* voidFn)(),VtValue (* xform)(VtValueRef,void (*)(),TfFunctionRef<VtValue (VtValueRef)>))
```

Реализация для этой записи пока не установлена.

<a id="sym-765116"></a>

## VtRegisterErasedTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueTransform.h, строка 184 · function

```
void VtRegisterErasedTransform(std::optional<T> (* fn)(T const & obj,TfFunctionRef<VtValue (VtValueRef)>))
```

AST · строки 184–214

```
187 Операция — static_assert(!VtIsKnownValueType<T>(), "Unexpected transform registration for one of the " "known value types");
191 Операция — static_assert(VtValueTypeCanTransform<T>::value, "Use VT_VALUE_TYPE_CAN_TRANSFORM or specialize " "VtValueTypeCanTransform<> before registering transform " "functionality");
196 Операция — using TypedFn = std::optional<T> (*)( T const &, TfFunctionRef<VtValue (VtValueRef)>);
198 Операция — using VoidFn = void (*)();
200 Объявляет — VoidFn voidFn = reinterpret_cast<VoidFn>(fn);
201 Вызывает Vt_RegisterErasedTransform( typeid(T), voidFn, [](VtValueRef obj, VoidFn vFn, TfFunctionRef<VtValue (VtValueRef)> xform) { TypedFn tFn = reinterpret_cast<TypedFn>(vFn); TF_DEV_AXIOM(obj.IsHolding<T>()); std::optional<T> optT = tFn(obj.UncheckedGet<T>(), xform); VtValue ret; if (optT) { ret = std::move(*optT); } return ret; })
```

<a id="sym-765117"></a>

## VtRegisterErasedTransform::__anon5c246a500602

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueTransform.h, строка 204 · function

```
VtRegisterErasedTransform::__anon5c246a500602(VtValueRef obj, VoidFn vFn, TfFunctionRef<VtValue (VtValueRef)> xform)
```

Лямбда AST · строки 204–213

```
203 Захват лямбды — []
205 Объявляет — TypedFn tFn = reinterpret_cast<TypedFn>(vFn);
206 Вызывает TF_DEV_AXIOM(obj.IsHolding<T>())
207 Объявляет — std::optional<T> optT = tFn(obj.UncheckedGet<T>(), xform);
208 Объявляет — VtValue ret;
209 Если (optT)
210   Записывает в ret значение std::move(*optT)
212 Возвращает ret
```

<a id="sym-765118"></a>

## Vt_ValueVisitDetail::Visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/visitValue.h, строка 24 · function

```
auto Vt_ValueVisitDetail::Visit(VtValue const & val,Visitor && visitor,int)
```

AST · строки 24–26

```
25 Возвращает std::forward<Visitor>(visitor)(val.UncheckedGet<T>())
```

<a id="sym-765119"></a>

## Vt_ValueVisitDetail::Visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/visitValue.h, строка 30 · function

```
auto Vt_ValueVisitDetail::Visit(VtValue const & val,Visitor && visitor,...)
```

AST · строки 30–32

```
31 Возвращает std::forward<Visitor>(visitor)(val)
```

<a id="sym-765120"></a>

## VtVisitValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/visitValue.h, строка 88 · function

```
auto VtVisitValue(VtValue const & value,Visitor && visitor)
```

AST с фрагментами · строки 88–109

```
92 Выбор ветви — switch (value.GetKnownValueTypeIndex())
95   Операция — #define VT_CASE_FOR_TYPE_INDEX(unused, elem) \ case VtGetKnownValueTypeIndex<VT_TYPE(elem)>(): \ return Vt_ValueVisitDetail::Visit<VT_TYPE(elem)>( \ value, std::forward<Visitor>(visitor), 0); \ break;
100   Вызывает VT_FOR_EACH_VALUE_TYPE(VT_CASE_FOR_TYPE_INDEX)
101   Операция — #undef VT_CASE_FOR_TYPE_INDEX
103   Ветка default
105     Возвращает Vt_ValueVisitDetail::Visit<VtValue>( value, std::forward<Visitor>(visitor), 0)
107     Выходит из ближайшего цикла или switch — break;
108 Операция — ;
```

<a id="sym-765121"></a>

## Vt_WrapArray::getitem_ellipsis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArray.h, строка 69 · function

```
object Vt_WrapArray::getitem_ellipsis(VtArray<T> const & self,object idx)
```

AST · строки 69–77

```
71 Объявляет — object ellipsis = object(handle<>(borrowed(Py_Ellipsis)));
72 Если (idx != ellipsis)
73   Вызывает PyErr_SetString(PyExc_TypeError, "unsupported index type")
74   Вызывает throw_error_already_set()
76 Возвращает object(self)
```

<a id="sym-765122"></a>

## Vt_WrapArray::getitem_index

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArray.h, строка 81 · function

```
object Vt_WrapArray::getitem_index(VtArray<T> const & self,int64_t idx)
```

AST · строки 81–86

```
83 Объявляет — static const bool throwError = true;
84 Записывает в idx значение TfPyNormalizeIndex(idx, self.size(), throwError)
85 Возвращает object(self[idx])
```

<a id="sym-765123"></a>

## Vt_WrapArray::getitem_slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArray.h, строка 90 · function

```
object Vt_WrapArray::getitem_slice(VtArray<T> const & self,slice idx)
```

AST · строки 90–107

```
92 Защищённый блок — try
93   Объявляет — slice::range<typename VtArray<T>::const_iterator> range = idx.get_indices(self.begin(), self.end());
95   Объявляет — const size_t setSize = 1 + (range.stop - range.start) / range.step;
96   Объявляет — VtArray<T> result(setSize);
97   Объявляет — size_t i = 0;
98   Цикл — for (; range.start != range.stop; range.start += range.step, ++i)
99     Записывает в result[i] значение *range.start
101   Записывает в result[i] значение *range.start
102   Возвращает object(result)
104   Обработчик исключения — catch (std::invalid_argument const &)
105     Возвращает object()
```

<a id="sym-765124"></a>

## Vt_WrapArray::setArraySlice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArray.h, строка 111 · function

```
void Vt_WrapArray::setArraySlice(VtArray<T> & self,S value,slice::range<T * > & range,size_t setSize,bool tile=false)
```

AST · строки 111–150

```
115 Объявляет — const size_t length = len(value);
116 Если (length == 0)
117   Вызывает TfPyThrowValueError("No values with which to set array slice.")
118 Если (!tile && length < setSize)
119   Объявляет — string msg = TfStringPrintf ("Not enough values to set slice.  Expected %zu, got %zu.", setSize, length);
122   Вызывает TfPyThrowValueError(msg)
127 Объявляет — std::vector<T> extracted;
128 Объявляет — extract<std::vector<T> > vectorExtraction(value);
129 Если (vectorExtraction.check())
130   Объявляет — std::vector<T> tmp = vectorExtraction();
131   Вызывает extracted.swap(tmp)
133 Иначе
134   Вызывает extracted.reserve(length)
135   Цикл — for (size_t i = 0; i != length; ++i)
136     Вызывает extracted.push_back(extract<T>(value[i]))
142 Если (range.step == 1 && length >= setSize)
143   Вызывает std::copy(extracted.begin(), extracted.begin() + setSize, range.start)
145 Иначе
146   Цикл — for (size_t i = 0; i != setSize; range.start += range.step, ++i)
147     Записывает в *range.start значение extracted[i % length]
```

<a id="sym-765125"></a>

## Vt_WrapArray::setArraySlice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArray.h, строка 154 · function

```
void Vt_WrapArray::setArraySlice(VtArray<T> & self,slice idx,object value,bool tile=false)
```

AST · строки 154–221

```
157 Объявляет — slice::range<T*> range;
158 Защищённый блок — try
159   Объявляет — T* data = self.data();
160   Записывает в range значение idx.get_indices(data, data + self.size())
162   Обработчик исключения — catch (std::invalid_argument const &)
164     Завершает вызов без значения
168 Объявляет — const size_t setSize = 1 + (range.stop - range.start) / range.step;
175 Если (extract< VtArray<T> &>(value).check())
176   Объявляет — const VtArray<T> val = extract< VtArray<T> >(value);
177   Объявляет — const size_t length = val.size();
178   Если (length == 0)
179     Вызывает TfPyThrowValueError("No values with which to set array slice.")
180   Если (!tile && length < setSize)
181     Объявляет — string msg = TfStringPrintf ("Not enough values to set slice.  Expected %zu, got %zu.", setSize, length);
184     Вызывает TfPyThrowValueError(msg)
188   Цикл — for (size_t i = 0; i != setSize; range.start += range.step, ++i)
189     Записывает в *range.start значение val[i % length]
194 Иначе
194   Если (extract<T>(value).check())
195     Если (!tile)
201     Объявляет — const T val = extract<T>(value);
202     Цикл — for (size_t i = 0; i != setSize; range.start += range.step, ++i)
203       Записывает в *range.start значение val
208   Иначе
208     Если (extract<list>(value).check())
209       Вызывает setArraySlice(self, extract<list>(value)(), range, setSize, tile)
213     Иначе
213       Если (extract<tuple>(value).check())
214         Вызывает setArraySlice(self, extract<tuple>(value)(), range, setSize, tile)
218       Иначе
219         Вызывает setArraySlice(self, list(value), range, setSize, tile)
```

<a id="sym-765126"></a>

## Vt_WrapArray::setitem_ellipsis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArray.h, строка 226 · function

```
void Vt_WrapArray::setitem_ellipsis(VtArray<T> & self,object idx,object value)
```

AST · строки 226–234

```
228 Объявляет — object ellipsis = object(handle<>(borrowed(Py_Ellipsis)));
229 Если (idx != ellipsis)
230   Вызывает PyErr_SetString(PyExc_TypeError, "unsupported index type")
231   Вызывает throw_error_already_set()
233 Вызывает setArraySlice(self, slice(0, self.size()), value)
```

<a id="sym-765127"></a>

## Vt_WrapArray::setitem_index

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArray.h, строка 238 · function

```
void Vt_WrapArray::setitem_index(VtArray<T> & self,int64_t idx,object value)
```

AST · строки 238–242

```
240 Записывает в idx значение TfPyNormalizeIndex(idx, self.size(), /*throwError=*/true)
241 Вызывает setArraySlice(self, slice(idx, idx+1), value, /*tile=*/true)
```

<a id="sym-765128"></a>

## Vt_WrapArray::setitem_slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArray.h, строка 246 · function

```
void Vt_WrapArray::setitem_slice(VtArray<T> & self,slice idx,object value)
```

Передаёт управление setArraySlice с аргументами self, idx, value. Сам вызов записан как отдельная инструкция.

AST · строки 246–249

```
248 Вызывает setArraySlice(self, idx, value)
```

<a id="sym-765129"></a>

## Vt_WrapArray::GetVtArrayName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArray.h, строка 253 · prototype

```
VT_API string Vt_WrapArray::GetVtArrayName()
```

Реализация для этой записи пока не установлена.

<a id="sym-765130"></a>

## Vt_WrapArray::Vt_IsAnySameImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArray.h, строка 256 · function

```
bool Vt_WrapArray::Vt_IsAnySameImpl(TfMetaList<Ts...>)
```

AST · строки 256–258

```
257 Возвращает (std::is_same_v<T, Ts> || ...)
```

<a id="sym-765131"></a>

## Vt_WrapArray::Vt_IsAnySame

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArray.h, строка 261 · function

```
bool Vt_WrapArray::Vt_IsAnySame()
```

AST · строки 261–263

```
262 Возвращает Vt_IsAnySameImpl<T>(TypeList{})
```

<a id="sym-765132"></a>

## Vt_WrapArray::_IsFinite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArray.h, строка 278 · function

```
bool Vt_WrapArray::_IsFinite(T const & value)
```

Возвращает результат std::isfinite с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–280

```
279 Возвращает std::isfinite(value)
```

<a id="sym-765133"></a>

## Vt_WrapArray::_IsFinite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArray.h, строка 281 · function

```
bool Vt_WrapArray::_IsFinite(GfHalf const & value)
```

AST · строки 281–283

```
282 Возвращает std::isfinite(static_cast<float>(value))
```

<a id="sym-765134"></a>

## Vt_WrapArray::streamValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArray.h, строка 286 · function

```
void Vt_WrapArray::streamValue(std::ostringstream & stream,T const & value)
```

AST · строки 286–304

```
289 Если (Vt_IsAnySame<T, Vt_OptimizedStreamIntegralTypes>())
290   Операция — stream << value
293 Иначе
293   Если (GfIsFloatingPoint<T>::value)
294     Если (_IsFinite(value))
295       Операция — stream << value
297     Иначе
298       Операция — stream << TfPyRepr(value)
301   Иначе
302     Операция — stream << TfPyRepr(value)
```

<a id="sym-765135"></a>

## Vt_WrapArray::Vt_ComputeEffectiveRankAndLastDimSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArray.h, строка 308 · prototype

```
VT_API unsigned int Vt_WrapArray::Vt_ComputeEffectiveRankAndLastDimSize(Vt_ShapeData const * sd,size_t * lastDimSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-765136"></a>

## Vt_WrapArray::__repr__

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArray.h, строка 312 · function

```
string Vt_WrapArray::__repr__(VtArray<T> const & self)
```

AST · строки 312–355

```
314 Если (self.empty())
315   Возвращает TF_PY_REPR_PREFIX + TfStringPrintf("%s()", GetVtArrayName<VtArray<T> >().c_str())
318 Объявляет — std::ostringstream stream;
319 Вызывает stream.precision(17)
320 Операция — stream << "("
321 Цикл — for (size_t i = 0; i < self.size(); ++i)
322   Операция — stream << (i ? ", " : "")
323   Вызывает streamValue(stream, self[i])
325 Операция — stream << (self.size() == 1 ? ",)" : ")")
327 Объявляет — const std::string repr = TF_PY_REPR_PREFIX + TfStringPrintf("%s(%zd, %s)", GetVtArrayName<VtArray<T> >().c_str(), self.size(), stream.str().c_str());
339 Объявляет — Vt_ShapeData const *shapeData = self._GetShapeData();
340 Объявляет — size_t lastDimSize = 0;
341 Объявляет — unsigned int rank = Vt_ComputeEffectiveRankAndLastDimSize(shapeData, &lastDimSize);
343 Если (rank > 1)
344   Объявляет — std::string shapeStr = "(";
345   Цикл — for (size_t i = 0; i != rank-1; ++i)
346     Обновляет shapeStr операцией += с TfStringPrintf( i ? ", %d" : "%d", shapeData->otherDims[i])
349   Обновляет shapeStr операцией += с TfStringPrintf(", %zu)", lastDimSize)
350   Возвращает TfStringPrintf("<%s with shape %s>", repr.c_str(), shapeStr.c_str())
354 Возвращает repr
```

<a id="sym-765137"></a>

## Vt_WrapArray::VtArray__init__

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArray.h, строка 358 · function

```
VtArray<T> * Vt_WrapArray::VtArray__init__(object const & values)
```

AST · строки 358–368

```
361 Объявляет — unique_ptr<VtArray<T> > ret(new VtArray<T>(len(values)));
365 Объявляет — static const bool tile = true;
366 Вызывает setArraySlice(*ret, slice(0, ret->size()), values, tile)
367 Возвращает ret.release()
```

<a id="sym-765138"></a>

## Vt_WrapArray::VtArray__init__2

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArray.h, строка 370 · function

```
VtArray<T> * Vt_WrapArray::VtArray__init__2(size_t size,object const & values)
```

AST · строки 370–381

```
373 Объявляет — unique_ptr<VtArray<T> > ret(new VtArray<T>(size));
377 Объявляет — static const bool tile = true;
378 Вызывает setArraySlice(*ret, slice(0, ret->size()), values, tile)
380 Возвращает ret.release()
```

<a id="sym-765139"></a>

## _VtStr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArray.h, строка 399 · function

```
std::string _VtStr(T const & self)
```

Возвращает результат TfStringify с аргументами self. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–402

```
401 Возвращает TfStringify(self)
```

<a id="sym-765140"></a>

## VtWrapArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArray.h, строка 405 · function

```
void VtWrapArray()
```

AST с фрагментами · строки 405–491

```
407 Объявляет — using namespace Vt_WrapArray;
409 Операция — typedef T This;
410 Операция — typedef typename This::ElementType Type;
412 Объявляет — string name = GetVtArrayName<This>();
413 Объявляет — string typeStr = ArchGetDemangled(typeid(Type));
414 Объявляет — string docStr = TfStringPrintf("An array of type %s.", typeStr.c_str());
416 Объявляет — auto selfCls = class_<This>(name.c_str(), docStr.c_str(), no_init) .setattr("_isVtArray", true) .def(TfTypePythonClass()) .def(init<>()) .def("__init__", make_constructor(VtArray__init__<Type>), (const char *) "__init__(values)\n\n" "values: a sequence (tuple, list, or another VtArray with " "element type convertible to the new array's element type)\n\n" ) .def("__init__", make_constructor(VtArray__init__2<Type>)) .def(init<unsigned int>()) .def("__getitem__", getitem_ellipsis<Type>) .def("__getitem__", getitem_slice<Type>) .def("__getitem__", getitem_index<Type>) .def("__setitem__", setitem_ellipsis<Type>) .def("__setitem__", setitem_slice<Type>) .def("__setitem__", setitem_index<Type>) .def("__len__", &This::size) .def("__iter__", iterator<This>()) .def("__repr__", __repr__<Type>) // .def(str(self)) .def("__str__", _VtStr<T>) .def(self == self) .def(self != self)
446 Ветка препроцессора — #ifdef NUMERIC_OPERATORS
447   Операция — #define ADDITION_OPERATOR
448   Операция — #define SUBTRACTION_OPERATOR
449   Операция — #define MULTIPLICATION_OPERATOR
450   Операция — #define DIVISION_OPERATOR
451   Операция — #define UNARY_NEG_OPERATOR
454 Ветка препроцессора — #ifdef ADDITION_OPERATOR
455   Вызывает VTOPERATOR_WRAPDECLARE(+,__add__,__radd__)
457 Ветка препроцессора — #ifdef SUBTRACTION_OPERATOR
458   Вызывает VTOPERATOR_WRAPDECLARE(-,__sub__,__rsub__)
460 Ветка препроцессора — #ifdef MULTIPLICATION_OPERATOR
461   Вызывает VTOPERATOR_WRAPDECLARE(*,__mul__,__rmul__)
463 Ветка препроцессора — #ifdef DIVISION_OPERATOR
464   Фрагмент с неоднозначным синтаксисом — VTOPERATOR_WRAPDECLARE(/,__div__,__rdiv__)
466 Ветка препроцессора — #ifdef MOD_OPERATOR
467   Вызывает VTOPERATOR_WRAPDECLARE(%,__mod__,__rmod__)
469 Ветка препроцессора — #ifdef DOUBLE_MULT_OPERATOR
470   Фрагмент с неоднозначным синтаксисом — .def(self * double()) .def(double() * self)
473 Ветка препроцессора — #ifdef DOUBLE_DIV_OPERATOR
474   Фрагмент с неоднозначным синтаксисом — .def(self / double())
476 Ветка препроцессора — #ifdef UNARY_NEG_OPERATOR
477   Фрагмент с неоднозначным синтаксисом — .def(- self)
480 Операция — ;
483 Вызывает TfPyContainerConversions::from_python_sequence< This, TfPyContainerConversions:: variable_capacity_all_items_convertible_policy>()
489 Вызывает implicitly_convertible<This, TfSpan<Type> >()
490 Вызывает implicitly_convertible<This, TfSpan<const Type> >()
```

<a id="sym-765141"></a>

## Vt_ConvertFromPySequenceOrIter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArray.h, строка 495 · function

```
VtValue Vt_ConvertFromPySequenceOrIter(TfPyObjWrapper const & obj)
```

AST · строки 495–533

```
497 Операция — typedef typename Array::ElementType ElemType;
498 Объявляет — TfPyLock lock;
499 Если (PySequence_Check(obj.ptr()))
500   Объявляет — Py_ssize_t len = PySequence_Length(obj.ptr());
501   Объявляет — Array result(len);
502   Объявляет — ElemType *elem = result.data();
503   Цикл — for (Py_ssize_t i = 0; i != len; ++i)
504     Объявляет — pxr_boost::python::handle<> h(PySequence_ITEM(obj.ptr(), i));
505     Если (!h)
506       Если (PyErr_Occurred())
507         Вызывает PyErr_Clear()
508       Возвращает VtValue()
510     Объявляет — pxr_boost::python::extract<ElemType> e(h.get());
511     Если (!e.check())
512       Возвращает VtValue()
513     Записывает в *elem++ значение e()
515   Возвращает VtValue(result)
516 Иначе
516   Если (PyIter_Check(obj.ptr()))
517     Объявляет — Array result;
518     Цикл с условием — while (PyObject *item = PyIter_Next(obj.ptr()))
519       Объявляет — pxr_boost::python::handle<> h(item);
520       Если (!h)
521         Если (PyErr_Occurred())
522           Вызывает PyErr_Clear()
523         Возвращает VtValue()
525       Объявляет — pxr_boost::python::extract<ElemType> e(h.get());
526       Если (!e.check())
527         Возвращает VtValue()
528       Вызывает result.push_back(e())
530     Возвращает VtValue(result)
532 Возвращает VtValue()
```

<a id="sym-765142"></a>

## Vt_ConvertFromRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArray.h, строка 537 · function

```
VtValue Vt_ConvertFromRange(Iter begin,Iter end)
```

AST · строки 537–548

```
539 Операция — typedef typename Array::ElementType ElemType;
540 Объявляет — Array result(distance(begin, end));
541 Цикл — for (ElemType *e = result.data(); begin != end; ++begin)
542   Объявляет — VtValue cast = VtValue::Cast<ElemType>(*begin);
543   Если (cast.IsEmpty())
544     Возвращает cast
545   Вызывает cast.Swap(*e++)
547 Возвращает VtValue(result)
```

<a id="sym-765143"></a>

## Vt_CastToArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArray.h, строка 552 · function

```
VtValue Vt_CastToArray(VtValue const & v)
```

AST · строки 552–563

```
553 Объявляет — VtValue ret;
554 Объявляет — TfPyObjWrapper obj;
556 Если (v.IsHolding<TfPyObjWrapper>())
557   Записывает в ret значение Vt_ConvertFromPySequenceOrIter<T>(v.UncheckedGet<TfPyObjWrapper>())
558 Иначе
558   Если (v.IsHolding<std::vector<VtValue> >())
559     Объявляет — std::vector<VtValue> const &vec = v.UncheckedGet<std::vector<VtValue> >();
560     Записывает в ret значение Vt_ConvertFromRange<T>(vec.begin(), vec.end())
562 Возвращает ret
```

<a id="sym-765144"></a>

## VtRegisterValueCastsFromPythonSequencesToArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArray.h, строка 567 · function

```
void VtRegisterValueCastsFromPythonSequencesToArray()
```

AST · строки 567–572

```
569 Операция — typedef VtArray<Elem> Array;
570 Вызывает VtValue::RegisterCast<TfPyObjWrapper, Array>(Vt_CastToArray<Array>)
571 Вызывает VtValue::RegisterCast<std::vector<VtValue>, Array>(Vt_CastToArray<Array>)
```

<a id="sym-765145"></a>

## VtWrapArrayEdit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArrayEdit.h, строка 24 · function

```
PXR_NAMESPACE_OPEN_SCOPE void VtWrapArrayEdit()
```

AST · строки 24–95

```
26 Объявляет — using namespace pxr_boost::python;
27 Объявляет — using namespace Vt_WrapArray;
29 Операция — using Array = typename ArrayEdit::Array;
30 Операция — using ElementType = typename ArrayEdit::ElementType;
32 Объявляет — const std::string name = GetVtArrayName<Array>() + "Edit";
34 Вызывает class_<ArrayEdit>(name.c_str()) .def(init<ArrayEdit const &>()) .def(self == self) .def(self != self) .def("__hash__", +[](ArrayEdit const &self) { return TfHash{}(self); }) .def("IsIdentity", &ArrayEdit::IsIdentity) .def("ComposeOver", +[](ArrayEdit const &self, ArrayEdit const &weaker) { return self.ComposeOver(weaker); }) .def("ComposeOver", +[](ArrayEdit const &self, Array const &weaker) { return self.ComposeOver(weaker); })
53 Операция — using Builder = VtArrayEditBuilder<ElementType>;
54 Вызывает class_<Builder>((name + "Builder").c_str()) .def("Write", &Builder::Write, (arg("elem"), arg("index")), return_self<>()) .def("WriteRef", &Builder::WriteRef, (arg("srcIndex"), arg("dstIndex")), return_self<>()) .def("Insert", &Builder::Insert, (arg("elem"), arg("index")), return_self<>()) .def("InsertRef", &Builder::InsertRef, (arg("srcIndex"), arg("dstIndex")), return_self<>()) .def("Prepend", &Builder::Prepend, (arg("elem")), return_self<>()) .def("PrependRef", &Builder::PrependRef, (arg("srcIndex")), return_self<>()) .def("Append", &Builder::Append, (arg("elem")), return_self<>()) .def("AppendRef", &Builder::AppendRef, (arg("srcIndex")), return_self<>()) .def("EraseRef", &Builder::EraseRef, (arg("index")), return_self<>()) .def("MinSize", +[](Builder &self, int64_t size) { self.MinSize(size); }, (arg("size")), return_self<>()) .def("MinSize", +[](Builder &self, int64_t size, ElementType const &fill) { self.MinSize(size, fill); }, (arg("size"), arg("fill")), return_self<>()) .def("MaxSize", &Builder::MaxSize, (arg("size")), return_self<>()) .def("SetSize", +[](Builder &self, int64_t size) { self.SetSize(size); }, (arg("size")), return_self<>()) .def("SetSize", +[](Builder &self, int64_t size, ElementType const &fill) { self.SetSize(size, fill); }, (arg("size"), arg("fill")), return_self<>()) .def("FinalizeAndReset", &Builder::FinalizeAndReset) .def("Optimize", +[](ArrayEdit edit) { return Builder::Optimize(std::move(edit)); }, (arg("edit"))) .staticmethod("Optimize")
```

<a id="sym-765146"></a>

## VtWrapArrayEdit::__anond2ff2c560102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArrayEdit.h, строка 39 · function

```
VtWrapArrayEdit::__anond2ff2c560102(ArrayEdit const &self)
```

Лямбда AST · строки 39–41

```
39 Захват лямбды — []
40 Возвращает TfHash{}(self)
```

<a id="sym-765147"></a>

## VtWrapArrayEdit::__anond2ff2c560202

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArrayEdit.h, строка 44 · function

```
VtWrapArrayEdit::__anond2ff2c560202(ArrayEdit const &self, ArrayEdit const &weaker)
```

Лямбда AST · строки 44–46

```
44 Захват лямбды — []
45 Возвращает self.ComposeOver(weaker)
```

<a id="sym-765148"></a>

## VtWrapArrayEdit::__anond2ff2c560302

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArrayEdit.h, строка 48 · function

```
VtWrapArrayEdit::__anond2ff2c560302(ArrayEdit const &self, Array const &weaker)
```

Лямбда AST · строки 48–50

```
48 Захват лямбды — []
49 Возвращает self.ComposeOver(weaker)
```

<a id="sym-765149"></a>

## VtWrapArrayEdit::__anond2ff2c560402

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArrayEdit.h, строка 72 · function

```
VtWrapArrayEdit::__anond2ff2c560402(Builder &self, int64_t size)
```

Лямбда AST · строки 72–74

```
72 Захват лямбды — []
73 Вызывает self.MinSize(size)
```

<a id="sym-765150"></a>

## VtWrapArrayEdit::__anond2ff2c560502

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArrayEdit.h, строка 77 · function

```
VtWrapArrayEdit::__anond2ff2c560502(Builder &self, int64_t size, ElementType const &fill)
```

Лямбда AST · строки 77–79

```
77 Захват лямбды — []
78 Вызывает self.MinSize(size, fill)
```

<a id="sym-765151"></a>

## VtWrapArrayEdit::__anond2ff2c560602

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArrayEdit.h, строка 82 · function

```
VtWrapArrayEdit::__anond2ff2c560602(Builder &self, int64_t size)
```

Лямбда AST · строки 82–84

```
82 Захват лямбды — []
83 Вызывает self.SetSize(size)
```

<a id="sym-765152"></a>

## VtWrapArrayEdit::__anond2ff2c560702

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArrayEdit.h, строка 86 · function

```
VtWrapArrayEdit::__anond2ff2c560702(Builder &self, int64_t size, ElementType const &fill)
```

Лямбда AST · строки 86–88

```
86 Захват лямбды — []
87 Вызывает self.SetSize(size, fill)
```

<a id="sym-765153"></a>

## VtWrapArrayEdit::__anond2ff2c560802

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/wrapArrayEdit.h, строка 90 · function

```
VtWrapArrayEdit::__anond2ff2c560802(ArrayEdit edit)
```

Лямбда AST · строки 90–92

```
90 Захват лямбды — []
91 Возвращает Builder::Optimize(std::move(edit))
```

<a id="sym-765154"></a>

## Work_DetachedTask::Work_DetachedTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/detachedTask.h, строка 26 · function

```
Work_DetachedTask::Work_DetachedTask(Fn && fn)
```

AST · строки 26–26

```
26 Инициализирует — : _fn(std::move(fn))
26 Пустое тело функции.
```

<a id="sym-765155"></a>

## Work_DetachedTask::Work_DetachedTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/detachedTask.h, строка 27 · function

```
Work_DetachedTask::Work_DetachedTask(Fn const & fn)
```

AST · строки 27–27

```
27 Инициализирует — : _fn(fn)
27 Пустое тело функции.
```

<a id="sym-765156"></a>

## Work_DetachedTask::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/detachedTask.h, строка 28 · function

```
void Work_DetachedTask::operator ()() const
```

AST · строки 28–32

```
29 Объявляет — TfErrorMark m;
30 Вызывает _fn()
31 Вызывает m.Clear()
```

<a id="sym-765157"></a>

## WorkRunDetachedTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/detachedTask.h, строка 40 · function

```
void WorkRunDetachedTask(Fn && fn)
```

AST · строки 40–51

```
42 Операция — using FnType = typename std::remove_reference<Fn>::type;
43 Объявляет — Work_DetachedTask<FnType> task(std::forward<Fn>(fn));
44 Если (WorkHasConcurrency())
45   Операция — PXR_WORK_IMPL_NAMESPACE_USING_DIRECTIVE
46   Вызывает WorkImpl_RunDetachedTask<Work_DetachedTask<FnType>>(std::move(task))
48 Иначе
49   Вызывает task()
```

<a id="sym-765158"></a>

## Work_Dispatcher::Work_Dispatcher

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/dispatcher.h, строка 36 · prototype

```
WORK_API Work_Dispatcher::Work_Dispatcher()
```

Комментарий исходника

```
Prevent construction of the work dispatcher base class.
```

<a id="sym-765159"></a>

## Work_Dispatcher::~Work_Dispatcher

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/dispatcher.h, строка 40 · prototype

```
WORK_API Work_Dispatcher::~Work_Dispatcher()
```

Комментарий исходника

```
Wait() for any pending tasks to complete, then destroy the dispatcher.
```

<a id="sym-765160"></a>

## Work_Dispatcher::Work_Dispatcher

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/dispatcher.h, строка 42 · prototype

```
Work_Dispatcher::Work_Dispatcher(Work_Dispatcher const &)
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-765161"></a>

## Work_Dispatcher::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/dispatcher.h, строка 43 · prototype

```
Work_Dispatcher & Work_Dispatcher::operator =(Work_Dispatcher const &)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-765162"></a>

## Work_Dispatcher::Run

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/dispatcher.h, строка 58 · prototype

```
void Work_Dispatcher::Run(Callable && c,A1 && a1,A2 && a2,...AN && aN)
```

Комментарий исходника

```
Add work for the dispatcher to run.

Before a call to Wait() is made it is safe for any client to invoke
Run().  Once Wait() is invoked, it is \b only safe to invoke Run() from
within the execution of tasks already added via Run().

This function does not block, in general.  It may block if concurrency
is limited to 1.  The added work may be not yet started, may be started
but not completed, or may be completed upon return.  No guarantee is
made.
```

<a id="sym-765163"></a>

## Work_Dispatcher::Run

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/dispatcher.h, строка 63 · function

```
void Work_Dispatcher::Run(Callable && c)
```

AST · строки 63–75

```
64 Если (TfMallocTag::IsInitialized())
65   Вызывает _dispatcher.Run( _MallocTagsInvokerTask< typename std::remove_reference<Callable>::type>( std::forward<Callable>(c), &_errors))
70 Иначе
71   Вызывает _dispatcher.Run( _InvokerTask<typename std::remove_reference<Callable>::type>( std::forward<Callable>(c), &_errors))
```

<a id="sym-765164"></a>

## Work_Dispatcher::Run

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/dispatcher.h, строка 78 · function

```
void Work_Dispatcher::Run(Callable && c,A0 && a0,Args &&...args)
```

AST · строки 78–82

```
79 Вызывает Run(std::bind(std::forward<Callable>(c), std::forward<A0>(a0), std::forward<Args>(args)...))
```

<a id="sym-765165"></a>

## Work_Dispatcher::Wait

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/dispatcher.h, строка 87 · prototype

```
WORK_API void Work_Dispatcher::Wait()
```

Комментарий исходника

```
Block until the work started by Run() completes.
```

<a id="sym-765166"></a>

## Work_Dispatcher::Cancel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/dispatcher.h, строка 99 · prototype

```
WORK_API void Work_Dispatcher::Cancel()
```

Комментарий исходника

```
Cancel remaining work and return immediately.

Calling this function affects task that are being run directly
by this dispatcher. If any of these tasks are using their own
dispatchers to run tasks, these dispatchers will not be affected
and these tasks will run to completion, unless they are also
explicitly cancelled.

This call does not block.  Call Wait() after Cancel() to wait for
pending tasks to complete.
```

<a id="sym-765167"></a>

## Work_Dispatcher::IsCancelled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/dispatcher.h, строка 103 · prototype

```
WORK_API bool Work_Dispatcher::IsCancelled() const
```

Комментарий исходника

```
Returns true if Cancel() has been called.  Calling Wait() will reset the
cancel state.
```

<a id="sym-765168"></a>

## Work_Dispatcher::_InvokerTask::_InvokerTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/dispatcher.h, строка 113 · function

```
Work_Dispatcher::_InvokerTask::_InvokerTask(Fn && fn,_ErrorTransports * err)
```

AST · строки 113–115

```
114 Инициализирует — : _fn(std::move(fn)) , _errors(err)
115 Пустое тело функции.
```

<a id="sym-765169"></a>

## Work_Dispatcher::_InvokerTask::_InvokerTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/dispatcher.h, строка 117 · function

```
Work_Dispatcher::_InvokerTask::_InvokerTask(Fn const & fn,_ErrorTransports * err)
```

AST · строки 117–119

```
118 Инициализирует — : _fn(fn) , _errors(err)
119 Пустое тело функции.
```

<a id="sym-765170"></a>

## Work_Dispatcher::_InvokerTask::_InvokerTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/dispatcher.h, строка 122 · prototype

```
Work_Dispatcher::_InvokerTask::_InvokerTask(_InvokerTask && other)
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-765171"></a>

## Work_Dispatcher::_InvokerTask::_InvokerTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/dispatcher.h, строка 123 · prototype

```
Work_Dispatcher::_InvokerTask::_InvokerTask(const _InvokerTask & other)
```

Явное объявление · строки 123–123

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-765172"></a>

## Work_Dispatcher::_InvokerTask::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/dispatcher.h, строка 124 · prototype

```
_InvokerTask & Work_Dispatcher::_InvokerTask::operator =(const _InvokerTask & other)
```

Явное объявление · строки 124–124

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-765173"></a>

## Work_Dispatcher::_InvokerTask::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/dispatcher.h, строка 126 · function

```
void Work_Dispatcher::_InvokerTask::operator ()() const
```

AST · строки 126–131

```
127 Объявляет — TfErrorMark m;
128 Вызывает _fn()
129 Если (!m.IsClean())
130   Вызывает Work_Dispatcher::_TransportErrors(m, _errors)
```

<a id="sym-765174"></a>

## Work_Dispatcher::_MallocTagsInvokerTask::_MallocTagsInvokerTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/dispatcher.h, строка 143 · function

```
Work_Dispatcher::_MallocTagsInvokerTask::_MallocTagsInvokerTask(Fn && fn,_ErrorTransports * err)
```

AST · строки 143–147

```
144 Инициализирует — : _fn(std::move(fn)) , _errors(err) , _mallocTagStack(TfMallocTag::GetCurrentStackState())
147 Пустое тело функции.
```

<a id="sym-765175"></a>

## Work_Dispatcher::_MallocTagsInvokerTask::_MallocTagsInvokerTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/dispatcher.h, строка 149 · function

```
Work_Dispatcher::_MallocTagsInvokerTask::_MallocTagsInvokerTask(Fn const & fn,_ErrorTransports * err)
```

AST · строки 149–152

```
150 Инициализирует — : _fn(fn) , _errors(err) , _mallocTagStack(TfMallocTag::GetCurrentStackState())
152 Пустое тело функции.
```

<a id="sym-765176"></a>

## Work_Dispatcher::_MallocTagsInvokerTask::_MallocTagsInvokerTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/dispatcher.h, строка 155 · prototype

```
Work_Dispatcher::_MallocTagsInvokerTask::_MallocTagsInvokerTask(_MallocTagsInvokerTask && other)
```

Явное объявление · строки 155–155

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-765177"></a>

## Work_Dispatcher::_MallocTagsInvokerTask::_MallocTagsInvokerTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/dispatcher.h, строка 156 · prototype

```
Work_Dispatcher::_MallocTagsInvokerTask::_MallocTagsInvokerTask(const _MallocTagsInvokerTask & other)
```

Явное объявление · строки 156–156

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-765178"></a>

## Work_Dispatcher::_MallocTagsInvokerTask::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/dispatcher.h, строка 158 · prototype

```
_MallocTagsInvokerTask & Work_Dispatcher::_MallocTagsInvokerTask::operator =(const _MallocTagsInvokerTask & other)
```

Явное объявление · строки 158–158

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-765179"></a>

## Work_Dispatcher::_MallocTagsInvokerTask::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/dispatcher.h, строка 160 · function

```
void Work_Dispatcher::_MallocTagsInvokerTask::operator ()() const
```

AST · строки 160–166

```
161 Объявляет — TfErrorMark m;
162 Объявляет — TfMallocTag::StackOverride ovr(_mallocTagStack);
163 Вызывает _fn()
164 Если (!m.IsClean())
165   Вызывает Work_Dispatcher::_TransportErrors(m, _errors)
```

<a id="sym-765180"></a>

## Work_Dispatcher::_TransportErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/dispatcher.h, строка 176 · prototype

```
WORK_API void Work_Dispatcher::_TransportErrors(const TfErrorMark & m,_ErrorTransports * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-765181"></a>

## Work_DeprecatedMutableTask::Work_DeprecatedMutableTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/dispatcher.h, строка 228 · function

```
Work_DeprecatedMutableTask::Work_DeprecatedMutableTask(Fn && fn)
```

AST · строки 228–229

```
229 Инициализирует — : _fn(std::move(fn))
229 Пустое тело функции.
```

<a id="sym-765182"></a>

## Work_DeprecatedMutableTask::Work_DeprecatedMutableTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/dispatcher.h, строка 231 · function

```
Work_DeprecatedMutableTask::Work_DeprecatedMutableTask(Fn const & fn)
```

AST · строки 231–232

```
232 Инициализирует — : _fn(fn)
232 Пустое тело функции.
```

<a id="sym-765183"></a>

## Work_DeprecatedMutableTask::Work_DeprecatedMutableTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/dispatcher.h, строка 235 · prototype

```
Work_DeprecatedMutableTask::Work_DeprecatedMutableTask(Work_DeprecatedMutableTask && other)
```

Явное объявление · строки 235–235

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-765184"></a>

## Work_DeprecatedMutableTask::Work_DeprecatedMutableTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/dispatcher.h, строка 237 · prototype

```
Work_DeprecatedMutableTask::Work_DeprecatedMutableTask(const Work_DeprecatedMutableTask & other)
```

Явное объявление · строки 237–237

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-765185"></a>

## Work_DeprecatedMutableTask::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/dispatcher.h, строка 240 · prototype

```
Work_DeprecatedMutableTask & Work_DeprecatedMutableTask::operator =(const Work_DeprecatedMutableTask & other)
```

Явное объявление · строки 240–240

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-765186"></a>

## Work_DeprecatedMutableTask::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/dispatcher.h, строка 242 · function

```
void Work_DeprecatedMutableTask::operator ()() const
```

Передаёт управление _fn без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 242–244

```
243 Вызывает _fn()
```

<a id="sym-765187"></a>

## WorkMakeDeprecatedMutableTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/dispatcher.h, строка 254 · function

```
Work_DeprecatedMutableTask<typename std::remove_reference_t<Fn>> WorkMakeDeprecatedMutableTask(Fn && fn)
```

AST · строки 254–257

```
255 Возвращает Work_DeprecatedMutableTask<typename std::remove_reference_t<Fn>> (std::forward<Fn>(fn))
```

<a id="sym-765188"></a>

## Work_LoopsTaskWrapper::Work_LoopsTaskWrapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/loops.h, строка 30 · function

```
Work_LoopsTaskWrapper::Work_LoopsTaskWrapper(Fn && callback,Work_ErrorTransports * errors)
```

AST · строки 30–34

```
33 Инициализирует — : _callback(callback) , _errors(errors)
34 Пустое тело функции.
```

<a id="sym-765189"></a>

## Work_LoopsTaskWrapper::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/loops.h, строка 37 · function

```
void Work_LoopsTaskWrapper::operator ()(Args &&...args) const
```

AST · строки 37–44

```
38 Объявляет — TfErrorMark m;
39 Вызывает _callback(std::forward<Args>(args)...)
40 Если (!m.IsClean())
41   Объявляет — TfErrorTransport transport = m.Transport();
42   Вызывает _errors->grow_by(1)->swap(transport)
```

<a id="sym-765190"></a>

## Work_MallocTagsLoopsTaskWrapper::Work_MallocTagsLoopsTaskWrapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/loops.h, строка 55 · function

```
Work_MallocTagsLoopsTaskWrapper::Work_MallocTagsLoopsTaskWrapper(Fn && callback,Work_ErrorTransports * errors)
```

AST · строки 55–60

```
58 Инициализирует — : _callback(callback) , _errors(errors) , _mallocTagStack(TfMallocTag::GetCurrentStackState())
60 Пустое тело функции.
```

<a id="sym-765191"></a>

## Work_MallocTagsLoopsTaskWrapper::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/loops.h, строка 63 · function

```
void Work_MallocTagsLoopsTaskWrapper::operator ()(Args &&...args) const
```

AST · строки 63–71

```
64 Объявляет — TfErrorMark m;
65 Объявляет — TfMallocTag::StackOverride ovr(_mallocTagStack);
66 Вызывает _callback(std::forward<Args>(args)...)
67 Если (!m.IsClean())
68   Объявляет — TfErrorTransport transport = m.Transport();
69   Вызывает _errors->grow_by(1)->swap(transport)
```

<a id="sym-765192"></a>

## Work_LoopsForEachTaskWrapper::Work_LoopsForEachTaskWrapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/loops.h, строка 83 · function

```
Work_LoopsForEachTaskWrapper::Work_LoopsForEachTaskWrapper(Fn && callback,Work_ErrorTransports * errors)
```

AST · строки 83–87

```
86 Инициализирует — : _callback(callback) , _errors(errors)
87 Пустое тело функции.
```

<a id="sym-765193"></a>

## Work_LoopsForEachTaskWrapper::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/loops.h, строка 90 · function

```
void Work_LoopsForEachTaskWrapper::operator ()(Arg && arg) const
```

AST · строки 90–97

```
91 Объявляет — TfErrorMark m;
92 Вызывает _callback(std::forward<Arg>(arg))
93 Если (!m.IsClean())
94   Объявляет — TfErrorTransport transport = m.Transport();
95   Вызывает _errors->grow_by(1)->swap(transport)
```

<a id="sym-765194"></a>

## Work_MallocTagsLoopsForEachTaskWrapper::Work_MallocTagsLoopsForEachTaskWrapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/loops.h, строка 108 · function

```
Work_MallocTagsLoopsForEachTaskWrapper::Work_MallocTagsLoopsForEachTaskWrapper(Fn && callback,Work_ErrorTransports * errors)
```

AST · строки 108–113

```
111 Инициализирует — : _callback(callback) , _errors(errors) , _mallocTagStack(TfMallocTag::GetCurrentStackState())
113 Пустое тело функции.
```

<a id="sym-765195"></a>

## Work_MallocTagsLoopsForEachTaskWrapper::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/loops.h, строка 116 · function

```
void Work_MallocTagsLoopsForEachTaskWrapper::operator ()(Arg && arg) const
```

AST · строки 116–124

```
117 Объявляет — TfErrorMark m;
118 Объявляет — TfMallocTag::StackOverride ovr(_mallocTagStack);
119 Вызывает _callback(std::forward<Arg>(arg))
120 Если (!m.IsClean())
121   Объявляет — TfErrorTransport transport = m.Transport();
122   Вызывает _errors->grow_by(1)->swap(transport)
```

<a id="sym-765196"></a>

## WorkSerialForN

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/loops.h, строка 146 · function

```
void WorkSerialForN(size_t n,Fn && fn)
```

AST · строки 146–149

```
148 Вызывает std::forward<Fn>(fn)(0, n)
```

<a id="sym-765197"></a>

## WorkParallelForN

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/loops.h, строка 168 · function

```
void WorkParallelForN(size_t n,Fn && callback,size_t grainSize)
```

AST · строки 168–195

```
170 Если (n == 0)
171   Завершает вызов без значения
174 Если (WorkHasConcurrency())
175   Операция — PXR_WORK_IMPL_NAMESPACE_USING_DIRECTIVE
176   Объявляет — Work_ErrorTransports errorTransports;
177   Если (TfMallocTag::IsInitialized())
178     Объявляет — Work_MallocTagsLoopsTaskWrapper<Fn> task(std::forward<Fn>(callback), &errorTransports);
180     Вызывает WorkImpl_ParallelForN(n, task, grainSize)
182   Иначе
183     Объявляет — Work_LoopsTaskWrapper<Fn> task(std::forward<Fn>(callback), &errorTransports);
185     Вызывает WorkImpl_ParallelForN(n, task, grainSize)
188   Перебор — for (auto &et: errorTransports)
189     Вызывает et.Post()
191 Иначе
193   Вызывает WorkSerialForN(n, std::forward<Fn>(callback))
```

<a id="sym-765198"></a>

## WorkParallelForN

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/loops.h, строка 210 · function

```
void WorkParallelForN(size_t n,Fn && callback)
```

AST · строки 210–213

```
212 Вызывает WorkParallelForN(n, std::forward<Fn>(callback), 1)
```

<a id="sym-765199"></a>

## WorkParallelForTBBRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/loops.h, строка 230 · function

```
void WorkParallelForTBBRange(const RangeType & range,Fn && callback)
```

AST · строки 230–299

```
233 Если (WorkHasConcurrency())
234   Операция — PXR_WORK_IMPL_NAMESPACE_USING_DIRECTIVE
238   Ветка препроцессора — #if defined WORK_IMPL_HAS_PARALLEL_FOR_TBB_RANGE
239     Объявляет — Work_ErrorTransports errorTransports;
240     Если (TfMallocTag::IsInitialized())
241       Объявляет — Work_MallocTagsLoopsTaskWrapper<Fn> task(std::forward<Fn>(callback), &errorTransports);
243       Вызывает WorkImpl_ParallelForTBBRange(range, task)
245     Иначе
246       Объявляет — Work_LoopsTaskWrapper<Fn> task(std::forward<Fn>(callback), &errorTransports);
248       Вызывает WorkImpl_ParallelForTBBRange(range, task)
250     Перебор — for (auto &et: errorTransports)
251       Вызывает et.Post()
253     Ветка препроцессора — #else
256       Операция — class _RangeTask { public: _RangeTask( WorkDispatcher &dispatcher, RangeType &&range, const Fn &callback) : _dispatcher(dispatcher) , _range(std::move(range)) , _callback(callback) {} void operator()() const { // Subdivide the given range until it is no longer divisible, and // recursively spawn _RangeTasks for the right side of the split. RangeType &leftRange = _range; while (leftRange.is_divisible()) { RangeType rightRange(leftRange, tbb::split()); _dispatcher.Run(_RangeTask( _dispatcher, std::move(rightRange), _callback)); } // If there are any more entries remaining in the left-most side // of the given range, invoke the callback on the left-most range. if (!leftRange.empty()) { std::invoke(_callback, leftRange); } } private: WorkDispatcher &_dispatcher; mutable RangeType _range; const Fn &_callback; }
290       Объявляет — WorkDispatcher dispatcher;
291       Объявляет — RangeType range = range;
292       Вызывает dispatcher.Run(_RangeTask( dispatcher, range, std::forward<Fn>(callback)))
295 Иначе
297   Вызывает std::forward<Fn>(callback)(range)
```

<a id="sym-765200"></a>

## WorkParallelForTBBRange::_RangeTask::_RangeTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/loops.h, строка 259 · function

```
WorkParallelForTBBRange::_RangeTask::_RangeTask(WorkDispatcher & dispatcher,RangeType && range,const Fn & callback)
```

AST · строки 259–265

```
263 Инициализирует — : _dispatcher(dispatcher) , _range(std::move(range)) , _callback(callback)
265 Пустое тело функции.
```

<a id="sym-765201"></a>

## WorkParallelForTBBRange::_RangeTask::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/loops.h, строка 267 · function

```
void WorkParallelForTBBRange::_RangeTask::operator ()() const
```

AST · строки 267–282

```
270 Объявляет — RangeType &leftRange = _range;
271 Цикл с условием — while (leftRange.is_divisible())
272   Объявляет — RangeType rightRange(leftRange, tbb::split());
273   Вызывает _dispatcher.Run(_RangeTask( _dispatcher, std::move(rightRange), _callback))
279 Если (!leftRange.empty())
280   Вызывает std::invoke(_callback, leftRange)
```

<a id="sym-765202"></a>

## WorkParallelForEach

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/loops.h, строка 315 · function

```
void WorkParallelForEach(InputIterator first,InputIterator last,Fn && fn)
```

AST · строки 315–337

```
318 Если (WorkHasConcurrency())
319   Операция — PXR_WORK_IMPL_NAMESPACE_USING_DIRECTIVE
320   Объявляет — Work_ErrorTransports errorTransports;
321   Если (TfMallocTag::IsInitialized())
322     Объявляет — Work_MallocTagsLoopsForEachTaskWrapper<Fn> task(std::forward<Fn>(fn), &errorTransports);
324     Вызывает WorkImpl_ParallelForEach(first, last, task)
326   Иначе
327     Объявляет — Work_LoopsForEachTaskWrapper<Fn> task(std::forward<Fn>(fn), &errorTransports);
329     Вызывает WorkImpl_ParallelForEach(first, last, task)
331   Перебор — for (auto &et: errorTransports)
332     Вызывает et.Post()
334 Иначе
335   Вызывает std::for_each(first, last, std::forward<Fn>(fn))
```

<a id="sym-765203"></a>

## WorkParallelReduceN

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/reduce.h, строка 80 · function

```
PXR_NAMESPACE_OPEN_SCOPE V WorkParallelReduceN(const V & identity,size_t n,Fn && loopCallback,Rn && reductionCallback,size_t grainSize)
```

AST · строки 80–103

```
87 Если (n == 0)
88   Возвращает identity
91 Если (WorkHasConcurrency())
92   Операция — PXR_WORK_IMPL_NAMESPACE_USING_DIRECTIVE
93   Возвращает WorkImpl_ParallelReduceN( identity, n, std::forward<Fn>(loopCallback), std::forward<Rn>(reductionCallback), grainSize)
102 Возвращает std::forward<Fn>(loopCallback)(0, n, identity)
```

<a id="sym-765204"></a>

## WorkParallelReduceN

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/reduce.h, строка 115 · function

```
V WorkParallelReduceN(const V & identity,size_t n,Fn && loopCallback,Rn && reductionCallback)
```

Возвращает результат WorkParallelReduceN с аргументами identity, n, loopCallback, reductionCallback, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–122

```
121 Возвращает WorkParallelReduceN(identity, n, loopCallback, reductionCallback, 1)
```

<a id="sym-765205"></a>

## WorkSingularTask::WorkSingularTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/singularTask.h, строка 43 · prototype

```
WorkSingularTask::WorkSingularTask(WorkSingularTask const &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-765206"></a>

## WorkSingularTask::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/singularTask.h, строка 44 · prototype

```
WorkSingularTask & WorkSingularTask::operator =(WorkSingularTask const &)
```

Явное объявление · строки 44–44

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-765207"></a>

## WorkSingularTask::WorkSingularTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/singularTask.h, строка 57 · prototype

```
WorkSingularTask::WorkSingularTask(WorkDispatcher & dispatcher,Callable && c,A1 && a1,A2 && a2,...AN && aN)
```

Комментарий исходника

```
Create a singular task to be run in \p dispatcher.  Callers must ensure
that \p dispatcher lives at least as long as this WorkSingularTask.

A singular task is one that will not run concurrently with itself.  See
the WorkSingularTask doc for more details.

After constructing a WorkSingularTask, call Wake() to ensure that the
task runs at least once.
```

<a id="sym-765208"></a>

## WorkSingularTask::WorkSingularTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/singularTask.h, строка 63 · function

```
WorkSingularTask::WorkSingularTask(WorkDispatcher & d,Callable && c,Args &&...args)
```

AST · строки 63–66

```
64 Инициализирует — : _waker(_MakeWaker(d, std::bind(std::forward<Callable>(c), std::forward<Args>(args)...))) , _count(0)
66 Пустое тело функции.
```

<a id="sym-765209"></a>

## WorkSingularTask::Wake

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/singularTask.h, строка 73 · function

```
void WorkSingularTask::Wake()
```

AST · строки 73–76

```
74 Если (++_count == 1)
75   Вызывает _waker(_count)
```

<a id="sym-765210"></a>

## WorkSingularTask::_Waker::_Waker

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/singularTask.h, строка 81 · function

```
WorkSingularTask::_Waker::_Waker(Dispatcher & d,Fn && fn)
```

AST · строки 81–82

```
82 Инициализирует — : _dispatcher(d), _fn(std::move(fn))
82 Пустое тело функции.
```

<a id="sym-765211"></a>

## WorkSingularTask::_Waker::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/singularTask.h, строка 84 · function

```
void WorkSingularTask::_Waker::operator ()(std::atomic_size_t & count) const
```

AST · строки 84–98

```
85 Вызывает _dispatcher.Run( [this, &count]() { // We read the current refCount into oldCount, then we // invoke the task function. Finally we try to CAS the // refCount to zero. If we fail, it means some other // clients have invoked Wake() in the meantime. In that // case we go again to ensure the task can do whatever it // was awakened to do. Once we successfully take the count // to zero, we stop. std::size_t old = count; do { _fn(); } while ( !count.compare_exchange_strong(old, 0)); })
```

<a id="sym-765212"></a>

## WorkSingularTask::_Waker::operator ()::__anon8643ed280102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/singularTask.h, строка 86 · function

```
WorkSingularTask::_Waker::operator ()::__anon8643ed280102()
```

Лямбда AST · строки 86–97

```
86 Захват лямбды — [this, &count]
94 Объявляет — std::size_t old = count;
95 Тело цикла — do
95   Вызывает _fn()
95 Условие продолжения — ( !count.compare_exchange_strong(old, 0))
```

<a id="sym-765213"></a>

## WorkSingularTask::_MakeWaker

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/singularTask.h, строка 105 · function

```
std::function<void (std::atomic_size_t &)> WorkSingularTask::_MakeWaker(Dispatcher & d,Fn && fn)
```

AST · строки 105–109

```
106 Возвращает std::function<void (std::atomic_size_t &)>( _Waker<Dispatcher, typename std::decay<Fn>::type>( d, std::forward<Fn>(fn)))
```

<a id="sym-765214"></a>

## WorkParallelSort

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/sort.h, строка 24 · function

```
PXR_NAMESPACE_OPEN_SCOPE void WorkParallelSort(C * container)
```

AST · строки 24–33

```
27 Если (WorkHasConcurrency())
28   Операция — PXR_WORK_IMPL_NAMESPACE_USING_DIRECTIVE
29   Вызывает WorkImpl_ParallelSort(container)
30 Иначе
31   Вызывает std::sort(container->begin(), container->end())
```

<a id="sym-765215"></a>

## WorkParallelSort

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/sort.h, строка 41 · function

```
void WorkParallelSort(C * container,const Compare & comp)
```

AST · строки 41–50

```
44 Если (WorkHasConcurrency())
45   Операция — PXR_WORK_IMPL_NAMESPACE_USING_DIRECTIVE
46   Вызывает WorkImpl_ParallelSort(container, comp)
47 Иначе
48   Вызывает std::sort(container->begin(), container->end(), comp)
```

<a id="sym-765216"></a>

## WorkTaskGraph::WorkTaskGraph

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph.h, строка 47 · prototype

```
WorkTaskGraph::WorkTaskGraph()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-765217"></a>

## WorkTaskGraph::~WorkTaskGraph

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph.h, строка 48 · prototype

```
WorkTaskGraph::~WorkTaskGraph()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-765218"></a>

## WorkTaskGraph::WorkTaskGraph

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph.h, строка 50 · prototype

```
WorkTaskGraph::WorkTaskGraph(WorkTaskGraph const &)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-765219"></a>

## WorkTaskGraph::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph.h, строка 51 · prototype

```
WorkTaskGraph & WorkTaskGraph::operator =(WorkTaskGraph const &)
```

Явное объявление · строки 51–51

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-765220"></a>

## WorkTaskGraph::AllocateTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph.h, строка 68 · function

```
F * WorkTaskGraph::AllocateTask(Args &&...args)
```

AST · строки 68–70

```
69 Возвращает _impl.AllocateTask<F>(std::forward<Args>(args)...)
```

<a id="sym-765221"></a>

## WorkTaskGraph::RunTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph.h, строка 76 · function

```
void WorkTaskGraph::RunTask(F * task)
```

Передаёт управление _impl.RunTask с аргументами task. Сам вызов записан как отдельная инструкция.

AST · строки 76–78

```
77 Вызывает _impl.RunTask(task)
```

<a id="sym-765222"></a>

## WorkTaskGraph::RunLists

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph.h, строка 85 · prototype

```
WORK_API void WorkTaskGraph::RunLists(const TaskLists & taskLists)
```

Комментарий исходника

```
Submit concurrent tasks accumulated in thread-local lists for
execution.

Transfers ownership of all the tasks in the \p taskLists to this task
graph instance.
```

<a id="sym-765223"></a>

## WorkTaskGraph::Wait

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph.h, строка 88 · function

```
void WorkTaskGraph::Wait()
```

Передаёт управление _impl.Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–90

```
89 Вызывает _impl.Wait()
```

<a id="sym-765224"></a>

## WorkTaskGraph::BaseTask::BaseTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph.h, строка 111 · prototype

```
WorkTaskGraph::BaseTask::BaseTask()
```

Явное объявление · строки 111–111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-765225"></a>

## WorkTaskGraph::BaseTask::~BaseTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph.h, строка 112 · prototype

```
WORK_API WorkTaskGraph::BaseTask::~BaseTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-765226"></a>

## WorkTaskGraph::BaseTask::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph.h, строка 116 · prototype

```
BaseTask * WorkTaskGraph::BaseTask::execute()
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765227"></a>

## WorkTaskGraph::BaseTask::AddChildReference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph.h, строка 120 · function

```
void WorkTaskGraph::BaseTask::AddChildReference()
```

Передаёт управление _Base::AddChildReference без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 120–122

```
121 Вызывает _Base::AddChildReference()
```

<a id="sym-765228"></a>

## WorkTaskGraph::BaseTask::RemoveChildReference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph.h, строка 126 · function

```
int WorkTaskGraph::BaseTask::RemoveChildReference()
```

Возвращает результат _Base::RemoveChildReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–128

```
127 Возвращает _Base::RemoveChildReference()
```

<a id="sym-765229"></a>

## WorkTaskGraph::BaseTask::AllocateChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph.h, строка 133 · function

```
F * WorkTaskGraph::BaseTask::AllocateChild(Args &&...args)
```

AST · строки 133–135

```
134 Возвращает _Base::AllocateChild<F>(std::forward<Args>(args)...)
```

<a id="sym-765230"></a>

## WorkTaskGraph::BaseTask::_RecycleAsContinuation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph.h, строка 147 · function

```
void WorkTaskGraph::BaseTask::_RecycleAsContinuation()
```

Передаёт управление _Base::_RecycleAsContinuation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 147–149

```
148 Вызывает _Base::_RecycleAsContinuation()
```

<a id="sym-765231"></a>

## WorkTaskGraph_DefaultImpl::WorkTaskGraph_DefaultImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph_defaultImpl.h, строка 26 · prototype

```
WorkTaskGraph_DefaultImpl::WorkTaskGraph_DefaultImpl()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-765232"></a>

## WorkTaskGraph_DefaultImpl::~WorkTaskGraph_DefaultImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph_defaultImpl.h, строка 27 · prototype

```
WorkTaskGraph_DefaultImpl::~WorkTaskGraph_DefaultImpl()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-765233"></a>

## WorkTaskGraph_DefaultImpl::WorkTaskGraph_DefaultImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph_defaultImpl.h, строка 29 · prototype

```
WorkTaskGraph_DefaultImpl::WorkTaskGraph_DefaultImpl(WorkTaskGraph_DefaultImpl const &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-765234"></a>

## WorkTaskGraph_DefaultImpl::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph_defaultImpl.h, строка 31 · prototype

```
WorkTaskGraph_DefaultImpl & WorkTaskGraph_DefaultImpl::operator =(WorkTaskGraph_DefaultImpl const &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-765235"></a>

## WorkTaskGraph_DefaultImpl::AllocateTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph_defaultImpl.h, строка 36 · prototype

```
F * WorkTaskGraph_DefaultImpl::AllocateTask(Args &&...args)
```

[Разбор связанной реализации](symbols-0766.md#sym-765247)

<a id="sym-765236"></a>

## WorkTaskGraph_DefaultImpl::RunTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph_defaultImpl.h, строка 39 · function

```
void WorkTaskGraph_DefaultImpl::RunTask(F * task)
```

AST · строки 39–42

```
40 Вызывает task->_SetTaskGraph(this)
41 Вызывает _dispatcher.Run(std::ref(*task))
```

<a id="sym-765237"></a>

## WorkTaskGraph_DefaultImpl::Wait

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph_defaultImpl.h, строка 44 · prototype

```
WORK_API void WorkTaskGraph_DefaultImpl::Wait()
```

Реализация для этой записи пока не установлена.

<a id="sym-765238"></a>

## WorkTaskGraph_DefaultImpl::BaseTask::BaseTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph_defaultImpl.h, строка 53 · prototype

```
WorkTaskGraph_DefaultImpl::BaseTask::BaseTask()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-765239"></a>

## WorkTaskGraph_DefaultImpl::BaseTask::~BaseTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph_defaultImpl.h, строка 54 · prototype

```
WORK_API WorkTaskGraph_DefaultImpl::BaseTask::~BaseTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-765240"></a>

## WorkTaskGraph_DefaultImpl::BaseTask::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph_defaultImpl.h, строка 58 · prototype

```
WORK_API void WorkTaskGraph_DefaultImpl::BaseTask::operator ()(const int depth=0,WorkTaskGraph_DefaultImpl * const taskGraph=nullptr) const
```

Комментарий исходника

```
Callable operator that implements continuation passing, recycling, and
scheduler bypass.
```

<a id="sym-765241"></a>

## WorkTaskGraph_DefaultImpl::BaseTask::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph_defaultImpl.h, строка 61 · prototype

```
BaseTask * WorkTaskGraph_DefaultImpl::BaseTask::execute()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765242"></a>

## WorkTaskGraph_DefaultImpl::BaseTask::AddChildReference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph_defaultImpl.h, строка 63 · function

```
void WorkTaskGraph_DefaultImpl::BaseTask::AddChildReference()
```

Передаёт управление _childCount.fetch_add с аргументами 1, std::memory_order_acquire. Сам вызов записан как отдельная инструкция.

AST · строки 63–65

```
64 Вызывает _childCount.fetch_add(1, std::memory_order_acquire)
```

<a id="sym-765243"></a>

## WorkTaskGraph_DefaultImpl::BaseTask::RemoveChildReference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph_defaultImpl.h, строка 67 · function

```
int WorkTaskGraph_DefaultImpl::BaseTask::RemoveChildReference()
```

AST · строки 67–69

```
68 Возвращает _childCount.fetch_sub(1, std::memory_order_release) - 1
```

<a id="sym-765244"></a>

## WorkTaskGraph_DefaultImpl::BaseTask::AllocateChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph_defaultImpl.h, строка 72 · function

```
F * WorkTaskGraph_DefaultImpl::BaseTask::AllocateChild(Args &&...args)
```

AST · строки 72–77

```
73 Вызывает AddChildReference()
74 Объявляет — F* obj = new F{std::forward<Args>(args)...};
75 Записывает в obj->_parent значение this
76 Возвращает obj
```

<a id="sym-765245"></a>

## WorkTaskGraph_DefaultImpl::BaseTask::_RecycleAsContinuation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph_defaultImpl.h, строка 80 · function

```
void WorkTaskGraph_DefaultImpl::BaseTask::_RecycleAsContinuation()
```

Выполняет присваивание _recycle из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–82

```
81 Записывает в _recycle значение true
```

<a id="sym-765246"></a>

## WorkTaskGraph_DefaultImpl::BaseTask::_SetTaskGraph

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph_defaultImpl.h, строка 89 · function

```
void WorkTaskGraph_DefaultImpl::BaseTask::_SetTaskGraph(WorkTaskGraph_DefaultImpl * const taskGraph)
```

Выполняет присваивание _taskGraph из taskGraph. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–91

```
90 Записывает в _taskGraph значение taskGraph
```

<a id="sym-765247"></a>

## WorkTaskGraph_DefaultImpl::AllocateTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/taskGraph_defaultImpl.h, строка 108 · function

```
F * WorkTaskGraph_DefaultImpl::AllocateTask(Args &&...args)
```

AST · строки 108–110

```
109 Возвращает new F{std::forward<Args>(args)...}
```

<a id="sym-765248"></a>

## WorkGetConcurrencyLimit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/threadLimits.h, строка 31 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE WORK_API unsigned WorkGetConcurrencyLimit()
```

Комментарий исходника

```
Return the current concurrency limit, always >= 1.

This value is determined by the underlying concurrency subsystem.  It may
have been set by a third party, by a call to Work API below, or by Work
itself if the PXR_WORK_THREAD_LIMIT env setting was set.  If the
PXR_WORK_THREAD_LIMIT env setting has been explicitly set to a non-zero
value, Work will attempt to configure the underlying concurrency subsystem
to use the specified limit and will ignore concurrency limits set via the
API calls below.

Note that this can return a value larger than
WorkGetPhysicalConcurrencyLimit() if WorkSetConcurrencyLimit() was called
with such a value, or if PXR_WORK_THREAD_LIMIT was set with such a value.
```

<a id="sym-765249"></a>

## WorkGetConcurrencyLimitSetting

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/threadLimits.h, строка 38 · prototype

```
WORK_API unsigned WorkGetConcurrencyLimitSetting()
```

Комментарий исходника

```
Return the concurrency limit setting, computed from the physical
concurrency limit and the PXR_WORK_THREAD_LIMIT env setting. This is the
concurrency limit that work will try to implement at startup.
The concurrency limit will either be "0", meaning work doesn't try to apply
any concurrency limit, or a (normalized) positive number of threads.
```

<a id="sym-765250"></a>

## WorkHasConcurrency

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/threadLimits.h, строка 44 · prototype

```
WORK_API bool WorkHasConcurrency()
```

Комментарий исходника

```
Return true if WorkGetPhysicalConcurrencyLimit() returns a number greater
than 1 and PXR_WORK_THREAD_LIMIT was not set in an attempt to limit the
process to a single thread, false otherwise.
```

<a id="sym-765251"></a>

## WorkGetPhysicalConcurrencyLimit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/threadLimits.h, строка 50 · prototype

```
WORK_API unsigned WorkGetPhysicalConcurrencyLimit()
```

Комментарий исходника

```
Return the number of physical execution cores available to the program.
This is either the number of physical cores on the machine or the number of
cores specified by the process's affinity mask, whichever is smaller.
```

<a id="sym-765252"></a>

## WorkSetConcurrencyLimit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/threadLimits.h, строка 63 · prototype

```
WORK_API void WorkSetConcurrencyLimit(unsigned n)
```

Комментарий исходника

```
Set the concurrency limit to \p n, if \p n is a non-zero value.

If \p n is zero, then do not change the current concurrency limit.

Note, calling this function with n > WorkGetPhysicalConcurrencyLimit() may
overtax the machine.

In general, very few places should call this function.  Call it in places
where the number of allowed threads is dictated, for example, by a hosting
environment.  Lower-level library code should never call this function.
```

<a id="sym-765253"></a>

## WorkSetConcurrencyLimitArgument

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/threadLimits.h, строка 81 · prototype

```
WORK_API void WorkSetConcurrencyLimitArgument(int n)
```

Комментарий исходника

```
Sanitize \p n as described below and set the concurrency limit accordingly.
This function is useful for interpreting command line arguments.

If \p n is zero, then do not change the current concurrency limit.

If \p n is a positive, non-zero value then call WorkSetConcurrencyLimit(n).
Note that calling this method with \p n greater than the value returned by
WorkGetPhysicalConcurrencyLimit() may overtax the machine.

If \p n is negative, then set the concurrency limit to all but abs(\p n)
cores. The number of cores is determined by the value returned by
WorkGetPhysicalConcurrencyLimit().
For example, if \p n is -2, then use all but two cores.  If abs(\p n) is
greater than the number of physical cores, then call
WorkSetConcurrencyLimit(1), effectively disabling concurrency.
```

<a id="sym-765254"></a>

## WorkSetMaximumConcurrencyLimit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/threadLimits.h, строка 89 · prototype

```
WORK_API void WorkSetMaximumConcurrencyLimit()
```

Комментарий исходника

```
Set the concurrency limit to be the maximum recommended for the hardware
on which it's running.  Equivalent to:
\code
WorkSetConcurrencyLimit(WorkGetPhysicalConcurrencyLimit()).
\endcode
```

<a id="sym-765255"></a>

## WorkSupportsGranularThreadLimits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/threadLimits.h, строка 97 · prototype

```
WORK_API bool WorkSupportsGranularThreadLimits()
```

Комментарий исходника

```
Returns true if a limit between 1 and the physical concurrency can be set,
and the implementation will make a best effort to respect the limit.

Returns false if the implementation can only support 1 or the physical
concurrency. If there is an attempt to set a limit between 1 and the
physical concurrency the limit will default to the physical concurrency.
```

<a id="sym-765256"></a>

## Work_ShouldSynchronizeAsyncDestroyCalls

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/utils.h, строка 21 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE WORK_API bool Work_ShouldSynchronizeAsyncDestroyCalls()
```

Реализация для этой записи пока не установлена.

<a id="sym-765257"></a>

## Work_AsyncMoveDestroyHelper::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/utils.h, строка 25 · function

```
void Work_AsyncMoveDestroyHelper::operator ()() const
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-765258"></a>

## Work_AsyncSwapDestroyHelper::Work_AsyncSwapDestroyHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/utils.h, строка 33 · prototype

```
Work_AsyncSwapDestroyHelper::Work_AsyncSwapDestroyHelper()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-765259"></a>

## Work_AsyncSwapDestroyHelper::Work_AsyncSwapDestroyHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/utils.h, строка 35 · prototype

```
Work_AsyncSwapDestroyHelper::Work_AsyncSwapDestroyHelper(Work_AsyncSwapDestroyHelper const &)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-765260"></a>

## Work_AsyncSwapDestroyHelper::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/utils.h, строка 36 · prototype

```
Work_AsyncSwapDestroyHelper & Work_AsyncSwapDestroyHelper::operator =(Work_AsyncSwapDestroyHelper const &)
```

Явное объявление · строки 36–36

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-765261"></a>

## Work_AsyncSwapDestroyHelper::Work_AsyncSwapDestroyHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/utils.h, строка 39 · function

```
Work_AsyncSwapDestroyHelper::Work_AsyncSwapDestroyHelper(Work_AsyncSwapDestroyHelper && other)
```

AST · строки 39–44

```
40 Инициализирует — : obj()
42 Объявляет — using std::swap;
43 Вызывает swap(obj, other.obj)
```

<a id="sym-765262"></a>

## Work_AsyncSwapDestroyHelper::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/utils.h, строка 46 · function

```
Work_AsyncSwapDestroyHelper & Work_AsyncSwapDestroyHelper::operator =(Work_AsyncSwapDestroyHelper && other)
```

Границы Ctags · строки 46–52

```
49 Объявляет — using std::swap;
50 Вызывает swap(obj, other.obj)
51 Возвращает *this
```

<a id="sym-765263"></a>

## Work_AsyncSwapDestroyHelper::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/utils.h, строка 54 · function

```
void Work_AsyncSwapDestroyHelper::operator ()() const
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-765264"></a>

## WorkSwapDestroyAsync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/utils.h, строка 66 · function

```
void WorkSwapDestroyAsync(T & obj)
```

AST · строки 66–73

```
68 Объявляет — using std::swap;
69 Объявляет — Work_AsyncSwapDestroyHelper<T> helper;
70 Вызывает swap(helper.obj, obj)
71 Если (!Work_ShouldSynchronizeAsyncDestroyCalls())
72   Вызывает WorkRunDetachedTask(std::move(helper))
```

<a id="sym-765265"></a>

## WorkMoveDestroyAsync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/utils.h, строка 78 · function

```
void WorkMoveDestroyAsync(T & obj)
```

AST · строки 78–83

```
80 Объявляет — Work_AsyncMoveDestroyHelper<T> helper { std::move(obj) };
81 Если (!Work_ShouldSynchronizeAsyncDestroyCalls())
82   Вызывает WorkRunDetachedTask(std::move(helper))
```

<a id="sym-765266"></a>

## WorkWithScopedParallelism

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/withScopedParallelism.h, строка 100 · function

```
PXR_NAMESPACE_OPEN_SCOPE auto WorkWithScopedParallelism(Fn && fn,bool dropPythonGIL=true)
```

AST · строки 100–109

```
102 Операция — PXR_WORK_IMPL_NAMESPACE_USING_DIRECTIVE
104 Если (dropPythonGIL)
105   Вызывает TF_PY_ALLOW_THREADS_IN_SCOPE()
106   Возвращает WorkImpl_WithScopedParallelism(std::forward<Fn>(fn))
108 Возвращает WorkImpl_WithScopedParallelism(std::forward<Fn>(fn))
```

<a id="sym-765267"></a>

## WorkWithScopedDispatcher

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/withScopedParallelism.h, строка 119 · function

```
auto WorkWithScopedDispatcher(Fn && fn,bool dropPythonGIL=true)
```

AST · строки 119–126

```
121 Возвращает WorkWithScopedParallelism([&fn]() { WorkDispatcher dispatcher; return std::forward<Fn>(fn)(dispatcher); // dispatcher's destructor invokes Wait() here. }, dropPythonGIL)
```

<a id="sym-765268"></a>

## WorkWithScopedDispatcher::__anondb96c6a00102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/withScopedParallelism.h, строка 121 · function

```
WorkWithScopedDispatcher::__anondb96c6a00102()
```

Лямбда AST · строки 121–125

```
121 Захват лямбды — [&fn]
122 Объявляет — WorkDispatcher dispatcher;
123 Возвращает std::forward<Fn>(fn)(dispatcher)
```

<a id="sym-765269"></a>

## WorkTBB_GetDetachedDispatcher

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/detachedTask_impl.h, строка 28 · prototype

```
WORK_API WorkImpl_Dispatcher & WorkTBB_GetDetachedDispatcher()
```

Реализация для этой записи пока не установлена.

<a id="sym-765270"></a>

## WorkTBB_EnsureDetachedTaskProgress

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/detachedTask_impl.h, строка 31 · prototype

```
WORK_API void WorkTBB_EnsureDetachedTaskProgress()
```

Реализация для этой записи пока не установлена.

<a id="sym-765271"></a>

## WorkImpl_RunDetachedTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/detachedTask_impl.h, строка 36 · function

```
void WorkImpl_RunDetachedTask(Fn && fn)
```

AST · строки 36–39

```
37 Вызывает WorkTBB_GetDetachedDispatcher().Run(std::forward<Fn>(fn))
38 Вызывает WorkTBB_EnsureDetachedTaskProgress()
```

<a id="sym-765272"></a>

## WorkImpl_Dispatcher::WorkImpl_Dispatcher

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/dispatcher_impl.h, строка 33 · prototype

```
WORK_API WorkImpl_Dispatcher::WorkImpl_Dispatcher()
```

Комментарий исходника

```
Construct a new dispatcher.
```

<a id="sym-765273"></a>

## WorkImpl_Dispatcher::~WorkImpl_Dispatcher

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/dispatcher_impl.h, строка 36 · prototype

```
WORK_API WorkImpl_Dispatcher::~WorkImpl_Dispatcher()
```

Комментарий исходника

```
Wait() for any pending tasks to complete, then destroy the dispatcher.
```

<a id="sym-765274"></a>

## WorkImpl_Dispatcher::WorkImpl_Dispatcher

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/dispatcher_impl.h, строка 38 · prototype

```
WorkImpl_Dispatcher::WorkImpl_Dispatcher(WorkImpl_Dispatcher const &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-765275"></a>

## WorkImpl_Dispatcher::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/dispatcher_impl.h, строка 39 · prototype

```
WorkImpl_Dispatcher & WorkImpl_Dispatcher::operator =(WorkImpl_Dispatcher const &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-765276"></a>

## WorkImpl_Dispatcher::Run

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/dispatcher_impl.h, строка 42 · function

```
void WorkImpl_Dispatcher::Run(Callable && c)
```

AST · строки 42–51

```
43 Ветка препроцессора — #if TBB_INTERFACE_VERSION_MAJOR >= 12
44   Вызывает _taskGroup.run(std::forward<Callable>(c))
45   Ветка препроцессора — #else
46     Вызывает _rootTask->spawn( *new(_rootTask->allocate_additional_child_of(*_rootTask)) _InvokerTaskWrapper<typename std::remove_reference<Callable>::type>( std::forward<Callable>(c)))
```

<a id="sym-765277"></a>

## WorkImpl_Dispatcher::Reset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/dispatcher_impl.h, строка 54 · prototype

```
WORK_API void WorkImpl_Dispatcher::Reset()
```

Комментарий исходника

```
Reinitialize context for WorkImpl_Dispatcher if it has one.
```

<a id="sym-765278"></a>

## WorkImpl_Dispatcher::Wait

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/dispatcher_impl.h, строка 57 · prototype

```
WORK_API void WorkImpl_Dispatcher::Wait()
```

Комментарий исходника

```
Block until the work started by Run() completes.
```

<a id="sym-765279"></a>

## WorkImpl_Dispatcher::Cancel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/dispatcher_impl.h, строка 69 · prototype

```
WORK_API void WorkImpl_Dispatcher::Cancel()
```

Комментарий исходника

```
Cancel remaining work and return immediately.

Calling this function affects task that are being run directly
by this dispatcher. If any of these tasks are using their own
dispatchers to run tasks, these dispatchers will not be affected
and these tasks will run to completion, unless they are also
explicitly cancelled.

This call does not block.  Call Wait() after Cancel() to wait for
pending tasks to complete.
```

<a id="sym-765280"></a>

## WorkImpl_Dispatcher::_InvokerTaskWrapper::_InvokerTaskWrapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/dispatcher_impl.h, строка 74 · function

```
WorkImpl_Dispatcher::_InvokerTaskWrapper::_InvokerTaskWrapper(Fn && fn)
```

AST · строки 74–75

```
75 Инициализирует — : _fn(std::move(fn))
75 Пустое тело функции.
```

<a id="sym-765281"></a>

## WorkImpl_Dispatcher::_InvokerTaskWrapper::_InvokerTaskWrapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/dispatcher_impl.h, строка 77 · function

```
WorkImpl_Dispatcher::_InvokerTaskWrapper::_InvokerTaskWrapper(Fn const & fn)
```

AST · строки 77–78

```
78 Инициализирует — : _fn(fn)
78 Пустое тело функции.
```

<a id="sym-765282"></a>

## WorkImpl_Dispatcher::_InvokerTaskWrapper::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/dispatcher_impl.h, строка 80 · function

```
tbb::task * WorkImpl_Dispatcher::_InvokerTaskWrapper::execute()
```

AST · строки 80–85

```
83 Вызывает const_cast<_InvokerTaskWrapper const *>(this)->_fn()
84 Возвращает NULL
```

<a id="sym-765283"></a>

## WorkImpl_Dispatcher::_TaskGroup::_TaskGroup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/dispatcher_impl.h, строка 96 · function

```
WorkImpl_Dispatcher::_TaskGroup::_TaskGroup(tbb::task_group_context & ctx)
```

AST · строки 96–96

```
96 Инициализирует — : tbb::task_group(ctx)
96 Пустое тело функции.
```

<a id="sym-765284"></a>

## WorkImpl_Dispatcher::_TaskGroup::_GetInternalWaitContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/dispatcher_impl.h, строка 97 · prototype

```
tbb::detail::d1::wait_context & WorkImpl_Dispatcher::_TaskGroup::_GetInternalWaitContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-765285"></a>

## WorkImpl_IsolatingDispatcher::WorkImpl_IsolatingDispatcher

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/isolatingDispatcher_impl.h, строка 32 · prototype

```
WORK_API WorkImpl_IsolatingDispatcher::WorkImpl_IsolatingDispatcher()
```

Реализация для этой записи пока не установлена.

<a id="sym-765286"></a>

## WorkImpl_IsolatingDispatcher::~WorkImpl_IsolatingDispatcher

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/isolatingDispatcher_impl.h, строка 33 · prototype

```
WORK_API WorkImpl_IsolatingDispatcher::~WorkImpl_IsolatingDispatcher()
```

Реализация для этой записи пока не установлена.

<a id="sym-765287"></a>

## WorkImpl_IsolatingDispatcher::WorkImpl_IsolatingDispatcher

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/isolatingDispatcher_impl.h, строка 35 · prototype

```
WorkImpl_IsolatingDispatcher::WorkImpl_IsolatingDispatcher(WorkImpl_IsolatingDispatcher const &)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-765288"></a>

## WorkImpl_IsolatingDispatcher::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/isolatingDispatcher_impl.h, строка 36 · prototype

```
WorkImpl_IsolatingDispatcher & WorkImpl_IsolatingDispatcher::operator =(WorkImpl_IsolatingDispatcher const &)
```

Явное объявление · строки 36–36

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-765289"></a>

## WorkImpl_IsolatingDispatcher::Run

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/isolatingDispatcher_impl.h, строка 40 · function

```
void WorkImpl_IsolatingDispatcher::Run(Callable && c)
```

AST · строки 40–44

```
41 Вызывает _arena->execute([&dispatcher = _dispatcher, &c](){ dispatcher.Run(std::forward<Callable>(c)); })
```

<a id="sym-765290"></a>

## WorkImpl_IsolatingDispatcher::Run::__anon24b30a1c0102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/isolatingDispatcher_impl.h, строка 41 · function

```
WorkImpl_IsolatingDispatcher::Run::__anon24b30a1c0102()
```

Лямбда AST · строки 41–43

```
41 Захват лямбды — [&dispatcher = _dispatcher, &c]
42 Вызывает dispatcher.Run(std::forward<Callable>(c))
```

<a id="sym-765291"></a>

## WorkImpl_IsolatingDispatcher::Reset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/isolatingDispatcher_impl.h, строка 46 · function

```
void WorkImpl_IsolatingDispatcher::Reset()
```

Передаёт управление _dispatcher.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–48

```
47 Вызывает _dispatcher.Reset()
```

<a id="sym-765292"></a>

## WorkImpl_IsolatingDispatcher::Wait

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/isolatingDispatcher_impl.h, строка 50 · prototype

```
WORK_API void WorkImpl_IsolatingDispatcher::Wait()
```

Реализация для этой записи пока не установлена.

<a id="sym-765293"></a>

## WorkImpl_IsolatingDispatcher::Cancel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/isolatingDispatcher_impl.h, строка 52 · function

```
void WorkImpl_IsolatingDispatcher::Cancel()
```

Передаёт управление _dispatcher.Cancel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–54

```
53 Вызывает _dispatcher.Cancel()
```

<a id="sym-765294"></a>

## WorkImpl_ParallelForN

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/loops_impl.h, строка 31 · function

```
PXR_NAMESPACE_OPEN_SCOPE void WorkImpl_ParallelForN(size_t n,Fn && callback,size_t grainSize)
```

AST · строки 31–57

```
33 Операция — class Work_ParallelForN_TBB { public: Work_ParallelForN_TBB(Fn &fn) : _fn(fn) { } void operator()(const tbb::blocked_range<size_t> &r) const { // Note that we std::forward _fn using Fn in order get the // right operator(). // We maintain the right type in this way: // If Fn is T&, then reference collapsing gives us T& for _fn // If Fn is T, then std::forward correctly gives us T&& for _fn std::forward<Fn>(_fn)(r.begin(), r.end()); } private: Fn &_fn; }
53 Объявляет — tbb::task_group_context ctx(tbb::task_group_context::isolated);
54 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0,n,grainSize), Work_ParallelForN_TBB(callback), ctx)
```

<a id="sym-765295"></a>

## WorkImpl_ParallelForN::Work_ParallelForN_TBB::Work_ParallelForN_TBB

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/loops_impl.h, строка 36 · function

```
WorkImpl_ParallelForN::Work_ParallelForN_TBB::Work_ParallelForN_TBB(Fn & fn)
```

AST · строки 36–36

```
36 Инициализирует — : _fn(fn)
36 Пустое тело функции.
```

<a id="sym-765296"></a>

## WorkImpl_ParallelForN::Work_ParallelForN_TBB::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/loops_impl.h, строка 38 · function

```
void WorkImpl_ParallelForN::Work_ParallelForN_TBB::operator ()(const tbb::blocked_range<size_t> & r) const
```

AST · строки 38–45

```
44 Вызывает std::forward<Fn>(_fn)(r.begin(), r.end())
```

<a id="sym-765297"></a>

## WorkImpl_ParallelForTBBRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/loops_impl.h, строка 63 · function

```
void WorkImpl_ParallelForTBBRange(const RangeType & range,Fn && callback)
```

AST · строки 63–67

```
65 Объявляет — tbb::task_group_context ctx(tbb::task_group_context::isolated);
66 Вызывает tbb::parallel_for(range, std::forward<Fn>(callback), ctx)
```

<a id="sym-765298"></a>

## WorkImpl_ParallelForEach

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/loops_impl.h, строка 73 · function

```
void WorkImpl_ParallelForEach(InputIterator first,InputIterator last,Fn && fn)
```

AST · строки 73–78

```
76 Объявляет — tbb::task_group_context ctx(tbb::task_group_context::isolated);
77 Вызывает tbb::parallel_for_each(first, last, std::forward<Fn>(fn), ctx)
```

<a id="sym-765299"></a>

## WorkImpl_ParallelReduceN

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/reduce_impl.h, строка 24 · function

```
PXR_NAMESPACE_OPEN_SCOPE V WorkImpl_ParallelReduceN(const V & identity,size_t n,Fn && loopCallback,Rn && reductionCallback,size_t grainSize)
```

AST · строки 24–60

```
32 Операция — class Work_Body_TBB { public: Work_Body_TBB(Fn &fn) : _fn(fn) { } V operator()( const tbb::blocked_range<size_t> &r, const V &value) const { // Note that we std::forward _fn using Fn in order get the // right operator(). // We maintain the right type in this way: // If Fn is T&, then reference collapsing gives us T& for _fn // If Fn is T, then std::forward correctly gives us T&& for _fn return std::forward<Fn>(_fn)(r.begin(), r.end(), value); } private: Fn &_fn; }
53 Объявляет — tbb::task_group_context ctx(tbb::task_group_context::isolated);
54 Возвращает tbb::parallel_reduce(tbb::blocked_range<size_t>(0,n,grainSize), identity, Work_Body_TBB(loopCallback), std::forward<Rn>(reductionCallback), tbb::auto_partitioner(), ctx)
```

<a id="sym-765300"></a>

## WorkImpl_ParallelReduceN::Work_Body_TBB::Work_Body_TBB

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/reduce_impl.h, строка 35 · function

```
WorkImpl_ParallelReduceN::Work_Body_TBB::Work_Body_TBB(Fn & fn)
```

AST · строки 35–35

```
35 Инициализирует — : _fn(fn)
35 Пустое тело функции.
```

<a id="sym-765301"></a>

## WorkImpl_ParallelReduceN::Work_Body_TBB::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/reduce_impl.h, строка 37 · function

```
V WorkImpl_ParallelReduceN::Work_Body_TBB::operator ()(const tbb::blocked_range<size_t> & r,const V & value) const
```

AST · строки 37–46

```
45 Возвращает std::forward<Fn>(_fn)(r.begin(), r.end(), value)
```

<a id="sym-765302"></a>

## WorkImpl_ParallelSort

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/sort_impl.h, строка 23 · function

```
PXR_NAMESPACE_OPEN_SCOPE void WorkImpl_ParallelSort(C * container)
```

AST · строки 23–26

```
25 Вызывает tbb::parallel_sort(container->begin(), container->end())
```

<a id="sym-765303"></a>

## WorkImpl_ParallelSort

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/sort_impl.h, строка 32 · function

```
void WorkImpl_ParallelSort(C * container,const Compare & comp)
```

AST · строки 32–35

```
34 Вызывает tbb::parallel_sort(container->begin(), container->end(), comp)
```

<a id="sym-765304"></a>

## WorkImpl_TaskGraph::WorkImpl_TaskGraph

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/taskGraph_impl.h, строка 40 · prototype

```
WORK_API WorkImpl_TaskGraph::WorkImpl_TaskGraph()
```

Реализация для этой записи пока не установлена.

<a id="sym-765305"></a>

## WorkImpl_TaskGraph::~WorkImpl_TaskGraph

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/taskGraph_impl.h, строка 41 · prototype

```
WORK_API WorkImpl_TaskGraph::~WorkImpl_TaskGraph()
```

Реализация для этой записи пока не установлена.

<a id="sym-765306"></a>

## WorkImpl_TaskGraph::WorkImpl_TaskGraph

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/taskGraph_impl.h, строка 43 · prototype

```
WorkImpl_TaskGraph::WorkImpl_TaskGraph(WorkImpl_TaskGraph const &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-765307"></a>

## WorkImpl_TaskGraph::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/taskGraph_impl.h, строка 44 · prototype

```
WorkImpl_TaskGraph & WorkImpl_TaskGraph::operator =(WorkImpl_TaskGraph const &)
```

Явное объявление · строки 44–44

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-765308"></a>

## WorkImpl_TaskGraph::AllocateTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/taskGraph_impl.h, строка 49 · prototype

```
F * WorkImpl_TaskGraph::AllocateTask(Args &&...args)
```

[Разбор связанной реализации](symbols-0766.md#sym-765317)

<a id="sym-765309"></a>

## WorkImpl_TaskGraph::RunTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/taskGraph_impl.h, строка 52 · function

```
void WorkImpl_TaskGraph::RunTask(F * task)
```

Передаёт управление tbb::task::spawn с аргументами *task. Сам вызов записан как отдельная инструкция.

AST · строки 52–54

```
53 Вызывает tbb::task::spawn(*task)
```

<a id="sym-765310"></a>

## WorkImpl_TaskGraph::Wait

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/taskGraph_impl.h, строка 56 · prototype

```
WORK_API void WorkImpl_TaskGraph::Wait()
```

Реализация для этой записи пока не установлена.

<a id="sym-765311"></a>

## WorkImpl_TaskGraph::BaseTask::BaseTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/taskGraph_impl.h, строка 69 · prototype

```
WorkImpl_TaskGraph::BaseTask::BaseTask()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-765312"></a>

## WorkImpl_TaskGraph::BaseTask::~BaseTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/taskGraph_impl.h, строка 70 · prototype

```
WORK_API WorkImpl_TaskGraph::BaseTask::~BaseTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-765313"></a>

## WorkImpl_TaskGraph::BaseTask::AddChildReference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/taskGraph_impl.h, строка 72 · function

```
void WorkImpl_TaskGraph::BaseTask::AddChildReference()
```

Передаёт управление increment_ref_count без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–74

```
73 Вызывает increment_ref_count()
```

<a id="sym-765314"></a>

## WorkImpl_TaskGraph::BaseTask::RemoveChildReference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/taskGraph_impl.h, строка 76 · function

```
int WorkImpl_TaskGraph::BaseTask::RemoveChildReference()
```

Возвращает результат decrement_ref_count без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–78

```
77 Возвращает decrement_ref_count()
```

<a id="sym-765315"></a>

## WorkImpl_TaskGraph::BaseTask::AllocateChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/taskGraph_impl.h, строка 81 · function

```
F * WorkImpl_TaskGraph::BaseTask::AllocateChild(Args &&...args)
```

AST · строки 81–84

```
82 Возвращает new (tbb::task::allocate_additional_child_of(*this)) F{std::forward<Args>(args)...}
```

<a id="sym-765316"></a>

## WorkImpl_TaskGraph::BaseTask::_RecycleAsContinuation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/taskGraph_impl.h, строка 87 · function

```
void WorkImpl_TaskGraph::BaseTask::_RecycleAsContinuation()
```

Передаёт управление recycle_as_safe_continuation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 87–89

```
88 Вызывает recycle_as_safe_continuation()
```

<a id="sym-765317"></a>

## WorkImpl_TaskGraph::AllocateTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/taskGraph_impl.h, строка 94 · function

```
F * WorkImpl_TaskGraph::AllocateTask(Args &&...args)
```

AST · строки 94–97

```
95 Возвращает new (tbb::task::allocate_additional_child_of(*_rootTask)) F{std::forward<Args>(args)...}
```

<a id="sym-765318"></a>

## WorkImpl_GetPhysicalConcurrencyLimit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/threadLimits_impl.h, строка 18 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE unsigned WorkImpl_GetPhysicalConcurrencyLimit()
```

Комментарий исходника

```
Implements WorkGetPhysicalConcurrencyLimit
```

<a id="sym-765319"></a>

## WorkImpl_SetConcurrencyLimit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/threadLimits_impl.h, строка 22 · prototype

```
void WorkImpl_SetConcurrencyLimit(unsigned n)
```

Комментарий исходника

```
Implements WorkSetConcurrencyLimit
```

<a id="sym-765320"></a>

## WorkImpl_InitializeThreading

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/threadLimits_impl.h, строка 26 · prototype

```
void WorkImpl_InitializeThreading(unsigned threadLimit)
```

Комментарий исходника

```
Helps implement Work_InitializeThreading
```

<a id="sym-765321"></a>

## WorkImpl_GetConcurrencyLimit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/threadLimits_impl.h, строка 30 · prototype

```
unsigned WorkImpl_GetConcurrencyLimit()
```

Комментарий исходника

```
Implements WorkGetConcurrencyLimit
```

<a id="sym-765322"></a>

## WorkImpl_SupportsGranularThreadLimits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/threadLimits_impl.h, строка 34 · prototype

```
bool WorkImpl_SupportsGranularThreadLimits()
```

Комментарий исходника

```
Implements SupportsGranularThreadLimits
```

<a id="sym-765323"></a>

## WorkImpl_WithScopedParallelism

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/workTBB/withScopedParallelism_impl.h, строка 24 · function

```
PXR_NAMESPACE_OPEN_SCOPE auto WorkImpl_WithScopedParallelism(Fn && fn)
```

AST · строки 24–27

```
26 Возвращает tbb::this_task_arena::isolate(std::forward<Fn>(fn))
```

<a id="sym-765324"></a>

## WorkZeroAllocator::WorkZeroAllocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/zeroAllocator.h, строка 35 · prototype

```
WorkZeroAllocator::WorkZeroAllocator()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-765325"></a>

## WorkZeroAllocator::WorkZeroAllocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/zeroAllocator.h, строка 38 · function

```
WorkZeroAllocator::WorkZeroAllocator(const WorkZeroAllocator<U> &)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-765326"></a>

## WorkZeroAllocator::allocate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/work/zeroAllocator.h, строка 40 · function

```
T * WorkZeroAllocator::allocate(std::size_t n)
```

AST · строки 40–44

```
41 Объявляет — T* ptr = tbb::cache_aligned_allocator<T>::allocate(n);
42 Вызывает std::memset(static_cast<void*>(ptr), 0, n * sizeof(value_type))
43 Возвращает ptr
```

<a id="sym-765327"></a>

## EfDependencyCache::EfDependencyCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/dependencyCache.h, строка 64 · prototype

```
EF_API EfDependencyCache::EfDependencyCache(PredicateFunction predicate)
```

Реализация для этой записи пока не установлена.

<a id="sym-765328"></a>

## EfDependencyCache::~EfDependencyCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/dependencyCache.h, строка 69 · prototype

```
EF_API EfDependencyCache::~EfDependencyCache()
```

Реализация для этой записи пока не установлена.

<a id="sym-765329"></a>

## EfDependencyCache::FindOutputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/dependencyCache.h, строка 85 · prototype

```
EF_API const VdfOutputToMaskMap & EfDependencyCache::FindOutputs(const VdfMaskedOutputVector & outputs,bool updateIncrementally) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765330"></a>

## EfDependencyCache::FindNodes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/dependencyCache.h, строка 98 · prototype

```
EF_API const std::vector<const VdfNode * > & EfDependencyCache::FindNodes(const VdfMaskedOutputVector & outputs,bool updateIncrementally) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765331"></a>

## EfDependencyCache::Invalidate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/dependencyCache.h, строка 108 · prototype

```
EF_API void EfDependencyCache::Invalidate()
```

Реализация для этой записи пока не установлена.

<a id="sym-765332"></a>

## EfDependencyCache::WillDeleteConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/dependencyCache.h, строка 118 · prototype

```
EF_API void EfDependencyCache::WillDeleteConnection(const VdfConnection & connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-765333"></a>

## EfDependencyCache::DidConnect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/dependencyCache.h, строка 128 · prototype

```
EF_API void EfDependencyCache::DidConnect(const VdfConnection & connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-765334"></a>

## EfDependencyCache::_Entry::_Entry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/dependencyCache.h, строка 136 · function

```
EfDependencyCache::_Entry::_Entry(bool updateIncrementally)
```

AST · строки 136–139

```
137 Инициализирует — : updateIncrementally(updateIncrementally) , valid(true)
139 Пустое тело функции.
```

<a id="sym-765335"></a>

## EfDependencyCache::_Entry::ContainsNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/dependencyCache.h, строка 142 · function

```
bool EfDependencyCache::_Entry::ContainsNode(const VdfNode & node) const
```

AST · строки 142–147

```
143 Объявляет — const VdfIndex nodeIndex = VdfNode::GetIndexFromId(node.GetId());
144 Возвращает nodeRefs.GetSize() > nodeIndex && nodeRefs.IsSet(nodeIndex)
```

<a id="sym-765336"></a>

## EfDependencyCache::_Entry::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/dependencyCache.h, строка 149 · function

```
bool EfDependencyCache::_Entry::IsValid() const
```

Возвращает результат valid.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–151

```
150 Возвращает valid.load(std::memory_order_relaxed)
```

<a id="sym-765337"></a>

## EfDependencyCache::_Entry::Invalidate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/dependencyCache.h, строка 153 · function

```
void EfDependencyCache::_Entry::Invalidate()
```

Передаёт управление valid.store с аргументами std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 153–155

```
154 Вызывает valid.store(std::memory_order_relaxed)
```

<a id="sym-765338"></a>

## EfDependencyCache::_Entry::_Connection::_Connection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/dependencyCache.h, строка 171 · function

```
EfDependencyCache::_Entry::_Connection::_Connection(VdfId sourceNodeId_,TfToken outputName_,VdfId targetNodeId_,TfToken inputName_)
```

AST · строки 171–180

```
176 Инициализирует — : sourceNodeId(sourceNodeId_) , outputName(outputName_) , targetNodeId(targetNodeId_) , inputName(inputName_)
180 Пустое тело функции.
```

<a id="sym-765339"></a>

## EfDependencyCache::_Entry::_Connection::GetConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/dependencyCache.h, строка 185 · prototype

```
EF_API VdfConnection * EfDependencyCache::_Entry::_Connection::GetConnection(const VdfNetwork * network) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765340"></a>

## EfDependencyCache::_Find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/dependencyCache.h, строка 220 · prototype

```
const _Entry & EfDependencyCache::_Find(const VdfMaskedOutputVector & outputs,bool updateIncrementally) const
```

Комментарий исходника

```
Find an entry in the cache.
```

<a id="sym-765341"></a>

## EfDependencyCache::_PopulateCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/dependencyCache.h, строка 225 · prototype

```
const _Entry & EfDependencyCache::_PopulateCache(const VdfMaskedOutputVector & outputs,bool updateIncrementally) const
```

Комментарий исходника

```
Populates the cache with a new entry for the given request.
```

<a id="sym-765342"></a>

## EfDependencyCache::_Traverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/dependencyCache.h, строка 230 · prototype

```
void EfDependencyCache::_Traverse(const VdfMaskedOutputVector & outputs,_Entry * entry) const
```

Комментарий исходника

```
Traverse with the specified outputs and extend the traversal entry.
```

<a id="sym-765343"></a>

## EfDependencyCache::_TraversePartially

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/dependencyCache.h, строка 236 · prototype

```
void EfDependencyCache::_TraversePartially(const VdfNetwork * network,_Entry * entry) const
```

Комментарий исходника

```
Update the existing traversal, by building a partial request from
the new connections stored in the traversal entry.
```

<a id="sym-765344"></a>

## EfDependencyCache::_GatherDependenciesForNewConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/dependencyCache.h, строка 243 · prototype

```
bool EfDependencyCache::_GatherDependenciesForNewConnection(_Entry * entry,const VdfConnection & connection,VdfMaskedOutputVector * dependencies) const
```

Комментарий исходника

```
Gather dependencies for the partial traversal across the new connection.
Will return \c true if the source output is included in the existing
traversal entry.
```

<a id="sym-765345"></a>

## EfDependencyCache::_GatherDependenciesForExtendedNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/dependencyCache.h, строка 250 · prototype

```
void EfDependencyCache::_GatherDependenciesForExtendedNode(const _Entry & entry,const VdfNode & node,VdfMaskedOutputVector * dependencies) const
```

Комментарий исходника

```
Gather dependencies for the partial traversal on a node that has been
extended with additional outputs.
```

<a id="sym-765346"></a>

## EfDependencyCache::_NodeCallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/dependencyCache.h, строка 256 · prototype

```
bool EfDependencyCache::_NodeCallback(const VdfNode & node,PredicateFunction predicate,_Entry * entry)
```

Комментарий исходника

```
The traversal node callback.
```

<a id="sym-765347"></a>

## EfDependencyCache::_OutputCallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/dependencyCache.h, строка 262 · prototype

```
bool EfDependencyCache::_OutputCallback(const VdfOutput & output,const VdfMask & mask,const VdfInput * input,_Entry * entry)
```

Комментарий исходника

```
The traversal output callback.
```

<a id="sym-765348"></a>

## EfExecutor::EfExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/executor.h, строка 64 · function

```
EfExecutor::EfExecutor()
```

AST · строки 64–64

```
64 Инициализирует — : _engine(*this, &this->_dataManager)
64 Пустое тело функции.
```

<a id="sym-765349"></a>

## EfExecutor::~EfExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/executor.h, строка 68 · function

```
EfExecutor::~EfExecutor()
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-765350"></a>

## EfExecutor::GetFactory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/executor.h, строка 72 · function

```
const VdfExecutorFactoryBase & EfExecutor::GetFactory() const
```

Границы Ctags · строки 72–74

```
73 Возвращает _factory
```

<a id="sym-765351"></a>

## EfExecutor::_Run

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/executor.h, строка 80 · prototype

```
void EfExecutor::_Run(const VdfSchedule & schedule,const VdfRequest & computeRequest,VdfExecutorErrorLogger * errorLogger)
```

[Разбор связанной реализации](symbols-0766.md#sym-765353)

Комментарий исходника

```
Run this executor with the given \p schedule and \p request.
```

<a id="sym-765352"></a>

## EfExecutor::_ClearData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/executor.h, строка 87 · prototype

```
void EfExecutor::_ClearData()
```

[Разбор связанной реализации](symbols-0766.md#sym-765354)

Комментарий исходника

```
Causes the DataManager to clear its temporary execution buffers.
```

<a id="sym-765353"></a>

## EfExecutor::_Run

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/executor.h, строка 108 · function

```
void EfExecutor::_Run(const VdfSchedule & schedule,const VdfRequest & computeRequest,VdfExecutorErrorLogger * errorLogger)
```

AST · строки 108–122

```
114 Если (computeRequest.IsEmpty())
115   Завершает вызов без значения
118 Вызывает TRACE_FUNCTION()
119 Объявляет — TfAutoMallocTag2 tag("Ef", "EfExecutor::Run");
121 Вызывает _engine.RunSchedule(schedule, computeRequest, errorLogger)
```

<a id="sym-765354"></a>

## EfExecutor::_ClearData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/executor.h, строка 126 · function

```
void EfExecutor::_ClearData()
```

Передаёт управление Base::_dataManager.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает Base::_dataManager.Clear()
```

<a id="sym-765355"></a>

## EfGetFirstValidInputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/firstValidInputValue.h, строка 33 · function

```
PXR_NAMESPACE_OPEN_SCOPE Type EfGetFirstValidInputValue(const VdfContext & context)
```

AST · строки 33–51

```
35 Операция — struct ContextAccess final : public VdfIterator { const VdfNode &GetNode(const VdfContext &context) { return _GetNode(context); } }
42 Объявляет — const VdfNode &node = ContextAccess().GetNode(context);
43 Перебор — for (const std::pair<TfToken, VdfInput *> &in : node.GetInputsIterator())
44   Если (const Type *value = context.GetInputValuePtr<Type>(in.first))
45     Возвращает *value
50 Возвращает VdfExecutionTypeRegistry::GetInstance().GetFallback<Type>()
```

<a id="sym-765356"></a>

## EfGetFirstValidInputValue::ContextAccess::GetNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/firstValidInputValue.h, строка 36 · function

```
const VdfNode & EfGetFirstValidInputValue::ContextAccess::GetNode(const VdfContext & context)
```

Возвращает результат _GetNode с аргументами context. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 36–38

```
37 Возвращает _GetNode(context)
```

<a id="sym-765357"></a>

## EfInputValueBlock::EfInputValueBlock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/inputValueBlock.h, строка 47 · prototype

```
EfInputValueBlock::EfInputValueBlock()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-765358"></a>

## EfInputValueBlock::EfInputValueBlock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/inputValueBlock.h, строка 52 · prototype

```
EF_API EfInputValueBlock::EfInputValueBlock(const EfInputValueBlock & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-765359"></a>

## EfInputValueBlock::EfInputValueBlock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/inputValueBlock.h, строка 56 · prototype

```
EfInputValueBlock::EfInputValueBlock(EfInputValueBlock && rhs)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-765360"></a>

## EfInputValueBlock::~EfInputValueBlock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/inputValueBlock.h, строка 61 · prototype

```
EF_API EfInputValueBlock::~EfInputValueBlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-765361"></a>

## EfInputValueBlock::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/inputValueBlock.h, строка 66 · prototype

```
EF_API EfInputValueBlock & EfInputValueBlock::operator =(const EfInputValueBlock & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-765362"></a>

## EfInputValueBlock::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/inputValueBlock.h, строка 70 · prototype

```
EfInputValueBlock & EfInputValueBlock::operator =(EfInputValueBlock && rhs)
```

Явное объявление · строки 70–70

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-765363"></a>

## EfInputValueBlock::AddOutputValuePair

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/inputValueBlock.h, строка 78 · function

```
void EfInputValueBlock::AddOutputValuePair(const VdfMaskedOutput & output,const T & value)
```

AST · строки 78–82

```
80 Вызывает _values.push_back(std::make_pair( output, new VdfTypedVector<T>()))
81 Вызывает _values.back().second->Set(value)
```

<a id="sym-765364"></a>

## EfInputValueBlock::AddOutputVectorPair

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/inputValueBlock.h, строка 86 · function

```
void EfInputValueBlock::AddOutputVectorPair(const VdfMaskedOutput & output,const VdfVector & value)
```

AST · строки 86–90

```
89 Вызывает _values.push_back(std::make_pair( output, new VdfVector(value) ) )
```

<a id="sym-765365"></a>

## EfInputValueBlock::Apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/inputValueBlock.h, строка 100 · prototype

```
EF_API void EfInputValueBlock::Apply(VdfExecutorInterface * executor,VdfMaskedOutputVector * invalidationRequest=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765366"></a>

## EfInputValueBlock::InvalidateAndApply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/inputValueBlock.h, строка 109 · prototype

```
EF_API void EfInputValueBlock::InvalidateAndApply(VdfExecutorInterface * executor,const VdfMaskedOutputVector & invalidationRequest) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765367"></a>

## EfInputValueBlock::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/inputValueBlock.h, строка 118 · function

```
const_iterator EfInputValueBlock::begin() const
```

Возвращает результат _values.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–120

```
119 Возвращает _values.begin()
```

<a id="sym-765368"></a>

## EfInputValueBlock::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/inputValueBlock.h, строка 124 · function

```
const_iterator EfInputValueBlock::end() const
```

Возвращает результат _values.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–126

```
125 Возвращает _values.end()
```

<a id="sym-765369"></a>

## EfInputValueBlock::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/inputValueBlock.h, строка 130 · function

```
size_t EfInputValueBlock::GetSize() const
```

Возвращает результат _values.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–132

```
131 Возвращает _values.size()
```

<a id="sym-765370"></a>

## EfInputValueBlock::_Invalidate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/inputValueBlock.h, строка 138 · prototype

```
void EfInputValueBlock::_Invalidate(VdfExecutorInterface * executor,const VdfMaskedOutputVector & invalidationRequest) const
```

Комментарий исходника

```
Push invalidation on to the executor.
```

<a id="sym-765371"></a>

## EfInputValueBlock::_SetValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/inputValueBlock.h, строка 143 · prototype

```
void EfInputValueBlock::_SetValues(VdfExecutorInterface * executor) const
```

Комментарий исходника

```
Sets the output values on the executor.
```

<a id="sym-765372"></a>

## EfInputValueBlock::_Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/inputValueBlock.h, строка 147 · prototype

```
void EfInputValueBlock::_Clear()
```

Комментарий исходника

```
Clears the input value block.
```

<a id="sym-765373"></a>

## EfInputValueBlock::_Append

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/inputValueBlock.h, строка 151 · prototype

```
void EfInputValueBlock::_Append(const EfInputValueBlock & rhs)
```

Комментарий исходника

```
Appends the contents of \p to this object.
```

<a id="sym-765374"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNode.h, строка 25 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(EfLeafTokens,EF_API,EF_LEAF_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-765375"></a>

## EfLeafNode::IsALeafNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNode.h, строка 43 · function

```
bool EfLeafNode::IsALeafNode(const VdfNode & node)
```

AST · строки 43–45

```
44 Возвращает node.GetNumOutputs() == 0 && node.IsA<EfLeafNode>()
```

<a id="sym-765376"></a>

## EfLeafNode::AsALeafNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNode.h, строка 50 · function

```
EfLeafNode * EfLeafNode::AsALeafNode(VdfNode * const node)
```

AST · строки 50–55

```
51 Если (node && node->GetNumOutputs() == 0)
52   Возвращает dynamic_cast<EfLeafNode *>(node)
54 Возвращает nullptr
```

<a id="sym-765377"></a>

## EfLeafNode::AsALeafNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNode.h, строка 60 · function

```
const EfLeafNode * EfLeafNode::AsALeafNode(const VdfNode * const node)
```

AST · строки 60–65

```
61 Если (node && node->GetNumOutputs() == 0)
62   Возвращает dynamic_cast<const EfLeafNode *>(node)
64 Возвращает nullptr
```

<a id="sym-765378"></a>

## EfLeafNode::GetSourceOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNode.h, строка 70 · prototype

```
const VdfOutput * EfLeafNode::GetSourceOutput(const VdfNode & node)
```

[Разбор связанной реализации](symbols-0766.md#sym-765383)

Комментарий исходника

```
Returns the single output the leaf node sources its value from. Returns
\c nullptr if the leaf node is not connected.
```

<a id="sym-765379"></a>

## EfLeafNode::GetSourceMaskedOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNode.h, строка 75 · prototype

```
VdfMaskedOutput EfLeafNode::GetSourceMaskedOutput(const VdfNode & node)
```

[Разбор связанной реализации](symbols-0766.md#sym-765384)

Комментарий исходника

```
Returns the single masked output the leaf node sources its value from.
Returns an invalid masked output if the leaf node is not connected.
```

<a id="sym-765380"></a>

## EfLeafNode::EfLeafNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNode.h, строка 78 · prototype

```
EF_API EfLeafNode::EfLeafNode(VdfNetwork * network,TfType inputType)
```

Реализация для этой записи пока не установлена.

<a id="sym-765381"></a>

## EfLeafNode::Compute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNode.h, строка 83 · prototype

```
void EfLeafNode::Compute(const VdfContext & context) const
```

Комментарий исходника

```
Should never be called.
```

<a id="sym-765382"></a>

## EfLeafNode::~EfLeafNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNode.h, строка 86 · prototype

```
EfLeafNode::~EfLeafNode()
```

Комментарий исходника

```
Only a network is allowed to delete nodes.
```

<a id="sym-765383"></a>

## EfLeafNode::GetSourceOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNode.h, строка 90 · function

```
const VdfOutput * EfLeafNode::GetSourceOutput(const VdfNode & node)
```

AST · строки 90–97

```
92 Объявляет — const VdfInput *const input = node.GetInputsIterator().begin()->second;
93 Если (input && input->GetNumConnections() > 0)
94   Возвращает &(*input)[0].GetSourceOutput()
96 Возвращает nullptr
```

<a id="sym-765384"></a>

## EfLeafNode::GetSourceMaskedOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNode.h, строка 100 · function

```
VdfMaskedOutput EfLeafNode::GetSourceMaskedOutput(const VdfNode & node)
```

AST · строки 100–107

```
102 Объявляет — const VdfInput *const input = node.GetInputsIterator().begin()->second;
103 Если (input && input->GetNumConnections() > 0)
104   Возвращает (*input)[0].GetSourceMaskedOutput()
106 Возвращает VdfMaskedOutput()
```

<a id="sym-765385"></a>

## EfLeafNodeCache::EfLeafNodeCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNodeCache.h, строка 43 · prototype

```
EF_API EfLeafNodeCache::EfLeafNodeCache()
```

Реализация для этой записи пока не установлена.

<a id="sym-765386"></a>

## EfLeafNodeCache::GetVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNodeCache.h, строка 52 · function

```
size_t EfLeafNodeCache::GetVersion() const
```

Возвращает результат _version.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–54

```
53 Возвращает _version.load(std::memory_order_relaxed)
```

<a id="sym-765387"></a>

## EfLeafNodeCache::FindOutputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNodeCache.h, строка 59 · prototype

```
EF_API const VdfOutputToMaskMap & EfLeafNodeCache::FindOutputs(const VdfMaskedOutputVector & outputs,bool updateIncrementally)
```

Реализация для этой записи пока не установлена.

<a id="sym-765388"></a>

## EfLeafNodeCache::FindNodes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNodeCache.h, строка 66 · prototype

```
EF_API const std::vector<const VdfNode * > & EfLeafNodeCache::FindNodes(const VdfMaskedOutputVector & outputs,bool updateIncrementally)
```

Реализация для этой записи пока не установлена.

<a id="sym-765389"></a>

## EfLeafNodeCache::FindNodes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNodeCache.h, строка 76 · prototype

```
EF_API const std::vector<const VdfNode * > & EfLeafNodeCache::FindNodes(const VdfMaskedOutputVector & outputs,const TfBits & outputsMask)
```

Реализация для этой записи пока не установлена.

<a id="sym-765390"></a>

## EfLeafNodeCache::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNodeCache.h, строка 83 · prototype

```
EF_API void EfLeafNodeCache::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-765391"></a>

## EfLeafNodeCache::WillDeleteConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNodeCache.h, строка 91 · prototype

```
EF_API void EfLeafNodeCache::WillDeleteConnection(const VdfConnection & connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-765392"></a>

## EfLeafNodeCache::DidConnect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNodeCache.h, строка 99 · prototype

```
EF_API void EfLeafNodeCache::DidConnect(const VdfConnection & connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-765393"></a>

## EfLeafNodeCache::_ClearCachesIfInvalid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNodeCache.h, строка 119 · prototype

```
void EfLeafNodeCache::_ClearCachesIfInvalid()
```

Комментарий исходника

```
Clears the vectorized and sparse caches along with the traverser used to
populate those caches, if their internal state has been flagged as being
invalid.
```

<a id="sym-765394"></a>

## EfLeafNodeCache::_CombineLeafNodes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNodeCache.h, строка 122 · prototype

```
TfBits EfLeafNodeCache::_CombineLeafNodes(const TfBits & outputsMask,const std::vector<TfBits> & leafNodes) const
```

Комментарий исходника

```
Combine separate sets of leaf nodes into a single set.
```

<a id="sym-765395"></a>

## EfLeafNodeCache::_PopulateVectorizedEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNodeCache.h, строка 127 · prototype

```
_VectorizedCacheEntry * EfLeafNodeCache::_PopulateVectorizedEntry(const VdfMaskedOutputVector & outputs)
```

Комментарий исходника

```
Populates the vectorized cache by doing a vectorized traversal.
```

<a id="sym-765396"></a>

## EfLeafNodeCache::_PopulateSparseEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNodeCache.h, строка 132 · prototype

```
_SparseCacheEntry * EfLeafNodeCache::_PopulateSparseEntry(const VdfMaskedOutputVector & outputs,const TfBits & leafNodes)
```

Комментарий исходника

```
Populates the sparse cache by using the results from a previous,
vectorized traversal.
```

<a id="sym-765397"></a>

## Ef_LeafNodeIndexer::GetCapacity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNodeIndexer.h, строка 48 · function

```
size_t Ef_LeafNodeIndexer::GetCapacity() const
```

Возвращает результат _nodes.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–50

```
49 Возвращает _nodes.size()
```

<a id="sym-765398"></a>

## Ef_LeafNodeIndexer::GetIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNodeIndexer.h, строка 55 · prototype

```
Index Ef_LeafNodeIndexer::GetIndex(const VdfNode & node) const
```

Комментарий исходника

```
Returns an index for a given leaf \p node. Returns InvalidIndex if no
such index exists.
```

<a id="sym-765399"></a>

## Ef_LeafNodeIndexer::GetNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNodeIndexer.h, строка 60 · function

```
const VdfNode * Ef_LeafNodeIndexer::GetNode(Index index) const
```

AST · строки 60–62

```
61 Возвращает index < _nodes.size() ? _nodes[index].node : nullptr
```

<a id="sym-765400"></a>

## Ef_LeafNodeIndexer::GetSourceOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNodeIndexer.h, строка 67 · function

```
const VdfOutput * Ef_LeafNodeIndexer::GetSourceOutput(Index index) const
```

AST · строки 67–69

```
68 Возвращает index < _nodes.size() ? _nodes[index].output : nullptr
```

<a id="sym-765401"></a>

## Ef_LeafNodeIndexer::GetSourceMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNodeIndexer.h, строка 74 · function

```
const VdfMask * Ef_LeafNodeIndexer::GetSourceMask(Index index) const
```

AST · строки 74–76

```
75 Возвращает index < _nodes.size() ? _nodes[index].mask : nullptr
```

<a id="sym-765402"></a>

## Ef_LeafNodeIndexer::Invalidate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNodeIndexer.h, строка 80 · prototype

```
void Ef_LeafNodeIndexer::Invalidate()
```

Комментарий исходника

```
Invalidate the entire cache.
```

<a id="sym-765403"></a>

## Ef_LeafNodeIndexer::DidDisconnect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNodeIndexer.h, строка 86 · prototype

```
void Ef_LeafNodeIndexer::DidDisconnect(const VdfConnection & connection)
```

Комментарий исходника

```
Call this to notify the cache of connections that have been deleted.

\note It is safe to call DidDisconnect() and DidConnect() concurrently.
```

<a id="sym-765404"></a>

## Ef_LeafNodeIndexer::DidConnect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNodeIndexer.h, строка 92 · prototype

```
void Ef_LeafNodeIndexer::DidConnect(const VdfConnection & connection)
```

Комментарий исходника

```
Call this to notify the cache of newly added connections.

\note It is safe to call DidDisconnect() and DidConnect() concurrently.
```

<a id="sym-765405"></a>

## Ef_LeafNodeIndexer::GetIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/leafNodeIndexer.h, строка 117 · function

```
Ef_LeafNodeIndexer::Index Ef_LeafNodeIndexer::GetIndex(const VdfNode & node) const
```

AST · строки 117–121

```
119 Объявляет — const auto it = _indices.find(VdfNode::GetIndexFromId(node.GetId()));
120 Возвращает it != _indices.end() ? it->second : InvalidIndex
```

<a id="sym-765406"></a>

## Ef_LoftedOutputSet::Ef_LoftedOutputSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/loftedOutputSet.h, строка 39 · prototype

```
EF_API Ef_LoftedOutputSet::Ef_LoftedOutputSet()
```

Реализация для этой записи пока не установлена.

<a id="sym-765407"></a>

## Ef_LoftedOutputSet::~Ef_LoftedOutputSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/loftedOutputSet.h, строка 42 · prototype

```
EF_API Ef_LoftedOutputSet::~Ef_LoftedOutputSet()
```

Реализация для этой записи пока не установлена.

<a id="sym-765408"></a>

## Ef_LoftedOutputSet::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/loftedOutputSet.h, строка 45 · function

```
size_t Ef_LoftedOutputSet::GetSize() const
```

Возвращает результат _loftedOutputs.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–47

```
46 Возвращает _loftedOutputs.size()
```

<a id="sym-765409"></a>

## Ef_LoftedOutputSet::Resize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/loftedOutputSet.h, строка 56 · prototype

```
EF_API void Ef_LoftedOutputSet::Resize(const VdfNetwork & network)
```

Реализация для этой записи пока не установлена.

<a id="sym-765410"></a>

## Ef_LoftedOutputSet::Add

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/loftedOutputSet.h, строка 63 · prototype

```
EF_API bool Ef_LoftedOutputSet::Add(const VdfOutput & output,const VdfMask & mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-765411"></a>

## Ef_LoftedOutputSet::Remove

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/loftedOutputSet.h, строка 69 · prototype

```
EF_API void Ef_LoftedOutputSet::Remove(const VdfId outputId,const VdfId nodeId,const VdfMask & mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-765412"></a>

## Ef_LoftedOutputSet::RemoveAllOutputsForNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/loftedOutputSet.h, строка 76 · prototype

```
EF_API void Ef_LoftedOutputSet::RemoveAllOutputsForNode(const VdfNode & node)
```

Реализация для этой записи пока не установлена.

<a id="sym-765413"></a>

## Ef_LoftedOutputSet::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/loftedOutputSet.h, строка 80 · prototype

```
EF_API void Ef_LoftedOutputSet::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-765414"></a>

## Ef_LoftedOutputSet::CollectLoftedDependencies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/loftedOutputSet.h, строка 84 · prototype

```
EF_API void Ef_LoftedOutputSet::CollectLoftedDependencies(const VdfOutputToMaskMap & deps,VdfMaskedOutputVector * processedRequest) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765415"></a>

## EfMaskedSubExecutor::EfMaskedSubExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/maskedSubExecutor.h, строка 61 · prototype

```
EF_API EfMaskedSubExecutor::EfMaskedSubExecutor(const VdfExecutorInterface * parentExecutor)
```

Реализация для этой записи пока не установлена.

<a id="sym-765416"></a>

## EfMaskedSubExecutor::~EfMaskedSubExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/maskedSubExecutor.h, строка 66 · prototype

```
EF_API EfMaskedSubExecutor::~EfMaskedSubExecutor()
```

Реализация для этой записи пока не установлена.

<a id="sym-765417"></a>

## EfMaskedSubExecutor::GetFactory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/maskedSubExecutor.h, строка 70 · function

```
const VdfExecutorFactoryBase & EfMaskedSubExecutor::GetFactory() const
```

Границы Ctags · строки 70–72

```
71 Возвращает _factory
```

<a id="sym-765418"></a>

## EfMaskedSubExecutor::DuplicateOutputData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/maskedSubExecutor.h, строка 78 · prototype

```
EF_API void EfMaskedSubExecutor::DuplicateOutputData(const VdfOutput & sourceOutput,const VdfOutput & destOutput)
```

Реализация для этой записи пока не установлена.

<a id="sym-765419"></a>

## EfMaskedSubExecutor::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/maskedSubExecutor.h, строка 90 · function

```
bool EfMaskedSubExecutor::IsEmpty() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 90–92

```
91 Возвращает false
```

<a id="sym-765420"></a>

## EfMaskedSubExecutor::HasInvalidationTimestampMismatch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/maskedSubExecutor.h, строка 101 · function

```
bool EfMaskedSubExecutor::HasInvalidationTimestampMismatch(const VdfOutput & source,const VdfOutput & dest) const
```

AST · строки 101–108

```
104 Объявляет — const VdfExecutorInterface *parentExecutor = GetParentExecutor();
105 Возвращает parentExecutor && parentExecutor->HasInvalidationTimestampMismatch(source, dest)
```

<a id="sym-765421"></a>

## EfMaskedSubExecutor::_InvalidateOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/maskedSubExecutor.h, строка 115 · prototype

```
bool EfMaskedSubExecutor::_InvalidateOutput(const VdfOutput & output,const VdfMask & invalidationMask)
```

Комментарий исходника

```
This executor supports invalidation. Any invalid output will not be
read from the parent executor.
```

<a id="sym-765422"></a>

## EfMaskedSubExecutor::_ClearData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/maskedSubExecutor.h, строка 122 · prototype

```
void EfMaskedSubExecutor::_ClearData()
```

Комментарий исходника

```
This executor does not store temporary data caches, instead the locally
stored invalidation state will be cleared out.
```

<a id="sym-765423"></a>

## EfMaskedSubExecutor::_Run

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/maskedSubExecutor.h, строка 128 · prototype

```
void EfMaskedSubExecutor::_Run(const VdfSchedule & schedule,const VdfRequest & computeRequest,VdfExecutorErrorLogger * errorLogger)
```

Комментарий исходника

```
Running this executor is not supported.
```

<a id="sym-765424"></a>

## EfMaskedSubExecutor::_GetOutputValueForReading

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/maskedSubExecutor.h, строка 135 · prototype

```
const VdfVector * EfMaskedSubExecutor::_GetOutputValueForReading(const VdfOutput & output,const VdfMask & mask) const
```

[Разбор связанной реализации](symbols-0766.md#sym-765426)

Комментарий исходника

```
Returns an output value for reading.
```

<a id="sym-765425"></a>

## EfMaskedSubExecutor::_IsOutputInvalid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/maskedSubExecutor.h, строка 142 · prototype

```
bool EfMaskedSubExecutor::_IsOutputInvalid(const VdfId outputId,const VdfMask & invalidationMask) const
```

Комментарий исходника

```
Returns \c true if the output is already invalid for the given
\p invalidationMask.
```

<a id="sym-765426"></a>

## EfMaskedSubExecutor::_GetOutputValueForReading

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/maskedSubExecutor.h, строка 161 · function

```
const VdfVector * EfMaskedSubExecutor::_GetOutputValueForReading(const VdfOutput & output,const VdfMask & mask) const
```

AST · строки 161–175

```
167 Объявляет — const VdfExecutorInterface *parentExecutor = GetParentExecutor();
168 Объявляет — _InvalidOutputs::const_iterator it = _invalidOutputs.find(output.GetId());
170 Если (parentExecutor && (it == _invalidOutputs.end() || !it->second.Overlaps(mask)))
172   Возвращает parentExecutor->GetOutputValue(output, mask)
174 Возвращает NULL
```

<a id="sym-765427"></a>

## Ef_OutputValueCache::Ef_OutputValueCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 44 · prototype

```
EF_API Ef_OutputValueCache::Ef_OutputValueCache()
```

Реализация для этой записи пока не установлена.

<a id="sym-765428"></a>

## Ef_OutputValueCache::~Ef_OutputValueCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 49 · prototype

```
EF_API Ef_OutputValueCache::~Ef_OutputValueCache()
```

Реализация для этой записи пока не установлена.

<a id="sym-765429"></a>

## Ef_OutputValueCache::ExclusiveAccess::ExclusiveAccess

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 59 · prototype

```
Ef_OutputValueCache::ExclusiveAccess::ExclusiveAccess(const ExclusiveAccess &)
```

Явное объявление · строки 59–59

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-765430"></a>

## Ef_OutputValueCache::ExclusiveAccess::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 60 · prototype

```
const ExclusiveAccess & Ef_OutputValueCache::ExclusiveAccess::operator =(const ExclusiveAccess &)
```

Явное объявление · строки 60–60

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-765431"></a>

## Ef_OutputValueCache::ExclusiveAccess::ExclusiveAccess

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 64 · function

```
Ef_OutputValueCache::ExclusiveAccess::ExclusiveAccess(Ef_OutputValueCache * cache)
```

AST · строки 64–67

```
64 Инициализирует — : _cache(cache), _lock(cache->_mutex, /* write = */ true)
67 Пустое тело функции.
```

<a id="sym-765432"></a>

## Ef_OutputValueCache::ExclusiveAccess::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 71 · function

```
bool Ef_OutputValueCache::ExclusiveAccess::IsEmpty() const
```

Возвращает результат _cache->_IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–73

```
72 Возвращает _cache->_IsEmpty()
```

<a id="sym-765433"></a>

## Ef_OutputValueCache::ExclusiveAccess::IsUncached

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 78 · function

```
bool Ef_OutputValueCache::ExclusiveAccess::IsUncached(const VdfRequest & request) const
```

Возвращает результат _cache->_IsUncached с аргументами request. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–80

```
79 Возвращает _cache->_IsUncached(request)
```

<a id="sym-765434"></a>

## Ef_OutputValueCache::ExclusiveAccess::GetUncached

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 85 · function

```
VdfRequest Ef_OutputValueCache::ExclusiveAccess::GetUncached(const VdfRequest & request) const
```

Возвращает результат _cache->_GetUncached с аргументами request. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает _cache->_GetUncached(request)
```

<a id="sym-765435"></a>

## Ef_OutputValueCache::ExclusiveAccess::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 93 · function

```
const VdfVector * Ef_OutputValueCache::ExclusiveAccess::GetValue(const VdfOutput & output,const VdfMask & mask) const
```

Возвращает результат _cache->_GetValue с аргументами output, mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–97

```
96 Возвращает _cache->_GetValue(output, mask)
```

<a id="sym-765436"></a>

## Ef_OutputValueCache::ExclusiveAccess::SetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 106 · function

```
size_t Ef_OutputValueCache::ExclusiveAccess::SetValue(const VdfOutput & output,const VdfVector & value,const VdfMask & mask)
```

Возвращает результат _cache->_SetValue с аргументами output, value, mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–111

```
110 Возвращает _cache->_SetValue(output, value, mask)
```

<a id="sym-765437"></a>

## Ef_OutputValueCache::ExclusiveAccess::Invalidate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 116 · function

```
size_t Ef_OutputValueCache::ExclusiveAccess::Invalidate(const VdfOutput & output)
```

Возвращает результат _cache->_Invalidate с аргументами output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–118

```
117 Возвращает _cache->_Invalidate(output)
```

<a id="sym-765438"></a>

## Ef_OutputValueCache::ExclusiveAccess::Invalidate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 124 · function

```
size_t Ef_OutputValueCache::ExclusiveAccess::Invalidate(const VdfMaskedOutputVector & outputs)
```

Возвращает результат _cache->_Invalidate с аргументами outputs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–126

```
125 Возвращает _cache->_Invalidate(outputs)
```

<a id="sym-765439"></a>

## Ef_OutputValueCache::ExclusiveAccess::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 131 · function

```
size_t Ef_OutputValueCache::ExclusiveAccess::Clear()
```

Возвращает результат _cache->_Clear без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–133

```
132 Возвращает _cache->_Clear()
```

<a id="sym-765440"></a>

## Ef_OutputValueCache::SharedAccess::SharedAccess

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 149 · prototype

```
Ef_OutputValueCache::SharedAccess::SharedAccess(const SharedAccess &)
```

Явное объявление · строки 149–149

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-765441"></a>

## Ef_OutputValueCache::SharedAccess::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 150 · prototype

```
const SharedAccess & Ef_OutputValueCache::SharedAccess::operator =(const SharedAccess &)
```

Явное объявление · строки 150–150

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-765442"></a>

## Ef_OutputValueCache::SharedAccess::SharedAccess

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 154 · function

```
Ef_OutputValueCache::SharedAccess::SharedAccess(Ef_OutputValueCache * cache)
```

AST · строки 154–157

```
154 Инициализирует — : _cache(cache), _lock(cache->_mutex, /* write = */ false)
157 Пустое тело функции.
```

<a id="sym-765443"></a>

## Ef_OutputValueCache::SharedAccess::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 162 · function

```
const VdfVector * Ef_OutputValueCache::SharedAccess::GetValue(const VdfOutput & output,const VdfMask & mask) const
```

Возвращает результат _cache->_GetValue с аргументами output, mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–166

```
165 Возвращает _cache->_GetValue(output, mask)
```

<a id="sym-765444"></a>

## Ef_OutputValueCache::_ContainsOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 176 · prototype

```
bool Ef_OutputValueCache::_ContainsOutput(const VdfOutput & output) const
```

Комментарий исходника

```
Returns \c true if the given output is contained in this cache.
```

<a id="sym-765445"></a>

## Ef_OutputValueCache::_AddOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 179 · prototype

```
void Ef_OutputValueCache::_AddOutput(const VdfOutput & output)
```

Комментарий исходника

```
Marks the given output as contained in the cache.
```

<a id="sym-765446"></a>

## Ef_OutputValueCache::_RemoveOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 182 · prototype

```
void Ef_OutputValueCache::_RemoveOutput(const VdfOutput & output)
```

Комментарий исходника

```
Marks the given output as not contained in the cache.
```

<a id="sym-765447"></a>

## Ef_OutputValueCache::_GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 187 · prototype

```
EF_API const VdfVector * Ef_OutputValueCache::_GetValue(const VdfOutput & output,const VdfMask & mask) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765448"></a>

## Ef_OutputValueCache::_SetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 194 · prototype

```
size_t Ef_OutputValueCache::_SetValue(const VdfOutput & output,const VdfVector & value,const VdfMask & mask)
```

Комментарий исходника

```
Sets the value stored at the output. This does not update
any elements currently stored! Only uncached elements will be
merged into the cache.
```

<a id="sym-765449"></a>

## Ef_OutputValueCache::_Invalidate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 200 · prototype

```
size_t Ef_OutputValueCache::_Invalidate(const VdfOutput & outut)
```

Комментарий исходника

```
Invalidate the entire data stored at the given output.
```

<a id="sym-765450"></a>

## Ef_OutputValueCache::_Invalidate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 203 · prototype

```
size_t Ef_OutputValueCache::_Invalidate(const VdfMaskedOutputVector & outputs)
```

Комментарий исходника

```
Invalidate the value stored at the given outputs.
```

<a id="sym-765451"></a>

## Ef_OutputValueCache::_Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 206 · prototype

```
size_t Ef_OutputValueCache::_Clear()
```

Комментарий исходника

```
Clear the entire cache.
```

<a id="sym-765452"></a>

## Ef_OutputValueCache::_IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 209 · prototype

```
bool Ef_OutputValueCache::_IsEmpty() const
```

Комментарий исходника

```
Is this cache empty?
```

<a id="sym-765453"></a>

## Ef_OutputValueCache::_IsUncached

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 212 · prototype

```
bool Ef_OutputValueCache::_IsUncached(const VdfRequest & request) const
```

Комментарий исходника

```
Are there any uncached outputs in the given request?
```

<a id="sym-765454"></a>

## Ef_OutputValueCache::_GetUncached

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 215 · prototype

```
VdfRequest Ef_OutputValueCache::_GetUncached(const VdfRequest & request) const
```

Комментарий исходника

```
Get all uncached outputs from the given request.
```

<a id="sym-765455"></a>

## Ef_OutputValueCache::_Entry::_Entry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 222 · prototype

```
Ef_OutputValueCache::_Entry::_Entry()
```

Комментарий исходника

```
Constructor
```

<a id="sym-765456"></a>

## Ef_OutputValueCache::_Entry::~_Entry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 225 · prototype

```
Ef_OutputValueCache::_Entry::~_Entry()
```

Комментарий исходника

```
Destructor
```

<a id="sym-765457"></a>

## Ef_OutputValueCache::_Entry::GetNumBytes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 228 · prototype

```
size_t Ef_OutputValueCache::_Entry::GetNumBytes() const
```

Комментарий исходника

```
Returns the number of bytes stored at this output.
```

<a id="sym-765458"></a>

## Ef_OutputValueCache::_Entry::GetMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 231 · function

```
const VdfMask & Ef_OutputValueCache::_Entry::GetMask() const
```

Границы Ctags · строки 231–233

```
232 Возвращает _mask
```

<a id="sym-765459"></a>

## Ef_OutputValueCache::_Entry::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 236 · function

```
const VdfVector * Ef_OutputValueCache::_Entry::GetValue() const
```

AST · строки 236–238

```
237 Возвращает _value
```

<a id="sym-765460"></a>

## Ef_OutputValueCache::_Entry::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 242 · prototype

```
const VdfVector * Ef_OutputValueCache::_Entry::GetValue(const VdfMask & mask) const
```

Комментарий исходника

```
Returns the value stored at the output, if it exists and
contains all elements specified in the given \p mask.
```

<a id="sym-765461"></a>

## Ef_OutputValueCache::_Entry::SetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 247 · prototype

```
size_t Ef_OutputValueCache::_Entry::SetValue(const VdfVector & value,const VdfMask & mask)
```

Комментарий исходника

```
Sets the value at this output, not overwriting any existing
data. This will return the number of bytes allocated to
store the additional data.
```

<a id="sym-765462"></a>

## Ef_OutputValueCache::_Entry::Invalidate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 253 · prototype

```
size_t Ef_OutputValueCache::_Entry::Invalidate()
```

Комментарий исходника

```
Invalidate the entire data stored at this output. Returns the
number of bytes invalidated.
```

<a id="sym-765463"></a>

## Ef_OutputValueCache::_Entry::Invalidate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/outputValueCache.h, строка 257 · prototype

```
size_t Ef_OutputValueCache::_Entry::Invalidate(const VdfMask & mask)
```

Комментарий исходника

```
Invalidate the data stored at this output. Returns the number
of bytes invalidated.
```

<a id="sym-765464"></a>

## Ef_PageCache::~Ef_PageCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCache.h, строка 34 · prototype

```
EF_API Ef_PageCache::~Ef_PageCache()
```

Реализация для этой записи пока не установлена.

<a id="sym-765465"></a>

## Ef_PageCache::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCache.h, строка 43 · function

```
Ef_PageCache * Ef_PageCache::New()
```

AST · строки 43–45

```
44 Возвращает new Ef_PageCache(&_KeyFactory<T>)
```

<a id="sym-765466"></a>

## Ef_PageCache::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCache.h, строка 51 · prototype

```
EF_API Ef_OutputValueCache * Ef_PageCache::Get(const VdfVector & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765467"></a>

## Ef_PageCache::GetOrCreate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCache.h, строка 58 · prototype

```
EF_API Ef_OutputValueCache * Ef_PageCache::GetOrCreate(const VdfVector & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-765468"></a>

## Ef_PageCache::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCache.h, строка 63 · prototype

```
EF_API size_t Ef_PageCache::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-765469"></a>

## Ef_PageCache::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCache.h, строка 79 · function

```
iterator Ef_PageCache::begin()
```

Возвращает результат _cache.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–81

```
80 Возвращает _cache.begin()
```

<a id="sym-765470"></a>

## Ef_PageCache::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCache.h, строка 85 · function

```
iterator Ef_PageCache::end()
```

Возвращает результат _cache.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–87

```
86 Возвращает _cache.end()
```

<a id="sym-765471"></a>

## Ef_PageCache::Ef_PageCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCache.h, строка 97 · prototype

```
EF_API Ef_PageCache::Ef_PageCache(_KeyFactoryFunction keyFactory)
```

Вхождение вызова · строки 97–97

```
97 В теле другой функции вызывается Ef_PageCache(_KeyFactoryFunction keyFactory). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-765472"></a>

## Ef_PageCache::_KeyFactory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCache.h, строка 102 · function

```
Ef_VectorKey::StoredType Ef_PageCache::_KeyFactory(const VdfVector & value)
```

AST · строки 102–104

```
103 Возвращает Ef_VectorKey::StoredType(new Ef_TypedVectorKey<T>(value))
```

<a id="sym-765473"></a>

## EfPageCacheBasedExecutor::EfPageCacheBasedExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheBasedExecutor.h, строка 53 · function

```
EfPageCacheBasedExecutor::EfPageCacheBasedExecutor(EfPageCacheStorage * cacheStorage)
```

AST · строки 53–61

```
54 Инициализирует — : _engine(*this, &this->_dataManager), _cacheStorage(cacheStorage), _currentCache(NULL)
60 Вызывает TF_VERIFY(_cacheStorage)
```

<a id="sym-765474"></a>

## EfPageCacheBasedExecutor::~EfPageCacheBasedExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheBasedExecutor.h, строка 65 · function

```
EfPageCacheBasedExecutor::~EfPageCacheBasedExecutor()
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-765475"></a>

## EfPageCacheBasedExecutor::SetOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheBasedExecutor.h, строка 72 · prototype

```
void EfPageCacheBasedExecutor::SetOutputValue(const VdfOutput & output,const VdfVector & value,const VdfMask & mask)
```

[Разбор связанной реализации](symbols-0766.md#sym-765486)

Комментарий исходника

```
Set an output value.

Changes the currently selected page in the page cache, if \p output
is a key output in the EfPageCacheStorage container.
```

<a id="sym-765476"></a>

## EfPageCacheBasedExecutor::WillDeleteNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheBasedExecutor.h, строка 80 · prototype

```
void EfPageCacheBasedExecutor::WillDeleteNode(const VdfNode & node)
```

[Разбор связанной реализации](symbols-0766.md#sym-765487)

Комментарий исходника

```
Removes any internal references to \p node upon deleting the
node from the VdfNetwork.
```

<a id="sym-765477"></a>

## EfPageCacheBasedExecutor::_GetInputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheBasedExecutor.h, строка 84 · prototype

```
const VdfVector * EfPageCacheBasedExecutor::_GetInputValue(const VdfConnection & connection,const VdfMask & mask) const
```

[Разбор связанной реализации](symbols-0766.md#sym-765488)

Комментарий исходника

```
Returns a value for the cache that flows across \p connection.
```

<a id="sym-765478"></a>

## EfPageCacheBasedExecutor::_GetOutputValueForReading

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheBasedExecutor.h, строка 89 · prototype

```
const VdfVector * EfPageCacheBasedExecutor::_GetOutputValueForReading(const VdfOutput & output,const VdfMask & mask) const
```

[Разбор связанной реализации](symbols-0766.md#sym-765489)

Комментарий исходника

```
Returns an output value for reading.
```

<a id="sym-765479"></a>

## EfPageCacheBasedExecutor::_ClearData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheBasedExecutor.h, строка 94 · prototype

```
void EfPageCacheBasedExecutor::_ClearData()
```

[Разбор связанной реализации](symbols-0766.md#sym-765497)

Комментарий исходника

```
Clear all data in the local data manager.
```

<a id="sym-765480"></a>

## EfPageCacheBasedExecutor::_Run

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheBasedExecutor.h, строка 98 · prototype

```
void EfPageCacheBasedExecutor::_Run(const VdfSchedule & schedule,const VdfRequest & computeRequest,VdfExecutorErrorLogger * errorLogger)
```

[Разбор связанной реализации](symbols-0766.md#sym-765490)

Комментарий исходника

```
Run the specified schedule.
```

<a id="sym-765481"></a>

## EfPageCacheBasedExecutor::_IsCaching

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheBasedExecutor.h, строка 105 · prototype

```
bool EfPageCacheBasedExecutor::_IsCaching() const
```

[Разбор связанной реализации](symbols-0766.md#sym-765492)

Комментарий исходника

```
Returns \c true if the values resulting from evaluation should be stored
away in the page cache.
```

<a id="sym-765482"></a>

## EfPageCacheBasedExecutor::_GetPageCacheValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheBasedExecutor.h, строка 108 · prototype

```
const VdfVector * EfPageCacheBasedExecutor::_GetPageCacheValue(const VdfOutput & output,const VdfMask & mask) const
```

[Разбор связанной реализации](symbols-0766.md#sym-765493)

Комментарий исходника

```
Query the page cache for a value.
```

<a id="sym-765483"></a>

## EfPageCacheBasedExecutor::_InvalidateOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheBasedExecutor.h, строка 113 · prototype

```
bool EfPageCacheBasedExecutor::_InvalidateOutput(const VdfOutput & output,const VdfMask & invalidationMask)
```

[Разбор связанной реализации](symbols-0766.md#sym-765494)

Комментарий исходника

```
Executor data invalidation
```

<a id="sym-765484"></a>

## EfPageCacheBasedExecutor::_PreProcessInvalidation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheBasedExecutor.h, строка 119 · prototype

```
bool EfPageCacheBasedExecutor::_PreProcessInvalidation(const VdfMaskedOutputVector & invalidationRequest,VdfMaskedOutputVector * processedRequest)
```

[Разбор связанной реализации](symbols-0766.md#sym-765495)

Комментарий исходника

```
Pre-process executor invalidation by augmenting the invalidation
request to also invalidate any lofted outputs.
```

<a id="sym-765485"></a>

## EfPageCacheBasedExecutor::_ClearDataForOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheBasedExecutor.h, строка 124 · prototype

```
void EfPageCacheBasedExecutor::_ClearDataForOutput(VdfId outputId,VdfId nodeId)
```

Комментарий исходника

```
Clear data at a specified output.
```

<a id="sym-765486"></a>

## EfPageCacheBasedExecutor::SetOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheBasedExecutor.h, строка 147 · function

```
void EfPageCacheBasedExecutor::SetOutputValue(const VdfOutput & output,const VdfVector & value,const VdfMask & mask)
```

AST · строки 147–162

```
154 Вызывает Base::SetOutputValue(output, value, mask)
159 Если (_cacheStorage->_IsKeyOutput(output, mask))
160   Записывает в _currentCache значение _cacheStorage->_GetOrCreateCache(value)
```

<a id="sym-765487"></a>

## EfPageCacheBasedExecutor::WillDeleteNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheBasedExecutor.h, строка 166 · function

```
void EfPageCacheBasedExecutor::WillDeleteNode(const VdfNode & node)
```

Передаёт управление _loftedOutputs.RemoveAllOutputsForNode с аргументами node. Сам вызов записан как отдельная инструкция.

AST · строки 166–170

```
169 Вызывает _loftedOutputs.RemoveAllOutputsForNode(node)
```

<a id="sym-765488"></a>

## EfPageCacheBasedExecutor::_GetInputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheBasedExecutor.h, строка 175 · function

```
const VdfVector * EfPageCacheBasedExecutor::_GetInputValue(const VdfConnection & connection,const VdfMask & mask) const
```

AST · строки 175–190

```
183 Если (const VdfVector *value = Base::_dataManager.GetInputValue(connection, mask))
185   Возвращает value
189 Возвращает _GetPageCacheValue(connection.GetSourceOutput(), mask)
```

<a id="sym-765489"></a>

## EfPageCacheBasedExecutor::_GetOutputValueForReading

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheBasedExecutor.h, строка 196 · function

```
const VdfVector * EfPageCacheBasedExecutor::_GetOutputValueForReading(const VdfOutput & output,const VdfMask & mask) const
```

AST · строки 196–212

```
204 Если (const VdfVector *value = Base::_dataManager.GetOutputValueForReading( Base::_dataManager.GetDataHandle(output.GetId()), mask))
207   Возвращает value
211 Возвращает _GetPageCacheValue(output, mask)
```

<a id="sym-765490"></a>

## EfPageCacheBasedExecutor::_Run

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheBasedExecutor.h, строка 216 · function

```
void EfPageCacheBasedExecutor::_Run(const VdfSchedule & schedule,const VdfRequest & computeRequest,VdfExecutorErrorLogger * errorLogger)
```

AST · строки 216–274

```
222 Если (computeRequest.IsEmpty())
223   Завершает вызов без значения
226 Вызывает TRACE_FUNCTION()
227 Объявляет — TfAutoMallocTag2 tag("Ef", "EfPageCacheBasedExecutor::Run");
230 Вызывает _loftedOutputs.Resize(*schedule.GetNetwork())
234 Если (TF_VERIFY(_currentCache) && _IsCaching())
235   Объявляет — const DataManagerType &dataManager = Base::_dataManager;
236   Объявляет — const VdfRequest &cacheableRequest = _cacheStorage->GetCacheableRequest(computeRequest);
238   Объявляет — VdfRequest::IndexedView cacheableView(cacheableRequest);
239   Объявляет — Ef_OutputValueCache *cache = _currentCache;
240   Объявляет — EfPageCacheStorage *storage = _cacheStorage;
242   Вызывает _engine.RunSchedule( schedule, computeRequest, errorLogger, [&dataManager, &cacheableView, cache, storage] (const VdfMaskedOutput &mo, size_t requestedIndex) { // Lookup the value in the local data manager. This is the // value to store away in the page cache. Bail out if no such // value exists, or if the output is not cacheable. const VdfVector *value = dataManager.GetOutputValueForReading( dataManager.GetDataHandle(mo.GetOutput()->GetId()), mo.GetMask()); if (!value || !cacheableView.Get(requestedIndex)) { return; } // If the output has already been cached, bail out. { Ef_OutputValueCache::SharedAccess access(cache); if (access.GetValue(*mo.GetOutput(), mo.GetMask())) { return; } } // Attempt to cache the value in the page cache. Ef_OutputValueCache::ExclusiveAccess access(cache); storage->_Commit(mo, *value, &access); })
271 Иначе
272   Вызывает _engine.RunSchedule(schedule, computeRequest, errorLogger)
```

<a id="sym-765491"></a>

## EfPageCacheBasedExecutor::_Run::__anon8be078010102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheBasedExecutor.h, строка 245 · function

```
EfPageCacheBasedExecutor::_Run::__anon8be078010102(const VdfMaskedOutput &mo, size_t requestedIndex)
```

Лямбда AST · строки 245–267

```
244 Захват лямбды — [&dataManager, &cacheableView, cache, storage]
249 Объявляет — const VdfVector *value = dataManager.GetOutputValueForReading( dataManager.GetDataHandle(mo.GetOutput()->GetId()), mo.GetMask());
252 Если (!value || !cacheableView.Get(requestedIndex))
253   Завершает вызов без значения
258 Объявляет — Ef_OutputValueCache::SharedAccess access(cache);
259 Если (access.GetValue(*mo.GetOutput(), mo.GetMask()))
260   Завершает вызов без значения
265 Объявляет — Ef_OutputValueCache::ExclusiveAccess access(cache);
266 Вызывает storage->_Commit(mo, *value, &access)
```

<a id="sym-765492"></a>

## EfPageCacheBasedExecutor::_IsCaching

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheBasedExecutor.h, строка 278 · function

```
bool EfPageCacheBasedExecutor::_IsCaching() const
```

AST · строки 278–283

```
280 Возвращает _cacheStorage->IsEnabled() && !EfPageCacheStorage::HasReachedMemoryLimit()
```

<a id="sym-765493"></a>

## EfPageCacheBasedExecutor::_GetPageCacheValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheBasedExecutor.h, строка 287 · function

```
const VdfVector * EfPageCacheBasedExecutor::_GetPageCacheValue(const VdfOutput & output,const VdfMask & mask) const
```

AST · строки 287–320

```
297 Если (!_currentCache)
298   Возвращает nullptr
302 Объявляет — Ef_OutputValueCache::SharedAccess cacheAccess(_currentCache);
305 Если (const VdfVector *cachedValue = cacheAccess.GetValue(output, mask))
308   Если (_loftedOutputs.Add(output, mask))
311     Вызывает Base::_TouchOutput(output)
314     Возвращает cachedValue
319 Возвращает nullptr
```

<a id="sym-765494"></a>

## EfPageCacheBasedExecutor::_InvalidateOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheBasedExecutor.h, строка 325 · function

```
bool EfPageCacheBasedExecutor::_InvalidateOutput(const VdfOutput & output,const VdfMask & invalidationMask)
```

AST · строки 325–342

```
330 Если (Base::_InvalidateOutput(output, invalidationMask))
333   Вызывает _loftedOutputs.Remove( output.GetId(), output.GetNode().GetId(), invalidationMask)
337   Возвращает true
341 Возвращает false
```

<a id="sym-765495"></a>

## EfPageCacheBasedExecutor::_PreProcessInvalidation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheBasedExecutor.h, строка 347 · function

```
bool EfPageCacheBasedExecutor::_PreProcessInvalidation(const VdfMaskedOutputVector & invalidationRequest,VdfMaskedOutputVector * processedRequest)
```

AST · строки 347–394

```
353 Объявляет — const size_t numLoftedOutputs = _loftedOutputs.GetSize();
354 Если (numLoftedOutputs == 0)
355   Возвращает false
358 Вызывает TRACE_FUNCTION()
361 Объявляет — const VdfOutputToMaskMap &deps = _cacheStorage->_FindDependencies(invalidationRequest);
365 Если (deps.empty())
366   Возвращает false
371 Вызывает processedRequest->reserve( invalidationRequest.size() + std::min(numLoftedOutputs, deps.size()))
378 Вызывает _loftedOutputs.CollectLoftedDependencies(deps, processedRequest)
379 Если (processedRequest->empty())
380   Возвращает false
386 Вызывает processedRequest->insert( processedRequest->end(), invalidationRequest.begin(), invalidationRequest.end())
393 Возвращает true
```

<a id="sym-765496"></a>

## EfPageCacheBasedExecutor::_ClearDataForOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheBasedExecutor.h, строка 399 · function

```
void EfPageCacheBasedExecutor::_ClearDataForOutput(const VdfId outputId,const VdfId nodeId)
```

AST · строки 399–404

```
402 Вызывает Base::_ClearDataForOutput(outputId, nodeId)
403 Вызывает _loftedOutputs.Remove(outputId, nodeId, VdfMask())
```

<a id="sym-765497"></a>

## EfPageCacheBasedExecutor::_ClearData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheBasedExecutor.h, строка 409 · function

```
void EfPageCacheBasedExecutor::_ClearData()
```

Передаёт управление _loftedOutputs.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 409–412

```
411 Вызывает _loftedOutputs.Clear()
```

<a id="sym-765498"></a>

## EfPageCacheCommitRequest::EfPageCacheCommitRequest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheCommitRequest.h, строка 45 · prototype

```
EF_API EfPageCacheCommitRequest::EfPageCacheCommitRequest(const EfInputValueBlock & inputs,EfPageCacheStorage * storage)
```

Реализация для этой записи пока не установлена.

<a id="sym-765499"></a>

## EfPageCacheCommitRequest::~EfPageCacheCommitRequest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheCommitRequest.h, строка 52 · prototype

```
EF_API EfPageCacheCommitRequest::~EfPageCacheCommitRequest()
```

Реализация для этой записи пока не установлена.

<a id="sym-765500"></a>

## EfPageCacheCommitRequest::GetInputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheCommitRequest.h, строка 56 · function

```
const EfInputValueBlock & EfPageCacheCommitRequest::GetInputs() const
```

Границы Ctags · строки 56–58

```
57 Возвращает _inputs
```

<a id="sym-765501"></a>

## EfPageCacheCommitRequest::GetCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheCommitRequest.h, строка 62 · function

```
Ef_OutputValueCache * EfPageCacheCommitRequest::GetCache() const
```

AST · строки 62–64

```
63 Возвращает _cache
```

<a id="sym-765502"></a>

## EfPageCacheCommitRequest::IsUncached

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheCommitRequest.h, строка 70 · prototype

```
EF_API bool EfPageCacheCommitRequest::IsUncached(const VdfRequest & request) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765503"></a>

## EfPageCacheCommitRequest::GetUncached

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheCommitRequest.h, строка 75 · prototype

```
EF_API VdfRequest EfPageCacheCommitRequest::GetUncached(const VdfRequest & request) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765504"></a>

## EfPageCacheCommitRequest::Commit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheCommitRequest.h, строка 86 · prototype

```
EF_API bool EfPageCacheCommitRequest::Commit(const VdfExecutorInterface & executor,const VdfRequest & request,size_t * bytesCommitted)
```

Реализация для этой записи пока не установлена.

<a id="sym-765505"></a>

## EfPageCacheExecutor::EfPageCacheExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheExecutor.h, строка 59 · function

```
EfPageCacheExecutor::EfPageCacheExecutor(EfPageCacheStorage * cacheStorage)
```

AST · строки 59–61

```
59 Инициализирует — : Base(cacheStorage)
61 Пустое тело функции.
```

<a id="sym-765506"></a>

## EfPageCacheExecutor::~EfPageCacheExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheExecutor.h, строка 65 · function

```
EfPageCacheExecutor::~EfPageCacheExecutor()
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-765507"></a>

## EfPageCacheExecutor::GetFactory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheExecutor.h, строка 69 · function

```
const VdfExecutorFactoryBase & EfPageCacheExecutor::GetFactory() const
```

Границы Ctags · строки 69–71

```
70 Возвращает _factory
```

<a id="sym-765508"></a>

## EfPageCacheExecutor::_ClearData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheExecutor.h, строка 77 · prototype

```
void EfPageCacheExecutor::_ClearData()
```

[Разбор связанной реализации](symbols-0766.md#sym-765509)

Комментарий исходника

```
Clear all data in the local data manager.
```

<a id="sym-765509"></a>

## EfPageCacheExecutor::_ClearData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheExecutor.h, строка 92 · function

```
void EfPageCacheExecutor::_ClearData()
```

AST · строки 92–96

```
94 Вызывает Base::_ClearData()
95 Вызывает Base::_dataManager.Clear()
```

<a id="sym-765510"></a>

## EfPageCacheStorage::~EfPageCacheStorage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheStorage.h, строка 62 · prototype

```
EF_API EfPageCacheStorage::~EfPageCacheStorage()
```

Реализация для этой записи пока не установлена.

<a id="sym-765511"></a>

## EfPageCacheStorage::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheStorage.h, строка 70 · prototype

```
EfPageCacheStorage * EfPageCacheStorage::New(const VdfMaskedOutput & keyMaskedOutput,EfLeafNodeCache * leafNodeCache)
```

[Разбор связанной реализации](symbols-0766.md#sym-765533)

Комментарий исходника

```
Constructor helper.

Use this to construct heap allocated instances of this class, with the
given \p leafNodeCache.
```

<a id="sym-765512"></a>

## EfPageCacheStorage::GetNumBytesUsed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheStorage.h, строка 77 · prototype

```
EF_API size_t EfPageCacheStorage::GetNumBytesUsed()
```

Реализация для этой записи пока не установлена.

<a id="sym-765513"></a>

## EfPageCacheStorage::GetNumBytesLimit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheStorage.h, строка 82 · prototype

```
EF_API size_t EfPageCacheStorage::GetNumBytesLimit()
```

Реализация для этой записи пока не установлена.

<a id="sym-765514"></a>

## EfPageCacheStorage::HasReachedMemoryLimit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheStorage.h, строка 89 · prototype

```
EF_API bool EfPageCacheStorage::HasReachedMemoryLimit()
```

Реализация для этой записи пока не установлена.

<a id="sym-765515"></a>

## EfPageCacheStorage::SetMemoryUsageLimit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheStorage.h, строка 95 · prototype

```
EF_API void EfPageCacheStorage::SetMemoryUsageLimit(size_t bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-765516"></a>

## EfPageCacheStorage::IsEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheStorage.h, строка 101 · prototype

```
EF_API bool EfPageCacheStorage::IsEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-765517"></a>

## EfPageCacheStorage::SetEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheStorage.h, строка 106 · prototype

```
EF_API void EfPageCacheStorage::SetEnabled(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-765518"></a>

## EfPageCacheStorage::GetCacheableRequest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheStorage.h, строка 113 · prototype

```
EF_API const VdfRequest & EfPageCacheStorage::GetCacheableRequest(const VdfRequest & request) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765519"></a>

## EfPageCacheStorage::GetCachedKeys

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheStorage.h, строка 122 · prototype

```
EF_API bool EfPageCacheStorage::GetCachedKeys(const _CacheIteratorPredicateFunction & predicate,const VdfRequest & request,std::vector<const VdfVector * > * cachedKeys) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765520"></a>

## EfPageCacheStorage::Invalidate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheStorage.h, строка 131 · prototype

```
EF_API void EfPageCacheStorage::Invalidate(const _CacheIteratorPredicateFunction & predicate)
```

Реализация для этой записи пока не установлена.

<a id="sym-765521"></a>

## EfPageCacheStorage::Invalidate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheStorage.h, строка 139 · prototype

```
EF_API void EfPageCacheStorage::Invalidate(const _CacheIteratorPredicateFunction & predicate,const VdfMaskedOutputVector & invalidationRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-765522"></a>

## EfPageCacheStorage::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheStorage.h, строка 146 · prototype

```
EF_API void EfPageCacheStorage::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-765523"></a>

## EfPageCacheStorage::ClearNodes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheStorage.h, строка 152 · prototype

```
EF_API void EfPageCacheStorage::ClearNodes(const VdfNetwork & network,const tbb::concurrent_vector<VdfIndex> & nodes)
```

Реализация для этой записи пока не установлена.

<a id="sym-765524"></a>

## EfPageCacheStorage::Resize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheStorage.h, строка 164 · prototype

```
EF_API void EfPageCacheStorage::Resize(const VdfNetwork & network)
```

Реализация для этой записи пока не установлена.

<a id="sym-765525"></a>

## EfPageCacheStorage::WillDeleteNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheStorage.h, строка 170 · prototype

```
EF_API void EfPageCacheStorage::WillDeleteNode(const VdfNode & node)
```

Реализация для этой записи пока не установлена.

<a id="sym-765526"></a>

## EfPageCacheStorage::EfPageCacheStorage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheStorage.h, строка 175 · prototype

```
EF_API EfPageCacheStorage::EfPageCacheStorage(const VdfMaskedOutput & keyMaskedOutput,EfLeafNodeCache * leafNodeCache,Ef_PageCache * newPageCache)
```

Реализация для этой записи пока не установлена.

<a id="sym-765527"></a>

## EfPageCacheStorage::_IsKeyOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheStorage.h, строка 182 · prototype

```
EF_API bool EfPageCacheStorage::_IsKeyOutput(const VdfOutput & output,const VdfMask & mask) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765528"></a>

## EfPageCacheStorage::_GetOrCreateCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheStorage.h, строка 189 · prototype

```
EF_API Ef_OutputValueCache * EfPageCacheStorage::_GetOrCreateCache(const VdfVector & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-765529"></a>

## EfPageCacheStorage::_FindDependencies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheStorage.h, строка 193 · prototype

```
EF_API const VdfOutputToMaskMap & EfPageCacheStorage::_FindDependencies(const VdfMaskedOutputVector & request) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765530"></a>

## EfPageCacheStorage::_Commit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheStorage.h, строка 199 · prototype

```
EF_API size_t EfPageCacheStorage::_Commit(const VdfExecutorInterface & executor,const VdfRequest & request,Ef_OutputValueCache::ExclusiveAccess * cacheAccess)
```

Реализация для этой записи пока не установлена.

<a id="sym-765531"></a>

## EfPageCacheStorage::_Commit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheStorage.h, строка 207 · prototype

```
EF_API size_t EfPageCacheStorage::_Commit(const VdfMaskedOutput & maskedOutput,const VdfVector & value,Ef_OutputValueCache::ExclusiveAccess * cacheAccess)
```

Реализация для этой записи пока не установлена.

<a id="sym-765532"></a>

## EfPageCacheStorage::_CacheableRequestEntry::_CacheableRequestEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheStorage.h, строка 226 · function

```
EfPageCacheStorage::_CacheableRequestEntry::_CacheableRequestEntry()
```

AST · строки 226–226

```
226 Инициализирует — : version(0)
226 Пустое тело функции.
```

<a id="sym-765533"></a>

## EfPageCacheStorage::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheStorage.h, строка 257 · function

```
EfPageCacheStorage * EfPageCacheStorage::New(const VdfMaskedOutput & keyMaskedOutput,EfLeafNodeCache * leafNodeCache)
```

AST · строки 257–263

```
261 Возвращает new EfPageCacheStorage( keyMaskedOutput, leafNodeCache, Ef_PageCache::New<T>())
```

<a id="sym-765534"></a>

## EfPageCacheSubExecutor::EfPageCacheSubExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheSubExecutor.h, строка 60 · function

```
EfPageCacheSubExecutor::EfPageCacheSubExecutor(EfPageCacheStorage * cacheStorage)
```

AST · строки 60–62

```
60 Инициализирует — : Base(cacheStorage)
62 Пустое тело функции.
```

<a id="sym-765535"></a>

## EfPageCacheSubExecutor::EfPageCacheSubExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheSubExecutor.h, строка 66 · prototype

```
EfPageCacheSubExecutor::EfPageCacheSubExecutor(EfPageCacheStorage * cacheStorage,const VdfExecutorInterface * parentExecutor)
```

[Разбор связанной реализации](symbols-0766.md#sym-765542)

Комментарий исходника

```
Construct with parent executor.
```

<a id="sym-765536"></a>

## EfPageCacheSubExecutor::~EfPageCacheSubExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheSubExecutor.h, строка 72 · function

```
EfPageCacheSubExecutor::~EfPageCacheSubExecutor()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-765537"></a>

## EfPageCacheSubExecutor::GetFactory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheSubExecutor.h, строка 76 · function

```
const VdfExecutorFactoryBase & EfPageCacheSubExecutor::GetFactory() const
```

Границы Ctags · строки 76–78

```
77 Возвращает _factory
```

<a id="sym-765538"></a>

## EfPageCacheSubExecutor::_GetInputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheSubExecutor.h, строка 84 · prototype

```
const VdfVector * EfPageCacheSubExecutor::_GetInputValue(const VdfConnection & connection,const VdfMask & mask) const
```

[Разбор связанной реализации](symbols-0766.md#sym-765543)

Комментарий исходника

```
Returns a value for the cache that flows across \p connection.
```

<a id="sym-765539"></a>

## EfPageCacheSubExecutor::_GetOutputValueForReading

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheSubExecutor.h, строка 90 · prototype

```
const VdfVector * EfPageCacheSubExecutor::_GetOutputValueForReading(const VdfOutput & output,const VdfMask & mask) const
```

[Разбор связанной реализации](symbols-0766.md#sym-765544)

Комментарий исходника

```
Returns an output value for reading.
```

<a id="sym-765540"></a>

## EfPageCacheSubExecutor::_GetParentExecutorValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheSubExecutor.h, строка 96 · prototype

```
const VdfVector * EfPageCacheSubExecutor::_GetParentExecutorValue(const VdfOutput & output,const VdfMask & mask) const
```

[Разбор связанной реализации](symbols-0766.md#sym-765545)

Комментарий исходника

```
Get an output value from the parent executor.
```

<a id="sym-765541"></a>

## EfPageCacheSubExecutor::_ClearData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheSubExecutor.h, строка 102 · prototype

```
void EfPageCacheSubExecutor::_ClearData()
```

[Разбор связанной реализации](symbols-0766.md#sym-765546)

Комментарий исходника

```
Clear all data in the local data manager.
```

<a id="sym-765542"></a>

## EfPageCacheSubExecutor::EfPageCacheSubExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheSubExecutor.h, строка 117 · function

```
EfPageCacheSubExecutor::EfPageCacheSubExecutor(EfPageCacheStorage * cacheStorage,const VdfExecutorInterface * parentExecutor)
```

AST · строки 117–124

```
119 Инициализирует — : Base(cacheStorage)
123 Вызывает Base::SetParentExecutor(parentExecutor)
```

<a id="sym-765543"></a>

## EfPageCacheSubExecutor::_GetInputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheSubExecutor.h, строка 129 · function

```
const VdfVector * EfPageCacheSubExecutor::_GetInputValue(const VdfConnection & connection,const VdfMask & mask) const
```

AST · строки 129–141

```
134 Если (const VdfVector *value = Base::_GetInputValue(connection, mask))
136   Возвращает value
140 Возвращает _GetParentExecutorValue(connection.GetSourceOutput(), mask)
```

<a id="sym-765544"></a>

## EfPageCacheSubExecutor::_GetOutputValueForReading

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheSubExecutor.h, строка 146 · function

```
const VdfVector * EfPageCacheSubExecutor::_GetOutputValueForReading(const VdfOutput & output,const VdfMask & mask) const
```

AST · строки 146–158

```
151 Если (const VdfVector *value = Base::_GetOutputValueForReading(output, mask))
153   Возвращает value
157 Возвращает _GetParentExecutorValue(output, mask)
```

<a id="sym-765545"></a>

## EfPageCacheSubExecutor::_GetParentExecutorValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheSubExecutor.h, строка 162 · function

```
const VdfVector * EfPageCacheSubExecutor::_GetParentExecutorValue(const VdfOutput & output,const VdfMask & mask) const
```

AST · строки 162–170

```
166 Объявляет — const VdfExecutorInterface *parentExecutor = Base::GetParentExecutor();
167 Возвращает parentExecutor ? parentExecutor->GetOutputValue(output, mask) : nullptr
```

<a id="sym-765546"></a>

## EfPageCacheSubExecutor::_ClearData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/pageCacheSubExecutor.h, строка 175 · function

```
void EfPageCacheSubExecutor::_ClearData()
```

AST · строки 175–184

```
178 Вызывает Base::_ClearData()
181 Если (!Base::_dataManager.IsEmpty())
182   Вызывает Base::_dataManager.Clear()
```

<a id="sym-765547"></a>

## EfSubExecutor::EfSubExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/subExecutor.h, строка 63 · function

```
EfSubExecutor::EfSubExecutor()
```

AST · строки 63–65

```
63 Инициализирует — : _engine(*this, &this->_dataManager)
65 Пустое тело функции.
```

<a id="sym-765548"></a>

## EfSubExecutor::EfSubExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/subExecutor.h, строка 69 · function

```
EfSubExecutor::EfSubExecutor(const VdfExecutorInterface * parentExecutor)
```

AST · строки 69–72

```
69 Инициализирует — : Base(parentExecutor), _engine(*this, &this->_dataManager)
72 Пустое тело функции.
```

<a id="sym-765549"></a>

## EfSubExecutor::~EfSubExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/subExecutor.h, строка 76 · function

```
EfSubExecutor::~EfSubExecutor()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-765550"></a>

## EfSubExecutor::GetFactory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/subExecutor.h, строка 80 · function

```
const VdfExecutorFactoryBase & EfSubExecutor::GetFactory() const
```

Границы Ctags · строки 80–82

```
81 Возвращает _factory
```

<a id="sym-765551"></a>

## EfSubExecutor::_Run

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/subExecutor.h, строка 88 · prototype

```
void EfSubExecutor::_Run(const VdfSchedule & schedule,const VdfRequest & computeRequest,VdfExecutorErrorLogger * errorLogger)
```

[Разбор связанной реализации](symbols-0766.md#sym-765553)

Комментарий исходника

```
Run this executor with the given \p schedule and \p request.
```

<a id="sym-765552"></a>

## EfSubExecutor::_ClearData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/subExecutor.h, строка 97 · prototype

```
void EfSubExecutor::_ClearData()
```

[Разбор связанной реализации](symbols-0766.md#sym-765554)

Комментарий исходника

```
Clears the data in the data manager.
```

<a id="sym-765553"></a>

## EfSubExecutor::_Run

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/subExecutor.h, строка 117 · function

```
void EfSubExecutor::_Run(const VdfSchedule & schedule,const VdfRequest & computeRequest,VdfExecutorErrorLogger * errorLogger)
```

AST · строки 117–131

```
123 Если (computeRequest.IsEmpty())
124   Завершает вызов без значения
127 Вызывает TRACE_FUNCTION()
128 Объявляет — TfAutoMallocTag2 tag("Ef", "EfSubExecutor::Run");
130 Вызывает _engine.RunSchedule(schedule, computeRequest, errorLogger)
```

<a id="sym-765554"></a>

## EfSubExecutor::_ClearData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/subExecutor.h, строка 135 · function

```
void EfSubExecutor::_ClearData()
```

AST · строки 135–145

```
137 Вызывает TRACE_FUNCTION()
140 Если (!Base::_dataManager.IsEmpty())
141   Вызывает Base::_dataManager.Clear()
144 Вызывает Base::InvalidateTopologicalState()
```

<a id="sym-765555"></a>

## EfTime::EfTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/time.h, строка 45 · function

```
EfTime::EfTime()
```

AST · строки 45–48

```
45 Инициализирует — : _timeCode(UsdTimeCode::Default()), _splineFlags(0)
48 Пустое тело функции.
```

<a id="sym-765556"></a>

## EfTime::EfTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/time.h, строка 53 · function

```
EfTime::EfTime(const UsdTimeCode timeCode,SplineEvaluationFlags splineFlags=0)
```

AST · строки 53–58

```
55 Инициализирует — : _timeCode(timeCode), _splineFlags(splineFlags)
58 Пустое тело функции.
```

<a id="sym-765557"></a>

## EfTime::GetTimeCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/time.h, строка 66 · function

```
const UsdTimeCode EfTime::GetTimeCode() const
```

AST · строки 66–68

```
67 Возвращает _timeCode
```

<a id="sym-765558"></a>

## EfTime::SetTimeCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/time.h, строка 72 · function

```
void EfTime::SetTimeCode(const UsdTimeCode timeCode)
```

Выполняет присваивание _timeCode из timeCode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–74

```
73 Записывает в _timeCode значение timeCode
```

<a id="sym-765559"></a>

## EfTime::GetSplineEvaluationFlags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/time.h, строка 84 · function

```
SplineEvaluationFlags EfTime::GetSplineEvaluationFlags() const
```

AST · строки 84–86

```
85 Возвращает _splineFlags
```

<a id="sym-765560"></a>

## EfTime::SetSplineEvaluationFlags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/time.h, строка 90 · function

```
void EfTime::SetSplineEvaluationFlags(SplineEvaluationFlags flags)
```

Выполняет присваивание _splineFlags из flags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–92

```
91 Записывает в _splineFlags значение flags
```

<a id="sym-765561"></a>

## EfTime::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/time.h, строка 99 · function

```
bool EfTime::operator ==(const EfTime & rhs) const
```

AST · строки 99–105

```
100 Если (!_timeCode.IsDefault() && !rhs._timeCode.IsDefault())
101   Возвращает _timeCode == rhs._timeCode && _splineFlags == rhs._splineFlags
104 Возвращает _timeCode.IsDefault() == rhs._timeCode.IsDefault()
```

<a id="sym-765562"></a>

## EfTime::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/time.h, строка 107 · function

```
bool EfTime::operator !=(const EfTime & rhs) const
```

AST · строки 107–109

```
108 Возвращает !(*this == rhs)
```

<a id="sym-765563"></a>

## EfTime::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/time.h, строка 121 · function

```
bool EfTime::operator <(const EfTime & rhs) const
```

AST · строки 121–128

```
122 Если (_timeCode.IsDefault() || rhs._timeCode.IsDefault())
123   Возвращает _timeCode < rhs._timeCode
126 Возвращает _timeCode < rhs._timeCode || (_timeCode == rhs._timeCode && _splineFlags < rhs._splineFlags)
```

<a id="sym-765564"></a>

## EfTime::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/time.h, строка 130 · function

```
bool EfTime::operator <=(const EfTime & rhs) const
```

AST · строки 130–132

```
131 Возвращает !(rhs < *this)
```

<a id="sym-765565"></a>

## EfTime::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/time.h, строка 134 · function

```
bool EfTime::operator >(const EfTime & rhs) const
```

AST · строки 134–136

```
135 Возвращает rhs < *this
```

<a id="sym-765566"></a>

## EfTime::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/time.h, строка 138 · function

```
bool EfTime::operator >=(const EfTime & rhs) const
```

AST · строки 138–140

```
139 Возвращает !(*this < rhs)
```

<a id="sym-765567"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/time.h, строка 145 · function

```
void TfHashAppend(HashState & h,const EfTime & t)
```

AST · строки 145–150

```
146 Вызывает h.Append(t._timeCode)
147 Если (!t._timeCode.IsDefault())
148   Вызывает h.Append(t._splineFlags)
```

<a id="sym-765568"></a>

## EfTime::GetAsString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/time.h, строка 156 · prototype

```
EF_API std::string EfTime::GetAsString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-765569"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/time.h, строка 170 · prototype

```
EF_API std::ostream & operator <<(std::ostream & os,const EfTime & time)
```

Реализация для этой записи пока не установлена.

<a id="sym-765570"></a>

## EfTimeInputNode::EfTimeInputNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/timeInputNode.h, строка 33 · prototype

```
EF_API EfTimeInputNode::EfTimeInputNode(VdfNetwork * network)
```

Реализация для этой записи пока не установлена.

<a id="sym-765571"></a>

## EfTimeInputNode::IsATimeInputNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/timeInputNode.h, строка 38 · function

```
bool EfTimeInputNode::IsATimeInputNode(const VdfNode & node)
```

AST · строки 38–40

```
39 Возвращает node.GetNumInputs() == 0 && node.IsA<EfTimeInputNode>()
```

<a id="sym-765572"></a>

## EfTimeInputNode::~EfTimeInputNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/timeInputNode.h, строка 45 · prototype

```
EfTimeInputNode::~EfTimeInputNode()
```

Комментарий исходника

```
Only a network is allowed to delete nodes.
```

<a id="sym-765573"></a>

## EfTimeInterval::EfTimeInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/timeInterval.h, строка 39 · function

```
EfTimeInterval::EfTimeInterval(const GfMultiInterval & timeMultiInterval=GfMultiInterval (),bool defaultTime=false)
```

AST · строки 39–44

```
41 Инициализирует — : _timeMultiInterval(timeMultiInterval), _defaultTime(defaultTime)
44 Пустое тело функции.
```

<a id="sym-765574"></a>

## EfTimeInterval::EfTimeInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/timeInterval.h, строка 46 · function

```
EfTimeInterval::EfTimeInterval(const GfInterval & timeInterval,bool defaultTime=false)
```

AST · строки 46–51

```
48 Инициализирует — : _timeMultiInterval(timeInterval), _defaultTime(defaultTime)
51 Пустое тело функции.
```

<a id="sym-765575"></a>

## EfTimeInterval::EfTimeInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/timeInterval.h, строка 55 · function

```
EfTimeInterval::EfTimeInterval(const std::vector<double> & times,bool defaultTime=false)
```

AST · строки 55–62

```
57 Инициализирует — : _defaultTime(defaultTime)
60 Перебор — for(double t : times)
61   Вызывает _timeMultiInterval.Add(GfInterval(t))
```

<a id="sym-765576"></a>

## EfTimeInterval::EfTimeInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/timeInterval.h, строка 66 · function

```
EfTimeInterval::EfTimeInterval(const std::initializer_list<double> & times,bool defaultTime=false)
```

AST · строки 66–73

```
68 Инициализирует — : _defaultTime(defaultTime)
71 Перебор — for(double t : times)
72   Вызывает _timeMultiInterval.Add(GfInterval(t))
```

<a id="sym-765577"></a>

## EfTimeInterval::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/timeInterval.h, строка 77 · function

```
void EfTimeInterval::Clear()
```

AST · строки 77–80

```
78 Вызывает _timeMultiInterval.Clear()
79 Записывает в _defaultTime значение false
```

<a id="sym-765578"></a>

## EfTimeInterval::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/timeInterval.h, строка 84 · function

```
bool EfTimeInterval::IsEmpty() const
```

AST · строки 84–86

```
85 Возвращает !_defaultTime && _timeMultiInterval.IsEmpty()
```

<a id="sym-765579"></a>

## EfTimeInterval::GetTimeMultiInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/timeInterval.h, строка 91 · function

```
const GfMultiInterval & EfTimeInterval::GetTimeMultiInterval() const
```

Границы Ctags · строки 91–93

```
92 Возвращает _timeMultiInterval
```

<a id="sym-765580"></a>

## EfTimeInterval::IsDefaultTimeSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/timeInterval.h, строка 97 · function

```
bool EfTimeInterval::IsDefaultTimeSet() const
```

AST · строки 97–99

```
98 Возвращает _defaultTime
```

<a id="sym-765581"></a>

## EfTimeInterval::Contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/timeInterval.h, строка 110 · function

```
bool EfTimeInterval::Contains(const EfTime & time) const
```

AST · строки 110–114

```
111 Возвращает time.GetTimeCode().IsDefault() ? _defaultTime : _ContainsTime(time)
```

<a id="sym-765582"></a>

## EfTimeInterval::Contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/timeInterval.h, строка 122 · function

```
bool EfTimeInterval::Contains(const EfTimeInterval & rhs) const
```

AST · строки 122–127

```
123 Если (!_defaultTime && rhs.IsDefaultTimeSet())
124   Возвращает false
126 Возвращает _timeMultiInterval.Contains(rhs.GetTimeMultiInterval())
```

<a id="sym-765583"></a>

## EfTimeInterval::IsFullInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/timeInterval.h, строка 134 · function

```
bool EfTimeInterval::IsFullInterval() const
```

AST · строки 134–137

```
135 Возвращает _defaultTime && _timeMultiInterval == GfMultiInterval::GetFullInterval()
```

<a id="sym-765584"></a>

## EfTimeInterval::GetFullInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/timeInterval.h, строка 141 · function

```
EfTimeInterval EfTimeInterval::GetFullInterval()
```

AST · строки 141–143

```
142 Возвращает EfTimeInterval(GfMultiInterval::GetFullInterval(), true)
```

<a id="sym-765585"></a>

## EfTimeInterval::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/timeInterval.h, строка 145 · function

```
bool EfTimeInterval::operator ==(const EfTimeInterval & rhs) const
```

AST · строки 145–148

```
146 Возвращает _timeMultiInterval == rhs._timeMultiInterval && _defaultTime == rhs._defaultTime
```

<a id="sym-765586"></a>

## EfTimeInterval::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/timeInterval.h, строка 150 · function

```
bool EfTimeInterval::operator !=(const EfTimeInterval & rhs) const
```

AST · строки 150–152

```
151 Возвращает !(*this == rhs)
```

<a id="sym-765587"></a>

## EfTimeInterval::operator |=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/timeInterval.h, строка 156 · function

```
void EfTimeInterval::operator |=(const EfTimeInterval & rhs)
```

AST · строки 156–159

```
157 Вызывает _timeMultiInterval.Add(rhs._timeMultiInterval)
158 Обновляет _defaultTime операцией |= с rhs._defaultTime
```

<a id="sym-765588"></a>

## EfTimeInterval::operator |=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/timeInterval.h, строка 163 · function

```
void EfTimeInterval::operator |=(const GfInterval & interval)
```

Передаёт управление _timeMultiInterval.Add с аргументами interval. Сам вызов записан как отдельная инструкция.

AST · строки 163–165

```
164 Вызывает _timeMultiInterval.Add(interval)
```

<a id="sym-765589"></a>

## EfTimeInterval::operator |=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/timeInterval.h, строка 169 · function

```
void EfTimeInterval::operator |=(const EfTime & time)
```

AST · строки 169–176

```
170 Объявляет — const UsdTimeCode timeCode = time.GetTimeCode();
171 Если (timeCode.IsDefault())
172   Записывает в _defaultTime значение true
173 Иначе
174   Вызывает _timeMultiInterval.Add(GfInterval(timeCode.GetValue()))
```

<a id="sym-765590"></a>

## EfTimeInterval::operator &=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/timeInterval.h, строка 180 · function

```
void EfTimeInterval::operator &=(const EfTimeInterval & rhs)
```

AST · строки 180–183

```
181 Вызывает _timeMultiInterval.Intersect(rhs._timeMultiInterval)
182 Обновляет _defaultTime операцией &= с rhs._defaultTime
```

<a id="sym-765591"></a>

## EfTimeInterval::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/timeInterval.h, строка 186 · function

```
bool EfTimeInterval::operator <(const EfTimeInterval & rhs) const
```

AST · строки 186–193

```
187 Если (_timeMultiInterval < rhs._timeMultiInterval)
187   Возвращает true
188 Если (_timeMultiInterval != rhs._timeMultiInterval)
188   Возвращает false
189 Если (_defaultTime != rhs._defaultTime)
189   Возвращает _defaultTime
192 Возвращает false
```

<a id="sym-765592"></a>

## EfTimeInterval::Extend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/timeInterval.h, строка 202 · function

```
EfTimeInterval & EfTimeInterval::Extend(double leftFrames,double rightFrames)
```

Границы Ctags · строки 202–206

```
203 Объявляет — const GfInterval extension( -leftFrames, +rightFrames, true, true);
204 Вызывает _timeMultiInterval.ArithmeticAdd(extension)
205 Возвращает *this
```

<a id="sym-765593"></a>

## EfTimeInterval::GetAsString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/timeInterval.h, строка 210 · prototype

```
EF_API std::string EfTimeInterval::GetAsString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-765594"></a>

## EfTimeInterval::_ContainsTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/timeInterval.h, строка 217 · prototype

```
EF_API bool EfTimeInterval::_ContainsTime(const EfTime & time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765595"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/timeInterval.h, строка 229 · prototype

```
EF_API std::ostream & operator <<(std::ostream & os,const EfTimeInterval & timeInterval)
```

Реализация для этой записи пока не установлена.

<a id="sym-765596"></a>

## Ef_VectorKey::Ef_VectorKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/vectorKey.h, строка 45 · prototype

```
Ef_VectorKey::Ef_VectorKey(const Ef_VectorKey &)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-765597"></a>

## Ef_VectorKey::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/vectorKey.h, строка 46 · prototype

```
Ef_VectorKey & Ef_VectorKey::operator =(const Ef_VectorKey &)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-765598"></a>

## Ef_VectorKey::~Ef_VectorKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/vectorKey.h, строка 51 · prototype

```
EF_API Ef_VectorKey::~Ef_VectorKey()
```

Реализация для этой записи пока не установлена.

<a id="sym-765599"></a>

## Ef_VectorKey::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/vectorKey.h, строка 55 · function

```
const VdfVector & Ef_VectorKey::GetValue() const
```

Границы Ctags · строки 55–57

```
56 Возвращает _value
```

<a id="sym-765600"></a>

## Ef_VectorKey::CreateHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/vectorKey.h, строка 63 · prototype

```
size_t Ef_VectorKey::CreateHash() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765601"></a>

## Ef_VectorKey::IsEqual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/vectorKey.h, строка 69 · prototype

```
bool Ef_VectorKey::IsEqual(const Ef_VectorKey &) const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765602"></a>

## Ef_VectorKey::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/vectorKey.h, строка 73 · function

```
bool Ef_VectorKey::operator ==(const Ef_VectorKey & rhs) const
```

Возвращает результат IsEqual с аргументами rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–75

```
74 Возвращает IsEqual(rhs)
```

<a id="sym-765603"></a>

## Ef_VectorKey::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/vectorKey.h, строка 77 · function

```
bool Ef_VectorKey::operator !=(const Ef_VectorKey & rhs) const
```

AST · строки 77–79

```
78 Возвращает !(*this == rhs)
```

<a id="sym-765604"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/vectorKey.h, строка 84 · function

```
void TfHashAppend(HashState & h,const Ef_VectorKey::StoredType & v)
```

AST · строки 84–86

```
85 Вызывает h.Append(v->CreateHash())
```

<a id="sym-765605"></a>

## Ef_VectorKey::Equal::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/vectorKey.h, строка 91 · function

```
size_t Ef_VectorKey::Equal::operator ()(const StoredType & lhs,const StoredType & rhs) const
```

Возвращает результат lhs->IsEqual с аргументами *rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–93

```
92 Возвращает lhs->IsEqual(*rhs)
```

<a id="sym-765606"></a>

## Ef_VectorKey::Ef_VectorKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/vectorKey.h, строка 106 · function

```
Ef_VectorKey::Ef_VectorKey(const VdfVector & value)
```

AST · строки 106–108

```
106 Инициализирует — : _value(value)
108 Пустое тело функции.
```

<a id="sym-765607"></a>

## Ef_TypedVectorKey::Ef_TypedVectorKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/vectorKey.h, строка 131 · function

```
Ef_TypedVectorKey::Ef_TypedVectorKey(const VdfVector & value)
```

AST · строки 131–133

```
131 Инициализирует — : Ef_VectorKey(value)
133 Пустое тело функции.
```

<a id="sym-765608"></a>

## Ef_TypedVectorKey::Ef_TypedVectorKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/vectorKey.h, строка 137 · prototype

```
Ef_TypedVectorKey::Ef_TypedVectorKey(const Ef_TypedVectorKey &)
```

Явное объявление · строки 137–137

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-765609"></a>

## Ef_TypedVectorKey::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/vectorKey.h, строка 138 · prototype

```
Ef_TypedVectorKey & Ef_TypedVectorKey::operator =(const Ef_TypedVectorKey &)
```

Явное объявление · строки 138–138

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-765610"></a>

## Ef_TypedVectorKey::CreateHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/vectorKey.h, строка 143 · function

```
size_t Ef_TypedVectorKey::CreateHash() const
```

AST · строки 143–150

```
144 Объявляет — VdfVector::ReadAccessor<T> a = _value.GetReadAccessor<T>();
145 Объявляет — size_t hash = TfHash::Combine(a.GetNumValues());
146 Цикл — for (size_t i = 0; i < a.GetNumValues(); ++i)
147   Записывает в hash значение TfHash::Combine(hash, a[i])
149 Возвращает hash
```

<a id="sym-765611"></a>

## Ef_TypedVectorKey::IsEqual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/ef/vectorKey.h, строка 158 · function

```
bool Ef_TypedVectorKey::IsEqual(const Ef_VectorKey & rhs) const
```

AST · строки 158–184

```
159 Если (const Ef_TypedVectorKey<T> *rhsDerived = dynamic_cast<const Ef_TypedVectorKey<T>*>(&rhs))
163   Объявляет — VdfVector::ReadAccessor<T> a = _value.GetReadAccessor<T>();
166   Объявляет — const VdfVector &rhsV = rhsDerived->_value;
167   Объявляет — VdfVector::ReadAccessor<T> rhsA = rhsV.GetReadAccessor<T>();
171   Если (a.GetNumValues() == rhsA.GetNumValues())
172     Цикл — for (size_t i = 0; i < a.GetNumValues(); ++i)
173       Если (a[i] != rhsA[i])
174         Возвращает false
177     Возвращает true
183 Возвращает false
```

<a id="sym-765612"></a>

## EsfAttributeInterface::~EsfAttributeInterface

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/attribute.h, строка 38 · prototype

```
ESF_API EsfAttributeInterface::~EsfAttributeInterface()
```

Реализация для этой записи пока не установлена.

<a id="sym-765613"></a>

## EsfAttributeInterface::GetValueTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/attribute.h, строка 41 · prototype

```
ESF_API SdfValueTypeName EsfAttributeInterface::GetValueTypeName(EsfJournal * journal) const
```

Комментарий исходника

```
\see UsdAttribute::GetValueTypeName
```

<a id="sym-765614"></a>

## EsfAttributeInterface::GetQuery

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/attribute.h, строка 46 · prototype

```
ESF_API EsfAttributeQuery EsfAttributeInterface::GetQuery() const
```

Комментарий исходника

```
Returns an object for caching and querying value resolution information.
\see UsdAttributeQuery
```

<a id="sym-765615"></a>

## EsfAttributeInterface::GetConnections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/attribute.h, строка 49 · prototype

```
ESF_API SdfPathVector EsfAttributeInterface::GetConnections(EsfJournal * journal) const
```

Комментарий исходника

```
\see UsdAttribute::GetConnections
```

<a id="sym-765616"></a>

## EsfAttributeInterface::EsfAttributeInterface

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/attribute.h, строка 53 · function

```
EsfAttributeInterface::EsfAttributeInterface(const SdfPath & path)
```

AST · строки 53–53

```
53 Инициализирует — : EsfPropertyInterface(path)
53 Пустое тело функции.
```

<a id="sym-765617"></a>

## EsfAttributeInterface::_GetValueTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/attribute.h, строка 57 · prototype

```
SdfValueTypeName EsfAttributeInterface::_GetValueTypeName() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765618"></a>

## EsfAttributeInterface::_GetQuery

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/attribute.h, строка 58 · prototype

```
EsfAttributeQuery EsfAttributeInterface::_GetQuery() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765619"></a>

## EsfAttributeInterface::_GetConnections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/attribute.h, строка 59 · prototype

```
SdfPathVector EsfAttributeInterface::_GetConnections() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765620"></a>

## EsfAttributeQueryInterface::~EsfAttributeQueryInterface

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/attributeQuery.h, строка 37 · prototype

```
ESF_API EsfAttributeQueryInterface::~EsfAttributeQueryInterface()
```

Реализация для этой записи пока не установлена.

<a id="sym-765621"></a>

## EsfAttributeQueryInterface::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/attributeQuery.h, строка 43 · function

```
bool EsfAttributeQueryInterface::IsValid() const
```

Возвращает результат _IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–45

```
44 Возвращает _IsValid()
```

<a id="sym-765622"></a>

## EsfAttributeQueryInterface::GetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/attributeQuery.h, строка 48 · function

```
SdfPath EsfAttributeQueryInterface::GetPath() const
```

Возвращает результат _GetPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–50

```
49 Возвращает _GetPath()
```

<a id="sym-765623"></a>

## EsfAttributeQueryInterface::Initialize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/attributeQuery.h, строка 58 · function

```
void EsfAttributeQueryInterface::Initialize()
```

Передаёт управление _Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 58–60

```
59 Вызывает _Initialize()
```

<a id="sym-765624"></a>

## EsfAttributeQueryInterface::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/attributeQuery.h, строка 66 · function

```
bool EsfAttributeQueryInterface::Get(VtValue * value,UsdTimeCode time) const
```

Возвращает результат _Get с аргументами value, time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–68

```
67 Возвращает _Get(value, time)
```

<a id="sym-765625"></a>

## EsfAttributeQueryInterface::GetSpline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/attributeQuery.h, строка 74 · function

```
std::optional<TsSpline> EsfAttributeQueryInterface::GetSpline() const
```

Возвращает результат _GetSpline без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–76

```
75 Возвращает _GetSpline()
```

<a id="sym-765626"></a>

## EsfAttributeQueryInterface::ValueMightBeTimeVarying

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/attributeQuery.h, строка 83 · function

```
bool EsfAttributeQueryInterface::ValueMightBeTimeVarying() const
```

Возвращает результат _ValueMightBeTimeVarying без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–85

```
84 Возвращает _ValueMightBeTimeVarying()
```

<a id="sym-765627"></a>

## EsfAttributeQueryInterface::IsTimeVarying

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/attributeQuery.h, строка 95 · function

```
bool EsfAttributeQueryInterface::IsTimeVarying(UsdTimeCode from,UsdTimeCode to) const
```

Возвращает результат _IsTimeVarying с аргументами from, to. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–97

```
96 Возвращает _IsTimeVarying(from, to)
```

<a id="sym-765628"></a>

## EsfAttributeQueryInterface::EsfAttributeQueryInterface

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/attributeQuery.h, строка 101 · prototype

```
EsfAttributeQueryInterface::EsfAttributeQueryInterface()
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-765629"></a>

## EsfAttributeQueryInterface::_IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/attributeQuery.h, строка 105 · prototype

```
bool EsfAttributeQueryInterface::_IsValid() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765630"></a>

## EsfAttributeQueryInterface::_GetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/attributeQuery.h, строка 106 · prototype

```
SdfPath EsfAttributeQueryInterface::_GetPath() const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765631"></a>

## EsfAttributeQueryInterface::_Initialize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/attributeQuery.h, строка 107 · prototype

```
void EsfAttributeQueryInterface::_Initialize()
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765632"></a>

## EsfAttributeQueryInterface::_Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/attributeQuery.h, строка 108 · prototype

```
bool EsfAttributeQueryInterface::_Get(VtValue * value,UsdTimeCode time) const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765633"></a>

## EsfAttributeQueryInterface::_GetSpline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/attributeQuery.h, строка 109 · prototype

```
std::optional<TsSpline> EsfAttributeQueryInterface::_GetSpline() const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765634"></a>

## EsfAttributeQueryInterface::_ValueMightBeTimeVarying

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/attributeQuery.h, строка 110 · prototype

```
bool EsfAttributeQueryInterface::_ValueMightBeTimeVarying() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765635"></a>

## EsfAttributeQueryInterface::_IsTimeVarying

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/attributeQuery.h, строка 111 · prototype

```
bool EsfAttributeQueryInterface::_IsTimeVarying(UsdTimeCode from,UsdTimeCode to) const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765636"></a>

## EsfEditReason::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/editReason.h, строка 65 · function

```
EsfEditReason::operator bool() const
```

Границы Ctags · строки 65–67

```
66 Возвращает _bits
```

<a id="sym-765637"></a>

## EsfEditReason::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/editReason.h, строка 69 · function

```
bool EsfEditReason::operator ==(EsfEditReason other) const
```

Результат определяет оператор == для левого операнда _bits и правого операнда other._bits.

AST · строки 69–71

```
70 Возвращает _bits == other._bits
```

<a id="sym-765638"></a>

## EsfEditReason::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/editReason.h, строка 73 · function

```
bool EsfEditReason::operator !=(EsfEditReason other) const
```

Результат определяет оператор != для левого операнда _bits и правого операнда other._bits.

AST · строки 73–75

```
74 Возвращает _bits != other._bits
```

<a id="sym-765639"></a>

## EsfEditReason::operator &=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/editReason.h, строка 77 · function

```
EsfEditReason & EsfEditReason::operator &=(EsfEditReason other)
```

Границы Ctags · строки 77–80

```
78 Обновляет _bits операцией &= с other._bits
79 Возвращает *this
```

<a id="sym-765640"></a>

## EsfEditReason::operator |=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/editReason.h, строка 82 · function

```
EsfEditReason & EsfEditReason::operator |=(EsfEditReason other)
```

Границы Ctags · строки 82–85

```
83 Обновляет _bits операцией |= с other._bits
84 Возвращает *this
```

<a id="sym-765641"></a>

## EsfEditReason::operator &

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/editReason.h, строка 87 · function

```
EsfEditReason EsfEditReason::operator &(EsfEditReason other) const
```

AST · строки 87–89

```
88 Возвращает {_bits & other._bits}
```

<a id="sym-765642"></a>

## EsfEditReason::operator |

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/editReason.h, строка 91 · function

```
EsfEditReason EsfEditReason::operator |(EsfEditReason other) const
```

AST · строки 91–93

```
92 Возвращает {_bits | other._bits}
```

<a id="sym-765643"></a>

## EsfEditReason::Contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/editReason.h, строка 98 · function

```
bool EsfEditReason::Contains(EsfEditReason other) const
```

AST · строки 98–100

```
99 Возвращает (_bits & other._bits) == other._bits
```

<a id="sym-765644"></a>

## EsfEditReason::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/editReason.h, строка 105 · function

```
bool EsfEditReason::operator <(const EsfEditReason & other) const
```

Результат определяет оператор < для левого операнда _bits и правого операнда other._bits.

AST · строки 105–107

```
106 Возвращает _bits < other._bits
```

<a id="sym-765645"></a>

## EsfEditReason::EsfEditReason

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/editReason.h, строка 110 · prototype

```
EsfEditReason::EsfEditReason()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-765646"></a>

## EsfEditReason::GetDescription

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/editReason.h, строка 117 · prototype

```
ESF_API std::string EsfEditReason::GetDescription() const
```

Комментарий исходника

```
Get a string describing the contents of this edit reason.

The string is a comma-separated list of pre-defined edit reasons that
make up this value.
```

<a id="sym-765647"></a>

## EsfEditReason::EsfEditReason

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/editReason.h, строка 123 · function

```
EsfEditReason::EsfEditReason(_BitsType bits)
```

AST · строки 123–123

```
123 Инициализирует — : _bits(bits)
123 Пустое тело функции.
```

<a id="sym-765648"></a>

## EsfEditReason::EsfEditReason

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/editReason.h, строка 136 · function

```
EsfEditReason::EsfEditReason(_BitIndex bit)
```

AST · строки 136–138

```
137 Инициализирует — : _bits(1 << static_cast<int>(bit))
138 Пустое тело функции.
```

<a id="sym-765649"></a>

## EsfEditReason::_GetBitDescription

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/editReason.h, строка 141 · prototype

```
const char * EsfEditReason::_GetBitDescription(_BitIndex bit)
```

Комментарий исходника

```
Returns a string describing this _BitIndex enum value.
```

<a id="sym-765650"></a>

## EsfEditReason::ResyncedObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/editReason.h, строка 148 · prototype

```
EsfEditReason EsfEditReason::ResyncedObject(EsfEditReason::_BitIndex::ResyncedObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-765651"></a>

## EsfEditReason::ChangedPropertyList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/editReason.h, строка 151 · prototype

```
EsfEditReason EsfEditReason::ChangedPropertyList(EsfEditReason::_BitIndex::ChangedPropertyList)
```

Реализация для этой записи пока не установлена.

<a id="sym-765652"></a>

## EsfEditReason::ChangedConnectionPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/editReason.h, строка 154 · prototype

```
EsfEditReason EsfEditReason::ChangedConnectionPaths(EsfEditReason::_BitIndex::ChangedConnectionPaths)
```

Реализация для этой записи пока не установлена.

<a id="sym-765653"></a>

## EsfEditReason::ChangedTargetPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/editReason.h, строка 157 · prototype

```
EsfEditReason EsfEditReason::ChangedTargetPaths(EsfEditReason::_BitIndex::ChangedTargetPaths)
```

Реализация для этой записи пока не установлена.

<a id="sym-765654"></a>

## EsfFixedSizePolymorphicBase::~EsfFixedSizePolymorphicBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/fixedSizePolymorphicHolder.h, строка 34 · prototype

```
ESF_API EsfFixedSizePolymorphicBase::~EsfFixedSizePolymorphicBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-765655"></a>

## EsfFixedSizePolymorphicBase::_CopyTo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/fixedSizePolymorphicHolder.h, строка 47 · prototype

```
ESF_API void EsfFixedSizePolymorphicBase::_CopyTo(std::byte * storage) const
```

Комментарий исходника

```
Copies this object to the storage of another
EsfFixedSizePolymorphicHolder.

This class provides a default implementation so that derived types can be
instantiated without having to override it. The proper overridden
implementation will be defined by EsfFixedSizePolymorphicHolder.
```

<a id="sym-765656"></a>

## EsfFixedSizePolymorphicBase::_MoveTo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/fixedSizePolymorphicHolder.h, строка 56 · prototype

```
ESF_API void EsfFixedSizePolymorphicBase::_MoveTo(std::byte * storage)
```

Комментарий исходника

```
Moves this object to the storage of another
EsfFixedSizePolymorphicHolder.

This class provides a default implementation so that derived types can be
instantiated without having to override it. The proper overridden
implementation will be defined by EsfFixedSizePolymorphicHolder.
```

<a id="sym-765657"></a>

## EsfFixedSizePolymorphicHolder::EsfFixedSizePolymorphicHolder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/fixedSizePolymorphicHolder.h, строка 88 · prototype

```
EsfFixedSizePolymorphicHolder::EsfFixedSizePolymorphicHolder()
```

Явное объявление · строки 88–88

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-765658"></a>

## EsfFixedSizePolymorphicHolder::EsfFixedSizePolymorphicHolder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/fixedSizePolymorphicHolder.h, строка 99 · prototype

```
EsfFixedSizePolymorphicHolder::EsfFixedSizePolymorphicHolder(std::in_place_type_t<Derived> derivedTypeHint,Args &&...args)
```

[Разбор связанной реализации](symbols-0766.md#sym-765674)

Комментарий исходника

```
Construct a holder emplaced with a new \p Derived instance.

The \p Derived type is deduced from the \p derivedTypeHint parameter,
usually passed as `std::in_place_type<Derived>`. This is necessary
because constructors cannot be invoked with explicit template arguments.

The \p Args are forwarded to the \p Derived instance's constructor.
```

<a id="sym-765659"></a>

## EsfFixedSizePolymorphicHolder::EsfFixedSizePolymorphicHolder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/fixedSizePolymorphicHolder.h, строка 105 · function

```
EsfFixedSizePolymorphicHolder::EsfFixedSizePolymorphicHolder(const This & other)
```

Передаёт управление other->_CopyTo с аргументами _storage. Сам вызов записан как отдельная инструкция.

AST · строки 105–107

```
106 Вызывает other->_CopyTo(_storage)
```

<a id="sym-765660"></a>

## EsfFixedSizePolymorphicHolder::EsfFixedSizePolymorphicHolder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/fixedSizePolymorphicHolder.h, строка 115 · function

```
EsfFixedSizePolymorphicHolder::EsfFixedSizePolymorphicHolder(This && other)
```

Передаёт управление other->_MoveTo с аргументами _storage. Сам вызов записан как отдельная инструкция.

AST · строки 115–117

```
116 Вызывает other->_MoveTo(_storage)
```

<a id="sym-765661"></a>

## EsfFixedSizePolymorphicHolder::~EsfFixedSizePolymorphicHolder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/fixedSizePolymorphicHolder.h, строка 121 · function

```
EsfFixedSizePolymorphicHolder::~EsfFixedSizePolymorphicHolder()
```

AST · строки 121–123

```
122 Вызывает Get()->~Base()
```

<a id="sym-765662"></a>

## EsfFixedSizePolymorphicHolder::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/fixedSizePolymorphicHolder.h, строка 131 · function

```
This & EsfFixedSizePolymorphicHolder::operator =(const This & other)
```

Границы Ctags · строки 131–137

```
132 Если (this != &other)
133   Вызывает Get()->~Base()
134   Вызывает other->_CopyTo(_storage)
136 Возвращает *this
```

<a id="sym-765663"></a>

## EsfFixedSizePolymorphicHolder::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/fixedSizePolymorphicHolder.h, строка 146 · function

```
This & EsfFixedSizePolymorphicHolder::operator =(This && other)
```

Границы Ctags · строки 146–152

```
147 Если (this != &other)
148   Вызывает Get()->~Base()
149   Вызывает other->_MoveTo(_storage)
151 Возвращает *this
```

<a id="sym-765664"></a>

## EsfFixedSizePolymorphicHolder::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/fixedSizePolymorphicHolder.h, строка 159 · function

```
Base * EsfFixedSizePolymorphicHolder::Get()
```

AST · строки 159–161

```
160 Возвращает reinterpret_cast<Base *>(_storage)
```

<a id="sym-765665"></a>

## EsfFixedSizePolymorphicHolder::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/fixedSizePolymorphicHolder.h, строка 163 · function

```
const Base * EsfFixedSizePolymorphicHolder::Get() const
```

AST · строки 163–165

```
164 Возвращает reinterpret_cast<const Base *>(_storage)
```

<a id="sym-765666"></a>

## EsfFixedSizePolymorphicHolder::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/fixedSizePolymorphicHolder.h, строка 167 · function

```
Base * EsfFixedSizePolymorphicHolder::operator ->()
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–169

```
168 Возвращает Get()
```

<a id="sym-765667"></a>

## EsfFixedSizePolymorphicHolder::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/fixedSizePolymorphicHolder.h, строка 171 · function

```
const Base * EsfFixedSizePolymorphicHolder::operator ->() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–173

```
172 Возвращает Get()
```

<a id="sym-765668"></a>

## EsfFixedSizePolymorphicHolder::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/fixedSizePolymorphicHolder.h, строка 175 · function

```
Base & EsfFixedSizePolymorphicHolder::operator *()
```

Границы Ctags · строки 175–177

```
176 Возвращает *Get()
```

<a id="sym-765669"></a>

## EsfFixedSizePolymorphicHolder::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/fixedSizePolymorphicHolder.h, строка 179 · function

```
const Base & EsfFixedSizePolymorphicHolder::operator *() const
```

Границы Ctags · строки 179–181

```
180 Возвращает *Get()
```

<a id="sym-765670"></a>

## EsfFixedSizePolymorphicHolder::Compatibility::HasBaseAtSameAddress

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/fixedSizePolymorphicHolder.h, строка 210 · prototype

```
bool EsfFixedSizePolymorphicHolder::Compatibility::HasBaseAtSameAddress(const Derived & derived)
```

[Разбор связанной реализации](symbols-0766.md#sym-765675)

Комментарий исходника

```
Verifies that a Derived instance has the same address as its Base.

This check would fail for certain cases of multiple-inheritance.
C++ does not currently allow checking this at compile-time, so this
check can only happen at runtime.
```

<a id="sym-765671"></a>

## EsfFixedSizePolymorphicHolder::_Holder::_Holder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/fixedSizePolymorphicHolder.h, строка 221 · function

```
EsfFixedSizePolymorphicHolder::_Holder::_Holder(Args &&...args)
```

AST · строки 221–223

```
221 Инициализирует — : Derived(std::forward<Args>(args)...)
222 Вызывает TF_AXIOM(Compatibility::HasBaseAtSameAddress(*this))
```

<a id="sym-765672"></a>

## EsfFixedSizePolymorphicHolder::_Holder::_CopyTo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/fixedSizePolymorphicHolder.h, строка 226 · function

```
void EsfFixedSizePolymorphicHolder::_Holder::_CopyTo(std::byte * storage) const
```

AST · строки 226–229

```
227 Объявляет — const Derived *thisDerived = static_cast<const Derived *>(this);
228 Операция — ::new (static_cast<void *>(storage)) _Holder<Derived>(*thisDerived)
```

<a id="sym-765673"></a>

## EsfFixedSizePolymorphicHolder::_Holder::_MoveTo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/fixedSizePolymorphicHolder.h, строка 231 · function

```
void EsfFixedSizePolymorphicHolder::_Holder::_MoveTo(std::byte * storage)
```

AST · строки 231–235

```
232 Объявляет — Derived *thisDerived = static_cast<Derived *>(this);
233 Операция — ::new (static_cast<void *>(storage)) _Holder<Derived>( std::move(*thisDerived))
```

<a id="sym-765674"></a>

## EsfFixedSizePolymorphicHolder::EsfFixedSizePolymorphicHolder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/fixedSizePolymorphicHolder.h, строка 244 · function

```
EsfFixedSizePolymorphicHolder::EsfFixedSizePolymorphicHolder(std::in_place_type_t<Derived> derivedTypeHint,Args &&...args)
```

AST · строки 244–262

```
247 Вызывает TF_UNUSED(derivedTypeHint)
249 Операция — static_assert( Compatibility::template FITS_IN_BUFFER<Derived>, "The size of the derived type is larger than the availble " "storage.");
253 Операция — static_assert( Compatibility::template DERIVES_FROM_BASE<Derived>, "Derived is not a derived class of Base.");
256 Операция — static_assert( Compatibility::template HAS_ALIGNMENT<Derived>, "The derived type has incompatible alignment.");
260 Операция — ::new (static_cast<void *>(_storage)) _Holder<Derived>( std::forward<Args>(args)...)
```

<a id="sym-765675"></a>

## EsfFixedSizePolymorphicHolder::Compatibility::HasBaseAtSameAddress

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/fixedSizePolymorphicHolder.h, строка 268 · function

```
bool EsfFixedSizePolymorphicHolder::Compatibility::HasBaseAtSameAddress(const Derived & derived)
```

AST · строки 268–278

```
270 Если (!DERIVES_FROM_BASE<Derived>)
271   Возвращает false
274 Объявляет — const Base *base = static_cast<const Base *>(&derived);
275 Объявляет — const void *baseAddress = static_cast<const void *>(base);
276 Объявляет — const void *derivedAddress = static_cast<const void *>(&derived);
277 Возвращает baseAddress == derivedAddress
```

<a id="sym-765676"></a>

## EsfJournal::Add

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/journal.h, строка 50 · function

```
EsfJournal & EsfJournal::Add(const SdfPath & path,EsfEditReason editReason)
```

Границы Ctags · строки 50–55

```
51 Если (TF_VERIFY(path.IsAbsolutePath()) && TF_VERIFY(!path.IsEmpty()))
52   Обновляет _hashMap[path] операцией |= с editReason
54 Возвращает *this
```

<a id="sym-765677"></a>

## EsfJournal::Merge

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/journal.h, строка 62 · function

```
void EsfJournal::Merge(const EsfJournal & other)
```

AST · строки 62–66

```
63 Перебор — for (const value_type &entry : other)
64   Обновляет _hashMap[entry.first] операцией |= с entry.second
```

<a id="sym-765678"></a>

## EsfJournal::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/journal.h, строка 68 · function

```
bool EsfJournal::operator ==(const EsfJournal & other) const
```

Результат определяет оператор == для левого операнда _hashMap и правого операнда other._hashMap.

AST · строки 68–70

```
69 Возвращает _hashMap == other._hashMap
```

<a id="sym-765679"></a>

## EsfJournal::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/journal.h, строка 72 · function

```
bool EsfJournal::operator !=(const EsfJournal & other) const
```

Результат определяет оператор != для левого операнда _hashMap и правого операнда other._hashMap.

AST · строки 72–74

```
73 Возвращает _hashMap != other._hashMap
```

<a id="sym-765680"></a>

## EsfJournal::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/journal.h, строка 87 · function

```
iterator EsfJournal::begin()
```

Возвращает результат _hashMap.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–89

```
88 Возвращает _hashMap.begin()
```

<a id="sym-765681"></a>

## EsfJournal::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/journal.h, строка 91 · function

```
iterator EsfJournal::end()
```

Возвращает результат _hashMap.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–93

```
92 Возвращает _hashMap.end()
```

<a id="sym-765682"></a>

## EsfJournal::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/journal.h, строка 95 · function

```
const_iterator EsfJournal::begin() const
```

Возвращает результат _hashMap.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–97

```
96 Возвращает _hashMap.begin()
```

<a id="sym-765683"></a>

## EsfJournal::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/journal.h, строка 99 · function

```
const_iterator EsfJournal::end() const
```

Возвращает результат _hashMap.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–101

```
100 Возвращает _hashMap.end()
```

<a id="sym-765684"></a>

## EsfJournal::cbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/journal.h, строка 103 · function

```
const_iterator EsfJournal::cbegin() const
```

Возвращает результат _hashMap.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–105

```
104 Возвращает _hashMap.begin()
```

<a id="sym-765685"></a>

## EsfJournal::cend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/journal.h, строка 107 · function

```
const_iterator EsfJournal::cend() const
```

Возвращает результат _hashMap.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–109

```
108 Возвращает _hashMap.end()
```

<a id="sym-765686"></a>

## EsfObjectInterface::~EsfObjectInterface

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/object.h, строка 47 · prototype

```
ESF_API EsfObjectInterface::~EsfObjectInterface()
```

Реализация для этой записи пока не установлена.

<a id="sym-765687"></a>

## EsfObjectInterface::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/object.h, строка 50 · prototype

```
ESF_API bool EsfObjectInterface::IsValid(EsfJournal * journal) const
```

Комментарий исходника

```
\see UsdObject::IsValid
```

<a id="sym-765688"></a>

## EsfObjectInterface::GetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/object.h, строка 53 · prototype

```
ESF_API SdfPath EsfObjectInterface::GetPath(EsfJournal * journal) const
```

Комментарий исходника

```
\see UsdObject::GetPath
```

<a id="sym-765689"></a>

## EsfObjectInterface::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/object.h, строка 56 · prototype

```
ESF_API TfToken EsfObjectInterface::GetName(EsfJournal * journal) const
```

Комментарий исходника

```
\see UsdObject::GetName
```

<a id="sym-765690"></a>

## EsfObjectInterface::GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/object.h, строка 59 · prototype

```
ESF_API EsfPrim EsfObjectInterface::GetPrim(EsfJournal * journal) const
```

Комментарий исходника

```
\see UsdObject::GetPrim
```

<a id="sym-765691"></a>

## EsfObjectInterface::GetStage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/object.h, строка 62 · function

```
EsfStage EsfObjectInterface::GetStage() const
```

Возвращает результат _GetStage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–64

```
63 Возвращает _GetStage()
```

<a id="sym-765692"></a>

## EsfObjectInterface::GetSchemaConfigKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/object.h, строка 71 · prototype

```
ESF_API EsfSchemaConfigKey EsfObjectInterface::GetSchemaConfigKey(EsfJournal * journal) const
```

Комментарий исходника

```
Returns an opaque value that is guaranteed to be unique and stable.

Any prims that have the same typed schema and the same list of applied
schemas will have the same schema config key.
```

<a id="sym-765693"></a>

## EsfObjectInterface::GetMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/object.h, строка 80 · prototype

```
ESF_API VtValue EsfObjectInterface::GetMetadata(const TfToken & key) const
```

Комментарий исходника

```
Returns the value of the metadata field indicated by \p key.

Emits an error if \p key is not a valid metadata key.
```

<a id="sym-765694"></a>

## EsfObjectInterface::IsValidMetadataKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/object.h, строка 85 · prototype

```
ESF_API bool EsfObjectInterface::IsValidMetadataKey(const TfToken & key) const
```

Комментарий исходника

```
Returns true if the field indicated by \p key is a valid metadata field
for this object.
```

<a id="sym-765695"></a>

## EsfObjectInterface::GetMetadataValueType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/object.h, строка 91 · prototype

```
ESF_API TfType EsfObjectInterface::GetMetadataValueType(const TfToken & key) const
```

Комментарий исходника

```
Returns the value type for the indicated \p key.

Emits an error if \p key is not a valid metadata key.
```

<a id="sym-765696"></a>

## EsfObjectInterface::IsPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/object.h, строка 96 · prototype

```
bool EsfObjectInterface::IsPrim() const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765697"></a>

## EsfObjectInterface::IsAttribute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/object.h, строка 99 · prototype

```
bool EsfObjectInterface::IsAttribute() const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765698"></a>

## EsfObjectInterface::IsRelationship

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/object.h, строка 102 · prototype

```
bool EsfObjectInterface::IsRelationship() const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765699"></a>

## EsfObjectInterface::AsObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/object.h, строка 105 · prototype

```
EsfObject EsfObjectInterface::AsObject() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765700"></a>

## EsfObjectInterface::AsAttribute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/object.h, строка 108 · prototype

```
EsfAttribute EsfObjectInterface::AsAttribute() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765701"></a>

## EsfObjectInterface::AsRelationship

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/object.h, строка 111 · prototype

```
EsfRelationship EsfObjectInterface::AsRelationship() const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765702"></a>

## EsfObjectInterface::AsPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/object.h, строка 114 · prototype

```
EsfPrim EsfObjectInterface::AsPrim() const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765703"></a>

## EsfObjectInterface::EsfObjectInterface

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/object.h, строка 118 · function

```
EsfObjectInterface::EsfObjectInterface(const SdfPath & path)
```

AST · строки 118–118

```
118 Инициализирует — : _path(path)
118 Пустое тело функции.
```

<a id="sym-765704"></a>

## EsfObjectInterface::_GetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/object.h, строка 121 · function

```
const SdfPath & EsfObjectInterface::_GetPath() const
```

Границы Ctags · строки 121–121

```
121 Возвращает _path
```

<a id="sym-765705"></a>

## EsfObjectInterface::_GetStage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/object.h, строка 123 · prototype

```
EsfStage EsfObjectInterface::_GetStage() const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765706"></a>

## EsfObjectInterface::CreateSchemaConfigKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/object.h, строка 125 · function

```
EsfSchemaConfigKey EsfObjectInterface::CreateSchemaConfigKey(const void * const id)
```

Возвращает результат EsfSchemaConfigKey с аргументами id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–127

```
126 Возвращает EsfSchemaConfigKey(id)
```

<a id="sym-765707"></a>

## EsfObjectInterface::_IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/object.h, строка 134 · prototype

```
bool EsfObjectInterface::_IsValid() const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765708"></a>

## EsfObjectInterface::_GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/object.h, строка 135 · prototype

```
TfToken EsfObjectInterface::_GetName() const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765709"></a>

## EsfObjectInterface::_GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/object.h, строка 136 · prototype

```
EsfPrim EsfObjectInterface::_GetPrim() const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765710"></a>

## EsfObjectInterface::_GetSchemaConfigKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/object.h, строка 137 · prototype

```
EsfSchemaConfigKey EsfObjectInterface::_GetSchemaConfigKey() const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765711"></a>

## EsfObjectInterface::_GetMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/object.h, строка 138 · prototype

```
VtValue EsfObjectInterface::_GetMetadata(const TfToken & key) const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765712"></a>

## EsfObjectInterface::_IsValidMetadataKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/object.h, строка 139 · prototype

```
bool EsfObjectInterface::_IsValidMetadataKey(const TfToken & key) const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765713"></a>

## EsfObjectInterface::_GetMetadataValueType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/object.h, строка 140 · prototype

```
TfType EsfObjectInterface::_GetMetadataValueType(const TfToken & key) const
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765714"></a>

## EsfPrimInterface::~EsfPrimInterface

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/prim.h, строка 39 · prototype

```
ESF_API EsfPrimInterface::~EsfPrimInterface()
```

Реализация для этой записи пока не установлена.

<a id="sym-765715"></a>

## EsfPrimInterface::GetAppliedSchemas

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/prim.h, строка 42 · prototype

```
ESF_API const TfTokenVector & EsfPrimInterface::GetAppliedSchemas(EsfJournal * journal) const
```

Комментарий исходника

```
\see UsdPrim::GetAppliedSchemas
```

<a id="sym-765716"></a>

## EsfPrimInterface::GetAttribute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/prim.h, строка 45 · prototype

```
ESF_API EsfAttribute EsfPrimInterface::GetAttribute(const TfToken & attributeName,EsfJournal * journal) const
```

Комментарий исходника

```
\see UsdPrim::GetAttribute
```

<a id="sym-765717"></a>

## EsfPrimInterface::GetRelationship

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/prim.h, строка 50 · prototype

```
ESF_API EsfRelationship EsfPrimInterface::GetRelationship(const TfToken & relationshipName,EsfJournal * journal) const
```

Комментарий исходника

```
\see UsdPrim::GetRelationship
```

<a id="sym-765718"></a>

## EsfPrimInterface::GetParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/prim.h, строка 55 · prototype

```
ESF_API EsfPrim EsfPrimInterface::GetParent(EsfJournal * journal) const
```

Комментарий исходника

```
\see UsdPrim::GetParent
```

<a id="sym-765719"></a>

## EsfPrimInterface::GetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/prim.h, строка 58 · prototype

```
ESF_API TfType EsfPrimInterface::GetType(EsfJournal * journal) const
```

Комментарий исходника

```
\see UsdPrim::GetPrimTypeInfo and \see UsdPrimTypeInfo::GetSchemaType
```

<a id="sym-765720"></a>

## EsfPrimInterface::IsPseudoRoot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/prim.h, строка 61 · prototype

```
bool EsfPrimInterface::IsPseudoRoot() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765721"></a>

## EsfPrimInterface::EsfPrimInterface

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/prim.h, строка 65 · function

```
EsfPrimInterface::EsfPrimInterface(const SdfPath & path)
```

AST · строки 65–65

```
65 Инициализирует — : EsfObjectInterface(path)
65 Пустое тело функции.
```

<a id="sym-765722"></a>

## EsfPrimInterface::_GetAppliedSchemas

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/prim.h, строка 69 · prototype

```
const TfTokenVector & EsfPrimInterface::_GetAppliedSchemas() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765723"></a>

## EsfPrimInterface::_GetAttribute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/prim.h, строка 70 · prototype

```
EsfAttribute EsfPrimInterface::_GetAttribute(const TfToken & attributeName) const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765724"></a>

## EsfPrimInterface::_GetParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/prim.h, строка 72 · prototype

```
EsfPrim EsfPrimInterface::_GetParent() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765725"></a>

## EsfPrimInterface::_GetRelationship

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/prim.h, строка 73 · prototype

```
EsfRelationship EsfPrimInterface::_GetRelationship(const TfToken & relationshipName) const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765726"></a>

## EsfPrimInterface::_GetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/prim.h, строка 75 · prototype

```
TfType EsfPrimInterface::_GetType() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765727"></a>

## EsfPropertyInterface::~EsfPropertyInterface

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/property.h, строка 36 · prototype

```
ESF_API EsfPropertyInterface::~EsfPropertyInterface()
```

Реализация для этой записи пока не установлена.

<a id="sym-765728"></a>

## EsfPropertyInterface::GetBaseName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/property.h, строка 39 · prototype

```
ESF_API TfToken EsfPropertyInterface::GetBaseName(EsfJournal * journal) const
```

Комментарий исходника

```
\see UsdProperty::GetBaseName
```

<a id="sym-765729"></a>

## EsfPropertyInterface::GetNamespace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/property.h, строка 42 · prototype

```
ESF_API TfToken EsfPropertyInterface::GetNamespace(EsfJournal * journal) const
```

Комментарий исходника

```
\see UsdProperty::GetNamespace
```

<a id="sym-765730"></a>

## EsfPropertyInterface::EsfPropertyInterface

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/property.h, строка 46 · function

```
EsfPropertyInterface::EsfPropertyInterface(const SdfPath & path)
```

AST · строки 46–46

```
46 Инициализирует — : EsfObjectInterface(path)
46 Пустое тело функции.
```

<a id="sym-765731"></a>

## EsfPropertyInterface::_GetBaseName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/property.h, строка 50 · prototype

```
TfToken EsfPropertyInterface::_GetBaseName() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765732"></a>

## EsfPropertyInterface::_GetNamespace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/property.h, строка 51 · prototype

```
TfToken EsfPropertyInterface::_GetNamespace() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765733"></a>

## EsfRelationshipInterface::~EsfRelationshipInterface

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/relationship.h, строка 36 · prototype

```
ESF_API EsfRelationshipInterface::~EsfRelationshipInterface()
```

Реализация для этой записи пока не установлена.

<a id="sym-765734"></a>

## EsfRelationshipInterface::GetTargets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/relationship.h, строка 39 · prototype

```
ESF_API SdfPathVector EsfRelationshipInterface::GetTargets(EsfJournal * journal) const
```

Комментарий исходника

```
\see UsdRelationship::GetTargets
```

<a id="sym-765735"></a>

## EsfRelationshipInterface::GetForwardedTargets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/relationship.h, строка 42 · prototype

```
ESF_API SdfPathVector EsfRelationshipInterface::GetForwardedTargets(EsfJournal * journal) const
```

Комментарий исходника

```
\see UsdRelationship::GetForwardedTargets
```

<a id="sym-765736"></a>

## EsfRelationshipInterface::EsfRelationshipInterface

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/relationship.h, строка 46 · function

```
EsfRelationshipInterface::EsfRelationshipInterface(const SdfPath & path)
```

AST · строки 46–46

```
46 Инициализирует — : EsfPropertyInterface(path)
46 Пустое тело функции.
```

<a id="sym-765737"></a>

## EsfRelationshipInterface::_GetTargets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/relationship.h, строка 50 · prototype

```
SdfPathVector EsfRelationshipInterface::_GetTargets() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765738"></a>

## EsfSchemaConfigKey::EsfSchemaConfigKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/schemaConfigKey.h, строка 24 · prototype

```
EsfSchemaConfigKey::EsfSchemaConfigKey()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-765739"></a>

## EsfSchemaConfigKey::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/schemaConfigKey.h, строка 26 · function

```
bool EsfSchemaConfigKey::operator ==(EsfSchemaConfigKey key) const
```

Результат определяет оператор == для левого операнда _key и правого операнда key._key.

AST · строки 26–28

```
27 Возвращает _key == key._key
```

<a id="sym-765740"></a>

## EsfSchemaConfigKey::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/schemaConfigKey.h, строка 30 · function

```
bool EsfSchemaConfigKey::operator !=(EsfSchemaConfigKey key) const
```

AST · строки 30–32

```
31 Возвращает !(*this == key)
```

<a id="sym-765741"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/schemaConfigKey.h, строка 35 · function

```
void TfHashAppend(HashState & h,const EsfSchemaConfigKey key)
```

Передаёт управление h.Append с аргументами key._key. Сам вызов записан как отдельная инструкция.

AST · строки 35–37

```
36 Вызывает h.Append(key._key)
```

<a id="sym-765742"></a>

## EsfSchemaConfigKey::EsfSchemaConfigKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/schemaConfigKey.h, строка 44 · function

```
EsfSchemaConfigKey::EsfSchemaConfigKey(const void * const key)
```

AST · строки 44–47

```
45 Инициализирует — : _key(key)
46 Пустое тело функции.
```

<a id="sym-765743"></a>

## EsfStageInterface::~EsfStageInterface

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/stage.h, строка 44 · prototype

```
ESF_API EsfStageInterface::~EsfStageInterface()
```

Реализация для этой записи пока не установлена.

<a id="sym-765744"></a>

## EsfStageInterface::GetAttributeAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/stage.h, строка 47 · prototype

```
ESF_API EsfAttribute EsfStageInterface::GetAttributeAtPath(const SdfPath & path,EsfJournal * journal) const
```

Комментарий исходника

```
\see UsdStage::GetAttributeAtPath
```

<a id="sym-765745"></a>

## EsfStageInterface::GetObjectAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/stage.h, строка 52 · prototype

```
ESF_API EsfObject EsfStageInterface::GetObjectAtPath(const SdfPath & path,EsfJournal * journal) const
```

Комментарий исходника

```
\see UsdStage::GetObjectAtPath
```

<a id="sym-765746"></a>

## EsfStageInterface::GetPrimAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/stage.h, строка 57 · prototype

```
ESF_API EsfPrim EsfStageInterface::GetPrimAtPath(const SdfPath & path,EsfJournal * journal) const
```

Комментарий исходника

```
\see UsdStage::GetPrimAtPath
```

<a id="sym-765747"></a>

## EsfStageInterface::GetPropertyAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/stage.h, строка 62 · prototype

```
ESF_API EsfProperty EsfStageInterface::GetPropertyAtPath(const SdfPath & path,EsfJournal * journal) const
```

Комментарий исходника

```
\see UsdStage::GetPropertyAtPath
```

<a id="sym-765748"></a>

## EsfStageInterface::GetRelationshipAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/stage.h, строка 67 · prototype

```
ESF_API EsfRelationship EsfStageInterface::GetRelationshipAtPath(const SdfPath & path,EsfJournal * journal) const
```

Комментарий исходника

```
\see UsdStage::GetRelationshipAtPath
```

<a id="sym-765749"></a>

## EsfStageInterface::GetTypeNameAndInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/stage.h, строка 72 · function

```
std::pair<TfToken,TfToken> EsfStageInterface::GetTypeNameAndInstance(const TfToken & apiSchemaName) const
```

Возвращает результат _GetTypeNameAndInstance с аргументами apiSchemaName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает _GetTypeNameAndInstance(apiSchemaName)
```

<a id="sym-765750"></a>

## EsfStageInterface::GetAPITypeFromSchemaTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/stage.h, строка 78 · function

```
TfType EsfStageInterface::GetAPITypeFromSchemaTypeName(const TfToken & schemaTypeName) const
```

Возвращает результат _GetAPITypeFromSchemaTypeName с аргументами schemaTypeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает _GetAPITypeFromSchemaTypeName(schemaTypeName)
```

<a id="sym-765751"></a>

## EsfStageInterface::_GetAttributeAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/stage.h, строка 85 · prototype

```
EsfAttribute EsfStageInterface::_GetAttributeAtPath(const SdfPath & path) const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765752"></a>

## EsfStageInterface::_GetObjectAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/stage.h, строка 87 · prototype

```
EsfObject EsfStageInterface::_GetObjectAtPath(const SdfPath & path) const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765753"></a>

## EsfStageInterface::_GetPrimAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/stage.h, строка 89 · prototype

```
EsfPrim EsfStageInterface::_GetPrimAtPath(const SdfPath & path) const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765754"></a>

## EsfStageInterface::_GetPropertyAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/stage.h, строка 91 · prototype

```
EsfProperty EsfStageInterface::_GetPropertyAtPath(const SdfPath & path) const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765755"></a>

## EsfStageInterface::_GetRelationshipAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/stage.h, строка 93 · prototype

```
EsfRelationship EsfStageInterface::_GetRelationshipAtPath(const SdfPath & path) const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765756"></a>

## EsfStageInterface::_GetTypeNameAndInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/stage.h, строка 95 · prototype

```
std::pair<TfToken,TfToken> EsfStageInterface::_GetTypeNameAndInstance(const TfToken & apiSchemaName) const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765757"></a>

## EsfStageInterface::_GetAPITypeFromSchemaTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esf/stage.h, строка 97 · prototype

```
TfType EsfStageInterface::_GetAPITypeFromSchemaTypeName(const TfToken & schemaTypeName) const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-765758"></a>

## EsfUsdSceneAdapter::AdaptStage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esfUsd/sceneAdapter.h, строка 39 · prototype

```
ESFUSD_API EsfStage EsfUsdSceneAdapter::AdaptStage(const UsdStageConstRefPtr & stage)
```

Реализация для этой записи пока не установлена.

<a id="sym-765759"></a>

## EsfUsdSceneAdapter::AdaptStage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esfUsd/sceneAdapter.h, строка 42 · prototype

```
ESFUSD_API EsfStage EsfUsdSceneAdapter::AdaptStage(UsdStageConstRefPtr && stage)
```

Реализация для этой записи пока не установлена.

<a id="sym-765760"></a>

## EsfUsdSceneAdapter::AdaptObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esfUsd/sceneAdapter.h, строка 45 · prototype

```
ESFUSD_API EsfObject EsfUsdSceneAdapter::AdaptObject(const UsdObject & object)
```

Реализация для этой записи пока не установлена.

<a id="sym-765761"></a>

## EsfUsdSceneAdapter::AdaptObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esfUsd/sceneAdapter.h, строка 48 · prototype

```
ESFUSD_API EsfObject EsfUsdSceneAdapter::AdaptObject(UsdObject && object)
```

Реализация для этой записи пока не установлена.

<a id="sym-765762"></a>

## EsfUsdSceneAdapter::AdaptPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esfUsd/sceneAdapter.h, строка 51 · prototype

```
ESFUSD_API EsfPrim EsfUsdSceneAdapter::AdaptPrim(const UsdPrim & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-765763"></a>

## EsfUsdSceneAdapter::AdaptPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esfUsd/sceneAdapter.h, строка 54 · prototype

```
ESFUSD_API EsfPrim EsfUsdSceneAdapter::AdaptPrim(UsdPrim && prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-765764"></a>

## EsfUsdSceneAdapter::AdaptProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esfUsd/sceneAdapter.h, строка 57 · prototype

```
ESFUSD_API EsfProperty EsfUsdSceneAdapter::AdaptProperty(const UsdProperty & property)
```

Реализация для этой записи пока не установлена.

<a id="sym-765765"></a>

## EsfUsdSceneAdapter::AdaptProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esfUsd/sceneAdapter.h, строка 60 · prototype

```
ESFUSD_API EsfProperty EsfUsdSceneAdapter::AdaptProperty(UsdProperty && property)
```

Реализация для этой записи пока не установлена.

<a id="sym-765766"></a>

## EsfUsdSceneAdapter::AdaptAttribute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esfUsd/sceneAdapter.h, строка 63 · prototype

```
ESFUSD_API EsfAttribute EsfUsdSceneAdapter::AdaptAttribute(const UsdAttribute & attribute)
```

Реализация для этой записи пока не установлена.

<a id="sym-765767"></a>

## EsfUsdSceneAdapter::AdaptAttribute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/esfUsd/sceneAdapter.h, строка 66 · prototype

```
ESFUSD_API EsfAttribute EsfUsdSceneAdapter::AdaptAttribute(UsdAttribute && attribute)
```

Реализация для этой записи пока не установлена.

<a id="sym-765768"></a>

## Exec_BuiltinComputations::Exec_BuiltinComputations

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/builtinComputations.h, строка 37 · prototype

```
EXEC_API Exec_BuiltinComputations::Exec_BuiltinComputations()
```

Реализация для этой записи пока не установлена.

<a id="sym-765769"></a>

## Exec_BuiltinComputations::GetComputationTokens

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/builtinComputations.h, строка 105 · prototype

```
const std::vector<TfToken> & Exec_BuiltinComputations::GetComputationTokens()
```

Комментарий исходника

```
Returns all builtin computation tokens.
```

<a id="sym-765770"></a>

## Exec_CacheView::Exec_CacheView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/cacheView.h, строка 35 · prototype

```
Exec_CacheView::Exec_CacheView()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-765771"></a>

## Exec_CacheView::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/cacheView.h, строка 43 · prototype

```
EXEC_API VtValue Exec_CacheView::Get(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765772"></a>

## Exec_CacheView::Exec_CacheView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/cacheView.h, строка 47 · prototype

```
Exec_CacheView::Exec_CacheView(const VdfDataManagerFacade dataManager,TfSpan<const VdfMaskedOutput> outputs,TfSpan<const Exec_ValueExtractor> extractors)
```

Реализация для этой записи пока не установлена.

<a id="sym-765773"></a>

## operator &

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 205 · function

```
bool operator &(const Exec_ComputationBuilderProviderTypes a,const Exec_ComputationBuilderProviderTypes b)
```

AST · строки 205–210

```
209 Возвращает static_cast<unsigned char>(a) & static_cast<unsigned char>(b)
```

<a id="sym-765774"></a>

## Exec_ComputationBuilderCommonBase::_GetMetadataValueSpecifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 223 · prototype

```
EXEC_API Exec_ComputationBuilderComputationValueSpecifier<allowed> Exec_ComputationBuilderCommonBase::_GetMetadataValueSpecifier(const TfType resultType,const SdfPath & localTraversal,const TfToken & metadataKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-765775"></a>

## Exec_ComputationBuilderValueSpecifierBase::Exec_ComputationBuilderValueSpecifierBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 239 · prototype

```
EXEC_API Exec_ComputationBuilderValueSpecifierBase::Exec_ComputationBuilderValueSpecifierBase(const TfToken & computationName,TfType resultType,ExecProviderResolution && providerResolution,const TfToken & inputName,const TfToken & disambiguatingId)
```

Реализация для этой записи пока не установлена.

<a id="sym-765776"></a>

## Exec_ComputationBuilderValueSpecifierBase::Exec_ComputationBuilderValueSpecifierBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 247 · prototype

```
EXEC_API Exec_ComputationBuilderValueSpecifierBase::Exec_ComputationBuilderValueSpecifierBase(const Exec_ComputationBuilderValueSpecifierBase &)
```

Реализация для этой записи пока не установлена.

<a id="sym-765777"></a>

## Exec_ComputationBuilderValueSpecifierBase::~Exec_ComputationBuilderValueSpecifierBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 251 · prototype

```
EXEC_API Exec_ComputationBuilderValueSpecifierBase::~Exec_ComputationBuilderValueSpecifierBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-765778"></a>

## Exec_ComputationBuilderValueSpecifierBase::_SetInputName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 255 · prototype

```
EXEC_API void Exec_ComputationBuilderValueSpecifierBase::_SetInputName(const TfToken & inputName)
```

Реализация для этой записи пока не установлена.

<a id="sym-765779"></a>

## Exec_ComputationBuilderValueSpecifierBase::_SetOptional

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 258 · prototype

```
EXEC_API void Exec_ComputationBuilderValueSpecifierBase::_SetOptional(const bool optional)
```

Реализация для этой записи пока не установлена.

<a id="sym-765780"></a>

## Exec_ComputationBuilderValueSpecifierBase::_SetFallsBackToDispatched

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 261 · prototype

```
EXEC_API void Exec_ComputationBuilderValueSpecifierBase::_SetFallsBackToDispatched(bool fallsBackToDispatched)
```

Реализация для этой записи пока не установлена.

<a id="sym-765781"></a>

## Exec_ComputationBuilderValueSpecifierBase::_GetInputKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 268 · prototype

```
EXEC_API void Exec_ComputationBuilderValueSpecifierBase::_GetInputKey(Exec_InputKey * inputKey) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765782"></a>

## Exec_ComputationBuilderConstantValueSpecifier::Exec_ComputationBuilderConstantValueSpecifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 287 · prototype

```
EXEC_API Exec_ComputationBuilderConstantValueSpecifier::Exec_ComputationBuilderConstantValueSpecifier(const TfType resultType,const SdfPath & localTraversal,const TfToken & inputName,VtValue && constantValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-765783"></a>

## Exec_ComputationBuilderComputationValueSpecifier::Exec_ComputationBuilderComputationValueSpecifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 303 · function

```
Exec_ComputationBuilderComputationValueSpecifier::Exec_ComputationBuilderComputationValueSpecifier(const TfToken & computationName,const TfType resultType,ExecProviderResolution && providerResolution,const TfToken & disambiguatingId=TfToken ())
```

AST · строки 303–314

```
308 Инициализирует — : Exec_ComputationBuilderValueSpecifierBase( computationName, resultType, std::move(providerResolution), computationName /* inputName */, disambiguatingId)
313 Пустое тело функции.
```

<a id="sym-765784"></a>

## Exec_ComputationBuilderComputationValueSpecifier::InputName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 346 · function

```
This & Exec_ComputationBuilderComputationValueSpecifier::InputName(const TfToken & inputName)
```

AST · строки 346–350

```
348 Вызывает _SetInputName(inputName)
349 Возвращает *this
```

<a id="sym-765785"></a>

## Exec_ComputationBuilderComputationValueSpecifier::Required

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 375 · function

```
This & Exec_ComputationBuilderComputationValueSpecifier::Required()
```

AST · строки 375–379

```
377 Вызывает _SetOptional(false)
378 Возвращает *this
```

<a id="sym-765786"></a>

## Exec_ComputationBuilderComputationValueSpecifier::FallsBackToDispatched

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 414 · function

```
This & Exec_ComputationBuilderComputationValueSpecifier::FallsBackToDispatched()
```

AST · строки 414–418

```
416 Вызывает _SetFallsBackToDispatched(true)
417 Возвращает *this
```

<a id="sym-765787"></a>

## Exec_ComputationBuilderAccessorBase::Exec_ComputationBuilderAccessorBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 429 · function

```
Exec_ComputationBuilderAccessorBase::Exec_ComputationBuilderAccessorBase(const SdfPath & localTraversal)
```

AST · строки 429–432

```
430 Инициализирует — : _localTraversal(localTraversal)
431 Пустое тело функции.
```

<a id="sym-765788"></a>

## Exec_ComputationBuilderAccessorBase::_GetLocalTraversal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 435 · function

```
const SdfPath & Exec_ComputationBuilderAccessorBase::_GetLocalTraversal() const
```

Границы Ctags · строки 435–437

```
436 Возвращает _localTraversal
```

<a id="sym-765789"></a>

## Exec_ComputationBuilderConstantAccessorBase::InputName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 455 · function

```
Exec_ComputationBuilderConstantValueSpecifier Exec_ComputationBuilderConstantAccessorBase::InputName(const TfToken & inputName)
```

AST · строки 455–462

```
457 Возвращает Exec_ComputationBuilderConstantValueSpecifier( _valueType, _GetLocalTraversal(), inputName, std::move(_constantValue))
```

<a id="sym-765790"></a>

## Exec_ComputationBuilderConstantAccessorBase::Exec_ComputationBuilderConstantAccessorBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 466 · prototype

```
EXEC_API Exec_ComputationBuilderConstantAccessorBase::Exec_ComputationBuilderConstantAccessorBase(VtValue && constantValue,TfType valueType)
```

Реализация для этой записи пока не установлена.

<a id="sym-765791"></a>

## Exec_ComputationBuilderAccessor::Exec_ComputationBuilderAccessor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 485 · function

```
Exec_ComputationBuilderAccessor::Exec_ComputationBuilderAccessor(const SdfPath & localTraversal)
```

AST · строки 485–488

```
486 Инициализирует — : Exec_ComputationBuilderAccessorBase(localTraversal)
487 Пустое тело функции.
```

<a id="sym-765792"></a>

## Exec_ComputationBuilderAccessor::Computation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 499 · function

```
ValueSpecifier Exec_ComputationBuilderAccessor::Computation(const TfToken & computationName)
```

AST · строки 499–509

```
501 Операция — static_assert(!VtIsArray<ResultType>::value, "VtArray is not a supported result type");
504 Возвращает ValueSpecifier( computationName, ExecTypeRegistry::GetInstance().CheckForRegistration<ResultType>(), {_GetLocalTraversal(), ExecProviderResolution::DynamicTraversal::Local})
```

<a id="sym-765793"></a>

## Exec_ComputationBuilderAccessor::Metadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 514 · function

```
ValueSpecifier Exec_ComputationBuilderAccessor::Metadata(const TfToken & metadataKey)
```

AST · строки 514–523

```
516 Операция — static_assert(!VtIsArray<ResultType>::value, "VtArray is not a supported result type");
519 Возвращает _GetMetadataValueSpecifier<allowed>( ExecTypeRegistry::GetInstance().CheckForRegistration<ResultType>(), _GetLocalTraversal(), metadataKey)
```

<a id="sym-765794"></a>

## Exec_ComputationBuilderPropertyAccessor::Exec_ComputationBuilderPropertyAccessor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 533 · function

```
Exec_ComputationBuilderPropertyAccessor::Exec_ComputationBuilderPropertyAccessor(const SdfPath & localTraversal)
```

AST · строки 533–536

```
534 Инициализирует — : Exec_ComputationBuilderAccessor<allowed>(localTraversal)
535 Пустое тело функции.
```

<a id="sym-765795"></a>

## Exec_ComputationBuilderAttributeAccessor::Exec_ComputationBuilderAttributeAccessor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 544 · function

```
Exec_ComputationBuilderAttributeAccessor::Exec_ComputationBuilderAttributeAccessor(const SdfPath & localTraversal)
```

AST · строки 544–547

```
545 Инициализирует — : Exec_ComputationBuilderPropertyAccessor<allowed>(localTraversal)
546 Пустое тело функции.
```

<a id="sym-765796"></a>

## Exec_ComputationBuilderAttributeAccessor::ConnectionTargetedObjects

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 559 · function

```
ValueSpecifier Exec_ComputationBuilderAttributeAccessor::ConnectionTargetedObjects(const TfToken & computationName)
```

AST · строки 559–567

```
561 Возвращает ValueSpecifier( computationName, ExecTypeRegistry::GetInstance().CheckForRegistration<ResultType>(), {Exec_ComputationBuilderAccessorBase::_GetLocalTraversal(), ExecProviderResolution::DynamicTraversal:: ConnectionTargetedObjects})
```

<a id="sym-765797"></a>

## Exec_ComputationBuilderRelationshipAccessor::Exec_ComputationBuilderRelationshipAccessor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 580 · function

```
Exec_ComputationBuilderRelationshipAccessor::Exec_ComputationBuilderRelationshipAccessor(const SdfPath & localTraversal)
```

AST · строки 580–583

```
581 Инициализирует — : Exec_ComputationBuilderPropertyAccessor<allowed>(localTraversal)
582 Пустое тело функции.
```

<a id="sym-765798"></a>

## Exec_ComputationBuilderRelationshipAccessor::TargetedObjects

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 623 · function

```
ValueSpecifier Exec_ComputationBuilderRelationshipAccessor::TargetedObjects(const TfToken & computationName)
```

AST · строки 623–631

```
625 Возвращает ValueSpecifier( computationName, ExecTypeRegistry::GetInstance().CheckForRegistration<ResultType>(), {Exec_ComputationBuilderAccessorBase::_GetLocalTraversal(), ExecProviderResolution::DynamicTraversal:: RelationshipTargetedObjects})
```

<a id="sym-765799"></a>

## exec_registration::Attribute::Attribute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 673 · function

```
exec_registration::Attribute::Attribute(const TfToken & attributeName)
```

AST · строки 673–678

```
674 Инициализирует — : Exec_ComputationBuilderAttributeAccessor< Exec_ComputationBuilderProviderTypes::Prim>( SdfPath::ReflexiveRelativePath().AppendProperty(attributeName))
677 Пустое тело функции.
```

<a id="sym-765800"></a>

## exec_registration::Relationship::Relationship

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 698 · function

```
exec_registration::Relationship::Relationship(const TfToken & relationshipName)
```

AST · строки 698–704

```
699 Инициализирует — : Exec_ComputationBuilderRelationshipAccessor< Exec_ComputationBuilderProviderTypes::Prim>( SdfPath::ReflexiveRelativePath().AppendProperty( relationshipName))
703 Пустое тело функции.
```

<a id="sym-765801"></a>

## exec_registration::Prim::Prim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 739 · function

```
exec_registration::Prim::Prim()
```

AST · строки 739–744

```
740 Инициализирует — : Exec_ComputationBuilderAccessor< Exec_ComputationBuilderProviderTypes::Attribute>( SdfPath(".."))
743 Пустое тело функции.
```

<a id="sym-765802"></a>

## exec_registration::Prim::Attribute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 749 · function

```
Exec_ComputationBuilderAttributeAccessor<Exec_ComputationBuilderProviderTypes::Attribute> exec_registration::Prim::Attribute(const TfToken & attributeName)
```

AST · строки 749–754

```
751 Возвращает Exec_ComputationBuilderAttributeAccessor< Exec_ComputationBuilderProviderTypes::Attribute>( SdfPath("..").AppendProperty(attributeName))
```

<a id="sym-765803"></a>

## exec_registration::Prim::Relationship

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 759 · function

```
Exec_ComputationBuilderRelationshipAccessor<Exec_ComputationBuilderProviderTypes::Attribute> exec_registration::Prim::Relationship(const TfToken & relationshipName)
```

AST · строки 759–764

```
761 Возвращает Exec_ComputationBuilderRelationshipAccessor< Exec_ComputationBuilderProviderTypes::Attribute>( SdfPath("..").AppendProperty(relationshipName))
```

<a id="sym-765804"></a>

## exec_registration::Prim::AttributeValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 774 · function

```
auto exec_registration::Prim::AttributeValue(const TfToken & attributeName)
```

AST · строки 774–779

```
776 Возвращает Attribute(attributeName) .Computation<ValueType>(ExecBuiltinComputations->computeValue) .InputName(attributeName)
```

<a id="sym-765805"></a>

## exec_registration::Stage::Stage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 817 · function

```
exec_registration::Stage::Stage()
```

AST · строки 817–822

```
818 Инициализирует — : Exec_ComputationBuilderAccessor< Exec_ComputationBuilderProviderTypes::Any>( SdfPath::AbsoluteRootPath())
821 Пустое тело функции.
```

<a id="sym-765806"></a>

## exec_registration::Computation::Computation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 864 · function

```
exec_registration::Computation::Computation(const TfToken & computationName)
```

AST · строки 864–873

```
865 Инициализирует — : Exec_ComputationBuilderComputationValueSpecifier< Exec_ComputationBuilderProviderTypes::Any>( computationName, ExecTypeRegistry::GetInstance(). CheckForRegistration<ResultType>(), {SdfPath::ReflexiveRelativePath(), ExecProviderResolution::DynamicTraversal::Local})
872 Пустое тело функции.
```

<a id="sym-765807"></a>

## exec_registration::Metadata::Metadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 906 · function

```
exec_registration::Metadata::Metadata(const TfToken & metadataKey)
```

AST · строки 906–919

```
907 Инициализирует — : Exec_ComputationBuilderComputationValueSpecifier< Exec_ComputationBuilderProviderTypes::Any>( _GetMetadataValueSpecifier<allowedProviders>( ExecTypeRegistry::GetInstance() .CheckForRegistration<ValueType>(), SdfPath::ReflexiveRelativePath(), metadataKey))
915 Операция — static_assert(!VtIsArray<ValueType>::value, "VtArray is not a supported result type");
918 Вызывает InputName(metadataKey)
```

<a id="sym-765808"></a>

## exec_registration::Constant::Constant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1018 · function

```
exec_registration::Constant::Constant(ValueType && constantValue)
```

AST · строки 1018–1032

```
1020 Инициализирует — : Exec_ComputationBuilderConstantAccessorBase( VtValue(std::move(constantValue)), ExecTypeRegistry::GetInstance(). CheckForRegistration<ValueType>())
1025 Операция — static_assert( !std::is_same_v<std::decay_t<ValueType>, char*> && !std::is_same_v<std::decay_t<ValueType>, const char*>, "Must use std::string to represent string literal types.");
1029 Операция — static_assert( VtIsHashable<ValueType>(), "Types used to provide constant input values must be hashable.");
```

<a id="sym-765809"></a>

## exec_registration::Constant::Constant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1034 · function

```
exec_registration::Constant::Constant(const ValueType & constantValue)
```

AST · строки 1034–1048

```
1036 Инициализирует — : Exec_ComputationBuilderConstantAccessorBase( VtValue(constantValue), ExecTypeRegistry::GetInstance(). CheckForRegistration<ValueType>())
1041 Операция — static_assert( !std::is_same_v<std::decay_t<ValueType>, char*> && !std::is_same_v<std::decay_t<ValueType>, const char*>, "Must use std::string to represent string literal types.");
1045 Операция — static_assert( VtIsHashable<ValueType>(), "Types used to provide constant input values must be hashable.");
```

<a id="sym-765810"></a>

## exec_registration::Constant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1055 · prototype

```
exec_registration::Constant(const char *)
```

Комментарий исходника

```
Deduction guides that ensure std::string is the value type used to store
character string literals.
```

<a id="sym-765811"></a>

## exec_registration::Constant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1056 · prototype

```
exec_registration::Constant(char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-765812"></a>

## exec_registration::NamespaceAncestor::NamespaceAncestor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1099 · function

```
exec_registration::NamespaceAncestor::NamespaceAncestor(const TfToken & computationName)
```

AST · строки 1099–1108

```
1100 Инициализирует — : Exec_ComputationBuilderComputationValueSpecifier< Exec_ComputationBuilderProviderTypes::Prim>( computationName, ExecTypeRegistry::GetInstance(). CheckForRegistration<ResultType>(), {SdfPath::ReflexiveRelativePath(), ExecProviderResolution::DynamicTraversal::NamespaceAncestor})
1107 Пустое тело функции.
```

<a id="sym-765813"></a>

## exec_registration::AttributeValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1160 · function

```
auto exec_registration::AttributeValue(const TfToken & attributeName)
```

AST · строки 1160–1165

```
1162 Возвращает Attribute(attributeName) .Computation<ValueType>(ExecBuiltinComputations->computeValue) .InputName(attributeName)
```

<a id="sym-765814"></a>

## exec_registration::ConnectionTargetedObjects

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1206 · function

```
auto exec_registration::ConnectionTargetedObjects(const TfToken & computationName)
```

AST · строки 1206–1215

```
1208 Возвращает Exec_ComputationBuilderComputationValueSpecifier< Exec_ComputationBuilderProviderTypes::Attribute>( computationName, ExecTypeRegistry::GetInstance().CheckForRegistration<ResultType>(), {SdfPath::ReflexiveRelativePath(), ExecProviderResolution::DynamicTraversal:: ConnectionTargetedObjects})
```

<a id="sym-765815"></a>

## Exec_ComputationBuilder::Exec_ComputationBuilder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1235 · prototype

```
EXEC_API Exec_ComputationBuilder::Exec_ComputationBuilder(TfType schemaType)
```

Реализация для этой записи пока не установлена.

<a id="sym-765816"></a>

## Exec_ComputationBuilder::~Exec_ComputationBuilder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1239 · prototype

```
EXEC_API Exec_ComputationBuilder::~Exec_ComputationBuilder()
```

Реализация для этой записи пока не установлена.

<a id="sym-765817"></a>

## Exec_ComputationBuilder::ConstructionAccess::Construct

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1247 · function

```
Exec_ComputationBuilder Exec_ComputationBuilder::ConstructionAccess::Construct(TfType schemaType)
```

Возвращает результат Exec_ComputationBuilder с аргументами schemaType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1247–1249

```
1248 Возвращает Exec_ComputationBuilder(schemaType)
```

<a id="sym-765818"></a>

## Exec_ComputationBuilder::PrimComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1270 · prototype

```
EXEC_API Exec_PrimComputationBuilder Exec_ComputationBuilder::PrimComputation(const TfToken & computationName)
```

Реализация для этой записи пока не установлена.

<a id="sym-765819"></a>

## Exec_ComputationBuilder::AttributeComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1290 · prototype

```
EXEC_API Exec_AttributeComputationBuilder Exec_ComputationBuilder::AttributeComputation(const TfToken & attributeName,const TfToken & computationName)
```

Реализация для этой записи пока не установлена.

<a id="sym-765820"></a>

## Exec_ComputationBuilder::DispatchedPrimComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1345 · prototype

```
Exec_PrimComputationBuilder Exec_ComputationBuilder::DispatchedPrimComputation(const TfToken & computationName,DispatchedOntoSchemaTypes &&...schemaTypes)
```

[Разбор связанной реализации](symbols-0766.md#sym-765845)

<a id="sym-765821"></a>

## Exec_ComputationBuilder::DispatchedPrimComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1352 · prototype

```
EXEC_API Exec_PrimComputationBuilder Exec_ComputationBuilder::DispatchedPrimComputation(const TfToken & computationName,ExecDispatchesOntoSchemas && ontoSchemas)
```

Реализация для этой записи пока не установлена.

<a id="sym-765822"></a>

## Exec_ComputationBuilder::DispatchedAttributeComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1390 · prototype

```
Exec_AttributeComputationBuilder Exec_ComputationBuilder::DispatchedAttributeComputation(const TfToken & computationName,DispatchedOntoSchemaTypes &&...schemaTypes)
```

[Разбор связанной реализации](symbols-0766.md#sym-765846)

<a id="sym-765823"></a>

## Exec_ComputationBuilder::DispatchedAttributeComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1397 · prototype

```
EXEC_API Exec_AttributeComputationBuilder Exec_ComputationBuilder::DispatchedAttributeComputation(const TfToken & computationName,ExecDispatchesOntoSchemas && ontoSchemas)
```

Реализация для этой записи пока не установлена.

<a id="sym-765824"></a>

## Exec_ComputationBuilderBase::Exec_ComputationBuilderBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1414 · prototype

```
EXEC_API Exec_ComputationBuilderBase::Exec_ComputationBuilderBase(const TfToken & attributeName,TfType schemaType,const TfToken & computationName,bool dispatched,ExecDispatchesOntoSchemas && dispatchesOntoSchemas)
```

Реализация для этой записи пока не установлена.

<a id="sym-765825"></a>

## Exec_ComputationBuilderBase::~Exec_ComputationBuilderBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1421 · prototype

```
Exec_ComputationBuilderBase::~Exec_ComputationBuilderBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-765826"></a>

## Exec_ComputationBuilderBase::_AddCallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1425 · prototype

```
EXEC_API void Exec_ComputationBuilderBase::_AddCallback(ExecCallbackFn && calback,TfType resultType)
```

Реализация для этой записи пока не установлена.

<a id="sym-765827"></a>

## Exec_ComputationBuilderBase::_ValidateInputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1431 · prototype

```
void Exec_ComputationBuilderBase::_ValidateInputs()
```

[Разбор связанной реализации](symbols-0766.md#sym-765840)

Комментарий исходника

```
Validates that all inputs are allowed to be registered on computations of
the \p allowed provider types.
```

<a id="sym-765828"></a>

## Exec_ComputationBuilderBase::_AddInputKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1439 · prototype

```
EXEC_API void Exec_ComputationBuilderBase::_AddInputKey(const Exec_ComputationBuilderValueSpecifierBase * valueSpecifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-765829"></a>

## Exec_ComputationBuilderBase::_GetDispatchesOntoSchemas

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1446 · prototype

```
std::unique_ptr<ExecDispatchesOntoSchemas> Exec_ComputationBuilderBase::_GetDispatchesOntoSchemas()
```

Реализация для этой записи пока не установлена.

<a id="sym-765830"></a>

## Exec_ComputationBuilderBase::_GetData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1452 · prototype

```
_Data & Exec_ComputationBuilderBase::_GetData()
```

Реализация для этой записи пока не установлена.

<a id="sym-765831"></a>

## Exec_ComputationBuilderCRTPBase::Exec_ComputationBuilderCRTPBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1468 · prototype

```
EXEC_API Exec_ComputationBuilderCRTPBase::Exec_ComputationBuilderCRTPBase(const TfToken & attributeName,TfType schemaType,const TfToken & computationName,bool dispatched,ExecDispatchesOntoSchemas && dispatchesOntoSchemas)
```

Реализация для этой записи пока не установлена.

<a id="sym-765832"></a>

## Exec_ComputationBuilderCRTPBase::~Exec_ComputationBuilderCRTPBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1476 · prototype

```
EXEC_API Exec_ComputationBuilderCRTPBase::~Exec_ComputationBuilderCRTPBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-765833"></a>

## Exec_ComputationBuilderCRTPBase::Callback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1529 · prototype

```
Derived & Exec_ComputationBuilderCRTPBase::Callback(ReturnType (* callback)(const VdfContext &))
```

[Разбор связанной реализации](symbols-0766.md#sym-765841)

<a id="sym-765834"></a>

## Exec_PrimComputationBuilder::Exec_PrimComputationBuilder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1541 · prototype

```
EXEC_API Exec_PrimComputationBuilder::Exec_PrimComputationBuilder(TfType schemaType,const TfToken & computationName,bool dispatched=false,ExecDispatchesOntoSchemas && dispatchesOntoSchemas={})
```

Реализация для этой записи пока не установлена.

<a id="sym-765835"></a>

## Exec_PrimComputationBuilder::~Exec_PrimComputationBuilder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1549 · prototype

```
EXEC_API Exec_PrimComputationBuilder::~Exec_PrimComputationBuilder()
```

Реализация для этой записи пока не установлена.

<a id="sym-765836"></a>

## Exec_PrimComputationBuilder::Inputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1575 · prototype

```
Exec_PrimComputationBuilder & Exec_PrimComputationBuilder::Inputs(Args &&...args)
```

[Разбор связанной реализации](symbols-0766.md#sym-765843)

<a id="sym-765837"></a>

## Exec_AttributeComputationBuilder::Exec_AttributeComputationBuilder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1587 · prototype

```
EXEC_API Exec_AttributeComputationBuilder::Exec_AttributeComputationBuilder(const TfToken & attributeName,TfType schemaType,const TfToken & computationName,bool dispatched=false,ExecDispatchesOntoSchemas && dispatchesOntoSchemas={})
```

Реализация для этой записи пока не установлена.

<a id="sym-765838"></a>

## Exec_AttributeComputationBuilder::~Exec_AttributeComputationBuilder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1596 · prototype

```
EXEC_API Exec_AttributeComputationBuilder::~Exec_AttributeComputationBuilder()
```

Реализация для этой записи пока не установлена.

<a id="sym-765839"></a>

## Exec_AttributeComputationBuilder::Inputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1623 · prototype

```
Exec_AttributeComputationBuilder & Exec_AttributeComputationBuilder::Inputs(Args &&...args)
```

[Разбор связанной реализации](symbols-0766.md#sym-765844)

<a id="sym-765840"></a>

## Exec_ComputationBuilderBase::_ValidateInputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1632 · function

```
void Exec_ComputationBuilderBase::_ValidateInputs()
```

AST · строки 1632–1646

```
1633 Операция — using regType = std::decay_t<T>;
1634 Операция — static_assert( !std::is_base_of_v<Exec_ComputationBuilderAccessorBase, regType>, "Accessor can't provide an input value.");
1637 Операция — static_assert( !std::is_same_v<Exec_ComputationBuilderConstantAccessorBase, regType>, "Constant(value) must be followed by .InputName(inputNameToken)");
1640 Операция — static_assert( std::is_base_of_v<Exec_ComputationBuilderValueSpecifierBase, regType>, "Invalid type used as an input registration.");
1643 Операция — static_assert( regType::allowedProviders & allowed, "Input is not allowed on a provider of this type.");
```

<a id="sym-765841"></a>

## Exec_ComputationBuilderCRTPBase::Callback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1655 · function

```
Derived & Exec_ComputationBuilderCRTPBase::Callback(ReturnType (* callback)(const VdfContext &))
```

AST · строки 1655–1698

```
1663 Операция — using ResultType = std::conditional_t< std::is_same_v<InputResultType, _UnspecifiedType>, ReturnType, InputResultType>;
1669 Операция — static_assert( !std::is_void_v<ResultType> || std::is_convertible_v<ReturnType, ResultType>, "Callback return type must be convertible to the computation result " "type");
1674 Операция — static_assert( !std::is_reference_v<ResultType>, "Callback functions must return by value");
1677 Операция — static_assert( !VtIsArray<ResultType>::value, "VtArray is not a supported result type");
1681 Объявляет — const TfType resultType = ExecTypeRegistry::GetInstance().CheckForRegistration<ResultType>();
1687 Если (std::is_void_v<ReturnType>)
1688   Вызывает _AddCallback(callback, resultType)
1689 Иначе
1690   Вызывает _AddCallback( [callback](const VdfContext& ctx) { ctx.SetOutput<ResultType>(callback(ctx)); }, resultType)
1697 Возвращает *static_cast<Derived*>(this)
```

<a id="sym-765842"></a>

## Exec_ComputationBuilderCRTPBase::Callback::__anon9d4470290102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1691 · function

```
Exec_ComputationBuilderCRTPBase::Callback::__anon9d4470290102(const VdfContext& ctx)
```

Лямбда AST · строки 1691–1693

```
1691 Захват лямбды — [callback]
1692 Вызывает ctx.SetOutput<ResultType>(callback(ctx))
```

<a id="sym-765843"></a>

## Exec_PrimComputationBuilder::Inputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1706 · function

```
Exec_PrimComputationBuilder & Exec_PrimComputationBuilder::Inputs(Args &&...args)
```

AST · строки 1706–1717

```
1710 Операция — (_ValidateInputs< Exec_ComputationBuilderProviderTypes::Prim, Args>(), ...)
1714 Операция — (_AddInputKey(&args), ...)
1716 Возвращает *this
```

<a id="sym-765844"></a>

## Exec_AttributeComputationBuilder::Inputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1725 · function

```
Exec_AttributeComputationBuilder & Exec_AttributeComputationBuilder::Inputs(Args &&...args)
```

AST · строки 1725–1736

```
1729 Операция — (_ValidateInputs< Exec_ComputationBuilderProviderTypes::Attribute, Args>(), ...)
1733 Операция — (_AddInputKey(&args), ...)
1735 Возвращает *this
```

<a id="sym-765845"></a>

## Exec_ComputationBuilder::DispatchedPrimComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1744 · function

```
Exec_PrimComputationBuilder Exec_ComputationBuilder::DispatchedPrimComputation(const TfToken & computationName,DispatchedOntoSchemaTypes &&...schemaTypes)
```

AST · строки 1744–1755

```
1748 Операция — static_assert( (std::is_same_v< std::decay_t<DispatchedOntoSchemaTypes>, TfType> && ...));
1752 Возвращает DispatchedPrimComputation( computationName, {std::forward<DispatchedOntoSchemaTypes>(schemaTypes)...})
```

<a id="sym-765846"></a>

## Exec_ComputationBuilder::DispatchedAttributeComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/computationBuilders.h, строка 1759 · function

```
Exec_AttributeComputationBuilder Exec_ComputationBuilder::DispatchedAttributeComputation(const TfToken & computationName,DispatchedOntoSchemaTypes &&...schemaTypes)
```

AST · строки 1759–1770

```
1763 Операция — static_assert( (std::is_same_v< std::decay_t<DispatchedOntoSchemaTypes>, TfType> && ...));
1767 Возвращает DispatchedAttributeComputation( computationName, {std::forward<DispatchedOntoSchemaTypes>(schemaTypes)...})
```

<a id="sym-765847"></a>

## TF_DEBUG_CODES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/debugCodes.h, строка 16 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DEBUG_CODES(EXEC_REQUEST_EXPIRATION,EXEC_REQUEST_INVALIDATION)
```

[Одноимённые определения макроса](macros.md#macro-1863)

<a id="sym-765848"></a>

## Exec_RequestImpl::DidInvalidateComputedValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/requestImpl.h, строка 51 · prototype

```
void Exec_RequestImpl::DidInvalidateComputedValues(const Exec_AttributeValueInvalidationResult & invalidationResult)
```

Комментарий исходника

```
Notify the request of invalid computed values as a consequence of
attribute authored value invalidation.
```

<a id="sym-765849"></a>

## Exec_RequestImpl::DidInvalidateComputedValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/requestImpl.h, строка 57 · prototype

```
void Exec_RequestImpl::DidInvalidateComputedValues(const Exec_MetadataInvalidationResult & invalidationResult)
```

Комментарий исходника

```
Notify the request of invalid computed values as a consequence of
metadata authored value invalidation.
```

<a id="sym-765850"></a>

## Exec_RequestImpl::DidInvalidateComputedValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/requestImpl.h, строка 63 · prototype

```
void Exec_RequestImpl::DidInvalidateComputedValues(const Exec_DisconnectedInputsInvalidationResult & invalidationResult)
```

Комментарий исходника

```
Notify the request of invalid computed values as a consequence of
uncompilation.
```

<a id="sym-765851"></a>

## Exec_RequestImpl::DidInvalidateUnknownValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/requestImpl.h, строка 69 · prototype

```
void Exec_RequestImpl::DidInvalidateUnknownValues()
```

Комментарий исходника

```
Notify the request to invalidate value keys that don't have a compiled
leaf node.
```

<a id="sym-765852"></a>

## Exec_RequestImpl::DidChangeTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/requestImpl.h, строка 72 · prototype

```
void Exec_RequestImpl::DidChangeTime(const Exec_TimeChangeInvalidationResult & invalidationResult)
```

Комментарий исходника

```
Notify the request of time having changed.
```

<a id="sym-765853"></a>

## Exec_RequestImpl::Expire

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/requestImpl.h, строка 80 · prototype

```
void Exec_RequestImpl::Expire()
```

Комментарий исходника

```
Expires all request indices and discards the request.

Sends value invalidation for all indicies over all time and renders
the request unusuable for any future operation.
```

<a id="sym-765854"></a>

## Exec_RequestImpl::Exec_RequestImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/requestImpl.h, строка 84 · prototype

```
EXEC_API Exec_RequestImpl::Exec_RequestImpl(ExecSystem * system,ExecRequestComputedValueInvalidationCallback && valueCallback,ExecRequestTimeChangeInvalidationCallback && timeCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-765855"></a>

## Exec_RequestImpl::Exec_RequestImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/requestImpl.h, строка 89 · prototype

```
Exec_RequestImpl::Exec_RequestImpl(const Exec_RequestImpl &)
```

Явное объявление · строки 89–89

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-765856"></a>

## Exec_RequestImpl::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/requestImpl.h, строка 90 · prototype

```
Exec_RequestImpl & Exec_RequestImpl::operator =(const Exec_RequestImpl &)
```

Явное объявление · строки 90–90

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-765857"></a>

## Exec_RequestImpl::~Exec_RequestImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/requestImpl.h, строка 93 · prototype

```
EXEC_API Exec_RequestImpl::~Exec_RequestImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-765858"></a>

## Exec_RequestImpl::_Compile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/requestImpl.h, строка 97 · prototype

```
EXEC_API void Exec_RequestImpl::_Compile(TfSpan<const ExecValueKey> valueKeys)
```

Реализация для этой записи пока не установлена.

<a id="sym-765859"></a>

## Exec_RequestImpl::_Schedule

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/requestImpl.h, строка 101 · prototype

```
EXEC_API void Exec_RequestImpl::_Schedule()
```

Реализация для этой записи пока не установлена.

<a id="sym-765860"></a>

## Exec_RequestImpl::_Compute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/requestImpl.h, строка 105 · prototype

```
EXEC_API Exec_CacheView Exec_RequestImpl::_Compute()
```

Реализация для этой записи пока не установлена.

<a id="sym-765861"></a>

## Exec_RequestImpl::_RequiresCompilation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/requestImpl.h, строка 113 · prototype

```
EXEC_API bool Exec_RequestImpl::_RequiresCompilation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-765862"></a>

## Exec_RequestImpl::_ExpireIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/requestImpl.h, строка 122 · prototype

```
EXEC_API void Exec_RequestImpl::_ExpireIndices(const ExecRequestIndexSet & expired)
```

Реализация для этой записи пока не установлена.

<a id="sym-765863"></a>

## Exec_RequestImpl::_Discard

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/requestImpl.h, строка 130 · prototype

```
EXEC_API void Exec_RequestImpl::_Discard()
```

Реализация для этой записи пока не установлена.

<a id="sym-765864"></a>

## Exec_RequestImpl::_BuildLeafNodeToIndexMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/requestImpl.h, строка 134 · prototype

```
void Exec_RequestImpl::_BuildLeafNodeToIndexMap()
```

Комментарий исходника

```
Ensures the _leafNodeToIndex map is up-to-date.
```

<a id="sym-765865"></a>

## Exec_RequestImpl::_InvalidateLeafOutputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/requestImpl.h, строка 139 · prototype

```
void Exec_RequestImpl::_InvalidateLeafOutputs(bool isNewlyInvalidInterval,TfSpan<const VdfNode * const> leafNodes,ExecRequestIndexSet * invalidIndices)
```

Комментарий исходника

```
Turns invalid leaf nodes into a set of requested - and not previously
invalidated - indices.
```

<a id="sym-765866"></a>

## ExecSystem::ExecSystem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/system.h, строка 52 · prototype

```
EXEC_API ExecSystem::ExecSystem(EsfStage && stage)
```

Реализация для этой записи пока не установлена.

<a id="sym-765867"></a>

## ExecSystem::ExecSystem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/system.h, строка 54 · prototype

```
ExecSystem::ExecSystem(const ExecSystem &)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-765868"></a>

## ExecSystem::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/system.h, строка 55 · prototype

```
ExecSystem & ExecSystem::operator =(const ExecSystem &)
```

Явное объявление · строки 55–55

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-765869"></a>

## ExecSystem::~ExecSystem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/system.h, строка 58 · prototype

```
EXEC_API ExecSystem::~ExecSystem()
```

Реализация для этой записи пока не установлена.

<a id="sym-765870"></a>

## ExecSystem::_ChangeTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/system.h, строка 67 · prototype

```
EXEC_API void ExecSystem::_ChangeTime(const EfTime & time)
```

Реализация для этой записи пока не установлена.

<a id="sym-765871"></a>

## ExecSystem::_Compute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/system.h, строка 73 · prototype

```
EXEC_API void ExecSystem::_Compute(const VdfSchedule & schedule,const VdfRequest & computeRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-765872"></a>

## ExecSystem::_ParallelForEachRequest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/system.h, строка 84 · prototype

```
EXEC_API void ExecSystem::_ParallelForEachRequest(TfFunctionRef<void (Exec_RequestImpl &)> f) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765873"></a>

## ExecSystem::_Compile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/system.h, строка 93 · prototype

```
std::vector<VdfMaskedOutput> ExecSystem::_Compile(TfSpan<const ExecValueKey> valueKeys)
```

Реализация для этой записи пока не установлена.

<a id="sym-765874"></a>

## ExecSystem::_HasPendingRecompilation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/system.h, строка 97 · prototype

```
EXEC_API bool ExecSystem::_HasPendingRecompilation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-765875"></a>

## ExecSystem::_InvalidateAll

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/system.h, строка 103 · prototype

```
EXEC_API void ExecSystem::_InvalidateAll()
```

Реализация для этой записи пока не установлена.

<a id="sym-765876"></a>

## ExecSystem::_InvalidateDisconnectedInputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/system.h, строка 107 · prototype

```
EXEC_API void ExecSystem::_InvalidateDisconnectedInputs()
```

Реализация для этой записи пока не установлена.

<a id="sym-765877"></a>

## ExecSystem::_InvalidateAttributeValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/system.h, строка 111 · prototype

```
EXEC_API void ExecSystem::_InvalidateAttributeValues(TfSpan<const SdfPath> invalidAttributes)
```

Реализация для этой записи пока не установлена.

<a id="sym-765878"></a>

## ExecSystem::_InvalidateMetadataValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/system.h, строка 115 · prototype

```
EXEC_API void ExecSystem::_InvalidateMetadataValues(TfSpan<const std::pair<SdfPath,TfToken>> invalidObjects)
```

Реализация для этой записи пока не установлена.

<a id="sym-765879"></a>

## ExecSystem::_InvalidateUnknownValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/system.h, строка 122 · prototype

```
EXEC_API void ExecSystem::_InvalidateUnknownValues()
```

Реализация для этой записи пока не установлена.

<a id="sym-765880"></a>

## ExecSystem::_ChangeProcessor::_ChangeProcessor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/systemChangeProcessor.h, строка 34 · prototype

```
EXEC_API ExecSystem::_ChangeProcessor::_ChangeProcessor(ExecSystem * system)
```

Реализация для этой записи пока не установлена.

<a id="sym-765881"></a>

## ExecSystem::_ChangeProcessor::~_ChangeProcessor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/systemChangeProcessor.h, строка 37 · prototype

```
EXEC_API ExecSystem::_ChangeProcessor::~_ChangeProcessor()
```

Реализация для этой записи пока не установлена.

<a id="sym-765882"></a>

## ExecSystem::_ChangeProcessor::DidResync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/systemChangeProcessor.h, строка 44 · prototype

```
EXEC_API void ExecSystem::_ChangeProcessor::DidResync(const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-765883"></a>

## ExecSystem::_ChangeProcessor::DidChangeInfoOnly

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/systemChangeProcessor.h, строка 53 · prototype

```
EXEC_API void ExecSystem::_ChangeProcessor::DidChangeInfoOnly(const SdfPath & path,const TfTokenVector & changedFields)
```

Реализация для этой записи пока не установлена.

<a id="sym-765884"></a>

## ExecSystem::_ChangeProcessor::_PostProcessChanges

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/systemChangeProcessor.h, строка 61 · prototype

```
void ExecSystem::_ChangeProcessor::_PostProcessChanges()
```

Комментарий исходника

```
Processes accumulated state from changes before the processor goes out of
scope.
```

<a id="sym-765885"></a>

## ExecSystem::Diagnostics::Diagnostics

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/systemDiagnostics.h, строка 25 · prototype

```
EXEC_API ExecSystem::Diagnostics::Diagnostics(ExecSystem * system)
```

Реализация для этой записи пока не установлена.

<a id="sym-765886"></a>

## ExecSystem::Diagnostics::InvalidateAll

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/systemDiagnostics.h, строка 31 · prototype

```
EXEC_API void ExecSystem::Diagnostics::InvalidateAll()
```

Реализация для этой записи пока не установлена.

<a id="sym-765887"></a>

## ExecSystem::Diagnostics::GraphNetwork

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/systemDiagnostics.h, строка 37 · prototype

```
EXEC_API void ExecSystem::Diagnostics::GraphNetwork(const char * filename) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765888"></a>

## ExecSystem::Diagnostics::GraphNetwork

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/systemDiagnostics.h, строка 43 · prototype

```
EXEC_API void ExecSystem::Diagnostics::GraphNetwork(const char * filename,const VdfGrapherOptions & grapherOptions) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765889"></a>

## ExecTypeRegistry::ExecTypeRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/typeRegistry.h, строка 50 · prototype

```
ExecTypeRegistry::ExecTypeRegistry(ExecTypeRegistry const &)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-765890"></a>

## ExecTypeRegistry::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/typeRegistry.h, строка 51 · prototype

```
ExecTypeRegistry & ExecTypeRegistry::operator =(ExecTypeRegistry const &)
```

Явное объявление · строки 51–51

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-765891"></a>

## ExecTypeRegistry::~ExecTypeRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/typeRegistry.h, строка 53 · prototype

```
ExecTypeRegistry::~ExecTypeRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-765892"></a>

## ExecTypeRegistry::GetInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/typeRegistry.h, строка 59 · prototype

```
EXEC_API const ExecTypeRegistry & ExecTypeRegistry::GetInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-765893"></a>

## ExecTypeRegistry::RegisterType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/typeRegistry.h, строка 77 · function

```
void ExecTypeRegistry::RegisterType(const ValueType & fallback)
```

AST · строки 77–85

```
78 Операция — static_assert( !VtIsArray<ValueType>::value, "VtArray is not a supported execution value type.");
81 Операция — static_assert( VdfIsEqualityComparable<ValueType>, "Equality comparison is required for execution value types.");
84 Вызывает _GetInstanceForRegistration()._RegisterType(fallback)
```

<a id="sym-765894"></a>

## ExecTypeRegistry::CheckForRegistration

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/typeRegistry.h, строка 96 · function

```
TfType ExecTypeRegistry::CheckForRegistration() const
```

AST · строки 96–98

```
97 Возвращает VdfExecutionTypeRegistry::CheckForRegistration<ValueType>()
```

<a id="sym-765895"></a>

## ExecTypeRegistry::CreateVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/typeRegistry.h, строка 102 · prototype

```
EXEC_API VdfVector ExecTypeRegistry::CreateVector(const VtValue & value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765896"></a>

## ExecTypeRegistry::GetExtractor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/typeRegistry.h, строка 112 · prototype

```
EXEC_API Exec_ValueExtractor ExecTypeRegistry::GetExtractor(TfType type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765897"></a>

## ExecTypeRegistry::_GetInstanceForRegistration

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/typeRegistry.h, строка 120 · prototype

```
EXEC_API ExecTypeRegistry & ExecTypeRegistry::_GetInstanceForRegistration()
```

Реализация для этой записи пока не установлена.

<a id="sym-765898"></a>

## ExecTypeRegistry::ExecTypeRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/typeRegistry.h, строка 122 · prototype

```
ExecTypeRegistry::ExecTypeRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-765899"></a>

## ExecTypeRegistry::_RegisterType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/typeRegistry.h, строка 125 · prototype

```
void ExecTypeRegistry::_RegisterType(ValueType const & fallback)
```

[Разбор связанной реализации](symbols-0766.md#sym-765904)

<a id="sym-765900"></a>

## ExecTypeRegistry::_CreateVector::Call

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/typeRegistry.h, строка 130 · function

```
VdfVector ExecTypeRegistry::_CreateVector::Call(const VtValue & value)
```

AST · строки 130–132

```
131 Возвращает Create(value.UncheckedGet<T>())
```

<a id="sym-765901"></a>

## ExecTypeRegistry::_CreateVector::Create

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/typeRegistry.h, строка 137 · prototype

```
VdfVector ExecTypeRegistry::_CreateVector::Create(const T & value)
```

[Разбор связанной реализации](symbols-0766.md#sym-765905)

Комментарий исходника

```
Typed implementation of CreateVector.

This is separate from Call so that it can be shared with the
Vt known type optimization in CreateVector.
```

<a id="sym-765902"></a>

## ExecTypeRegistry::_MakeExtractorFunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/typeRegistry.h, строка 146 · prototype

```
auto ExecTypeRegistry::_MakeExtractorFunction()
```

[Разбор связанной реализации](symbols-0766.md#sym-765906)

Комментарий исходника

```
Returns the appropriate value extractor for T.

When T is a VtArray type, the returned extractor expects a VdfVector
holding T::value_type elements as its input.
```

<a id="sym-765903"></a>

## ExecTypeRegistry::_RegisterExtractor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/typeRegistry.h, строка 150 · prototype

```
EXEC_API void ExecTypeRegistry::_RegisterExtractor(TfType type,Exec_ValueExtractorFunction & extractor)
```

Реализация для этой записи пока не установлена.

<a id="sym-765904"></a>

## ExecTypeRegistry::_RegisterType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/typeRegistry.h, строка 179 · function

```
void ExecTypeRegistry::_RegisterType(ValueType const & fallback)
```

AST · строки 179–190

```
181 Объявляет — const TfType type = VdfExecutionTypeRegistry::Define(fallback);
185 Если (!VtIsKnownValueType<ValueType>())
186   Вызывает _createVector.RegisterType<ValueType>()
189 Вызывает _RegisterExtractor(type, *+_MakeExtractorFunction<ValueType>())
```

<a id="sym-765905"></a>

## ExecTypeRegistry::_CreateVector::Create

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/typeRegistry.h, строка 194 · function

```
VdfVector ExecTypeRegistry::_CreateVector::Create(const T & value)
```

Границы Ctags · строки 194–213

```
196 Если (!VtIsArray<T>::value)
197   Объявляет — VdfVector v = VdfTypedVector<T>();
198   Вызывает v.Set(value)
199   Возвращает v
201 Иначе
202   Операция — using ElementType = typename T::value_type;
204   Объявляет — const size_t size = value.size();
206   Объявляет — Vdf_BoxedContainer<ElementType> execValue(size);
207   Вызывает std::copy_n(value.cdata(), size, execValue.data())
209   Объявляет — VdfVector v = VdfTypedVector<ElementType>();
210   Вызывает v.Set(std::move(execValue))
211   Возвращает v
```

<a id="sym-765906"></a>

## ExecTypeRegistry::_MakeExtractorFunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/typeRegistry.h, строка 217 · function

```
auto ExecTypeRegistry::_MakeExtractorFunction()
```

AST · строки 217–255

```
219 Если (!VtIsArray<T>::value)
220   Возвращает [](const VdfVector &v, const VdfMask::Bits &mask) { const VdfVector::ReadAccessor access = v.GetReadAccessor<T>(); if (access.IsEmpty()) { TF_VERIFY(mask.GetNumSet() == 0); return VtValue(); } if (!TF_VERIFY(mask.GetNumSet() == 1)) { return VtValue(); } const int offset = mask.GetFirstSet(); return VtValue(access[offset]); }
237 Иначе
238   Возвращает [](const VdfVector &v, const VdfMask::Bits &mask) { using ElementType = typename T::value_type; if (!TF_VERIFY(mask.AreContiguouslySet())) { return VtValue(); } const VdfVector::ReadAccessor access = v.GetReadAccessor<ElementType>(); const int offset = mask.GetFirstSet(); const size_t numValues = access.IsBoxed() ? access.GetNumValues() : mask.GetNumSet(); return VtValue(v.ExtractAsVtArray<ElementType>(numValues, offset)); }
```

<a id="sym-765907"></a>

## ExecTypeRegistry::_MakeExtractorFunction::__anon0ae95ef70102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/typeRegistry.h, строка 220 · function

```
ExecTypeRegistry::_MakeExtractorFunction::__anon0ae95ef70102(const VdfVector &v, const VdfMask::Bits &mask)
```

Лямбда AST · строки 220–235

```
220 Захват лямбды — []
221 Объявляет — const VdfVector::ReadAccessor access = v.GetReadAccessor<T>();
224 Если (access.IsEmpty())
225   Вызывает TF_VERIFY(mask.GetNumSet() == 0)
226   Возвращает VtValue()
229 Если (!TF_VERIFY(mask.GetNumSet() == 1))
230   Возвращает VtValue()
233 Объявляет — const int offset = mask.GetFirstSet();
234 Возвращает VtValue(access[offset])
```

<a id="sym-765908"></a>

## ExecTypeRegistry::_MakeExtractorFunction::__anon0ae95ef70202

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/typeRegistry.h, строка 238 · function

```
ExecTypeRegistry::_MakeExtractorFunction::__anon0ae95ef70202(const VdfVector &v, const VdfMask::Bits &mask)
```

Лямбда AST · строки 238–253

```
238 Захват лямбды — []
239 Операция — using ElementType = typename T::value_type;
241 Если (!TF_VERIFY(mask.AreContiguouslySet()))
242   Возвращает VtValue()
245 Объявляет — const VdfVector::ReadAccessor access = v.GetReadAccessor<ElementType>();
248 Объявляет — const int offset = mask.GetFirstSet();
249 Объявляет — const size_t numValues = access.IsBoxed() ? access.GetNumValues() : mask.GetNumSet();
252 Возвращает VtValue(v.ExtractAsVtArray<ElementType>(numValues, offset))
```

<a id="sym-765909"></a>

## ExecValueKey::ExecValueKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/valueKey.h, строка 31 · function

```
ExecValueKey::ExecValueKey(EsfObject && provider,const TfToken & computationName)
```

AST · строки 31–34

```
32 Инициализирует — : _provider(std::move(provider)) , _computationName(computationName)
34 Пустое тело функции.
```

<a id="sym-765910"></a>

## ExecValueKey::GetProvider

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/valueKey.h, строка 37 · function

```
const EsfObject & ExecValueKey::GetProvider() const
```

Границы Ctags · строки 37–39

```
38 Возвращает _provider
```

<a id="sym-765911"></a>

## ExecValueKey::GetComputationName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/valueKey.h, строка 42 · function

```
const TfToken & ExecValueKey::GetComputationName() const
```

Границы Ctags · строки 42–44

```
43 Возвращает _computationName
```

<a id="sym-765912"></a>

## ExecValueKey::GetDebugName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/exec/valueKey.h, строка 50 · prototype

```
EXEC_API std::string ExecValueKey::GetDebugName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-765913"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/execGeom/tokens.h, строка 23 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(ExecGeomXformableTokens,EXECGEOM_API,EXEC_GEOM_XFORMABLE_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-765914"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/execIr/tokens.h, строка 39 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(ExecIrTokens,EXECIR_API,EXEC_IR_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-765915"></a>

## ExecUsdCacheView::ExecUsdCacheView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/execUsd/cacheView.h, строка 31 · prototype

```
ExecUsdCacheView::ExecUsdCacheView()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-765916"></a>

## ExecUsdCacheView::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/execUsd/cacheView.h, строка 39 · prototype

```
EXECUSD_API VtValue ExecUsdCacheView::Get(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765917"></a>

## ExecUsdCacheView::ExecUsdCacheView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/execUsd/cacheView.h, строка 43 · function

```
ExecUsdCacheView::ExecUsdCacheView(Exec_CacheView && view)
```

AST · строки 43–46

```
45 Инициализирует — : _view(std::move(view))
46 Пустое тело функции.
```

<a id="sym-765918"></a>

## ExecUsdRequest::ExecUsdRequest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/execUsd/request.h, строка 35 · prototype

```
EXECUSD_API ExecUsdRequest::ExecUsdRequest(ExecUsdRequest &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-765919"></a>

## ExecUsdRequest::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/execUsd/request.h, строка 38 · prototype

```
EXECUSD_API ExecUsdRequest & ExecUsdRequest::operator =(ExecUsdRequest &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-765920"></a>

## ExecUsdRequest::~ExecUsdRequest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/execUsd/request.h, строка 41 · prototype

```
EXECUSD_API ExecUsdRequest::~ExecUsdRequest()
```

Реализация для этой записи пока не установлена.

<a id="sym-765921"></a>

## ExecUsdRequest::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/execUsd/request.h, строка 51 · prototype

```
EXECUSD_API bool ExecUsdRequest::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-765922"></a>

## ExecUsdRequest::ExecUsdRequest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/execUsd/request.h, строка 55 · prototype

```
ExecUsdRequest::ExecUsdRequest(std::unique_ptr<ExecUsd_RequestImpl> && impl)
```

Реализация для этой записи пока не установлена.

<a id="sym-765923"></a>

## ExecUsdRequest::_GetImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/execUsd/request.h, строка 57 · function

```
ExecUsd_RequestImpl & ExecUsdRequest::_GetImpl() const
```

Границы Ctags · строки 57–59

```
58 Возвращает *_impl
```

<a id="sym-765924"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/execUsd/system.h, строка 25 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_REF_PTRS(UsdStage)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-765925"></a>

## ExecUsdSystem::ExecUsdSystem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/execUsd/system.h, строка 48 · prototype

```
EXECUSD_API ExecUsdSystem::ExecUsdSystem(const UsdStageConstRefPtr & stage)
```

Реализация для этой записи пока не установлена.

<a id="sym-765926"></a>

## ExecUsdSystem::ExecUsdSystem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/execUsd/system.h, строка 53 · prototype

```
ExecUsdSystem::ExecUsdSystem(const ExecUsdSystem &)
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-765927"></a>

## ExecUsdSystem::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/execUsd/system.h, строка 54 · prototype

```
ExecUsdSystem & ExecUsdSystem::operator =(const ExecUsdSystem &)
```

Явное объявление · строки 54–54

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-765928"></a>

## ExecUsdSystem::~ExecUsdSystem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/execUsd/system.h, строка 57 · prototype

```
EXECUSD_API ExecUsdSystem::~ExecUsdSystem()
```

Реализация для этой записи пока не установлена.

<a id="sym-765929"></a>

## ExecUsdSystem::ChangeTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/execUsd/system.h, строка 74 · prototype

```
EXECUSD_API void ExecUsdSystem::ChangeTime(UsdTimeCode time)
```

Реализация для этой записи пока не установлена.

<a id="sym-765930"></a>

## ExecUsdSystem::BuildRequest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/execUsd/system.h, строка 104 · prototype

```
EXECUSD_API ExecUsdRequest ExecUsdSystem::BuildRequest(std::vector<ExecUsdValueKey> && valueKeys,ExecRequestComputedValueInvalidationCallback && valueCallback=ExecRequestComputedValueInvalidationCallback (),ExecRequestTimeChangeInvalidationCallback && timeCallback=ExecRequestTimeChangeInvalidationCallback ())
```

Реализация для этой записи пока не установлена.

<a id="sym-765931"></a>

## ExecUsdSystem::PrepareRequest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/execUsd/system.h, строка 119 · prototype

```
EXECUSD_API void ExecUsdSystem::PrepareRequest(const ExecUsdRequest & request)
```

Реализация для этой записи пока не установлена.

<a id="sym-765932"></a>

## ExecUsdSystem::Compute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/execUsd/system.h, строка 129 · prototype

```
EXECUSD_API ExecUsdCacheView ExecUsdSystem::Compute(const ExecUsdRequest & request)
```

Реализация для этой записи пока не установлена.

<a id="sym-765933"></a>

## ExecUsdValueKey::ExecUsdValueKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/execUsd/valueKey.h, строка 62 · prototype

```
EXECUSD_API ExecUsdValueKey::ExecUsdValueKey(const UsdAttribute & provider)
```

Реализация для этой записи пока не установлена.

<a id="sym-765934"></a>

## ExecUsdValueKey::ExecUsdValueKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/execUsd/valueKey.h, строка 66 · prototype

```
EXECUSD_API ExecUsdValueKey::ExecUsdValueKey(const UsdAttribute & provider,const TfToken & computation)
```

Реализация для этой записи пока не установлена.

<a id="sym-765935"></a>

## ExecUsdValueKey::ExecUsdValueKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/execUsd/valueKey.h, строка 70 · prototype

```
EXECUSD_API ExecUsdValueKey::ExecUsdValueKey(const UsdPrim & provider,const TfToken & computation)
```

Реализация для этой записи пока не установлена.

<a id="sym-765936"></a>

## ExecUsdValueKey::~ExecUsdValueKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/execUsd/valueKey.h, строка 73 · prototype

```
EXECUSD_API ExecUsdValueKey::~ExecUsdValueKey()
```

Реализация для этой записи пока не установлена.

<a id="sym-765937"></a>

## Vdf_AllocateBoxedValueVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/allocateBoxedValue.h, строка 28 · prototype

```
VDF_API VdfVector * Vdf_AllocateBoxedValueVector(const VdfContext &,const TfToken &)
```

Реализация для этой записи пока не установлена.

<a id="sym-765938"></a>

## Vdf_AllocateBoxedValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/allocateBoxedValue.h, строка 35 · function

```
bool Vdf_AllocateBoxedValue(const VdfContext & context,const TfToken & name,Args &&...args)
```

AST · строки 35–58

```
43 Объявляет — VdfVector *v = Vdf_AllocateBoxedValueVector(context, name);
44 Если (!v)
45   Возвращает false
49 Объявляет — TfAutoMallocTag tag( "Vdf", TfMallocTag::IsInitialized() ? TF_FUNC_NAME() : "");
51 Объявляет — TfAutoMallocTag typedTag("Vdf", __ARCH_PRETTY_FUNCTION__);
54 Вызывает v->Set(Vdf_BoxedContainer<T>(std::forward<Args>(args)...))
57 Возвращает true
```

<a id="sym-765939"></a>

## Vdf_BoxedRanges::Vdf_BoxedRanges

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/boxedContainer.h, строка 35 · prototype

```
Vdf_BoxedRanges::Vdf_BoxedRanges()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-765940"></a>

## Vdf_BoxedRanges::Vdf_BoxedRanges

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/boxedContainer.h, строка 39 · function

```
Vdf_BoxedRanges::Vdf_BoxedRanges(unsigned int n)
```

AST · строки 39–41

```
40 Инициализирует — : _ranges(1, Range{0, n})
41 Пустое тело функции.
```

<a id="sym-765941"></a>

## Vdf_BoxedRanges::GetNumRanges

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/boxedContainer.h, строка 45 · function

```
unsigned int Vdf_BoxedRanges::GetNumRanges() const
```

Возвращает результат _ranges.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–47

```
46 Возвращает _ranges.size()
```

<a id="sym-765942"></a>

## Vdf_BoxedRanges::GetRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/boxedContainer.h, строка 52 · function

```
Range Vdf_BoxedRanges::GetRange(unsigned int i) const
```

Возвращает результат индексирования _ranges значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _ranges.

AST · строки 52–54

```
53 Возвращает _ranges[i]
```

<a id="sym-765943"></a>

## Vdf_BoxedRanges::AppendRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/boxedContainer.h, строка 58 · function

```
void Vdf_BoxedRanges::AppendRange(unsigned int begin,unsigned int end)
```

Передаёт управление _ranges.push_back с аргументами Range{begin, end}. Сам вызов записан как отдельная инструкция.

AST · строки 58–60

```
59 Вызывает _ranges.push_back(Range{begin, end})
```

<a id="sym-765944"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/boxedContainer.h, строка 63 · function

```
void swap(Vdf_BoxedRanges & lhs,Vdf_BoxedRanges & rhs)
```

Передаёт управление lhs._ranges.swap с аргументами rhs._ranges. Сам вызов записан как отдельная инструкция.

AST · строки 63–65

```
64 Вызывает lhs._ranges.swap(rhs._ranges)
```

<a id="sym-765945"></a>

## Vdf_BoxedContainer::Vdf_BoxedContainer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/boxedContainer.h, строка 103 · prototype

```
Vdf_BoxedContainer::Vdf_BoxedContainer()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-765946"></a>

## Vdf_BoxedContainer::Vdf_BoxedContainer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/boxedContainer.h, строка 108 · function

```
Vdf_BoxedContainer::Vdf_BoxedContainer(unsigned int n)
```

AST · строки 108–111

```
108 Инициализирует — : _data(n, _DataVec::DefaultInit), _ranges(n)
111 Пустое тело функции.
```

<a id="sym-765947"></a>

## Vdf_BoxedContainer::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/boxedContainer.h, строка 115 · function

```
bool Vdf_BoxedContainer::operator ==(const Vdf_BoxedContainer & rhs) const
```

Результат определяет оператор == для левого операнда _data и правого операнда rhs._data.

AST · строки 115–117

```
116 Возвращает _data == rhs._data
```

<a id="sym-765948"></a>

## Vdf_BoxedContainer::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/boxedContainer.h, строка 121 · function

```
bool Vdf_BoxedContainer::operator !=(const Vdf_BoxedContainer & rhs) const
```

AST · строки 121–123

```
122 Возвращает !operator==(rhs)
```

<a id="sym-765949"></a>

## Vdf_BoxedContainer::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/boxedContainer.h, строка 127 · function

```
bool Vdf_BoxedContainer::empty() const
```

Возвращает результат _data.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–129

```
128 Возвращает _data.empty()
```

<a id="sym-765950"></a>

## Vdf_BoxedContainer::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/boxedContainer.h, строка 133 · function

```
size_t Vdf_BoxedContainer::size() const
```

Возвращает результат _data.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–135

```
134 Возвращает _data.size()
```

<a id="sym-765951"></a>

## Vdf_BoxedContainer::reserve

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/boxedContainer.h, строка 139 · function

```
void Vdf_BoxedContainer::reserve(unsigned int n)
```

Передаёт управление _data.reserve с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 139–141

```
140 Вызывает _data.reserve(n)
```

<a id="sym-765952"></a>

## Vdf_BoxedContainer::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/boxedContainer.h, строка 145 · function

```
const T & Vdf_BoxedContainer::operator [](unsigned int i) const
```

Возвращает результат индексирования _data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

Границы Ctags · строки 145–147

```
146 Возвращает _data[i]
```

<a id="sym-765953"></a>

## Vdf_BoxedContainer::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/boxedContainer.h, строка 151 · function

```
T & Vdf_BoxedContainer::operator [](unsigned int i)
```

Возвращает результат индексирования _data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

Границы Ctags · строки 151–153

```
152 Возвращает _data[i]
```

<a id="sym-765954"></a>

## Vdf_BoxedContainer::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/boxedContainer.h, строка 157 · function

```
const T * Vdf_BoxedContainer::data() const
```

Возвращает результат _data.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–159

```
158 Возвращает _data.data()
```

<a id="sym-765955"></a>

## Vdf_BoxedContainer::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/boxedContainer.h, строка 163 · function

```
T * Vdf_BoxedContainer::data()
```

Возвращает результат _data.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–165

```
164 Возвращает _data.data()
```

<a id="sym-765956"></a>

## Vdf_BoxedContainer::GetRanges

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/boxedContainer.h, строка 169 · function

```
const Vdf_BoxedRanges & Vdf_BoxedContainer::GetRanges() const
```

Границы Ctags · строки 169–171

```
170 Возвращает _ranges
```

<a id="sym-765957"></a>

## Vdf_BoxedContainer::AppendRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/boxedContainer.h, строка 177 · prototype

```
void Vdf_BoxedContainer::AppendRange(Iterator begin,Iterator end)
```

[Разбор связанной реализации](symbols-0766.md#sym-765959)

Комментарий исходника

```
Appends the data elements [ \p begin, \p end ) to the end of the
container, and adds a new group containing those same data elements.
```

<a id="sym-765958"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/boxedContainer.h, строка 180 · function

```
void swap(Vdf_BoxedContainer & lhs,Vdf_BoxedContainer & rhs)
```

AST · строки 180–183

```
181 Вызывает lhs._data.swap(rhs._data)
182 Вызывает swap(lhs._ranges, rhs._ranges)
```

<a id="sym-765959"></a>

## Vdf_BoxedContainer::AppendRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/boxedContainer.h, строка 201 · function

```
void Vdf_BoxedContainer::AppendRange(Iterator begin,Iterator end)
```

AST · строки 201–205

```
202 Объявляет — const unsigned int previousSize = _data.size();
203 Вызывает _data.insert(_data.end(), begin, end)
204 Вызывает _ranges.AppendRange(previousSize, _data.size())
```

<a id="sym-765960"></a>

## Vdf_IndexBlockMapping::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/compressedIndexMapping.h, строка 38 · function

```
bool Vdf_IndexBlockMapping::operator <(const Vdf_IndexBlockMapping & rhs) const
```

Результат определяет оператор < для левого операнда logicalStartIndex и правого операнда rhs.logicalStartIndex.

AST · строки 38–40

```
39 Возвращает logicalStartIndex < rhs.logicalStartIndex
```

<a id="sym-765961"></a>

## Vdf_CompressedIndexMapping::Initialize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/compressedIndexMapping.h, строка 70 · prototype

```
VDF_API void Vdf_CompressedIndexMapping::Initialize(const VdfMask::Bits & bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-765962"></a>

## Vdf_CompressedIndexMapping::FindDataIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/compressedIndexMapping.h, строка 78 · prototype

```
VDF_API size_t Vdf_CompressedIndexMapping::FindDataIndex(size_t logicalIdx,size_t * blockHint) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765963"></a>

## Vdf_CompressedIndexMapping::FindBlockIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/compressedIndexMapping.h, строка 83 · prototype

```
VDF_API size_t Vdf_CompressedIndexMapping::FindBlockIndex(size_t logicalIdx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765964"></a>

## Vdf_CompressedIndexMapping::ComputeDataIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/compressedIndexMapping.h, строка 88 · prototype

```
VDF_API bool Vdf_CompressedIndexMapping::ComputeDataIndex(size_t blockIndex,size_t logicalIndex,size_t * dataIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765965"></a>

## Vdf_CompressedIndexMapping::GetBlockFirstIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/compressedIndexMapping.h, строка 94 · prototype

```
VDF_API size_t Vdf_CompressedIndexMapping::GetBlockFirstIndex(size_t blockIdx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765966"></a>

## Vdf_CompressedIndexMapping::GetBlockLastIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/compressedIndexMapping.h, строка 98 · prototype

```
VDF_API size_t Vdf_CompressedIndexMapping::GetBlockLastIndex(size_t blockIdx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765967"></a>

## Vdf_CompressedIndexMapping::GetBlockLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/compressedIndexMapping.h, строка 101 · prototype

```
VDF_API size_t Vdf_CompressedIndexMapping::GetBlockLength(size_t blockIdx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765968"></a>

## Vdf_CompressedIndexMapping::FindBlockRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/compressedIndexMapping.h, строка 106 · prototype

```
VDF_API void Vdf_CompressedIndexMapping::FindBlockRange(size_t first,size_t last,size_t * firstBlockIdx,size_t * lastBlockIdx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765969"></a>

## Vdf_CompressedIndexMapping::GetFirstIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/compressedIndexMapping.h, строка 110 · function

```
size_t Vdf_CompressedIndexMapping::GetFirstIndex() const
```

Возвращает результат GetBlockFirstIndex с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–112

```
111 Возвращает GetBlockFirstIndex(0)
```

<a id="sym-765970"></a>

## Vdf_CompressedIndexMapping::GetLastIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/compressedIndexMapping.h, строка 115 · function

```
size_t Vdf_CompressedIndexMapping::GetLastIndex() const
```

AST · строки 115–117

```
116 Возвращает GetBlockLastIndex(_blockMappings.size() - 1)
```

<a id="sym-765971"></a>

## Vdf_CompressedIndexMapping::ComputeStoredBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/compressedIndexMapping.h, строка 122 · prototype

```
VDF_API void Vdf_CompressedIndexMapping::ComputeStoredBits(VdfMask::Bits * bits,size_t num) const
```

Реализация для этой записи пока не установлена.

<a id="sym-765972"></a>

## VdfConnection::VdfConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connection.h, строка 33 · function

```
VdfConnection::VdfConnection(VdfOutput & output,const VdfMask & mask,VdfInput & input)
```

AST · строки 33–36

```
33 Инициализирует — : _output(&output), _mask(mask), _input(&input)
36 Пустое тело функции.
```

<a id="sym-765973"></a>

## VdfConnection::GetSourceNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connection.h, строка 39 · function

```
const VdfNode & VdfConnection::GetSourceNode() const
```

Границы Ctags · строки 39–42

```
40 Вызывает TF_DEV_AXIOM(_output)
41 Возвращает _output->GetNode()
```

<a id="sym-765974"></a>

## VdfConnection::GetSourceNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connection.h, строка 45 · function

```
VdfNode & VdfConnection::GetSourceNode()
```

Границы Ctags · строки 45–48

```
46 Вызывает TF_DEV_AXIOM(_output)
47 Возвращает _output->GetNode()
```

<a id="sym-765975"></a>

## VdfConnection::GetTargetNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connection.h, строка 51 · function

```
const VdfNode & VdfConnection::GetTargetNode() const
```

Границы Ctags · строки 51–54

```
52 Вызывает TF_DEV_AXIOM(_input)
53 Возвращает _input->GetNode()
```

<a id="sym-765976"></a>

## VdfConnection::GetTargetNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connection.h, строка 57 · function

```
VdfNode & VdfConnection::GetTargetNode()
```

Границы Ctags · строки 57–60

```
58 Вызывает TF_DEV_AXIOM(_input)
59 Возвращает _input->GetNode()
```

<a id="sym-765977"></a>

## VdfConnection::GetSourceOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connection.h, строка 63 · function

```
const VdfOutput & VdfConnection::GetSourceOutput() const
```

Границы Ctags · строки 63–66

```
64 Вызывает TF_DEV_AXIOM(_output)
65 Возвращает *_output
```

<a id="sym-765978"></a>

## VdfConnection::GetSourceOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connection.h, строка 69 · function

```
VdfOutput & VdfConnection::GetSourceOutput()
```

Границы Ctags · строки 69–72

```
70 Вызывает TF_DEV_AXIOM(_output)
71 Возвращает *_output
```

<a id="sym-765979"></a>

## VdfConnection::GetNonConstSourceOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connection.h, строка 76 · function

```
VdfOutput & VdfConnection::GetNonConstSourceOutput() const
```

Границы Ctags · строки 76–79

```
77 Вызывает TF_DEV_AXIOM(_output)
78 Возвращает *_output
```

<a id="sym-765980"></a>

## VdfConnection::GetSourceMaskedOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connection.h, строка 82 · function

```
VdfMaskedOutput VdfConnection::GetSourceMaskedOutput() const
```

AST · строки 82–84

```
83 Возвращает VdfMaskedOutput(&GetNonConstSourceOutput(), GetMask())
```

<a id="sym-765981"></a>

## VdfConnection::GetTargetInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connection.h, строка 87 · function

```
const VdfInput & VdfConnection::GetTargetInput() const
```

Границы Ctags · строки 87–90

```
88 Вызывает TF_DEV_AXIOM(_input)
89 Возвращает *_input
```

<a id="sym-765982"></a>

## VdfConnection::GetTargetInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connection.h, строка 93 · function

```
VdfInput & VdfConnection::GetTargetInput()
```

Границы Ctags · строки 93–96

```
94 Вызывает TF_DEV_AXIOM(_input)
95 Возвращает *_input
```

<a id="sym-765983"></a>

## VdfConnection::GetMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connection.h, строка 99 · function

```
const VdfMask & VdfConnection::GetMask() const
```

Границы Ctags · строки 99–99

```
99 Возвращает _mask
```

<a id="sym-765984"></a>

## VdfConnection::GetDebugName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connection.h, строка 103 · prototype

```
VDF_API std::string VdfConnection::GetDebugName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-765985"></a>

## VdfConnectorMap::VdfConnectorMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorMap.h, строка 56 · prototype

```
VdfConnectorMap::VdfConnectorMap()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-765986"></a>

## VdfConnectorMap::VdfConnectorMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorMap.h, строка 61 · function

```
VdfConnectorMap::VdfConnectorMap(size_t n)
```

Передаёт управление _vec.reserve с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 61–63

```
62 Вызывает _vec.reserve(n)
```

<a id="sym-765987"></a>

## VdfConnectorMap::~VdfConnectorMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorMap.h, строка 66 · function

```
VdfConnectorMap::~VdfConnectorMap()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 66–68

```
67 Вызывает clear()
```

<a id="sym-765988"></a>

## VdfConnectorMap::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorMap.h, строка 71 · function

```
const_iterator VdfConnectorMap::begin() const
```

Возвращает результат _vec.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–73

```
72 Возвращает _vec.begin()
```

<a id="sym-765989"></a>

## VdfConnectorMap::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorMap.h, строка 76 · function

```
const_iterator VdfConnectorMap::end() const
```

Возвращает результат _vec.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–78

```
77 Возвращает _vec.end()
```

<a id="sym-765990"></a>

## VdfConnectorMap::rbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorMap.h, строка 81 · function

```
const_reverse_iterator VdfConnectorMap::rbegin() const
```

Возвращает результат _vec.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–83

```
82 Возвращает _vec.rbegin()
```

<a id="sym-765991"></a>

## VdfConnectorMap::rend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorMap.h, строка 86 · function

```
const_reverse_iterator VdfConnectorMap::rend() const
```

Возвращает результат _vec.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–88

```
87 Возвращает _vec.rend()
```

<a id="sym-765992"></a>

## VdfConnectorMap::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorMap.h, строка 91 · function

```
size_type VdfConnectorMap::size() const
```

Возвращает результат _vec.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–93

```
92 Возвращает _vec.size()
```

<a id="sym-765993"></a>

## VdfConnectorMap::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorMap.h, строка 96 · function

```
bool VdfConnectorMap::empty() const
```

Возвращает результат _vec.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–98

```
97 Возвращает _vec.empty()
```

<a id="sym-765994"></a>

## VdfConnectorMap::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorMap.h, строка 101 · function

```
void VdfConnectorMap::swap(VdfConnectorMap & x)
```

Передаёт управление _vec.swap с аргументами x._vec. Сам вызов записан как отдельная инструкция.

AST · строки 101–103

```
102 Вызывает _vec.swap(x._vec)
```

<a id="sym-765995"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorMap.h, строка 106 · function

```
void swap(VdfConnectorMap & lhs,VdfConnectorMap & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 106–108

```
107 Вызывает lhs.swap(rhs)
```

<a id="sym-765996"></a>

## VdfConnectorMap::clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorMap.h, строка 114 · prototype

```
void VdfConnectorMap::clear()
```

[Разбор связанной реализации](symbols-0767.md#sym-766003)

Комментарий исходника

```
Erases all of the elements.

This destroys all connector instances owned by this map.
```

<a id="sym-765997"></a>

## VdfConnectorMap::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorMap.h, строка 117 · prototype

```
const_iterator VdfConnectorMap::find(const key_type & k) const
```

Комментарий исходника

```
Finds the element with key \p k.
```

<a id="sym-765998"></a>

## VdfConnectorMap::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorMap.h, строка 120 · function

```
bool VdfConnectorMap::operator ==(const VdfConnectorMap & x) const
```

Результат определяет оператор == для левого операнда _vec и правого операнда x._vec.

AST · строки 120–122

```
121 Возвращает _vec == x._vec
```

<a id="sym-765999"></a>

## VdfConnectorMap::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorMap.h, строка 124 · function

```
bool VdfConnectorMap::operator !=(const VdfConnectorMap & x) const
```

Результат определяет оператор != для левого операнда _vec и правого операнда x._vec.

AST · строки 124–126

```
125 Возвращает _vec != x._vec
```

<a id="sym-766000"></a>

## VdfConnectorMap::try_emplace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorMap.h, строка 139 · prototype

```
std::pair<const_iterator,bool> VdfConnectorMap::try_emplace(const key_type & k,Args &&...args)
```

Реализация для этой записи пока не установлена.

