# Записи 781001–782000

[По модулям](README.md) · [Предыдущий том](symbols-0781.md) · [Следующий том](symbols-0783.md)

<a id="sym-781001"></a>

## SdrShaderNodeQueryResult::GetValuesAs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeQuery.h, строка 238 · function

```
std::vector<std::vector<T>> SdrShaderNodeQueryResult::GetValuesAs() const
```

AST · строки 238–258

```
239 Объявляет — std::vector<std::vector<T>> result;
240 Вызывает result.reserve(_values.size())
241 Перебор — for (const std::vector<VtValue>& row : _values)
242   Объявляет — std::vector<T> convertedRows;
243   Вызывает convertedRows.reserve(row.size())
244   Перебор — for (const VtValue& value : row)
245     Объявляет — const VtValue convertedValue = VtValue::Cast<T>(value);
246     Если (convertedValue.IsEmpty())
247       Вызывает TF_CODING_ERROR( "Failed to get value of type %s from value '%s'", typeid(T).name(), TfStringify(value).c_str())
250       Возвращает {}
251     Иначе
252       Вызывает convertedRows.push_back(convertedValue)
254     Вызывает result.push_back(convertedRows)
257 Возвращает result
```

<a id="sym-781002"></a>

## SdrShaderNodeQueryResult::GetStringifiedValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeQuery.h, строка 262 · prototype

```
SDR_API std::vector<std::vector<std::string>> SdrShaderNodeQueryResult::GetStringifiedValues() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781003"></a>

## SdrShaderNodeQueryResult::GetShaderNodesByValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeQuery.h, строка 276 · prototype

```
SDR_API std::vector<SdrShaderNodePtrVec> SdrShaderNodeQueryResult::GetShaderNodesByValues() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781004"></a>

## SdrShaderNodeQueryResult::GetAllShaderNodes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeQuery.h, строка 283 · prototype

```
SDR_API SdrShaderNodePtrVec SdrShaderNodeQueryResult::GetAllShaderNodes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781005"></a>

## SdrShaderNodeQueryResult::_IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeQuery.h, строка 289 · prototype

```
bool SdrShaderNodeQueryResult::_IsValid() const
```

Комментарий исходника

```
Returns true if the contents of this result are well-formed.
```

<a id="sym-781006"></a>

## SdrShaderNodeQueryUtils::GroupQueryResults

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeQueryUtils.h, строка 53 · prototype

```
SDR_API VtDictionary SdrShaderNodeQueryUtils::GroupQueryResults(const SdrShaderNodeQueryResult & result)
```

Реализация для этой записи пока не установлена.

<a id="sym-781007"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 44 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(SdrPropertyTypes,SDR_API,SDR_PROPERTY_TYPE_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-781008"></a>

## SdrShaderProperty::SdrShaderProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 69 · prototype

```
SDR_API SdrShaderProperty::SdrShaderProperty(const TfToken & name,const TfToken & type,const VtValue & defaultValue,bool isOutput,size_t arraySize,const SdrShaderPropertyMetadata & metadata,const SdrTokenMap & hints,const SdrOptionVec & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-781009"></a>

## SdrShaderProperty::~SdrShaderProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 82 · prototype

```
SDR_API SdrShaderProperty::~SdrShaderProperty()
```

Реализация для этой записи пока не установлена.

<a id="sym-781010"></a>

## SdrShaderProperty::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 89 · function

```
SDR_API const TfToken & SdrShaderProperty::GetName() const
```

Границы Ctags · строки 89–89

```
89 Возвращает _name
```

<a id="sym-781011"></a>

## SdrShaderProperty::GetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 93 · function

```
SDR_API const TfToken & SdrShaderProperty::GetType() const
```

Границы Ctags · строки 93–93

```
93 Возвращает _type
```

<a id="sym-781012"></a>

## SdrShaderProperty::GetDefaultValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 100 · function

```
SDR_API const VtValue & SdrShaderProperty::GetDefaultValue() const
```

Границы Ctags · строки 100–100

```
100 Возвращает _defaultValue
```

<a id="sym-781013"></a>

## SdrShaderProperty::IsOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 104 · function

```
SDR_API bool SdrShaderProperty::IsOutput() const
```

AST · строки 104–104

```
104 Возвращает _isOutput
```

<a id="sym-781014"></a>

## SdrShaderProperty::IsArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 108 · function

```
SDR_API bool SdrShaderProperty::IsArray() const
```

AST · строки 108–108

```
108 Возвращает (_arraySize > 0) || _isDynamicArray
```

<a id="sym-781015"></a>

## SdrShaderProperty::IsDynamicArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 112 · function

```
SDR_API bool SdrShaderProperty::IsDynamicArray() const
```

AST · строки 112–112

```
112 Возвращает _isDynamicArray
```

<a id="sym-781016"></a>

## SdrShaderProperty::GetArraySize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 123 · function

```
SDR_API int SdrShaderProperty::GetArraySize() const
```

AST · строки 123–123

```
123 Возвращает _arraySize
```

<a id="sym-781017"></a>

## SdrShaderProperty::GetTupleSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 135 · function

```
SDR_API int SdrShaderProperty::GetTupleSize() const
```

AST · строки 135–135

```
135 Возвращает _tupleSize
```

<a id="sym-781018"></a>

## SdrShaderProperty::GetInfoString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 140 · prototype

```
SDR_API std::string SdrShaderProperty::GetInfoString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781019"></a>

## SdrShaderProperty::GetMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 160 · function

```
const SdrTokenMap & SdrShaderProperty::GetMetadata() const
```

Границы Ctags · строки 160–160

```
160 Возвращает _legacyMetadata
```

<a id="sym-781020"></a>

## SdrShaderProperty::GetMetadataObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 163 · function

```
const SdrShaderPropertyMetadata & SdrShaderProperty::GetMetadataObject() const
```

Границы Ctags · строки 163–165

```
164 Возвращает _metadata
```

<a id="sym-781021"></a>

## SdrShaderProperty::GetLabel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 171 · function

```
SDR_API const TfToken & SdrShaderProperty::GetLabel() const
```

Границы Ctags · строки 171–171

```
171 Возвращает _label
```

<a id="sym-781022"></a>

## SdrShaderProperty::GetHelp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 175 · prototype

```
SDR_API std::string SdrShaderProperty::GetHelp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781023"></a>

## SdrShaderProperty::GetPage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 181 · function

```
SDR_API const TfToken & SdrShaderProperty::GetPage() const
```

Границы Ctags · строки 181–181

```
181 Возвращает _page
```

<a id="sym-781024"></a>

## SdrShaderProperty::GetWidget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 187 · function

```
SDR_API const TfToken & SdrShaderProperty::GetWidget() const
```

Границы Ctags · строки 187–187

```
187 Возвращает _widget
```

<a id="sym-781025"></a>

## SdrShaderProperty::GetHints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 192 · function

```
SDR_API const SdrTokenMap & SdrShaderProperty::GetHints() const
```

Границы Ctags · строки 192–192

```
192 Возвращает _hints
```

<a id="sym-781026"></a>

## SdrShaderProperty::GetOptions

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 198 · function

```
SDR_API const SdrOptionVec & SdrShaderProperty::GetOptions() const
```

Границы Ctags · строки 198–198

```
198 Возвращает _options
```

<a id="sym-781027"></a>

## SdrShaderProperty::GetImplementationName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 208 · prototype

```
SDR_API std::string SdrShaderProperty::GetImplementationName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781028"></a>

## SdrShaderProperty::GetShownIf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 219 · prototype

```
SDR_API std::string SdrShaderProperty::GetShownIf() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781029"></a>

## SdrShaderProperty::GetVStructMemberOf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 229 · function

```
SDR_API const TfToken & SdrShaderProperty::GetVStructMemberOf() const
```

Границы Ctags · строки 229–231

```
230 Возвращает _vstructMemberOf
```

<a id="sym-781030"></a>

## SdrShaderProperty::GetVStructMemberName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 235 · function

```
SDR_API const TfToken & SdrShaderProperty::GetVStructMemberName() const
```

Границы Ctags · строки 235–237

```
236 Возвращает _vstructMemberName
```

<a id="sym-781031"></a>

## SdrShaderProperty::IsVStructMember

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 241 · prototype

```
SDR_API bool SdrShaderProperty::IsVStructMember() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781032"></a>

## SdrShaderProperty::IsVStruct

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 245 · prototype

```
SDR_API bool SdrShaderProperty::IsVStruct() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781033"></a>

## SdrShaderProperty::GetVStructConditionalExpr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 250 · function

```
SDR_API const TfToken & SdrShaderProperty::GetVStructConditionalExpr() const
```

Границы Ctags · строки 250–252

```
251 Возвращает _vstructConditionalExpr
```

<a id="sym-781034"></a>

## SdrShaderProperty::IsConnectable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 268 · function

```
SDR_API bool SdrShaderProperty::IsConnectable() const
```

AST · строки 268–268

```
268 Возвращает _isConnectable
```

<a id="sym-781035"></a>

## SdrShaderProperty::GetValidConnectionTypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 275 · function

```
SDR_API const SdrTokenVec & SdrShaderProperty::GetValidConnectionTypes() const
```

Границы Ctags · строки 275–277

```
276 Возвращает _validConnectionTypes
```

<a id="sym-781036"></a>

## SdrShaderProperty::CanConnectTo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 281 · prototype

```
SDR_API bool SdrShaderProperty::CanConnectTo(const SdrShaderProperty & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781037"></a>

## SdrShaderProperty::GetTypeAsSdfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 302 · prototype

```
SDR_API SdrSdfTypeIndicator SdrShaderProperty::GetTypeAsSdfType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781038"></a>

## SdrShaderProperty::GetDefaultValueAsSdfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 312 · function

```
SDR_API const VtValue & SdrShaderProperty::GetDefaultValueAsSdfType() const
```

Границы Ctags · строки 312–314

```
313 Возвращает _sdfTypeDefaultValue
```

<a id="sym-781039"></a>

## SdrShaderProperty::IsAssetIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 323 · prototype

```
SDR_API bool SdrShaderProperty::IsAssetIdentifier() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781040"></a>

## SdrShaderProperty::IsDefaultInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 328 · prototype

```
SDR_API bool SdrShaderProperty::IsDefaultInput() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781041"></a>

## SdrShaderProperty::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 333 · prototype

```
SdrShaderProperty & SdrShaderProperty::operator =(const SdrShaderProperty &)
```

Явное объявление · строки 333–333

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-781042"></a>

## SdrShaderProperty::_SetUsdEncodingVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 343 · prototype

```
void SdrShaderProperty::_SetUsdEncodingVersion(int usdEncodingVersion)
```

Комментарий исходника

```
Set the USD encoding version to something other than the default.
This can be set in SdrShaderNode::_PostProcessProperties for all the
properties on a shader node.
```

<a id="sym-781043"></a>

## SdrShaderProperty::_ConvertToVStruct

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 347 · prototype

```
void SdrShaderProperty::_ConvertToVStruct()
```

Комментарий исходника

```
Convert this property to a VStruct, which has a special type and a
different default value
```

<a id="sym-781044"></a>

## SdrShaderProperty::_ConvertExpressions

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 351 · prototype

```
void SdrShaderProperty::_ConvertExpressions(const SdrShaderPropertyUniquePtrVec & properties,SdrShaderNodeConstPtr shader)
```

Комментарий исходника

```
If a shownIf expression is not provided, attempt to synthesize one from
other conditional visibility metadata.
```

<a id="sym-781045"></a>

## SdrShaderProperty::_FinalizeProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderProperty.h, строка 357 · prototype

```
void SdrShaderProperty::_FinalizeProperty()
```

Комментарий исходника

```
This function is called by SdrShaderNode::_PostProcessProperties once all
information is locked in and won't be changed anymore. This allows each
property to take some extra steps once all information is available.
```

<a id="sym-781046"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 64 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(SdrPropertyMetadata,SDR_API,SDR_PROPERTY_METADATA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

Комментарий исходника

```
SdrPropertyMetadata contains named metadata keys that should
have consistent types and semantics across all clients

\deprecated
Certain fields in SdrPropertyMetadata are deprecated:
- SdrPropertyMetadata->Hints
- SdrPropertyMetadata->Options
- SdrPropertyMetadata->Tag
- SdrPropertyMetadata->Target
```

<a id="sym-781047"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 66 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(SdrPropertyRole,SDR_API,SDR_PROPERTY_ROLE_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-781048"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 68 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(SdrPropertyTokens,SDR_API,SDR_PROPERTY_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-781049"></a>

## SdrShaderPropertyMetadata::SdrShaderPropertyMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 89 · prototype

```
SDR_API SdrShaderPropertyMetadata::SdrShaderPropertyMetadata(const SdrTokenMap & legacyMetadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-781050"></a>

## SdrShaderPropertyMetadata::SdrShaderPropertyMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 96 · function

```
SdrShaderPropertyMetadata::SdrShaderPropertyMetadata(const std::initializer_list<std::pair<TfToken,std::string>> & init)
```

AST · строки 96–98

```
98 Инициализирует — : SdrShaderPropertyMetadata(_LegacyCtorFromInitializer(init))
98 Пустое тело функции.
```

<a id="sym-781051"></a>

## SdrShaderPropertyMetadata::SdrShaderPropertyMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 100 · function

```
SdrShaderPropertyMetadata::SdrShaderPropertyMetadata(const VtDictionary & items)
```

AST · строки 100–101

```
101 Инициализирует — : _items(items)
101 Пустое тело функции.
```

<a id="sym-781052"></a>

## SdrShaderPropertyMetadata::SdrShaderPropertyMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 103 · function

```
SdrShaderPropertyMetadata::SdrShaderPropertyMetadata(VtDictionary && items)
```

AST · строки 103–104

```
104 Инициализирует — : _items(std::move(items))
104 Пустое тело функции.
```

<a id="sym-781053"></a>

## SdrShaderPropertyMetadata::SdrShaderPropertyMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 106 · function

```
SdrShaderPropertyMetadata::SdrShaderPropertyMetadata()
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-781054"></a>

## SdrShaderPropertyMetadata::HasItem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 110 · prototype

```
SDR_API bool SdrShaderPropertyMetadata::HasItem(const TfToken & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781055"></a>

## SdrShaderPropertyMetadata::SetItem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 121 · prototype

```
SDR_API void SdrShaderPropertyMetadata::SetItem(const TfToken & key,const VtValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-781056"></a>

## SdrShaderPropertyMetadata::SetItem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 125 · function

```
void SdrShaderPropertyMetadata::SetItem(const TfToken & key,const T & value)
```

AST · строки 125–127

```
126 Вызывает SetItem(key, VtValue(value))
```

<a id="sym-781057"></a>

## SdrShaderPropertyMetadata::GetItemValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 137 · prototype

```
SDR_API VtValue SdrShaderPropertyMetadata::GetItemValue(const TfToken & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781058"></a>

## SdrShaderPropertyMetadata::GetItemValueAs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 144 · function

```
T SdrShaderPropertyMetadata::GetItemValueAs(const TfToken & key) const
```

AST · строки 144–154

```
145 Объявляет — const VtValue v = GetItemValue(key);
146 Если (!v.IsEmpty())
147   Объявляет — const VtValue converted = VtValue::Cast<T>(v);
148   Если (!converted.IsEmpty())
149     Возвращает converted.UncheckedGet<T>()
153 Возвращает {}
```

<a id="sym-781059"></a>

## SdrShaderPropertyMetadata::ClearItem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 158 · prototype

```
SDR_API void SdrShaderPropertyMetadata::ClearItem(const TfToken & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-781060"></a>

## SdrShaderPropertyMetadata::GetItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 161 · function

```
const VtDictionary & SdrShaderPropertyMetadata::GetItems() const
```

Границы Ctags · строки 161–161

```
161 Возвращает _items
```

<a id="sym-781061"></a>

## SdrShaderPropertyMetadata::GetItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 164 · function

```
VtDictionary SdrShaderPropertyMetadata::GetItems()
```

Возвращает результат std::move с аргументами _items. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает std::move(_items)
```

<a id="sym-781062"></a>

## SdrShaderPropertyMetadata::HasLabel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 171 · prototype

```
SDR_API bool SdrShaderPropertyMetadata::HasLabel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781063"></a>

## SdrShaderPropertyMetadata::GetLabel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 173 · prototype

```
SDR_API TfToken SdrShaderPropertyMetadata::GetLabel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781064"></a>

## SdrShaderPropertyMetadata::SetLabel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 175 · prototype

```
SDR_API void SdrShaderPropertyMetadata::SetLabel(const TfToken & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-781065"></a>

## SdrShaderPropertyMetadata::ClearLabel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 177 · prototype

```
SDR_API void SdrShaderPropertyMetadata::ClearLabel()
```

Реализация для этой записи пока не установлена.

<a id="sym-781066"></a>

## SdrShaderPropertyMetadata::HasHelp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 180 · prototype

```
SDR_API bool SdrShaderPropertyMetadata::HasHelp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781067"></a>

## SdrShaderPropertyMetadata::GetHelp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 182 · prototype

```
SDR_API std::string SdrShaderPropertyMetadata::GetHelp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781068"></a>

## SdrShaderPropertyMetadata::SetHelp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 184 · prototype

```
SDR_API void SdrShaderPropertyMetadata::SetHelp(const std::string & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-781069"></a>

## SdrShaderPropertyMetadata::ClearHelp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 186 · prototype

```
SDR_API void SdrShaderPropertyMetadata::ClearHelp()
```

Реализация для этой записи пока не установлена.

<a id="sym-781070"></a>

## SdrShaderPropertyMetadata::HasPage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 189 · prototype

```
SDR_API bool SdrShaderPropertyMetadata::HasPage() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781071"></a>

## SdrShaderPropertyMetadata::GetPage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 191 · prototype

```
SDR_API TfToken SdrShaderPropertyMetadata::GetPage() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781072"></a>

## SdrShaderPropertyMetadata::SetPage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 193 · prototype

```
SDR_API void SdrShaderPropertyMetadata::SetPage(const TfToken & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-781073"></a>

## SdrShaderPropertyMetadata::ClearPage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 195 · prototype

```
SDR_API void SdrShaderPropertyMetadata::ClearPage()
```

Реализация для этой записи пока не установлена.

<a id="sym-781074"></a>

## SdrShaderPropertyMetadata::HasRenderType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 198 · prototype

```
SDR_API bool SdrShaderPropertyMetadata::HasRenderType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781075"></a>

## SdrShaderPropertyMetadata::GetRenderType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 200 · prototype

```
SDR_API std::string SdrShaderPropertyMetadata::GetRenderType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781076"></a>

## SdrShaderPropertyMetadata::SetRenderType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 202 · prototype

```
SDR_API void SdrShaderPropertyMetadata::SetRenderType(const std::string & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-781077"></a>

## SdrShaderPropertyMetadata::ClearRenderType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 204 · prototype

```
SDR_API void SdrShaderPropertyMetadata::ClearRenderType()
```

Реализация для этой записи пока не установлена.

<a id="sym-781078"></a>

## SdrShaderPropertyMetadata::HasRole

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 207 · prototype

```
SDR_API bool SdrShaderPropertyMetadata::HasRole() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781079"></a>

## SdrShaderPropertyMetadata::GetRole

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 209 · prototype

```
SDR_API std::string SdrShaderPropertyMetadata::GetRole() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781080"></a>

## SdrShaderPropertyMetadata::SetRole

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 211 · prototype

```
SDR_API void SdrShaderPropertyMetadata::SetRole(const std::string & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-781081"></a>

## SdrShaderPropertyMetadata::ClearRole

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 213 · prototype

```
SDR_API void SdrShaderPropertyMetadata::ClearRole()
```

Реализация для этой записи пока не установлена.

<a id="sym-781082"></a>

## SdrShaderPropertyMetadata::HasWidget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 216 · prototype

```
SDR_API bool SdrShaderPropertyMetadata::HasWidget() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781083"></a>

## SdrShaderPropertyMetadata::GetWidget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 218 · prototype

```
SDR_API TfToken SdrShaderPropertyMetadata::GetWidget() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781084"></a>

## SdrShaderPropertyMetadata::SetWidget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 220 · prototype

```
SDR_API void SdrShaderPropertyMetadata::SetWidget(const TfToken & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-781085"></a>

## SdrShaderPropertyMetadata::ClearWidget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 222 · prototype

```
SDR_API void SdrShaderPropertyMetadata::ClearWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-781086"></a>

## SdrShaderPropertyMetadata::HasIsDynamicArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 225 · prototype

```
SDR_API bool SdrShaderPropertyMetadata::HasIsDynamicArray() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781087"></a>

## SdrShaderPropertyMetadata::GetIsDynamicArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 227 · prototype

```
SDR_API bool SdrShaderPropertyMetadata::GetIsDynamicArray() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781088"></a>

## SdrShaderPropertyMetadata::SetIsDynamicArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 229 · prototype

```
SDR_API void SdrShaderPropertyMetadata::SetIsDynamicArray(const bool & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-781089"></a>

## SdrShaderPropertyMetadata::ClearIsDynamicArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 231 · prototype

```
SDR_API void SdrShaderPropertyMetadata::ClearIsDynamicArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-781090"></a>

## SdrShaderPropertyMetadata::HasTupleSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 234 · prototype

```
SDR_API bool SdrShaderPropertyMetadata::HasTupleSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781091"></a>

## SdrShaderPropertyMetadata::GetTupleSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 236 · prototype

```
SDR_API int SdrShaderPropertyMetadata::GetTupleSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781092"></a>

## SdrShaderPropertyMetadata::SetTupleSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 238 · prototype

```
SDR_API void SdrShaderPropertyMetadata::SetTupleSize(const int & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-781093"></a>

## SdrShaderPropertyMetadata::ClearTupleSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 240 · prototype

```
SDR_API void SdrShaderPropertyMetadata::ClearTupleSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-781094"></a>

## SdrShaderPropertyMetadata::HasConnectable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 243 · prototype

```
SDR_API bool SdrShaderPropertyMetadata::HasConnectable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781095"></a>

## SdrShaderPropertyMetadata::GetConnectable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 245 · prototype

```
SDR_API bool SdrShaderPropertyMetadata::GetConnectable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781096"></a>

## SdrShaderPropertyMetadata::SetConnectable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 247 · prototype

```
SDR_API void SdrShaderPropertyMetadata::SetConnectable(const bool & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-781097"></a>

## SdrShaderPropertyMetadata::ClearConnectable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 249 · prototype

```
SDR_API void SdrShaderPropertyMetadata::ClearConnectable()
```

Реализация для этой записи пока не установлена.

<a id="sym-781098"></a>

## SdrShaderPropertyMetadata::HasShownIf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 252 · prototype

```
SDR_API bool SdrShaderPropertyMetadata::HasShownIf() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781099"></a>

## SdrShaderPropertyMetadata::GetShownIf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 254 · prototype

```
SDR_API std::string SdrShaderPropertyMetadata::GetShownIf() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781100"></a>

## SdrShaderPropertyMetadata::SetShownIf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 256 · prototype

```
SDR_API void SdrShaderPropertyMetadata::SetShownIf(const std::string & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-781101"></a>

## SdrShaderPropertyMetadata::ClearShownIf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 258 · prototype

```
SDR_API void SdrShaderPropertyMetadata::ClearShownIf()
```

Реализация для этой записи пока не установлена.

<a id="sym-781102"></a>

## SdrShaderPropertyMetadata::HasValidConnectionTypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 261 · prototype

```
SDR_API bool SdrShaderPropertyMetadata::HasValidConnectionTypes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781103"></a>

## SdrShaderPropertyMetadata::GetValidConnectionTypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 263 · prototype

```
SDR_API SdrTokenVec SdrShaderPropertyMetadata::GetValidConnectionTypes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781104"></a>

## SdrShaderPropertyMetadata::SetValidConnectionTypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 265 · prototype

```
SDR_API void SdrShaderPropertyMetadata::SetValidConnectionTypes(const SdrTokenVec & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-781105"></a>

## SdrShaderPropertyMetadata::ClearValidConnectionTypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 267 · prototype

```
SDR_API void SdrShaderPropertyMetadata::ClearValidConnectionTypes()
```

Реализация для этой записи пока не установлена.

<a id="sym-781106"></a>

## SdrShaderPropertyMetadata::HasIsAssetIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 270 · prototype

```
SDR_API bool SdrShaderPropertyMetadata::HasIsAssetIdentifier() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781107"></a>

## SdrShaderPropertyMetadata::GetIsAssetIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 272 · prototype

```
SDR_API bool SdrShaderPropertyMetadata::GetIsAssetIdentifier() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781108"></a>

## SdrShaderPropertyMetadata::SetIsAssetIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 274 · prototype

```
SDR_API void SdrShaderPropertyMetadata::SetIsAssetIdentifier(const bool & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-781109"></a>

## SdrShaderPropertyMetadata::ClearIsAssetIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 276 · prototype

```
SDR_API void SdrShaderPropertyMetadata::ClearIsAssetIdentifier()
```

Реализация для этой записи пока не установлена.

<a id="sym-781110"></a>

## SdrShaderPropertyMetadata::HasImplementationName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 279 · prototype

```
SDR_API bool SdrShaderPropertyMetadata::HasImplementationName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781111"></a>

## SdrShaderPropertyMetadata::GetImplementationName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 281 · prototype

```
SDR_API std::string SdrShaderPropertyMetadata::GetImplementationName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781112"></a>

## SdrShaderPropertyMetadata::SetImplementationName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 283 · prototype

```
SDR_API void SdrShaderPropertyMetadata::SetImplementationName(const std::string & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-781113"></a>

## SdrShaderPropertyMetadata::ClearImplementationName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 285 · prototype

```
SDR_API void SdrShaderPropertyMetadata::ClearImplementationName()
```

Реализация для этой записи пока не установлена.

<a id="sym-781114"></a>

## SdrShaderPropertyMetadata::HasSdrUsdDefinitionType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 288 · prototype

```
SDR_API bool SdrShaderPropertyMetadata::HasSdrUsdDefinitionType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781115"></a>

## SdrShaderPropertyMetadata::GetSdrUsdDefinitionType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 290 · prototype

```
SDR_API TfToken SdrShaderPropertyMetadata::GetSdrUsdDefinitionType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781116"></a>

## SdrShaderPropertyMetadata::SetSdrUsdDefinitionType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 292 · prototype

```
SDR_API void SdrShaderPropertyMetadata::SetSdrUsdDefinitionType(const TfToken & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-781117"></a>

## SdrShaderPropertyMetadata::ClearSdrUsdDefinitionType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 294 · prototype

```
SDR_API void SdrShaderPropertyMetadata::ClearSdrUsdDefinitionType()
```

Реализация для этой записи пока не установлена.

<a id="sym-781118"></a>

## SdrShaderPropertyMetadata::HasDefaultInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 297 · prototype

```
SDR_API bool SdrShaderPropertyMetadata::HasDefaultInput() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781119"></a>

## SdrShaderPropertyMetadata::GetDefaultInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 299 · prototype

```
SDR_API bool SdrShaderPropertyMetadata::GetDefaultInput() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781120"></a>

## SdrShaderPropertyMetadata::SetDefaultInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 301 · prototype

```
SDR_API void SdrShaderPropertyMetadata::SetDefaultInput(const bool & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-781121"></a>

## SdrShaderPropertyMetadata::ClearDefaultInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 303 · prototype

```
SDR_API void SdrShaderPropertyMetadata::ClearDefaultInput()
```

Реализация для этой записи пока не установлена.

<a id="sym-781122"></a>

## SdrShaderPropertyMetadata::HasColorspace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 306 · prototype

```
SDR_API bool SdrShaderPropertyMetadata::HasColorspace() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781123"></a>

## SdrShaderPropertyMetadata::GetColorspace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 308 · prototype

```
SDR_API TfToken SdrShaderPropertyMetadata::GetColorspace() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781124"></a>

## SdrShaderPropertyMetadata::SetColorspace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 310 · prototype

```
SDR_API void SdrShaderPropertyMetadata::SetColorspace(const TfToken & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-781125"></a>

## SdrShaderPropertyMetadata::ClearColorspace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 312 · prototype

```
SDR_API void SdrShaderPropertyMetadata::ClearColorspace()
```

Реализация для этой записи пока не установлена.

<a id="sym-781126"></a>

## SdrShaderPropertyMetadata::_EncodeLegacyMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 323 · prototype

```
SdrTokenMap SdrShaderPropertyMetadata::_EncodeLegacyMetadata() const
```

Комментарий исходника

```
Deprecated function for legacy metadata support.

Unnamed metadata with non-string values are not returned in
the legacy map.
```

<a id="sym-781127"></a>

## SdrShaderPropertyMetadata::_LegacyCtorFromInitializer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderPropertyMetadata.h, строка 326 · function

```
SdrTokenMap SdrShaderPropertyMetadata::_LegacyCtorFromInitializer(std::initializer_list<std::pair<TfToken,std::string>> f)
```

AST · строки 326–330

```
329 Возвращает SdrTokenMap(f.begin(), f.end())
```

<a id="sym-781128"></a>

## UsdAPISchemaBase::UsdAPISchemaBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/apiSchemaBase.h, строка 106 · function

```
UsdAPISchemaBase::UsdAPISchemaBase(const UsdPrim & prim=UsdPrim ())
```

AST · строки 106–109

```
107 Инициализирует — : UsdSchemaBase(prim)
108 Пустое тело функции.
```

<a id="sym-781129"></a>

## UsdAPISchemaBase::UsdAPISchemaBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/apiSchemaBase.h, строка 114 · function

```
UsdAPISchemaBase::UsdAPISchemaBase(const UsdSchemaBase & schemaObj)
```

AST · строки 114–117

```
115 Инициализирует — : UsdSchemaBase(schemaObj)
116 Пустое тело функции.
```

<a id="sym-781130"></a>

## UsdAPISchemaBase::~UsdAPISchemaBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/apiSchemaBase.h, строка 121 · prototype

```
USD_API UsdAPISchemaBase::~UsdAPISchemaBase()
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-781131"></a>

## UsdAPISchemaBase::GetSchemaAttributeNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/apiSchemaBase.h, строка 128 · prototype

```
USD_API const TfTokenVector & UsdAPISchemaBase::GetSchemaAttributeNames(bool includeInherited=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-781132"></a>

## UsdAPISchemaBase::_GetSchemaKind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/apiSchemaBase.h, строка 136 · prototype

```
USD_API UsdSchemaKind UsdAPISchemaBase::_GetSchemaKind() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781133"></a>

## UsdAPISchemaBase::_GetStaticTfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/apiSchemaBase.h, строка 142 · prototype

```
USD_API const TfType & UsdAPISchemaBase::_GetStaticTfType()
```

Реализация для этой записи пока не установлена.

<a id="sym-781134"></a>

## UsdAPISchemaBase::_IsTypedSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/apiSchemaBase.h, строка 144 · prototype

```
bool UsdAPISchemaBase::_IsTypedSchema()
```

Реализация для этой записи пока не установлена.

<a id="sym-781135"></a>

## UsdAPISchemaBase::_GetTfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/apiSchemaBase.h, строка 148 · prototype

```
USD_API const TfType & UsdAPISchemaBase::_GetTfType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781136"></a>

## UsdAPISchemaBase::UsdAPISchemaBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/apiSchemaBase.h, строка 165 · function

```
UsdAPISchemaBase::UsdAPISchemaBase(const UsdPrim & prim,const TfToken & instanceName)
```

AST · строки 165–170

```
167 Инициализирует — : UsdSchemaBase(prim) , _instanceName(instanceName)
169 Пустое тело функции.
```

<a id="sym-781137"></a>

## UsdAPISchemaBase::UsdAPISchemaBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/apiSchemaBase.h, строка 174 · function

```
UsdAPISchemaBase::UsdAPISchemaBase(const UsdSchemaBase & schemaObj,const TfToken & instanceName)
```

AST · строки 174–179

```
176 Инициализирует — : UsdSchemaBase(schemaObj) , _instanceName(instanceName)
178 Пустое тело функции.
```

<a id="sym-781138"></a>

## UsdAPISchemaBase::_GetInstanceName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/apiSchemaBase.h, строка 186 · function

```
const TfToken & UsdAPISchemaBase::_GetInstanceName() const
```

Границы Ctags · строки 186–188

```
187 Возвращает _instanceName
```

<a id="sym-781139"></a>

## UsdAPISchemaBase::_GetMultipleApplyInstanceNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/apiSchemaBase.h, строка 193 · prototype

```
USD_API TfTokenVector UsdAPISchemaBase::_GetMultipleApplyInstanceNames(const UsdPrim & prim,const TfType & schemaType)
```

Реализация для этой записи пока не установлена.

<a id="sym-781140"></a>

## UsdAPISchemaBase::_IsCompatible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/apiSchemaBase.h, строка 210 · prototype

```
USD_API bool UsdAPISchemaBase::_IsCompatible() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781141"></a>

## UsdAttribute::UsdAttribute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 186 · function

```
UsdAttribute::UsdAttribute()
```

AST · строки 186–186

```
186 Инициализирует — : UsdProperty(_Null<UsdAttribute>())
186 Пустое тело функции.
```

<a id="sym-781142"></a>

## UsdAttribute::GetVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 201 · prototype

```
USD_API SdfVariability UsdAttribute::GetVariability() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781143"></a>

## UsdAttribute::SetVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 210 · prototype

```
USD_API bool UsdAttribute::SetVariability(SdfVariability variability) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781144"></a>

## UsdAttribute::GetTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 214 · prototype

```
USD_API SdfValueTypeName UsdAttribute::GetTypeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781145"></a>

## UsdAttribute::SetTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 223 · prototype

```
USD_API bool UsdAttribute::SetTypeName(const SdfValueTypeName & typeName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781146"></a>

## UsdAttribute::GetRoleName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 227 · prototype

```
USD_API TfToken UsdAttribute::GetRoleName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781147"></a>

## UsdAttribute::GetTimeSamples

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 255 · prototype

```
USD_API bool UsdAttribute::GetTimeSamples(std::vector<double> * times) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781148"></a>

## UsdAttribute::GetTimeSamplesInInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 272 · prototype

```
USD_API bool UsdAttribute::GetTimeSamplesInInterval(const GfInterval & interval,std::vector<double> * times) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781149"></a>

## UsdAttribute::GetUnionedTimeSamples

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 294 · prototype

```
USD_API bool UsdAttribute::GetUnionedTimeSamples(const std::vector<UsdAttribute> & attrs,std::vector<double> * times)
```

Реализация для этой записи пока не установлена.

<a id="sym-781150"></a>

## UsdAttribute::GetUnionedTimeSamplesInInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 317 · prototype

```
USD_API bool UsdAttribute::GetUnionedTimeSamplesInInterval(const std::vector<UsdAttribute> & attrs,const GfInterval & interval,std::vector<double> * times)
```

Реализация для этой записи пока не установлена.

<a id="sym-781151"></a>

## UsdAttribute::GetNumTimeSamples

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 332 · prototype

```
USD_API size_t UsdAttribute::GetNumTimeSamples() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781152"></a>

## UsdAttribute::GetBracketingTimeSamples

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 360 · prototype

```
USD_API bool UsdAttribute::GetBracketingTimeSamples(double desiredTime,double * lower,double * upper,bool * hasTimeSamples) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781153"></a>

## UsdAttribute::HasValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 370 · prototype

```
USD_API bool UsdAttribute::HasValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781154"></a>

## UsdAttribute::HasAuthoredValueOpinion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 381 · prototype

```
USD_API bool UsdAttribute::HasAuthoredValueOpinion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781155"></a>

## UsdAttribute::HasAuthoredValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 387 · prototype

```
USD_API bool UsdAttribute::HasAuthoredValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781156"></a>

## UsdAttribute::HasFallbackValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 392 · prototype

```
USD_API bool UsdAttribute::HasFallbackValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781157"></a>

## UsdAttribute::ValueMightBeTimeVarying

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 405 · prototype

```
USD_API bool UsdAttribute::ValueMightBeTimeVarying() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781158"></a>

## UsdAttribute::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 468 · function

```
bool UsdAttribute::Get(T * value,UsdTimeCode time=UsdTimeCode::Default ()) const
```

AST · строки 468–472

```
469 Операция — static_assert(!std::is_const<T>::value, "");
470 Операция — static_assert(SdfValueTypeTraits<T>::IsValueType, "");
471 Возвращает _Get(value, time)
```

<a id="sym-781159"></a>

## UsdAttribute::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 476 · prototype

```
USD_API bool UsdAttribute::Get(VtValue * value,UsdTimeCode time=UsdTimeCode::Default ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781160"></a>

## UsdAttribute::GetFallbackValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 481 · function

```
bool UsdAttribute::GetFallbackValue(T * value) const
```

AST · строки 481–487

```
482 Операция — static_assert(!std::is_const<T>::value);
483 Операция — static_assert(SdfValueTypeTraits<T>::IsValueType);
484 Объявляет — UsdPrimDefinition::Attribute attrDef = _GetStage()->_GetSchemaAttribute(*this);
486 Возвращает attrDef && attrDef.GetFallbackValue<T>(value)
```

<a id="sym-781161"></a>

## UsdAttribute::GetFallbackValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 492 · prototype

```
USD_API bool UsdAttribute::GetFallbackValue(VtValue * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781162"></a>

## UsdAttribute::GetResolveInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 498 · prototype

```
USD_API UsdResolveInfo UsdAttribute::GetResolveInfo(UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781163"></a>

## UsdAttribute::GetResolveInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 513 · prototype

```
USD_API UsdResolveInfo UsdAttribute::GetResolveInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781164"></a>

## UsdAttribute::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 531 · function

```
bool UsdAttribute::Set(const T & value,UsdTimeCode time=UsdTimeCode::Default ()) const
```

AST · строки 531–537

```
532 Операция — static_assert(!std::is_pointer<T>::value, "");
533 Операция — static_assert(SdfValueTypeTraits<T>::IsValueType || std::is_same<T, SdfValueBlock>::value || std::is_same<T, SdfAnimationBlock>::value, "");
536 Возвращает _Set(value, time)
```

<a id="sym-781165"></a>

## UsdAttribute::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 543 · prototype

```
USD_API bool UsdAttribute::Set(const char * value,UsdTimeCode time=UsdTimeCode::Default ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781166"></a>

## UsdAttribute::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 547 · prototype

```
USD_API bool UsdAttribute::Set(const VtValue & value,UsdTimeCode time=UsdTimeCode::Default ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781167"></a>

## UsdAttribute::HasSpline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 552 · prototype

```
USD_API bool UsdAttribute::HasSpline() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781168"></a>

## UsdAttribute::GetSpline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 559 · prototype

```
USD_API TsSpline UsdAttribute::GetSpline() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781169"></a>

## UsdAttribute::SetSpline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 563 · prototype

```
USD_API bool UsdAttribute::SetSpline(const TsSpline & spline)
```

Реализация для этой записи пока не установлена.

<a id="sym-781170"></a>

## UsdAttribute::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 573 · prototype

```
USD_API bool UsdAttribute::Clear() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781171"></a>

## UsdAttribute::ClearAtTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 586 · prototype

```
USD_API bool UsdAttribute::ClearAtTime(UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781172"></a>

## UsdAttribute::ClearDefault

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 590 · prototype

```
USD_API bool UsdAttribute::ClearDefault() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781173"></a>

## UsdAttribute::Block

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 599 · prototype

```
USD_API void UsdAttribute::Block() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781174"></a>

## UsdAttribute::BlockAnimation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 610 · prototype

```
USD_API void UsdAttribute::BlockAnimation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781175"></a>

## UsdAttribute::AddConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 628 · prototype

```
USD_API bool UsdAttribute::AddConnection(const SdfPath & source,UsdListPosition position=UsdListPositionBackOfPrependList) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781176"></a>

## UsdAttribute::RemoveConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 637 · prototype

```
USD_API bool UsdAttribute::RemoveConnection(const SdfPath & source) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781177"></a>

## UsdAttribute::SetConnections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 648 · prototype

```
USD_API bool UsdAttribute::SetConnections(const SdfPathVector & sources) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781178"></a>

## UsdAttribute::ClearConnections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 653 · prototype

```
USD_API bool UsdAttribute::ClearConnections() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781179"></a>

## UsdAttribute::GetConnections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 669 · prototype

```
USD_API bool UsdAttribute::GetConnections(SdfPathVector * sources) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781180"></a>

## UsdAttribute::HasAuthoredConnections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 676 · prototype

```
USD_API bool UsdAttribute::HasAuthoredConnections() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781181"></a>

## UsdAttribute::GetColorSpace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 708 · prototype

```
USD_API TfToken UsdAttribute::GetColorSpace() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781182"></a>

## UsdAttribute::SetColorSpace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 720 · prototype

```
USD_API void UsdAttribute::SetColorSpace(const TfToken & colorSpace) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781183"></a>

## UsdAttribute::HasColorSpace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 725 · prototype

```
USD_API bool UsdAttribute::HasColorSpace() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781184"></a>

## UsdAttribute::ClearColorSpace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 730 · prototype

```
USD_API bool UsdAttribute::ClearColorSpace() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781185"></a>

## UsdAttribute::GetLimits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 782 · prototype

```
USD_API VtDictionary UsdAttribute::GetLimits() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781186"></a>

## UsdAttribute::SetLimits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 799 · prototype

```
USD_API bool UsdAttribute::SetLimits(const VtDictionary & limits) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781187"></a>

## UsdAttribute::HasAuthoredLimits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 803 · prototype

```
USD_API bool UsdAttribute::HasAuthoredLimits() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781188"></a>

## UsdAttribute::ClearLimits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 812 · prototype

```
USD_API bool UsdAttribute::ClearLimits() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781189"></a>

## UsdAttribute::GetSoftLimits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 824 · prototype

```
USD_API UsdAttributeLimits UsdAttribute::GetSoftLimits() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781190"></a>

## UsdAttribute::GetHardLimits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 838 · prototype

```
USD_API UsdAttributeLimits UsdAttribute::GetHardLimits() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781191"></a>

## UsdAttribute::GetLimits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 848 · prototype

```
USD_API UsdAttributeLimits UsdAttribute::GetLimits(const TfToken & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781192"></a>

## UsdAttribute::GetArraySizeConstraint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 874 · prototype

```
USD_API int64_t UsdAttribute::GetArraySizeConstraint() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781193"></a>

## UsdAttribute::SetArraySizeConstraint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 878 · prototype

```
USD_API bool UsdAttribute::SetArraySizeConstraint(int64_t constraint) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781194"></a>

## UsdAttribute::HasAuthoredArraySizeConstraint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 883 · prototype

```
USD_API bool UsdAttribute::HasAuthoredArraySizeConstraint() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781195"></a>

## UsdAttribute::ClearArraySizeConstraint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 888 · prototype

```
USD_API bool UsdAttribute::ClearArraySizeConstraint() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781196"></a>

## UsdAttribute::UsdAttribute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 903 · function

```
UsdAttribute::UsdAttribute(const Usd_PrimDataHandle & prim,const SdfPath & proxyPrimPath,const TfToken & attrName)
```

AST · строки 903–906

```
906 Инициализирует — : UsdProperty(UsdTypeAttribute, prim, proxyPrimPath, attrName)
906 Пустое тело функции.
```

<a id="sym-781197"></a>

## UsdAttribute::UsdAttribute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 908 · function

```
UsdAttribute::UsdAttribute(UsdObjType objType,const Usd_PrimDataHandle & prim,const SdfPath & proxyPrimPath,const TfToken & propName)
```

AST · строки 908–912

```
912 Инициализирует — : UsdProperty(objType, prim, proxyPrimPath, propName)
912 Пустое тело функции.
```

<a id="sym-781198"></a>

## UsdAttribute::_CreateSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 915 · prototype

```
SdfAttributeSpecHandle UsdAttribute::_CreateSpec(const SdfValueTypeName & typeName,bool custom,const SdfVariability & variability) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781199"></a>

## UsdAttribute::_CreateSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 921 · prototype

```
SdfAttributeSpecHandle UsdAttribute::_CreateSpec() const
```

Комментарий исходника

```
Like _CreateSpec(), but fail if this attribute is not built-in and there
isn't already existing scene description to go on rather than stamping
new information.
```

<a id="sym-781200"></a>

## UsdAttribute::_Create

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 923 · prototype

```
bool UsdAttribute::_Create(const SdfValueTypeName & typeName,bool custom,const SdfVariability & variability) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781201"></a>

## UsdAttribute::_Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 927 · prototype

```
bool UsdAttribute::_Get(T * value,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781202"></a>

## UsdAttribute::_Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 930 · prototype

```
bool UsdAttribute::_Set(const T & value,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781203"></a>

## UsdAttribute::_GetPathForAuthoring

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attribute.h, строка 933 · prototype

```
SdfPath UsdAttribute::_GetPathForAuthoring(const SdfPath & path,std::string * whyNot) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781204"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 28 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(UsdLimitsKeys,USD_API,USD_LIMITS_KEYS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-781205"></a>

## UsdAttributeLimits::UsdAttributeLimits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 114 · prototype

```
UsdAttributeLimits::UsdAttributeLimits()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-781206"></a>

## UsdAttributeLimits::UsdAttributeLimits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 119 · prototype

```
USD_API UsdAttributeLimits::UsdAttributeLimits(const UsdAttribute & attr,const TfToken & subDictKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-781207"></a>

## UsdAttributeLimits::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 134 · prototype

```
USD_API bool UsdAttributeLimits::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781208"></a>

## UsdAttributeLimits::GetAttribute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 138 · prototype

```
USD_API UsdAttribute UsdAttributeLimits::GetAttribute() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781209"></a>

## UsdAttributeLimits::GetSubDictKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 142 · prototype

```
USD_API TfToken UsdAttributeLimits::GetSubDictKey() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781210"></a>

## UsdAttributeLimits::HasAuthored

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 155 · prototype

```
USD_API bool UsdAttributeLimits::HasAuthored() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781211"></a>

## UsdAttributeLimits::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 160 · prototype

```
USD_API bool UsdAttributeLimits::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-781212"></a>

## UsdAttributeLimits::HasAuthored

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 165 · prototype

```
USD_API bool UsdAttributeLimits::HasAuthored(const TfToken & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781213"></a>

## UsdAttributeLimits::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 170 · prototype

```
USD_API bool UsdAttributeLimits::Clear(const TfToken & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-781214"></a>

## UsdAttributeLimits::HasAuthoredMinimum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 175 · prototype

```
USD_API bool UsdAttributeLimits::HasAuthoredMinimum() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781215"></a>

## UsdAttributeLimits::ClearMinimum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 180 · prototype

```
USD_API bool UsdAttributeLimits::ClearMinimum()
```

Реализация для этой записи пока не установлена.

<a id="sym-781216"></a>

## UsdAttributeLimits::HasAuthoredMaximum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 185 · prototype

```
USD_API bool UsdAttributeLimits::HasAuthoredMaximum() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781217"></a>

## UsdAttributeLimits::ClearMaximum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 190 · prototype

```
USD_API bool UsdAttributeLimits::ClearMaximum()
```

Реализация для этой записи пока не установлена.

<a id="sym-781218"></a>

## UsdAttributeLimits::ValidationResult::ValidationResult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 206 · prototype

```
UsdAttributeLimits::ValidationResult::ValidationResult()
```

Явное объявление · строки 206–206

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-781219"></a>

## UsdAttributeLimits::ValidationResult::Success

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 209 · function

```
bool UsdAttributeLimits::ValidationResult::Success() const
```

AST · строки 209–211

```
210 Возвращает _success
```

<a id="sym-781220"></a>

## UsdAttributeLimits::ValidationResult::GetInvalidValuesDict

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 219 · function

```
const VtDictionary & UsdAttributeLimits::ValidationResult::GetInvalidValuesDict() const
```

Границы Ctags · строки 219–221

```
220 Возвращает _invalidValuesDict
```

<a id="sym-781221"></a>

## UsdAttributeLimits::ValidationResult::GetConformedSubDict

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 231 · function

```
const VtDictionary & UsdAttributeLimits::ValidationResult::GetConformedSubDict() const
```

Границы Ctags · строки 231–233

```
232 Возвращает _conformedSubDict
```

<a id="sym-781222"></a>

## UsdAttributeLimits::ValidationResult::GetErrorString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 239 · prototype

```
USD_API std::string UsdAttributeLimits::ValidationResult::GetErrorString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781223"></a>

## UsdAttributeLimits::ValidationResult::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 244 · function

```
UsdAttributeLimits::ValidationResult::operator bool() const
```

Возвращает результат Success без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 244–246

```
245 Возвращает Success()
```

<a id="sym-781224"></a>

## UsdAttributeLimits::ValidationResult::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 249 · function

```
bool UsdAttributeLimits::ValidationResult::operator ==(const ValidationResult & rhs) const
```

AST · строки 249–255

```
250 Возвращает _success == rhs._success && _invalidValuesDict == rhs._invalidValuesDict && _conformedSubDict == rhs._conformedSubDict && _attrPath == rhs._attrPath && _attrTypeName == rhs._attrTypeName
```

<a id="sym-781225"></a>

## UsdAttributeLimits::ValidationResult::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 258 · function

```
bool UsdAttributeLimits::ValidationResult::operator !=(const ValidationResult & rhs) const
```

AST · строки 258–260

```
259 Возвращает !(*this == rhs)
```

<a id="sym-781226"></a>

## UsdAttributeLimits::ValidationResult::ValidationResult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 264 · function

```
UsdAttributeLimits::ValidationResult::ValidationResult(bool success,const VtDictionary & invalidValuesDict,const VtDictionary & conformedSubDict,const SdfPath & attrPath,const std::string & attrTypeName)
```

AST · строки 264–274

```
270 Инициализирует — : _success(success), _invalidValuesDict(invalidValuesDict), _conformedSubDict(conformedSubDict), _attrPath(attrPath), _attrTypeName(attrTypeName)
274 Пустое тело функции.
```

<a id="sym-781227"></a>

## UsdAttributeLimits::Validate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 292 · prototype

```
USD_API bool UsdAttributeLimits::Validate(const VtDictionary & subDict,ValidationResult * result=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781228"></a>

## UsdAttributeLimits::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 302 · prototype

```
USD_API bool UsdAttributeLimits::Set(const VtDictionary & subDict)
```

Реализация для этой записи пока не установлена.

<a id="sym-781229"></a>

## UsdAttributeLimits::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 317 · prototype

```
std::optional<T> UsdAttributeLimits::Get(const TfToken & key) const
```

[Разбор связанной реализации](symbols-0782.md#sym-781248)

Комментарий исходника

```
Return the value encoded under \p key in the limits sub-dictionary.
Return an empty \c std::optional if no authored or fallback
value is present, or if the template type \c T does not match the type
of the stored value.
```

<a id="sym-781230"></a>

## UsdAttributeLimits::GetOr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 323 · prototype

```
T UsdAttributeLimits::GetOr(const TfToken & key,const T & defaultValue) const
```

[Разбор связанной реализации](symbols-0782.md#sym-781249)

Комментарий исходника

```
Return the value encoded under \p key in the limits sub-dictionary.
Return \p defaultValue if no authored or fallback value is present, or
if the template type \c T does not match the type of the stored value.
```

<a id="sym-781231"></a>

## UsdAttributeLimits::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 328 · prototype

```
bool UsdAttributeLimits::Set(const TfToken & key,const T & value)
```

[Разбор связанной реализации](symbols-0782.md#sym-781250)

Комментарий исходника

```
Set the value encoded under \p key in the limits sub-dictionary to
\p value. Return \c true if successful.
```

<a id="sym-781232"></a>

## UsdAttributeLimits::GetMinimum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 334 · prototype

```
std::optional<T> UsdAttributeLimits::GetMinimum() const
```

[Разбор связанной реализации](symbols-0782.md#sym-781251)

Комментарий исходника

```
Return the minimum value from the limits sub-dictionary. Return an
empty \c std::optional if no authored or fallback value is present, or
if the template type \c T does not match the type of the stored value.
```

<a id="sym-781233"></a>

## UsdAttributeLimits::GetMinimumOr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 340 · prototype

```
T UsdAttributeLimits::GetMinimumOr(const T & defaultValue) const
```

[Разбор связанной реализации](symbols-0782.md#sym-781252)

Комментарий исходника

```
Return the minimum value from the limits sub-dictionary. Return
\p defaultValue if no authored or fallback value is present, or
if the template type \c T does not match the type of the stored value.
```

<a id="sym-781234"></a>

## UsdAttributeLimits::SetMinimum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 347 · prototype

```
bool UsdAttributeLimits::SetMinimum(const T & value)
```

[Разбор связанной реализации](symbols-0782.md#sym-781253)

Комментарий исходника

```
Set the minimum value in the limits sub-dictionary. Return \c true if
successful.

The type of \p value must match the attribute's value type.
```

<a id="sym-781235"></a>

## UsdAttributeLimits::GetMaximum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 353 · prototype

```
std::optional<T> UsdAttributeLimits::GetMaximum() const
```

[Разбор связанной реализации](symbols-0782.md#sym-781254)

Комментарий исходника

```
Return the maximum value from the limits sub-dictionary. Return an
empty \c std::optional if no authored or fallback value is present, or
if the template type \c T does not match the type of the stored value.
```

<a id="sym-781236"></a>

## UsdAttributeLimits::GetMaximumOr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 359 · prototype

```
T UsdAttributeLimits::GetMaximumOr(const T & defaultValue) const
```

[Разбор связанной реализации](symbols-0782.md#sym-781255)

Комментарий исходника

```
Return the maximum value from the limits sub-dictionary. Return
\p defaultValue if no authored or fallback value is present, or if
the template type \c T does not match the type of the stored value.
```

<a id="sym-781237"></a>

## UsdAttributeLimits::SetMaximum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 366 · prototype

```
bool UsdAttributeLimits::SetMaximum(const T & value)
```

[Разбор связанной реализации](symbols-0782.md#sym-781256)

Комментарий исходника

```
Set the maximum value in the limits sub-dictionary. Return \c true if
successful.

The type of \p value must match the attribute's value type.
```

<a id="sym-781238"></a>

## UsdAttributeLimits::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 378 · prototype

```
USD_API VtValue UsdAttributeLimits::Get(const TfToken & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781239"></a>

## UsdAttributeLimits::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 382 · prototype

```
USD_API bool UsdAttributeLimits::Set(const TfToken & key,const VtValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-781240"></a>

## UsdAttributeLimits::GetMinimum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 386 · prototype

```
USD_API VtValue UsdAttributeLimits::GetMinimum() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781241"></a>

## UsdAttributeLimits::SetMinimum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 390 · prototype

```
USD_API bool UsdAttributeLimits::SetMinimum(const VtValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-781242"></a>

## UsdAttributeLimits::GetMaximum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 394 · prototype

```
USD_API VtValue UsdAttributeLimits::GetMaximum() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781243"></a>

## UsdAttributeLimits::SetMaximum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 398 · prototype

```
USD_API bool UsdAttributeLimits::SetMaximum(const VtValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-781244"></a>

## UsdAttributeLimits::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 405 · function

```
UsdAttributeLimits::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 405–407

```
406 Возвращает IsValid()
```

<a id="sym-781245"></a>

## UsdAttributeLimits::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 410 · function

```
bool UsdAttributeLimits::operator ==(const UsdAttributeLimits & rhs) const
```

AST · строки 410–412

```
411 Возвращает _attr == rhs._attr && _subDictKey == rhs._subDictKey
```

<a id="sym-781246"></a>

## UsdAttributeLimits::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 415 · function

```
bool UsdAttributeLimits::operator !=(const UsdAttributeLimits & rhs) const
```

AST · строки 415–417

```
416 Возвращает !(*this == rhs)
```

<a id="sym-781247"></a>

## UsdAttributeLimits::_MakeKeyPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 421 · prototype

```
USD_API TfToken UsdAttributeLimits::_MakeKeyPath(const TfToken &,const TfToken &)
```

Реализация для этой записи пока не установлена.

<a id="sym-781248"></a>

## UsdAttributeLimits::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 430 · function

```
std::optional<T> UsdAttributeLimits::Get(const TfToken & key) const
```

AST · строки 430–444

```
432 Если (!IsValid() || key.IsEmpty())
433   Возвращает {}
436 Объявляет — T value;
437 Если (_attr.GetMetadataByDictKey( SdfFieldKeys->Limits, _MakeKeyPath(_subDictKey, key), &value))
441   Возвращает value
443 Возвращает {}
```

<a id="sym-781249"></a>

## UsdAttributeLimits::GetOr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 448 · function

```
T UsdAttributeLimits::GetOr(const TfToken & key,const T & defaultValue) const
```

AST · строки 448–464

```
452 Если (!IsValid() || key.IsEmpty())
453   Возвращает defaultValue
456 Объявляет — T value;
457 Если (_attr.GetMetadataByDictKey( SdfFieldKeys->Limits, _MakeKeyPath(_subDictKey, key), &value))
461   Возвращает value
463 Возвращает defaultValue
```

<a id="sym-781250"></a>

## UsdAttributeLimits::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 468 · function

```
bool UsdAttributeLimits::Set(const TfToken & key,const T & value)
```

AST · строки 468–473

```
472 Возвращает Set(key, VtValue(value))
```

<a id="sym-781251"></a>

## UsdAttributeLimits::GetMinimum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 477 · function

```
std::optional<T> UsdAttributeLimits::GetMinimum() const
```

AST · строки 477–480

```
479 Возвращает Get<T>(UsdLimitsKeys->Minimum)
```

<a id="sym-781252"></a>

## UsdAttributeLimits::GetMinimumOr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 484 · function

```
T UsdAttributeLimits::GetMinimumOr(const T & defaultValue) const
```

AST · строки 484–487

```
486 Возвращает GetOr<T>(UsdLimitsKeys->Minimum, defaultValue)
```

<a id="sym-781253"></a>

## UsdAttributeLimits::SetMinimum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 491 · function

```
bool UsdAttributeLimits::SetMinimum(const T & value)
```

Возвращает результат Set с аргументами UsdLimitsKeys->Minimum, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 491–494

```
493 Возвращает Set(UsdLimitsKeys->Minimum, value)
```

<a id="sym-781254"></a>

## UsdAttributeLimits::GetMaximum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 498 · function

```
std::optional<T> UsdAttributeLimits::GetMaximum() const
```

AST · строки 498–501

```
500 Возвращает Get<T>(UsdLimitsKeys->Maximum)
```

<a id="sym-781255"></a>

## UsdAttributeLimits::GetMaximumOr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 505 · function

```
T UsdAttributeLimits::GetMaximumOr(const T & defaultValue) const
```

AST · строки 505–508

```
507 Возвращает GetOr<T>(UsdLimitsKeys->Maximum, defaultValue)
```

<a id="sym-781256"></a>

## UsdAttributeLimits::SetMaximum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeLimits.h, строка 512 · function

```
bool UsdAttributeLimits::SetMaximum(const T & value)
```

Возвращает результат Set с аргументами UsdLimitsKeys->Maximum, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 512–515

```
514 Возвращает Set(UsdLimitsKeys->Maximum, value)
```

<a id="sym-781257"></a>

## UsdAttributeQuery::UsdAttributeQuery

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 65 · prototype

```
USD_API UsdAttributeQuery::UsdAttributeQuery()
```

Реализация для этой записи пока не установлена.

<a id="sym-781258"></a>

## UsdAttributeQuery::UsdAttributeQuery

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 69 · prototype

```
USD_API UsdAttributeQuery::UsdAttributeQuery(const UsdAttributeQuery & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-781259"></a>

## UsdAttributeQuery::UsdAttributeQuery

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 73 · prototype

```
USD_API UsdAttributeQuery::UsdAttributeQuery(UsdAttributeQuery && other)
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-781260"></a>

## UsdAttributeQuery::UsdAttributeQuery

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 77 · prototype

```
USD_API UsdAttributeQuery::UsdAttributeQuery(const UsdAttribute & attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-781261"></a>

## UsdAttributeQuery::UsdAttributeQuery

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 82 · prototype

```
USD_API UsdAttributeQuery::UsdAttributeQuery(const UsdPrim & prim,const TfToken & attrName)
```

Реализация для этой записи пока не установлена.

<a id="sym-781262"></a>

## UsdAttributeQuery::UsdAttributeQuery

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 90 · prototype

```
USD_API UsdAttributeQuery::UsdAttributeQuery(const UsdAttribute & attr,const UsdResolveTarget & resolveTarget)
```

Реализация для этой записи пока не установлена.

<a id="sym-781263"></a>

## UsdAttributeQuery::CreateQueries

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 97 · prototype

```
USD_API std::vector<UsdAttributeQuery> UsdAttributeQuery::CreateQueries(const UsdPrim & prim,const TfTokenVector & attrNames)
```

Реализация для этой записи пока не установлена.

<a id="sym-781264"></a>

## UsdAttributeQuery::GetAttribute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 108 · prototype

```
USD_API const UsdAttribute & UsdAttributeQuery::GetAttribute() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781265"></a>

## UsdAttributeQuery::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 112 · function

```
bool UsdAttributeQuery::IsValid() const
```

AST · строки 112–114

```
113 Возвращает GetAttribute().IsValid()
```

<a id="sym-781266"></a>

## UsdAttributeQuery::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 118 · function

```
UsdAttributeQuery::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 118–120

```
119 Возвращает IsValid()
```

<a id="sym-781267"></a>

## UsdAttributeQuery::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 124 · prototype

```
USD_API UsdAttributeQuery & UsdAttributeQuery::operator =(const UsdAttributeQuery & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-781268"></a>

## UsdAttributeQuery::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 128 · prototype

```
USD_API UsdAttributeQuery & UsdAttributeQuery::operator =(UsdAttributeQuery && other)
```

Явное объявление · строки 128–128

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-781269"></a>

## UsdAttributeQuery::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 143 · function

```
bool UsdAttributeQuery::Get(T * value,UsdTimeCode time=UsdTimeCode::Default ()) const
```

AST · строки 143–147

```
144 Операция — static_assert(SdfValueTypeTraits<T>::IsValueType, "T must be an SdfValueType.");
146 Возвращает _Get(value, time)
```

<a id="sym-781270"></a>

## UsdAttributeQuery::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 151 · prototype

```
USD_API bool UsdAttributeQuery::Get(VtValue * value,UsdTimeCode time=UsdTimeCode::Default ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781271"></a>

## UsdAttributeQuery::GetTimeSamples

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 160 · prototype

```
USD_API bool UsdAttributeQuery::GetTimeSamples(std::vector<double> * times) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781272"></a>

## UsdAttributeQuery::GetSpline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 167 · prototype

```
USD_API TsSpline UsdAttributeQuery::GetSpline() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781273"></a>

## UsdAttributeQuery::GetTimeSamplesInInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 174 · prototype

```
USD_API bool UsdAttributeQuery::GetTimeSamplesInInterval(const GfInterval & interval,std::vector<double> * times) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781274"></a>

## UsdAttributeQuery::GetUnionedTimeSamples

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 190 · prototype

```
USD_API bool UsdAttributeQuery::GetUnionedTimeSamples(const std::vector<UsdAttributeQuery> & attrQueries,std::vector<double> * times)
```

Реализация для этой записи пока не установлена.

<a id="sym-781275"></a>

## UsdAttributeQuery::GetUnionedTimeSamplesInInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 206 · prototype

```
USD_API bool UsdAttributeQuery::GetUnionedTimeSamplesInInterval(const std::vector<UsdAttributeQuery> & attrQueries,const GfInterval & interval,std::vector<double> * times)
```

Реализация для этой записи пока не установлена.

<a id="sym-781276"></a>

## UsdAttributeQuery::GetNumTimeSamples

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 215 · prototype

```
USD_API size_t UsdAttributeQuery::GetNumTimeSamples() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781277"></a>

## UsdAttributeQuery::GetBracketingTimeSamples

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 222 · prototype

```
USD_API bool UsdAttributeQuery::GetBracketingTimeSamples(double desiredTime,double * lower,double * upper,bool * hasTimeSamples) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781278"></a>

## UsdAttributeQuery::HasValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 233 · prototype

```
USD_API bool UsdAttributeQuery::HasValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781279"></a>

## UsdAttributeQuery::HasSpline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 242 · prototype

```
USD_API bool UsdAttributeQuery::HasSpline() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781280"></a>

## UsdAttributeQuery::HasAuthoredValueOpinion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 254 · prototype

```
USD_API bool UsdAttributeQuery::HasAuthoredValueOpinion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781281"></a>

## UsdAttributeQuery::HasAuthoredValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 261 · prototype

```
USD_API bool UsdAttributeQuery::HasAuthoredValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781282"></a>

## UsdAttributeQuery::HasFallbackValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 268 · prototype

```
USD_API bool UsdAttributeQuery::HasFallbackValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781283"></a>

## UsdAttributeQuery::GetFallbackValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 275 · function

```
bool UsdAttributeQuery::GetFallbackValue(T * value) const
```

AST · строки 275–277

```
276 Возвращает _attr.GetFallbackValue<T>(value)
```

<a id="sym-781284"></a>

## UsdAttributeQuery::GetFallbackValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 284 · prototype

```
USD_API bool UsdAttributeQuery::GetFallbackValue(VtValue * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781285"></a>

## UsdAttributeQuery::ValueMightBeTimeVarying

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 291 · prototype

```
USD_API bool UsdAttributeQuery::ValueMightBeTimeVarying() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781286"></a>

## UsdAttributeQuery::_Initialize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 296 · prototype

```
void UsdAttributeQuery::_Initialize()
```

Реализация для этой записи пока не установлена.

<a id="sym-781287"></a>

## UsdAttributeQuery::_Initialize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 298 · prototype

```
void UsdAttributeQuery::_Initialize(const UsdResolveTarget & resolveTarget)
```

Реализация для этой записи пока не установлена.

<a id="sym-781288"></a>

## UsdAttributeQuery::_Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/attributeQuery.h, строка 302 · prototype

```
USD_API bool UsdAttributeQuery::_Get(T * value,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781289"></a>

## UsdClipsAPI::UsdClipsAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 100 · function

```
UsdClipsAPI::UsdClipsAPI(const UsdPrim & prim=UsdPrim ())
```

AST · строки 100–103

```
101 Инициализирует — : UsdAPISchemaBase(prim)
102 Пустое тело функции.
```

<a id="sym-781290"></a>

## UsdClipsAPI::UsdClipsAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 108 · function

```
UsdClipsAPI::UsdClipsAPI(const UsdSchemaBase & schemaObj)
```

AST · строки 108–111

```
109 Инициализирует — : UsdAPISchemaBase(schemaObj)
110 Пустое тело функции.
```

<a id="sym-781291"></a>

## UsdClipsAPI::~UsdClipsAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 115 · prototype

```
USD_API UsdClipsAPI::~UsdClipsAPI()
```

Реализация для этой записи пока не установлена.

<a id="sym-781292"></a>

## UsdClipsAPI::GetSchemaAttributeNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 122 · prototype

```
USD_API const TfTokenVector & UsdClipsAPI::GetSchemaAttributeNames(bool includeInherited=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-781293"></a>

## UsdClipsAPI::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 135 · prototype

```
USD_API UsdClipsAPI UsdClipsAPI::Get(const UsdStagePtr & stage,const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-781294"></a>

## UsdClipsAPI::_GetSchemaKind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 143 · prototype

```
USD_API UsdSchemaKind UsdClipsAPI::_GetSchemaKind() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781295"></a>

## UsdClipsAPI::_GetStaticTfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 149 · prototype

```
USD_API const TfType & UsdClipsAPI::_GetStaticTfType()
```

Реализация для этой записи пока не установлена.

<a id="sym-781296"></a>

## UsdClipsAPI::_IsTypedSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 151 · prototype

```
bool UsdClipsAPI::_IsTypedSchema()
```

Реализация для этой записи пока не установлена.

<a id="sym-781297"></a>

## UsdClipsAPI::_GetTfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 155 · prototype

```
USD_API const TfType & UsdClipsAPI::_GetTfType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781298"></a>

## UsdClipsAPI::GetClips

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 190 · prototype

```
USD_API bool UsdClipsAPI::GetClips(VtDictionary * clips) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781299"></a>

## UsdClipsAPI::SetClips

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 195 · prototype

```
USD_API bool UsdClipsAPI::SetClips(const VtDictionary & clips)
```

Реализация для этой записи пока не установлена.

<a id="sym-781300"></a>

## UsdClipsAPI::GetClipSets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 213 · prototype

```
USD_API bool UsdClipsAPI::GetClipSets(SdfStringListOp * clipSets) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781301"></a>

## UsdClipsAPI::SetClipSets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 218 · prototype

```
USD_API bool UsdClipsAPI::SetClipSets(const SdfStringListOp & clipSets)
```

Реализация для этой записи пока не установлена.

<a id="sym-781302"></a>

## UsdClipsAPI::ComputeClipAssetPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 230 · prototype

```
USD_API VtArray<SdfAssetPath> UsdClipsAPI::ComputeClipAssetPaths(const std::string & clipSet) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781303"></a>

## UsdClipsAPI::ComputeClipAssetPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 235 · prototype

```
USD_API VtArray<SdfAssetPath> UsdClipsAPI::ComputeClipAssetPaths() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781304"></a>

## UsdClipsAPI::GetClipAssetPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 241 · prototype

```
USD_API bool UsdClipsAPI::GetClipAssetPaths(VtArray<SdfAssetPath> * assetPaths,const std::string & clipSet) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781305"></a>

## UsdClipsAPI::GetClipAssetPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 247 · prototype

```
USD_API bool UsdClipsAPI::GetClipAssetPaths(VtArray<SdfAssetPath> * assetPaths) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781306"></a>

## UsdClipsAPI::SetClipAssetPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 252 · prototype

```
USD_API bool UsdClipsAPI::SetClipAssetPaths(const VtArray<SdfAssetPath> & assetPaths,const std::string & clipSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-781307"></a>

## UsdClipsAPI::SetClipAssetPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 258 · prototype

```
USD_API bool UsdClipsAPI::SetClipAssetPaths(const VtArray<SdfAssetPath> & assetPaths)
```

Реализация для этой записи пока не установлена.

<a id="sym-781308"></a>

## UsdClipsAPI::GetClipPrimPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 270 · prototype

```
USD_API bool UsdClipsAPI::GetClipPrimPath(std::string * primPath,const std::string & clipSet) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781309"></a>

## UsdClipsAPI::GetClipPrimPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 276 · prototype

```
USD_API bool UsdClipsAPI::GetClipPrimPath(std::string * primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781310"></a>

## UsdClipsAPI::SetClipPrimPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 281 · prototype

```
USD_API bool UsdClipsAPI::SetClipPrimPath(const std::string & primPath,const std::string & clipSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-781311"></a>

## UsdClipsAPI::SetClipPrimPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 287 · prototype

```
USD_API bool UsdClipsAPI::SetClipPrimPath(const std::string & primPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-781312"></a>

## UsdClipsAPI::GetClipActive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 295 · prototype

```
USD_API bool UsdClipsAPI::GetClipActive(VtVec2dArray * activeClips,const std::string & clipSet) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781313"></a>

## UsdClipsAPI::GetClipActive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 301 · prototype

```
USD_API bool UsdClipsAPI::GetClipActive(VtVec2dArray * activeClips) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781314"></a>

## UsdClipsAPI::SetClipActive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 306 · prototype

```
USD_API bool UsdClipsAPI::SetClipActive(const VtVec2dArray & activeClips,const std::string & clipSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-781315"></a>

## UsdClipsAPI::SetClipActive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 312 · prototype

```
USD_API bool UsdClipsAPI::SetClipActive(const VtVec2dArray & activeClips)
```

Реализация для этой записи пока не установлена.

<a id="sym-781316"></a>

## UsdClipsAPI::GetClipTimes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 325 · prototype

```
USD_API bool UsdClipsAPI::GetClipTimes(VtVec2dArray * clipTimes,const std::string & clipSet) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781317"></a>

## UsdClipsAPI::GetClipTimes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 331 · prototype

```
USD_API bool UsdClipsAPI::GetClipTimes(VtVec2dArray * clipTimes) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781318"></a>

## UsdClipsAPI::SetClipTimes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 336 · prototype

```
USD_API bool UsdClipsAPI::SetClipTimes(const VtVec2dArray & clipTimes,const std::string & clipSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-781319"></a>

## UsdClipsAPI::SetClipTimes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 342 · prototype

```
USD_API bool UsdClipsAPI::SetClipTimes(const VtVec2dArray & clipTimes)
```

Реализация для этой записи пока не установлена.

<a id="sym-781320"></a>

## UsdClipsAPI::GetClipManifestAssetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 356 · prototype

```
USD_API bool UsdClipsAPI::GetClipManifestAssetPath(SdfAssetPath * manifestAssetPath,const std::string & clipSet) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781321"></a>

## UsdClipsAPI::GetClipManifestAssetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 362 · prototype

```
USD_API bool UsdClipsAPI::GetClipManifestAssetPath(SdfAssetPath * manifestAssetPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781322"></a>

## UsdClipsAPI::SetClipManifestAssetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 367 · prototype

```
USD_API bool UsdClipsAPI::SetClipManifestAssetPath(const SdfAssetPath & manifestAssetPath,const std::string & clipSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-781323"></a>

## UsdClipsAPI::SetClipManifestAssetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 373 · prototype

```
USD_API bool UsdClipsAPI::SetClipManifestAssetPath(const SdfAssetPath & manifestAssetPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-781324"></a>

## UsdClipsAPI::GenerateClipManifest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 389 · prototype

```
USD_API SdfLayerRefPtr UsdClipsAPI::GenerateClipManifest(const std::string & clipSet,bool writeBlocksForClipsWithMissingValues=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781325"></a>

## UsdClipsAPI::GenerateClipManifest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 397 · prototype

```
USD_API SdfLayerRefPtr UsdClipsAPI::GenerateClipManifest(bool writeBlocksForClipsWithMissingValues=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781326"></a>

## UsdClipsAPI::GenerateClipManifestFromLayers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 408 · prototype

```
USD_API SdfLayerRefPtr UsdClipsAPI::GenerateClipManifestFromLayers(const SdfLayerHandleVector & clipLayers,const SdfPath & clipPrimPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-781327"></a>

## UsdClipsAPI::GetInterpolateMissingClipValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 419 · prototype

```
USD_API bool UsdClipsAPI::GetInterpolateMissingClipValues(bool * interpolate,const std::string & clipSet) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781328"></a>

## UsdClipsAPI::GetInterpolateMissingClipValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 425 · prototype

```
USD_API bool UsdClipsAPI::GetInterpolateMissingClipValues(bool * interpolate) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781329"></a>

## UsdClipsAPI::SetInterpolateMissingClipValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 430 · prototype

```
USD_API bool UsdClipsAPI::SetInterpolateMissingClipValues(bool interpolate,const std::string & clipSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-781330"></a>

## UsdClipsAPI::SetInterpolateMissingClipValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 436 · prototype

```
USD_API bool UsdClipsAPI::SetInterpolateMissingClipValues(bool interpolate)
```

Реализация для этой записи пока не установлена.

<a id="sym-781331"></a>

## UsdClipsAPI::GetClipTemplateAssetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 469 · prototype

```
USD_API bool UsdClipsAPI::GetClipTemplateAssetPath(std::string * clipTemplateAssetPath,const std::string & clipSet) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781332"></a>

## UsdClipsAPI::GetClipTemplateAssetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 475 · prototype

```
USD_API bool UsdClipsAPI::GetClipTemplateAssetPath(std::string * clipTemplateAssetPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781333"></a>

## UsdClipsAPI::SetClipTemplateAssetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 480 · prototype

```
USD_API bool UsdClipsAPI::SetClipTemplateAssetPath(const std::string & clipTemplateAssetPath,const std::string & clipSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-781334"></a>

## UsdClipsAPI::SetClipTemplateAssetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 486 · prototype

```
USD_API bool UsdClipsAPI::SetClipTemplateAssetPath(const std::string & clipTemplateAssetPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-781335"></a>

## UsdClipsAPI::GetClipTemplateStride

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 492 · prototype

```
USD_API bool UsdClipsAPI::GetClipTemplateStride(double * clipTemplateStride,const std::string & clipSet) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781336"></a>

## UsdClipsAPI::GetClipTemplateStride

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 498 · prototype

```
USD_API bool UsdClipsAPI::GetClipTemplateStride(double * clipTemplateStride) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781337"></a>

## UsdClipsAPI::SetClipTemplateActiveOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 503 · prototype

```
USD_API bool UsdClipsAPI::SetClipTemplateActiveOffset(const double clipTemplateActiveOffset,const std::string & clipSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-781338"></a>

## UsdClipsAPI::SetClipTemplateActiveOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 510 · prototype

```
USD_API bool UsdClipsAPI::SetClipTemplateActiveOffset(const double clipTemplateActiveOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-781339"></a>

## UsdClipsAPI::GetClipTemplateActiveOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 515 · prototype

```
USD_API bool UsdClipsAPI::GetClipTemplateActiveOffset(double * clipTemplateActiveOffset,const std::string & clipSet) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781340"></a>

## UsdClipsAPI::GetClipTemplateActiveOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 522 · prototype

```
USD_API bool UsdClipsAPI::GetClipTemplateActiveOffset(double * clipTemplateActiveOffset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781341"></a>

## UsdClipsAPI::SetClipTemplateStride

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 527 · prototype

```
USD_API bool UsdClipsAPI::SetClipTemplateStride(const double clipTemplateStride,const std::string & clipSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-781342"></a>

## UsdClipsAPI::SetClipTemplateStride

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 533 · prototype

```
USD_API bool UsdClipsAPI::SetClipTemplateStride(const double clipTemplateStride)
```

Реализация для этой записи пока не установлена.

<a id="sym-781343"></a>

## UsdClipsAPI::GetClipTemplateStartTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 540 · prototype

```
USD_API bool UsdClipsAPI::GetClipTemplateStartTime(double * clipTemplateStartTime,const std::string & clipSet) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781344"></a>

## UsdClipsAPI::GetClipTemplateStartTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 546 · prototype

```
USD_API bool UsdClipsAPI::GetClipTemplateStartTime(double * clipTemplateStartTime) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781345"></a>

## UsdClipsAPI::SetClipTemplateStartTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 551 · prototype

```
USD_API bool UsdClipsAPI::SetClipTemplateStartTime(const double clipTemplateStartTime,const std::string & clipSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-781346"></a>

## UsdClipsAPI::SetClipTemplateStartTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 557 · prototype

```
USD_API bool UsdClipsAPI::SetClipTemplateStartTime(const double clipTemplateStartTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-781347"></a>

## UsdClipsAPI::GetClipTemplateEndTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 564 · prototype

```
USD_API bool UsdClipsAPI::GetClipTemplateEndTime(double * clipTemplateEndTime,const std::string & clipSet) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781348"></a>

## UsdClipsAPI::GetClipTemplateEndTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 570 · prototype

```
USD_API bool UsdClipsAPI::GetClipTemplateEndTime(double * clipTemplateEndTime) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781349"></a>

## UsdClipsAPI::SetClipTemplateEndTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 575 · prototype

```
USD_API bool UsdClipsAPI::SetClipTemplateEndTime(const double clipTemplateEndTime,const std::string & clipSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-781350"></a>

## UsdClipsAPI::SetClipTemplateEndTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 581 · prototype

```
USD_API bool UsdClipsAPI::SetClipTemplateEndTime(const double clipTemplateEndTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-781351"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 621 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(UsdClipsAPIInfoKeys,USD_API,USDCLIPS_INFO_KEYS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

Комментарий исходника

```
\anchor UsdClipsAPIInfoKeys

<b>UsdClipsAPIInfoKeys</b> provides tokens for the various entries
in the clips dictionary. UsdClipsAPI provides named API corresponding
to each of these entries; see documentation on API for expected values.

\sa UsdClipsAPI::GetClips

The keys provided here are:
\li <b>active</b> - see UsdClipsAPI::GetClipActive
\li <b>assetPaths</b> - see UsdClipsAPI::GetClipAssetPaths
\li <b>manifestAssetPath</b> - see UsdClipsAPI::GetClipManifestAssetPath
\li <b>primPath</b> - see UsdClipsAPI::GetClipPrimPath
\li <b>templateAssetPath</b> - see UsdClipsAPI::GetClipTemplateAssetPath
\li <b>templateEndTime</b> - see UsdClipsAPI::GetClipTemplateEndTime
\li <b>templateStartTime</b> - see UsdClipsAPI::GetClipTemplateStartTime
\li <b>templateStride</b> - see UsdClipsAPI::GetClipTemplateStride
\li <b>templateActiveOffset</b> - see UsdClipsAPI::GetClipTemplateActiveOffset
\li <b>times</b> - see UsdClipsAPI::GetClipTimes
\li <b>interpolateMissingClipValues</b> - see UsdClipsAPI::GetInterpolateMissingClipValues
```

<a id="sym-781352"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/clipsAPI.h, строка 635 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(UsdClipsAPISetNames,USD_API,USDCLIPS_SET_NAMES)
```

[Одноимённые определения макроса](macros.md#macro-1864)

Комментарий исходника

```
\anchor UsdClipsAPISetNames

<b>UsdClipsAPISetNames</b> provides tokens for pre-defined clip set
names that may be used with the
\ref Usd_ClipInfo_API "value clip info functions" on UsdClipsAPI.

The tokens are:
\li <b>default_</b> - The default clip set used for API where no clip set is specified.
```

<a id="sym-781353"></a>

## UsdCollectionAPI::UsdCollectionAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 201 · function

```
UsdCollectionAPI::UsdCollectionAPI(const UsdPrim & prim=UsdPrim (),const TfToken & name=TfToken ())
```

AST · строки 201–204

```
203 Инициализирует — : UsdAPISchemaBase(prim, /*instanceName*/ name)
204 Пустое тело функции.
```

<a id="sym-781354"></a>

## UsdCollectionAPI::UsdCollectionAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 210 · function

```
UsdCollectionAPI::UsdCollectionAPI(const UsdSchemaBase & schemaObj,const TfToken & name)
```

AST · строки 210–213

```
212 Инициализирует — : UsdAPISchemaBase(schemaObj, /*instanceName*/ name)
213 Пустое тело функции.
```

<a id="sym-781355"></a>

## UsdCollectionAPI::~UsdCollectionAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 217 · prototype

```
USD_API UsdCollectionAPI::~UsdCollectionAPI()
```

Реализация для этой записи пока не установлена.

<a id="sym-781356"></a>

## UsdCollectionAPI::GetSchemaAttributeNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 224 · prototype

```
USD_API const TfTokenVector & UsdCollectionAPI::GetSchemaAttributeNames(bool includeInherited=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-781357"></a>

## UsdCollectionAPI::GetSchemaAttributeNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 233 · prototype

```
USD_API TfTokenVector UsdCollectionAPI::GetSchemaAttributeNames(bool includeInherited,const TfToken & instanceName)
```

Реализация для этой записи пока не установлена.

<a id="sym-781358"></a>

## UsdCollectionAPI::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 236 · function

```
TfToken UsdCollectionAPI::GetName() const
```

Возвращает результат _GetInstanceName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–238

```
237 Возвращает _GetInstanceName()
```

<a id="sym-781359"></a>

## UsdCollectionAPI::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 256 · prototype

```
USD_API UsdCollectionAPI UsdCollectionAPI::Get(const UsdStagePtr & stage,const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-781360"></a>

## UsdCollectionAPI::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 262 · prototype

```
USD_API UsdCollectionAPI UsdCollectionAPI::Get(const UsdPrim & prim,const TfToken & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-781361"></a>

## UsdCollectionAPI::GetAll

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 268 · prototype

```
USD_API std::vector<UsdCollectionAPI> UsdCollectionAPI::GetAll(const UsdPrim & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-781362"></a>

## UsdCollectionAPI::IsSchemaPropertyBaseName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 274 · prototype

```
USD_API bool UsdCollectionAPI::IsSchemaPropertyBaseName(const TfToken & baseName)
```

Реализация для этой записи пока не установлена.

<a id="sym-781363"></a>

## UsdCollectionAPI::IsCollectionAPIPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 281 · prototype

```
USD_API bool UsdCollectionAPI::IsCollectionAPIPath(const SdfPath & path,TfToken * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-781364"></a>

## UsdCollectionAPI::CanApply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 301 · prototype

```
USD_API bool UsdCollectionAPI::CanApply(const UsdPrim & prim,const TfToken & name,std::string * whyNot=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-781365"></a>

## UsdCollectionAPI::Apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 325 · prototype

```
USD_API UsdCollectionAPI UsdCollectionAPI::Apply(const UsdPrim & prim,const TfToken & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-781366"></a>

## UsdCollectionAPI::_GetSchemaKind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 332 · prototype

```
USD_API UsdSchemaKind UsdCollectionAPI::_GetSchemaKind() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781367"></a>

## UsdCollectionAPI::_GetStaticTfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 338 · prototype

```
USD_API const TfType & UsdCollectionAPI::_GetStaticTfType()
```

Реализация для этой записи пока не установлена.

<a id="sym-781368"></a>

## UsdCollectionAPI::_IsTypedSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 340 · prototype

```
bool UsdCollectionAPI::_IsTypedSchema()
```

Реализация для этой записи пока не установлена.

<a id="sym-781369"></a>

## UsdCollectionAPI::_GetTfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 344 · prototype

```
USD_API const TfType & UsdCollectionAPI::_GetTfType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781370"></a>

## UsdCollectionAPI::GetExpansionRuleAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 361 · prototype

```
USD_API UsdAttribute UsdCollectionAPI::GetExpansionRuleAttr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781371"></a>

## UsdCollectionAPI::CreateExpansionRuleAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 369 · prototype

```
USD_API UsdAttribute UsdCollectionAPI::CreateExpansionRuleAttr(VtValue const & defaultValue=VtValue (),bool writeSparsely=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781372"></a>

## UsdCollectionAPI::GetIncludeRootAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 387 · prototype

```
USD_API UsdAttribute UsdCollectionAPI::GetIncludeRootAttr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781373"></a>

## UsdCollectionAPI::CreateIncludeRootAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 395 · prototype

```
USD_API UsdAttribute UsdCollectionAPI::CreateIncludeRootAttr(VtValue const & defaultValue=VtValue (),bool writeSparsely=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781374"></a>

## UsdCollectionAPI::GetMembershipExpressionAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 411 · prototype

```
USD_API UsdAttribute UsdCollectionAPI::GetMembershipExpressionAttr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781375"></a>

## UsdCollectionAPI::CreateMembershipExpressionAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 419 · prototype

```
USD_API UsdAttribute UsdCollectionAPI::CreateMembershipExpressionAttr(VtValue const & defaultValue=VtValue (),bool writeSparsely=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781376"></a>

## UsdCollectionAPI::GetCollectionAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 439 · prototype

```
USD_API UsdAttribute UsdCollectionAPI::GetCollectionAttr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781377"></a>

## UsdCollectionAPI::CreateCollectionAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 447 · prototype

```
USD_API UsdAttribute UsdCollectionAPI::CreateCollectionAttr(VtValue const & defaultValue=VtValue (),bool writeSparsely=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781378"></a>

## UsdCollectionAPI::GetIncludesRel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 460 · prototype

```
USD_API UsdRelationship UsdCollectionAPI::GetIncludesRel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781379"></a>

## UsdCollectionAPI::CreateIncludesRel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 465 · prototype

```
USD_API UsdRelationship UsdCollectionAPI::CreateIncludesRel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781380"></a>

## UsdCollectionAPI::GetExcludesRel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 485 · prototype

```
USD_API UsdRelationship UsdCollectionAPI::GetExcludesRel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781381"></a>

## UsdCollectionAPI::CreateExcludesRel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 490 · prototype

```
USD_API UsdRelationship UsdCollectionAPI::CreateExcludesRel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781382"></a>

## UsdCollectionAPI::GetCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 508 · prototype

```
USD_API UsdCollectionAPI UsdCollectionAPI::GetCollection(const UsdStagePtr & stage,const SdfPath & collectionPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-781383"></a>

## UsdCollectionAPI::GetCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 514 · prototype

```
USD_API UsdCollectionAPI UsdCollectionAPI::GetCollection(const UsdPrim & prim,const TfToken & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-781384"></a>

## UsdCollectionAPI::GetAllCollections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 520 · prototype

```
USD_API std::vector<UsdCollectionAPI> UsdCollectionAPI::GetAllCollections(const UsdPrim & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-781385"></a>

## UsdCollectionAPI::GetCollectionPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 529 · prototype

```
USD_API SdfPath UsdCollectionAPI::GetCollectionPath() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781386"></a>

## UsdCollectionAPI::GetNamedCollectionPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 536 · prototype

```
USD_API SdfPath UsdCollectionAPI::GetNamedCollectionPath(const UsdPrim & prim,const TfToken & collectionName)
```

Реализация для этой записи пока не установлена.

<a id="sym-781387"></a>

## UsdCollectionAPI::ResolveCompleteMembershipExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 549 · prototype

```
USD_API SdfPathExpression UsdCollectionAPI::ResolveCompleteMembershipExpression() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781388"></a>

## UsdCollectionAPI::ComputeMembershipQuery

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 557 · prototype

```
USD_API UsdCollectionMembershipQuery UsdCollectionAPI::ComputeMembershipQuery() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781389"></a>

## UsdCollectionAPI::ComputeMembershipQuery

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 562 · prototype

```
USD_API void UsdCollectionAPI::ComputeMembershipQuery(UsdCollectionMembershipQuery * query) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781390"></a>

## UsdCollectionAPI::HasNoIncludedPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 580 · prototype

```
USD_API bool UsdCollectionAPI::HasNoIncludedPaths() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781391"></a>

## UsdCollectionAPI::IsInRelationshipsMode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 589 · prototype

```
USD_API bool UsdCollectionAPI::IsInRelationshipsMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781392"></a>

## UsdCollectionAPI::IsInExpressionMode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 595 · function

```
bool UsdCollectionAPI::IsInExpressionMode() const
```

AST · строки 595–597

```
596 Возвращает !IsInRelationshipsMode()
```

<a id="sym-781393"></a>

## UsdCollectionAPI::ComputeIncludedObjects

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 605 · prototype

```
USD_API std::set<UsdObject> UsdCollectionAPI::ComputeIncludedObjects(const UsdCollectionMembershipQuery & query,const UsdStageWeakPtr & stage,const Usd_PrimFlagsPredicate & pred=UsdPrimDefaultPredicate)
```

Реализация для этой записи пока не установлена.

<a id="sym-781394"></a>

## UsdCollectionAPI::ComputeIncludedPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 616 · prototype

```
USD_API SdfPathSet UsdCollectionAPI::ComputeIncludedPaths(const UsdCollectionMembershipQuery & query,const UsdStageWeakPtr & stage,const Usd_PrimFlagsPredicate & pred=UsdPrimDefaultPredicate)
```

Реализация для этой записи пока не установлена.

<a id="sym-781395"></a>

## UsdCollectionAPI::IncludePath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 640 · prototype

```
USD_API bool UsdCollectionAPI::IncludePath(const SdfPath & pathToInclude) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781396"></a>

## UsdCollectionAPI::ExcludePath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 655 · prototype

```
USD_API bool UsdCollectionAPI::ExcludePath(const SdfPath & pathToExclude) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781397"></a>

## UsdCollectionAPI::Validate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 667 · prototype

```
USD_API bool UsdCollectionAPI::Validate(std::string * reason) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781398"></a>

## UsdCollectionAPI::ResetCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 675 · prototype

```
USD_API bool UsdCollectionAPI::ResetCollection() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781399"></a>

## UsdCollectionAPI::BlockCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 683 · prototype

```
USD_API bool UsdCollectionAPI::BlockCollection() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781400"></a>

## UsdCollectionAPI::CanContainPropertyName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 688 · prototype

```
USD_API bool UsdCollectionAPI::CanContainPropertyName(const TfToken & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-781401"></a>

## UsdCollectionAPI::_ComputeMembershipQueryImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 702 · prototype

```
void UsdCollectionAPI::_ComputeMembershipQueryImpl(UsdCollectionMembershipQuery * query,const SdfPathSet & chainedCollectionPaths,bool * foundCircularDependency=nullptr) const
```

Комментарий исходника

```
Helper method for computing the UsdCollectionMembershipQuery object for
a collection.
This makes recursive calls if the collection includes other collections.
\p chainedCollectionPaths is used to pass in the set of all seen and
included collections in the dependency chain and is used to detect
circular dependencies.
If \p foundCircularDependency is not nullptr, it is set to true if a
circular dependency is detected amongst the included collections.
If it is nullptr, a warning is issued when a circular dependency is
detected.
```

<a id="sym-781402"></a>

## UsdCollectionAPI::_ResolveCompleteMembershipExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionAPI.h, строка 711 · prototype

```
SdfPathExpression UsdCollectionAPI::_ResolveCompleteMembershipExpression(bool * foundCircularDependency) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781403"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 33 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(UsdCollectionMembershipQueryTokens,USD_API,USD_COLLECTION_MEMBERSHIP_QUERY_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-781404"></a>

## Usd_CollectionMembershipQueryBase::Usd_CollectionMembershipQueryBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 54 · prototype

```
Usd_CollectionMembershipQueryBase::Usd_CollectionMembershipQueryBase()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-781405"></a>

## Usd_CollectionMembershipQueryBase::Usd_CollectionMembershipQueryBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 59 · prototype

```
Usd_CollectionMembershipQueryBase::Usd_CollectionMembershipQueryBase(const PathExpansionRuleMap & pathExpansionRuleMap,const SdfPathSet & includedCollections)
```

Комментарий исходника

```
Constructor that takes a path expansion rule map.  The map is scanned
for 'excludes' when the Usd_CollectionMembershipQueryBase object is
constructed.
```

<a id="sym-781406"></a>

## Usd_CollectionMembershipQueryBase::Usd_CollectionMembershipQueryBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 64 · prototype

```
Usd_CollectionMembershipQueryBase::Usd_CollectionMembershipQueryBase(PathExpansionRuleMap && pathExpansionRuleMap,SdfPathSet && includedCollections)
```

Комментарий исходника

```
Constructor that takes a path expansion rule map as an rvalue reference
```

<a id="sym-781407"></a>

## Usd_CollectionMembershipQueryBase::Usd_CollectionMembershipQueryBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 70 · prototype

```
Usd_CollectionMembershipQueryBase::Usd_CollectionMembershipQueryBase(const PathExpansionRuleMap & pathExpansionRuleMap,const SdfPathSet & includedCollections,const TfToken & topExpansionRule)
```

Комментарий исходника

```
Constructor that additionally takes an additional expression evaluator
and a top-level expansion rule.
```

<a id="sym-781408"></a>

## Usd_CollectionMembershipQueryBase::Usd_CollectionMembershipQueryBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 77 · prototype

```
Usd_CollectionMembershipQueryBase::Usd_CollectionMembershipQueryBase(PathExpansionRuleMap && pathExpansionRuleMap,SdfPathSet && includedCollections,TfToken const & topExpansionRule)
```

Комментарий исходника

```
Constructor that additionally takes an additional expression evaluator
as an rvalue reference and a top-level expansion rule.
```

<a id="sym-781409"></a>

## Usd_CollectionMembershipQueryBase::HasExcludes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 85 · function

```
bool Usd_CollectionMembershipQueryBase::HasExcludes() const
```

AST · строки 85–87

```
86 Возвращает _hasExcludes
```

<a id="sym-781410"></a>

## Usd_CollectionMembershipQueryBase::GetAsPathExpansionRuleMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 93 · function

```
const PathExpansionRuleMap & Usd_CollectionMembershipQueryBase::GetAsPathExpansionRuleMap() const
```

Границы Ctags · строки 93–95

```
94 Возвращает _pathExpansionRuleMap
```

<a id="sym-781411"></a>

## Usd_CollectionMembershipQueryBase::GetIncludedCollections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 103 · function

```
const SdfPathSet & Usd_CollectionMembershipQueryBase::GetIncludedCollections() const
```

Границы Ctags · строки 103–105

```
104 Возвращает _includedCollections
```

<a id="sym-781412"></a>

## Usd_CollectionMembershipQueryBase::GetTopExpansionRule

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 112 · function

```
TfToken Usd_CollectionMembershipQueryBase::GetTopExpansionRule() const
```

AST · строки 112–114

```
113 Возвращает _topExpansionRule
```

<a id="sym-781413"></a>

## Usd_CollectionMembershipQueryBase::_Hash::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 121 · prototype

```
USD_API size_t Usd_CollectionMembershipQueryBase::_Hash::operator ()(Usd_CollectionMembershipQueryBase const & query) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781414"></a>

## Usd_CollectionMembershipQueryBase::_GetHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 125 · function

```
size_t Usd_CollectionMembershipQueryBase::_GetHash() const
```

AST · строки 125–127

```
126 Возвращает _Hash()(*this)
```

<a id="sym-781415"></a>

## Usd_CollectionMembershipQueryBase::_IsPathIncludedByRuleMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 130 · prototype

```
USD_API bool Usd_CollectionMembershipQueryBase::_IsPathIncludedByRuleMap(const SdfPath & path,TfToken * expansionRule=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781416"></a>

## Usd_CollectionMembershipQueryBase::_IsPathIncludedByRuleMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 134 · prototype

```
USD_API bool Usd_CollectionMembershipQueryBase::_IsPathIncludedByRuleMap(const SdfPath & path,const TfToken & parentExpansionRule,TfToken * expansionRule=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781417"></a>

## Usd_CollectionMembershipQueryBase::_HasEmptyRuleMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 141 · prototype

```
USD_API bool Usd_CollectionMembershipQueryBase::_HasEmptyRuleMap() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781418"></a>

## UsdComputePathExpressionFromCollectionMembershipQueryRuleMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 159 · prototype

```
USD_API SdfPathExpression UsdComputePathExpressionFromCollectionMembershipQueryRuleMap(Usd_CollectionMembershipQueryBase::PathExpansionRuleMap const & ruleMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-781419"></a>

## Usd_CollectionMembershipQuery::IsPathIncluded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 208 · function

```
SdfPredicateFunctionResult Usd_CollectionMembershipQuery::IsPathIncluded(const SdfPath & path,TfToken * expansionRule=nullptr) const
```

AST · строки 208–225

```
211 Если (UsesPathExpansionRuleMap())
212   Возвращает SdfPredicateFunctionResult::MakeVarying( _IsPathIncludedByRuleMap(path, expansionRule))
215 Объявляет — const SdfPredicateFunctionResult res = GetExpressionEvaluator().Match(path);
217 Если (expansionRule)
218   Записывает в *expansionRule значение res ? UsdCollectionMembershipQueryTokens-> IncludedByMembershipExpression : UsdCollectionMembershipQueryTokens-> ExcludedByMembershipExpression
224 Возвращает res
```

<a id="sym-781420"></a>

## Usd_CollectionMembershipQuery::IsPathIncluded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 246 · function

```
SdfPredicateFunctionResult Usd_CollectionMembershipQuery::IsPathIncluded(const SdfPath & path,const TfToken & parentExpansionRule,TfToken * expansionRule=nullptr) const
```

AST · строки 246–265

```
250 Если (UsesPathExpansionRuleMap())
251   Возвращает SdfPredicateFunctionResult::MakeVarying( _IsPathIncludedByRuleMap( path, parentExpansionRule, expansionRule))
255 Объявляет — const SdfPredicateFunctionResult res = GetExpressionEvaluator().Match(path);
257 Если (expansionRule)
258   Записывает в *expansionRule значение res ? UsdCollectionMembershipQueryTokens-> IncludedByMembershipExpression : UsdCollectionMembershipQueryTokens-> ExcludedByMembershipExpression
264 Возвращает res
```

<a id="sym-781421"></a>

## Usd_CollectionMembershipQuery::UsesPathExpansionRuleMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 270 · function

```
bool Usd_CollectionMembershipQuery::UsesPathExpansionRuleMap() const
```

AST · строки 270–272

```
271 Возвращает !_HasEmptyRuleMap()
```

<a id="sym-781422"></a>

## Usd_CollectionMembershipQuery::SetExpressionEvaluator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 275 · function

```
void Usd_CollectionMembershipQuery::SetExpressionEvaluator(ExpressionEvaluator && exprEval)
```

AST · строки 275–277

```
276 Записывает в _exprEval значение std::move(exprEval)
```

<a id="sym-781423"></a>

## Usd_CollectionMembershipQuery::SetExpressionEvaluator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 280 · function

```
void Usd_CollectionMembershipQuery::SetExpressionEvaluator(ExpressionEvaluator const & exprEval)
```

Передаёт управление SetExpressionEvaluator с аргументами ExpressionEvaluator { exprEval } . Сам вызов записан как отдельная инструкция.

AST · строки 280–282

```
281 Вызывает SetExpressionEvaluator(ExpressionEvaluator { exprEval } )
```

<a id="sym-781424"></a>

## Usd_CollectionMembershipQuery::GetExpressionEvaluator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 287 · function

```
ExpressionEvaluator const & Usd_CollectionMembershipQuery::GetExpressionEvaluator() const
```

AST · строки 287–289

```
288 Возвращает _exprEval
```

<a id="sym-781425"></a>

## Usd_CollectionMembershipQuery::HasExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 293 · function

```
bool Usd_CollectionMembershipQuery::HasExpression() const
```

AST · строки 293–295

```
294 Возвращает !_exprEval.IsEmpty()
```

<a id="sym-781426"></a>

## Usd_CollectionMembershipQuery::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 298 · function

```
bool Usd_CollectionMembershipQuery::operator ==(Usd_CollectionMembershipQuery const & rhs) const
```

AST · строки 298–308

```
302 Возвращает _topExpansionRule == rhs._topExpansionRule && _hasExcludes == rhs._hasExcludes && _pathExpansionRuleMap == rhs._pathExpansionRuleMap && _includedCollections == rhs._includedCollections && _exprEval.IsEmpty() == rhs._exprEval.IsEmpty()
307 Операция — ;
```

<a id="sym-781427"></a>

## Usd_CollectionMembershipQuery::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 311 · function

```
bool Usd_CollectionMembershipQuery::operator !=(Usd_CollectionMembershipQuery const & rhs) const
```

AST · строки 311–313

```
312 Возвращает !(*this == rhs)
```

<a id="sym-781428"></a>

## Usd_CollectionMembershipQuery::Hash::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 317 · function

```
size_t Usd_CollectionMembershipQuery::Hash::operator ()(Usd_CollectionMembershipQuery const & query) const
```

AST · строки 317–319

```
318 Возвращает TfHash::Combine(query._GetHash(), query._exprEval.IsEmpty())
```

<a id="sym-781429"></a>

## Usd_CollectionMembershipQuery::GetHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 323 · function

```
size_t Usd_CollectionMembershipQuery::GetHash() const
```

AST · строки 323–325

```
324 Возвращает Hash()(*this)
```

<a id="sym-781430"></a>

## UsdObjectCollectionExpressionEvaluator::PathToObj::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 337 · function

```
UsdObject UsdObjectCollectionExpressionEvaluator::PathToObj::operator ()(SdfPath const & path) const
```

Возвращает результат stage->GetObjectAtPath с аргументами path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–339

```
338 Возвращает stage->GetObjectAtPath(path)
```

<a id="sym-781431"></a>

## UsdObjectCollectionExpressionEvaluator::UsdObjectCollectionExpressionEvaluator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 349 · prototype

```
UsdObjectCollectionExpressionEvaluator::UsdObjectCollectionExpressionEvaluator()
```

Явное объявление · строки 349–349

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-781432"></a>

## UsdObjectCollectionExpressionEvaluator::UsdObjectCollectionExpressionEvaluator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 362 · prototype

```
USD_API UsdObjectCollectionExpressionEvaluator::UsdObjectCollectionExpressionEvaluator(UsdStageWeakPtr const & stage,SdfPathExpression const & expr)
```

Реализация для этой записи пока не установлена.

<a id="sym-781433"></a>

## UsdObjectCollectionExpressionEvaluator::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 367 · function

```
bool UsdObjectCollectionExpressionEvaluator::IsEmpty() const
```

AST · строки 367–369

```
368 Возвращает !_stage || _evaluator.IsEmpty()
```

<a id="sym-781434"></a>

## UsdObjectCollectionExpressionEvaluator::GetStage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 373 · function

```
UsdStageWeakPtr const & UsdObjectCollectionExpressionEvaluator::GetStage() const
```

Границы Ctags · строки 373–373

```
373 Возвращает _stage
```

<a id="sym-781435"></a>

## UsdObjectCollectionExpressionEvaluator::Match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 378 · prototype

```
USD_API SdfPredicateFunctionResult UsdObjectCollectionExpressionEvaluator::Match(SdfPath const & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781436"></a>

## UsdObjectCollectionExpressionEvaluator::Match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 383 · prototype

```
USD_API SdfPredicateFunctionResult UsdObjectCollectionExpressionEvaluator::Match(UsdObject const & object) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781437"></a>

## UsdObjectCollectionExpressionEvaluator::MakeIncrementalSearcher

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 393 · prototype

```
USD_API IncrementalSearcher UsdObjectCollectionExpressionEvaluator::MakeIncrementalSearcher() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781438"></a>

## UsdComputeIncludedObjectsFromCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 409 · prototype

```
USD_API std::set<UsdObject> UsdComputeIncludedObjectsFromCollection(const UsdCollectionMembershipQuery & query,const UsdStageWeakPtr & stage,const Usd_PrimFlagsPredicate & pred=UsdPrimDefaultPredicate)
```

Реализация для этой записи пока не установлена.

<a id="sym-781439"></a>

## UsdComputeIncludedPathsFromCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionMembershipQuery.h, строка 420 · prototype

```
USD_API SdfPathSet UsdComputeIncludedPathsFromCollection(const UsdCollectionMembershipQuery & query,const UsdStageWeakPtr & stage,const Usd_PrimFlagsPredicate & pred=UsdPrimDefaultPredicate)
```

Реализация для этой записи пока не установлена.

<a id="sym-781440"></a>

## UsdGetCollectionPredicateLibrary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/collectionPredicateLibrary.h, строка 78 · prototype

```
USD_API UsdObjectPredicateLibrary const & UsdGetCollectionPredicateLibrary()
```

Реализация для этой записи пока не установлена.

<a id="sym-781441"></a>

## UsdColorSpaceAPI::UsdColorSpaceAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceAPI.h, строка 105 · function

```
UsdColorSpaceAPI::UsdColorSpaceAPI(const UsdPrim & prim=UsdPrim ())
```

AST · строки 105–108

```
106 Инициализирует — : UsdAPISchemaBase(prim)
107 Пустое тело функции.
```

<a id="sym-781442"></a>

## UsdColorSpaceAPI::UsdColorSpaceAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceAPI.h, строка 113 · function

```
UsdColorSpaceAPI::UsdColorSpaceAPI(const UsdSchemaBase & schemaObj)
```

AST · строки 113–116

```
114 Инициализирует — : UsdAPISchemaBase(schemaObj)
115 Пустое тело функции.
```

<a id="sym-781443"></a>

## UsdColorSpaceAPI::~UsdColorSpaceAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceAPI.h, строка 120 · prototype

```
USD_API UsdColorSpaceAPI::~UsdColorSpaceAPI()
```

Реализация для этой записи пока не установлена.

<a id="sym-781444"></a>

## UsdColorSpaceAPI::GetSchemaAttributeNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceAPI.h, строка 127 · prototype

```
USD_API const TfTokenVector & UsdColorSpaceAPI::GetSchemaAttributeNames(bool includeInherited=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-781445"></a>

## UsdColorSpaceAPI::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceAPI.h, строка 140 · prototype

```
USD_API UsdColorSpaceAPI UsdColorSpaceAPI::Get(const UsdStagePtr & stage,const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-781446"></a>

## UsdColorSpaceAPI::CanApply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceAPI.h, строка 161 · prototype

```
USD_API bool UsdColorSpaceAPI::CanApply(const UsdPrim & prim,std::string * whyNot=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-781447"></a>

## UsdColorSpaceAPI::Apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceAPI.h, строка 180 · prototype

```
USD_API UsdColorSpaceAPI UsdColorSpaceAPI::Apply(const UsdPrim & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-781448"></a>

## UsdColorSpaceAPI::_GetSchemaKind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceAPI.h, строка 187 · prototype

```
USD_API UsdSchemaKind UsdColorSpaceAPI::_GetSchemaKind() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781449"></a>

## UsdColorSpaceAPI::_GetStaticTfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceAPI.h, строка 193 · prototype

```
USD_API const TfType & UsdColorSpaceAPI::_GetStaticTfType()
```

Реализация для этой записи пока не установлена.

<a id="sym-781450"></a>

## UsdColorSpaceAPI::_IsTypedSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceAPI.h, строка 195 · prototype

```
bool UsdColorSpaceAPI::_IsTypedSchema()
```

Реализация для этой записи пока не установлена.

<a id="sym-781451"></a>

## UsdColorSpaceAPI::_GetTfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceAPI.h, строка 199 · prototype

```
USD_API const TfType & UsdColorSpaceAPI::_GetTfType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781452"></a>

## UsdColorSpaceAPI::GetColorSpaceNameAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceAPI.h, строка 216 · prototype

```
USD_API UsdAttribute UsdColorSpaceAPI::GetColorSpaceNameAttr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781453"></a>

## UsdColorSpaceAPI::CreateColorSpaceNameAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceAPI.h, строка 224 · prototype

```
USD_API UsdAttribute UsdColorSpaceAPI::CreateColorSpaceNameAttr(VtValue const & defaultValue=VtValue (),bool writeSparsely=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781454"></a>

## UsdColorSpaceAPI::ColorSpaceCache::ColorSpaceCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceAPI.h, строка 246 · prototype

```
UsdColorSpaceAPI::ColorSpaceCache::ColorSpaceCache()
```

Явное объявление · строки 246–246

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-781455"></a>

## UsdColorSpaceAPI::ColorSpaceCache::~ColorSpaceCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceAPI.h, строка 247 · prototype

```
UsdColorSpaceAPI::ColorSpaceCache::~ColorSpaceCache()
```

Явное объявление · строки 247–247

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-781456"></a>

## UsdColorSpaceAPI::ColorSpaceCache::Find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceAPI.h, строка 249 · prototype

```
TfToken UsdColorSpaceAPI::ColorSpaceCache::Find(const SdfPath & prim)
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-781457"></a>

## UsdColorSpaceAPI::ColorSpaceCache::Insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceAPI.h, строка 250 · prototype

```
void UsdColorSpaceAPI::ColorSpaceCache::Insert(const SdfPath & prim,const TfToken & colorSpace)
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-781458"></a>

## UsdColorSpaceAPI::ColorSpaceHashCache::ColorSpaceHashCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceAPI.h, строка 274 · prototype

```
UsdColorSpaceAPI::ColorSpaceHashCache::ColorSpaceHashCache()
```

Явное объявление · строки 274–274

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-781459"></a>

## UsdColorSpaceAPI::ColorSpaceHashCache::~ColorSpaceHashCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceAPI.h, строка 275 · prototype

```
UsdColorSpaceAPI::ColorSpaceHashCache::~ColorSpaceHashCache()
```

Явное объявление · строки 275–275

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-781460"></a>

## UsdColorSpaceAPI::ColorSpaceHashCache::Find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceAPI.h, строка 277 · function

```
TfToken UsdColorSpaceAPI::ColorSpaceHashCache::Find(const SdfPath & prim)
```

AST · строки 277–284

```
278 Объявляет — TfBigRWMutex::ScopedLock lock(_mutex, /*write=*/false);
279 Объявляет — auto it = _cache.find(prim);
280 Если (it != _cache.end())
281   Возвращает it->second
283 Возвращает TfToken()
```

<a id="sym-781461"></a>

## UsdColorSpaceAPI::ColorSpaceHashCache::Insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceAPI.h, строка 286 · function

```
void UsdColorSpaceAPI::ColorSpaceHashCache::Insert(const SdfPath & prim,const TfToken & colorSpace)
```

AST · строки 286–289

```
287 Объявляет — TfBigRWMutex::ScopedLock lock(_mutex);
288 Записывает в _cache[prim] значение colorSpace
```

<a id="sym-781462"></a>

## UsdColorSpaceAPI::ComputeColorSpaceName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceAPI.h, строка 311 · prototype

```
USD_API TfToken UsdColorSpaceAPI::ComputeColorSpaceName(const UsdAttribute & attribute,ColorSpaceCache * cache=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-781463"></a>

## UsdColorSpaceAPI::ComputeColorSpace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceAPI.h, строка 320 · prototype

```
USD_API GfColorSpace UsdColorSpaceAPI::ComputeColorSpace(const UsdAttribute & attribute,ColorSpaceCache * cache=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-781464"></a>

## UsdColorSpaceAPI::ComputeColorSpaceName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceAPI.h, строка 342 · prototype

```
USD_API TfToken UsdColorSpaceAPI::ComputeColorSpaceName(UsdPrim prim,ColorSpaceCache * cache=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-781465"></a>

## UsdColorSpaceAPI::ComputeColorSpace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceAPI.h, строка 351 · prototype

```
USD_API GfColorSpace UsdColorSpaceAPI::ComputeColorSpace(UsdPrim prim,const TfToken & colorSpace,ColorSpaceCache * cache=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-781466"></a>

## UsdColorSpaceAPI::ComputeColorSpace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceAPI.h, строка 360 · prototype

```
USD_API GfColorSpace UsdColorSpaceAPI::ComputeColorSpace(UsdPrim prim,ColorSpaceCache * cache=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-781467"></a>

## UsdColorSpaceAPI::IsValidColorSpaceName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceAPI.h, строка 369 · prototype

```
USD_API bool UsdColorSpaceAPI::IsValidColorSpaceName(UsdPrim prim,const TfToken & colorSpace,ColorSpaceCache * cache=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-781468"></a>

## UsdColorSpaceDefinitionAPI::UsdColorSpaceDefinitionAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 78 · function

```
UsdColorSpaceDefinitionAPI::UsdColorSpaceDefinitionAPI(const UsdPrim & prim=UsdPrim (),const TfToken & name=TfToken ())
```

AST · строки 78–81

```
80 Инициализирует — : UsdAPISchemaBase(prim, /*instanceName*/ name)
81 Пустое тело функции.
```

<a id="sym-781469"></a>

## UsdColorSpaceDefinitionAPI::UsdColorSpaceDefinitionAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 87 · function

```
UsdColorSpaceDefinitionAPI::UsdColorSpaceDefinitionAPI(const UsdSchemaBase & schemaObj,const TfToken & name)
```

AST · строки 87–90

```
89 Инициализирует — : UsdAPISchemaBase(schemaObj, /*instanceName*/ name)
90 Пустое тело функции.
```

<a id="sym-781470"></a>

## UsdColorSpaceDefinitionAPI::~UsdColorSpaceDefinitionAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 94 · prototype

```
USD_API UsdColorSpaceDefinitionAPI::~UsdColorSpaceDefinitionAPI()
```

Реализация для этой записи пока не установлена.

<a id="sym-781471"></a>

## UsdColorSpaceDefinitionAPI::GetSchemaAttributeNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 101 · prototype

```
USD_API const TfTokenVector & UsdColorSpaceDefinitionAPI::GetSchemaAttributeNames(bool includeInherited=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-781472"></a>

## UsdColorSpaceDefinitionAPI::GetSchemaAttributeNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 110 · prototype

```
USD_API TfTokenVector UsdColorSpaceDefinitionAPI::GetSchemaAttributeNames(bool includeInherited,const TfToken & instanceName)
```

Реализация для этой записи пока не установлена.

<a id="sym-781473"></a>

## UsdColorSpaceDefinitionAPI::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 113 · function

```
TfToken UsdColorSpaceDefinitionAPI::GetName() const
```

Возвращает результат _GetInstanceName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–115

```
114 Возвращает _GetInstanceName()
```

<a id="sym-781474"></a>

## UsdColorSpaceDefinitionAPI::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 133 · prototype

```
USD_API UsdColorSpaceDefinitionAPI UsdColorSpaceDefinitionAPI::Get(const UsdStagePtr & stage,const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-781475"></a>

## UsdColorSpaceDefinitionAPI::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 139 · prototype

```
USD_API UsdColorSpaceDefinitionAPI UsdColorSpaceDefinitionAPI::Get(const UsdPrim & prim,const TfToken & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-781476"></a>

## UsdColorSpaceDefinitionAPI::GetAll

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 145 · prototype

```
USD_API std::vector<UsdColorSpaceDefinitionAPI> UsdColorSpaceDefinitionAPI::GetAll(const UsdPrim & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-781477"></a>

## UsdColorSpaceDefinitionAPI::IsSchemaPropertyBaseName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 151 · prototype

```
USD_API bool UsdColorSpaceDefinitionAPI::IsSchemaPropertyBaseName(const TfToken & baseName)
```

Реализация для этой записи пока не установлена.

<a id="sym-781478"></a>

## UsdColorSpaceDefinitionAPI::IsColorSpaceDefinitionAPIPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 158 · prototype

```
USD_API bool UsdColorSpaceDefinitionAPI::IsColorSpaceDefinitionAPIPath(const SdfPath & path,TfToken * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-781479"></a>

## UsdColorSpaceDefinitionAPI::CanApply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 178 · prototype

```
USD_API bool UsdColorSpaceDefinitionAPI::CanApply(const UsdPrim & prim,const TfToken & name,std::string * whyNot=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-781480"></a>

## UsdColorSpaceDefinitionAPI::Apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 202 · prototype

```
USD_API UsdColorSpaceDefinitionAPI UsdColorSpaceDefinitionAPI::Apply(const UsdPrim & prim,const TfToken & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-781481"></a>

## UsdColorSpaceDefinitionAPI::_GetSchemaKind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 209 · prototype

```
USD_API UsdSchemaKind UsdColorSpaceDefinitionAPI::_GetSchemaKind() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781482"></a>

## UsdColorSpaceDefinitionAPI::_GetStaticTfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 215 · prototype

```
USD_API const TfType & UsdColorSpaceDefinitionAPI::_GetStaticTfType()
```

Реализация для этой записи пока не установлена.

<a id="sym-781483"></a>

## UsdColorSpaceDefinitionAPI::_IsTypedSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 217 · prototype

```
bool UsdColorSpaceDefinitionAPI::_IsTypedSchema()
```

Реализация для этой записи пока не установлена.

<a id="sym-781484"></a>

## UsdColorSpaceDefinitionAPI::_GetTfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 221 · prototype

```
USD_API const TfType & UsdColorSpaceDefinitionAPI::_GetTfType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781485"></a>

## UsdColorSpaceDefinitionAPI::GetNameAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 237 · prototype

```
USD_API UsdAttribute UsdColorSpaceDefinitionAPI::GetNameAttr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781486"></a>

## UsdColorSpaceDefinitionAPI::CreateNameAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 245 · prototype

```
USD_API UsdAttribute UsdColorSpaceDefinitionAPI::CreateNameAttr(VtValue const & defaultValue=VtValue (),bool writeSparsely=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781487"></a>

## UsdColorSpaceDefinitionAPI::GetRedChromaAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 259 · prototype

```
USD_API UsdAttribute UsdColorSpaceDefinitionAPI::GetRedChromaAttr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781488"></a>

## UsdColorSpaceDefinitionAPI::CreateRedChromaAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 267 · prototype

```
USD_API UsdAttribute UsdColorSpaceDefinitionAPI::CreateRedChromaAttr(VtValue const & defaultValue=VtValue (),bool writeSparsely=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781489"></a>

## UsdColorSpaceDefinitionAPI::GetGreenChromaAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 281 · prototype

```
USD_API UsdAttribute UsdColorSpaceDefinitionAPI::GetGreenChromaAttr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781490"></a>

## UsdColorSpaceDefinitionAPI::CreateGreenChromaAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 289 · prototype

```
USD_API UsdAttribute UsdColorSpaceDefinitionAPI::CreateGreenChromaAttr(VtValue const & defaultValue=VtValue (),bool writeSparsely=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781491"></a>

## UsdColorSpaceDefinitionAPI::GetBlueChromaAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 303 · prototype

```
USD_API UsdAttribute UsdColorSpaceDefinitionAPI::GetBlueChromaAttr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781492"></a>

## UsdColorSpaceDefinitionAPI::CreateBlueChromaAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 311 · prototype

```
USD_API UsdAttribute UsdColorSpaceDefinitionAPI::CreateBlueChromaAttr(VtValue const & defaultValue=VtValue (),bool writeSparsely=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781493"></a>

## UsdColorSpaceDefinitionAPI::GetWhitePointAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 325 · prototype

```
USD_API UsdAttribute UsdColorSpaceDefinitionAPI::GetWhitePointAttr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781494"></a>

## UsdColorSpaceDefinitionAPI::CreateWhitePointAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 333 · prototype

```
USD_API UsdAttribute UsdColorSpaceDefinitionAPI::CreateWhitePointAttr(VtValue const & defaultValue=VtValue (),bool writeSparsely=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781495"></a>

## UsdColorSpaceDefinitionAPI::GetGammaAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 347 · prototype

```
USD_API UsdAttribute UsdColorSpaceDefinitionAPI::GetGammaAttr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781496"></a>

## UsdColorSpaceDefinitionAPI::CreateGammaAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 355 · prototype

```
USD_API UsdAttribute UsdColorSpaceDefinitionAPI::CreateGammaAttr(VtValue const & defaultValue=VtValue (),bool writeSparsely=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781497"></a>

## UsdColorSpaceDefinitionAPI::GetLinearBiasAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 369 · prototype

```
USD_API UsdAttribute UsdColorSpaceDefinitionAPI::GetLinearBiasAttr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781498"></a>

## UsdColorSpaceDefinitionAPI::CreateLinearBiasAttr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 377 · prototype

```
USD_API UsdAttribute UsdColorSpaceDefinitionAPI::CreateLinearBiasAttr(VtValue const & defaultValue=VtValue (),bool writeSparsely=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781499"></a>

## UsdColorSpaceDefinitionAPI::CreateColorSpaceAttrsWithChroma

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 399 · prototype

```
USD_API void UsdColorSpaceDefinitionAPI::CreateColorSpaceAttrsWithChroma(const GfVec2f & redChroma,const GfVec2f & greenChroma,const GfVec2f & blueChroma,const GfVec2f & whitePoint,float gamma,float linearBias)
```

Реализация для этой записи пока не установлена.

<a id="sym-781500"></a>

## UsdColorSpaceDefinitionAPI::CreateColorSpaceAttrsWithMatrix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 411 · prototype

```
USD_API void UsdColorSpaceDefinitionAPI::CreateColorSpaceAttrsWithMatrix(const GfMatrix3f & rgbToXYZ,float gamma,float linearBias)
```

Реализация для этой записи пока не установлена.

<a id="sym-781501"></a>

## UsdColorSpaceDefinitionAPI::ComputeColorSpaceFromDefinitionAttributes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/colorSpaceDefinitionAPI.h, строка 416 · prototype

```
USD_API GfColorSpace UsdColorSpaceDefinitionAPI::ComputeColorSpaceFromDefinitionAttributes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781502"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/common.h, строка 37 · prototype

```
TF_DECLARE_WEAK_AND_REF_PTRS(UsdStage)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-781503"></a>

## UsdDescribe

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/common.h, строка 42 · prototype

```
USD_API std::string UsdDescribe(const UsdObject &)
```

Реализация для этой записи пока не установлена.

<a id="sym-781504"></a>

## UsdDescribe

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/common.h, строка 45 · prototype

```
USD_API std::string UsdDescribe(const UsdStageRefPtr &)
```

Реализация для этой записи пока не установлена.

<a id="sym-781505"></a>

## UsdDescribe

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/common.h, строка 48 · prototype

```
USD_API std::string UsdDescribe(const UsdStageWeakPtr &)
```

Реализация для этой записи пока не установлена.

<a id="sym-781506"></a>

## UsdDescribe

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/common.h, строка 51 · prototype

```
USD_API std::string UsdDescribe(const UsdStage *)
```

Реализация для этой записи пока не установлена.

<a id="sym-781507"></a>

## UsdDescribe

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/common.h, строка 54 · prototype

```
USD_API std::string UsdDescribe(const UsdStage &)
```

Реализация для этой записи пока не установлена.

<a id="sym-781508"></a>

## UsdDescribe

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/common.h, строка 57 · prototype

```
USD_API std::string UsdDescribe(const UsdStageCache &)
```

Реализация для этой записи пока не установлена.

<a id="sym-781509"></a>

## TF_DEBUG_CODES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/debugCodes.h, строка 16 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DEBUG_CODES(USD_AUTO_APPLY_API_SCHEMAS,USD_CHANGES,USD_CLIPS,USD_COMPOSITION,USD_INSTANCING,USD_PATH_RESOLUTION,USD_PAYLOADS,USD_PRIM_LIFETIMES,USD_SCHEMA_REGISTRATION,USD_STAGE_CACHE,USD_STAGE_LIFETIMES,USD_STAGE_OPEN,USD_STAGE_INSTANTIATION_TIME,USD_VALUE_RESOLUTION,USD_VALIDATE_VARIABILITY)
```

[Одноимённые определения макроса](macros.md#macro-1863)

<a id="sym-781510"></a>

## TF_DECLARE_WEAK_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/editContext.h, строка 21 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_WEAK_PTRS(UsdStage)
```

[Одноимённые определения макроса](macros.md#macro-1867)

<a id="sym-781511"></a>

## UsdEditContext::UsdEditContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/editContext.h, строка 52 · prototype

```
UsdEditContext::UsdEditContext(UsdEditContext const &)
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-781512"></a>

## UsdEditContext::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/editContext.h, строка 53 · prototype

```
UsdEditContext & UsdEditContext::operator =(UsdEditContext const &)
```

Явное объявление · строки 53–53

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-781513"></a>

## UsdEditContext::UsdEditContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/editContext.h, строка 61 · prototype

```
USD_API UsdEditContext::UsdEditContext(const UsdStagePtr & stage)
```

Реализация для этой записи пока не установлена.

<a id="sym-781514"></a>

## UsdEditContext::UsdEditContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/editContext.h, строка 72 · prototype

```
USD_API UsdEditContext::UsdEditContext(const UsdStagePtr & stage,const UsdEditTarget & editTarget)
```

Реализация для этой записи пока не установлена.

<a id="sym-781515"></a>

## UsdEditContext::UsdEditContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/editContext.h, строка 85 · prototype

```
USD_API UsdEditContext::UsdEditContext(const std::pair<UsdStagePtr,UsdEditTarget> & stageTarget)
```

Реализация для этой записи пока не установлена.

<a id="sym-781516"></a>

## UsdEditContext::~UsdEditContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/editContext.h, строка 90 · prototype

```
USD_API UsdEditContext::~UsdEditContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-781517"></a>

## TF_DECLARE_WEAK_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/editTarget.h, строка 24 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_WEAK_PTRS(UsdStage)
```

[Одноимённые определения макроса](macros.md#macro-1867)

<a id="sym-781518"></a>

## UsdEditTarget::UsdEditTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/editTarget.h, строка 70 · prototype

```
USD_API UsdEditTarget::UsdEditTarget()
```

Реализация для этой записи пока не установлена.

<a id="sym-781519"></a>

## UsdEditTarget::UsdEditTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/editTarget.h, строка 79 · prototype

```
USD_API UsdEditTarget::UsdEditTarget(const SdfLayerHandle & layer,SdfLayerOffset offset=SdfLayerOffset ())
```

Реализация для этой записи пока не установлена.

<a id="sym-781520"></a>

## UsdEditTarget::UsdEditTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/editTarget.h, строка 85 · prototype

```
USD_API UsdEditTarget::UsdEditTarget(const SdfLayerRefPtr & layer,SdfLayerOffset offset=SdfLayerOffset ())
```

Реализация для этой записи пока не установлена.

<a id="sym-781521"></a>

## UsdEditTarget::UsdEditTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/editTarget.h, строка 92 · prototype

```
USD_API UsdEditTarget::UsdEditTarget(const SdfLayerHandle & layer,const PcpNodeRef & node)
```

Реализация для этой записи пока не установлена.

<a id="sym-781522"></a>

## UsdEditTarget::UsdEditTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/editTarget.h, строка 97 · prototype

```
USD_API UsdEditTarget::UsdEditTarget(const SdfLayerRefPtr & layer,const PcpNodeRef & node)
```

Реализация для этой записи пока не установлена.

<a id="sym-781523"></a>

## UsdEditTarget::ForLocalDirectVariant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/editTarget.h, строка 104 · prototype

```
USD_API UsdEditTarget UsdEditTarget::ForLocalDirectVariant(const SdfLayerHandle & layer,const SdfPath & varSelPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-781524"></a>

## UsdEditTarget::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/editTarget.h, строка 109 · prototype

```
USD_API bool UsdEditTarget::operator ==(const UsdEditTarget & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781525"></a>

## UsdEditTarget::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/editTarget.h, строка 112 · function

```
bool UsdEditTarget::operator !=(const UsdEditTarget & other) const
```

AST · строки 112–114

```
113 Возвращает !(*this == other)
```

<a id="sym-781526"></a>

## UsdEditTarget::IsNull

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/editTarget.h, строка 118 · function

```
bool UsdEditTarget::IsNull() const
```

AST · строки 118–118

```
118 Возвращает *this == UsdEditTarget()
```

<a id="sym-781527"></a>

## UsdEditTarget::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/editTarget.h, строка 122 · function

```
bool UsdEditTarget::IsValid() const
```

AST · строки 122–122

```
122 Возвращает _layer
```

<a id="sym-781528"></a>

## UsdEditTarget::GetLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/editTarget.h, строка 125 · function

```
const SdfLayerHandle & UsdEditTarget::GetLayer() const
```

Границы Ctags · строки 125–125

```
125 Возвращает _layer
```

<a id="sym-781529"></a>

## UsdEditTarget::GetLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/editTarget.h, строка 126 · function

```
SdfLayerHandle UsdEditTarget::GetLayer()
```

Возвращает результат std::move с аргументами _layer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает std::move(_layer)
```

<a id="sym-781530"></a>

## UsdEditTarget::MapToSpecPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/editTarget.h, строка 133 · prototype

```
USD_API SdfPath UsdEditTarget::MapToSpecPath(const SdfPath & scenePath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781531"></a>

## UsdEditTarget::GetPrimSpecForScenePath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/editTarget.h, строка 143 · prototype

```
USD_API SdfPrimSpecHandle UsdEditTarget::GetPrimSpecForScenePath(const SdfPath & scenePath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781532"></a>

## UsdEditTarget::GetPropertySpecForScenePath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/editTarget.h, строка 153 · prototype

```
USD_API SdfPropertySpecHandle UsdEditTarget::GetPropertySpecForScenePath(const SdfPath & scenePath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781533"></a>

## UsdEditTarget::GetAttributeSpecForScenePath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/editTarget.h, строка 163 · prototype

```
USD_API SdfAttributeSpecHandle UsdEditTarget::GetAttributeSpecForScenePath(const SdfPath & scenePath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781534"></a>

## UsdEditTarget::GetRelationshipSpecForScenePath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/editTarget.h, строка 174 · prototype

```
USD_API SdfRelationshipSpecHandle UsdEditTarget::GetRelationshipSpecForScenePath(const SdfPath & scenePath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781535"></a>

## UsdEditTarget::GetSpecForScenePath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/editTarget.h, строка 184 · prototype

```
USD_API SdfSpecHandle UsdEditTarget::GetSpecForScenePath(const SdfPath & scenePath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781536"></a>

## UsdEditTarget::GetMapFunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/editTarget.h, строка 189 · function

```
const PcpMapFunction & UsdEditTarget::GetMapFunction() const
```

AST · строки 189–189

```
189 Возвращает _mapping
```

<a id="sym-781537"></a>

## UsdEditTarget::ComposeOver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/editTarget.h, строка 201 · prototype

```
USD_API UsdEditTarget UsdEditTarget::ComposeOver(const UsdEditTarget & weaker) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781538"></a>

## UsdEditTarget::UsdEditTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/editTarget.h, строка 205 · prototype

```
UsdEditTarget::UsdEditTarget(const SdfLayerHandle & layer,const PcpMapFunction & mapping)
```

Реализация для этой записи пока не установлена.

<a id="sym-781539"></a>

## UsdExpiredPrimAccessError::~UsdExpiredPrimAccessError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/errors.h, строка 26 · prototype

```
USD_API UsdExpiredPrimAccessError::~UsdExpiredPrimAccessError()
```

Реализация для этой записи пока не установлена.

<a id="sym-781540"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/flattenUtils.h, строка 22 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE SDF_DECLARE_HANDLES(SdfLayer)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-781541"></a>

## UsdFlattenLayerStack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/flattenUtils.h, строка 52 · prototype

```
USD_API SdfLayerRefPtr UsdFlattenLayerStack(const PcpLayerStackRefPtr & layerStack,const std::string & tag=std::string ())
```

Реализация для этой записи пока не установлена.

<a id="sym-781542"></a>

## UsdFlattenLayerStack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/flattenUtils.h, строка 100 · prototype

```
USD_API SdfLayerRefPtr UsdFlattenLayerStack(const PcpLayerStackRefPtr & layerStack,const UsdFlattenResolveAssetPathFn & resolveAssetPathFn,const std::string & tag=std::string ())
```

Реализация для этой записи пока не установлена.

<a id="sym-781543"></a>

## UsdFlattenLayerStackResolveAssetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/flattenUtils.h, строка 110 · prototype

```
USD_API std::string UsdFlattenLayerStackResolveAssetPath(const SdfLayerHandle & sourceLayer,const std::string & assetPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-781544"></a>

## UsdFlattenLayerStack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/flattenUtils.h, строка 152 · prototype

```
USD_API SdfLayerRefPtr UsdFlattenLayerStack(const PcpLayerStackRefPtr & layerStack,const UsdFlattenResolveAssetPathAdvancedFn & resolveAssetPathFn,const std::string & tag=std::string ())
```

Реализация для этой записи пока не установлена.

<a id="sym-781545"></a>

## UsdFlattenLayerStackResolveAssetPathAdvanced

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/flattenUtils.h, строка 164 · prototype

```
USD_API std::string UsdFlattenLayerStackResolveAssetPathAdvanced(const UsdFlattenResolveAssetPathContext & context)
```

Реализация для этой записи пока не установлена.

<a id="sym-781546"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/inherits.h, строка 20 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE SDF_DECLARE_HANDLES(SdfPrimSpec)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-781547"></a>

## UsdInherits::UsdInherits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/inherits.h, строка 37 · function

```
UsdInherits::UsdInherits(const UsdPrim & prim)
```

AST · строки 37–37

```
37 Инициализирует — : _prim(prim)
37 Пустое тело функции.
```

<a id="sym-781548"></a>

## UsdInherits::AddInherit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/inherits.h, строка 43 · prototype

```
USD_API bool UsdInherits::AddInherit(const SdfPath & primPath,UsdListPosition position=UsdListPositionBackOfPrependList)
```

Реализация для этой записи пока не установлена.

<a id="sym-781549"></a>

## UsdInherits::RemoveInherit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/inherits.h, строка 49 · prototype

```
USD_API bool UsdInherits::RemoveInherit(const SdfPath & primPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-781550"></a>

## UsdInherits::ClearInherits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/inherits.h, строка 54 · prototype

```
USD_API bool UsdInherits::ClearInherits()
```

Реализация для этой записи пока не установлена.

<a id="sym-781551"></a>

## UsdInherits::SetInherits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/inherits.h, строка 60 · prototype

```
USD_API bool UsdInherits::SetInherits(const SdfPathVector & items)
```

Реализация для этой записи пока не установлена.

<a id="sym-781552"></a>

## UsdInherits::GetAllDirectInherits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/inherits.h, строка 71 · prototype

```
USD_API SdfPathVector UsdInherits::GetAllDirectInherits() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781553"></a>

## UsdInherits::GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/inherits.h, строка 74 · function

```
const UsdPrim & UsdInherits::GetPrim() const
```

Границы Ctags · строки 74–74

```
74 Возвращает _prim
```

<a id="sym-781554"></a>

## UsdInherits::GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/inherits.h, строка 75 · function

```
UsdPrim UsdInherits::GetPrim()
```

AST · строки 75–75

```
75 Возвращает _prim
```

<a id="sym-781555"></a>

## UsdInherits::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/inherits.h, строка 77 · function

```
UsdInherits::operator bool()
```

Возвращает результат bool с аргументами _prim. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 77–77

```
77 Возвращает bool(_prim)
```

<a id="sym-781556"></a>

## UsdModelAPI::UsdModelAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/modelAPI.h, строка 67 · function

```
UsdModelAPI::UsdModelAPI(const UsdPrim & prim=UsdPrim ())
```

AST · строки 67–70

```
68 Инициализирует — : UsdAPISchemaBase(prim)
69 Пустое тело функции.
```

<a id="sym-781557"></a>

## UsdModelAPI::UsdModelAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/modelAPI.h, строка 75 · function

```
UsdModelAPI::UsdModelAPI(const UsdSchemaBase & schemaObj)
```

AST · строки 75–78

```
76 Инициализирует — : UsdAPISchemaBase(schemaObj)
77 Пустое тело функции.
```

<a id="sym-781558"></a>

## UsdModelAPI::~UsdModelAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/modelAPI.h, строка 82 · prototype

```
USD_API UsdModelAPI::~UsdModelAPI()
```

Реализация для этой записи пока не установлена.

<a id="sym-781559"></a>

## UsdModelAPI::GetSchemaAttributeNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/modelAPI.h, строка 89 · prototype

```
USD_API const TfTokenVector & UsdModelAPI::GetSchemaAttributeNames(bool includeInherited=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-781560"></a>

## UsdModelAPI::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/modelAPI.h, строка 102 · prototype

```
USD_API UsdModelAPI UsdModelAPI::Get(const UsdStagePtr & stage,const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-781561"></a>

## UsdModelAPI::_GetSchemaKind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/modelAPI.h, строка 110 · prototype

```
USD_API UsdSchemaKind UsdModelAPI::_GetSchemaKind() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781562"></a>

## UsdModelAPI::_GetStaticTfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/modelAPI.h, строка 116 · prototype

```
USD_API const TfType & UsdModelAPI::_GetStaticTfType()
```

Реализация для этой записи пока не установлена.

<a id="sym-781563"></a>

## UsdModelAPI::_IsTypedSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/modelAPI.h, строка 118 · prototype

```
bool UsdModelAPI::_IsTypedSchema()
```

Реализация для этой записи пока не установлена.

<a id="sym-781564"></a>

## UsdModelAPI::_GetTfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/modelAPI.h, строка 122 · prototype

```
USD_API const TfType & UsdModelAPI::_GetTfType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781565"></a>

## UsdModelAPI::GetKind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/modelAPI.h, строка 156 · prototype

```
USD_API bool UsdModelAPI::GetKind(TfToken * kind) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781566"></a>

## UsdModelAPI::SetKind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/modelAPI.h, строка 163 · prototype

```
USD_API bool UsdModelAPI::SetKind(const TfToken & kind) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781567"></a>

## UsdModelAPI::IsKind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/modelAPI.h, строка 181 · prototype

```
USD_API bool UsdModelAPI::IsKind(const TfToken & baseKind,KindValidation validation=KindValidationModelHierarchy) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781568"></a>

## UsdModelAPI::IsModel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/modelAPI.h, строка 187 · prototype

```
USD_API bool UsdModelAPI::IsModel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781569"></a>

## UsdModelAPI::IsGroup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/modelAPI.h, строка 192 · prototype

```
USD_API bool UsdModelAPI::IsGroup() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781570"></a>

## UsdModelAPI::GetAssetIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/modelAPI.h, строка 207 · prototype

```
USD_API bool UsdModelAPI::GetAssetIdentifier(SdfAssetPath * identifier) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781571"></a>

## UsdModelAPI::SetAssetIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/modelAPI.h, строка 214 · prototype

```
USD_API void UsdModelAPI::SetAssetIdentifier(const SdfAssetPath & identifier) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781572"></a>

## UsdModelAPI::GetAssetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/modelAPI.h, строка 222 · prototype

```
USD_API bool UsdModelAPI::GetAssetName(std::string * assetName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781573"></a>

## UsdModelAPI::SetAssetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/modelAPI.h, строка 229 · prototype

```
USD_API void UsdModelAPI::SetAssetName(const std::string & assetName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781574"></a>

## UsdModelAPI::GetAssetVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/modelAPI.h, строка 243 · prototype

```
USD_API bool UsdModelAPI::GetAssetVersion(std::string * version) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781575"></a>

## UsdModelAPI::SetAssetVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/modelAPI.h, строка 250 · prototype

```
USD_API void UsdModelAPI::SetAssetVersion(const std::string & version) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781576"></a>

## UsdModelAPI::GetPayloadAssetDependencies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/modelAPI.h, строка 262 · prototype

```
USD_API bool UsdModelAPI::GetPayloadAssetDependencies(VtArray<SdfAssetPath> * assetDeps) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781577"></a>

## UsdModelAPI::SetPayloadAssetDependencies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/modelAPI.h, строка 271 · prototype

```
USD_API void UsdModelAPI::SetPayloadAssetDependencies(const VtArray<SdfAssetPath> & assetDeps) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781578"></a>

## UsdModelAPI::GetAssetInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/modelAPI.h, строка 284 · prototype

```
USD_API bool UsdModelAPI::GetAssetInfo(VtDictionary * info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781579"></a>

## UsdModelAPI::SetAssetInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/modelAPI.h, строка 290 · prototype

```
USD_API void UsdModelAPI::SetAssetInfo(const VtDictionary & info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781580"></a>

## UsdModelAPI::_GetAssetInfoByKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/modelAPI.h, строка 297 · function

```
bool UsdModelAPI::_GetAssetInfoByKey(const TfToken & key,T * val) const
```

AST · строки 297–304

```
298 Объявляет — VtValue vtVal = GetPrim().GetAssetInfoByKey(key);
299 Если (!vtVal.IsEmpty() && vtVal.IsHolding<T>())
300   Записывает в *val значение vtVal.UncheckedGet<T>()
301   Возвращает true
303 Возвращает false
```

<a id="sym-781581"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/modelAPI.h, строка 327 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(UsdModelAPIAssetInfoKeys,USD_API,USDMODEL_ASSET_INFO_KEYS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-781582"></a>

## UsdNamespaceEditor::UsdNamespaceEditor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/namespaceEditor.h, строка 42 · prototype

```
USD_API UsdNamespaceEditor::UsdNamespaceEditor(const UsdStageRefPtr & stage)
```

Реализация для этой записи пока не установлена.

<a id="sym-781583"></a>

## UsdNamespaceEditor::UsdNamespaceEditor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/namespaceEditor.h, строка 45 · prototype

```
USD_API UsdNamespaceEditor::UsdNamespaceEditor(const UsdStageRefPtr & stage,EditOptions && editOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-781584"></a>

## UsdNamespaceEditor::UsdNamespaceEditor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/namespaceEditor.h, строка 50 · prototype

```
USD_API UsdNamespaceEditor::UsdNamespaceEditor(const UsdStageRefPtr & stage,const EditOptions & editOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-781585"></a>

## UsdNamespaceEditor::AddDependentStage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/namespaceEditor.h, строка 76 · prototype

```
USD_API void UsdNamespaceEditor::AddDependentStage(const UsdStageRefPtr & stage)
```

Реализация для этой записи пока не установлена.

<a id="sym-781586"></a>

## UsdNamespaceEditor::RemoveDependentStage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/namespaceEditor.h, строка 80 · prototype

```
USD_API void UsdNamespaceEditor::RemoveDependentStage(const UsdStageRefPtr & stage)
```

Реализация для этой записи пока не установлена.

<a id="sym-781587"></a>

## UsdNamespaceEditor::SetDependentStages

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/namespaceEditor.h, строка 85 · prototype

```
USD_API void UsdNamespaceEditor::SetDependentStages(const UsdStageRefPtrVector & stages)
```

Реализация для этой записи пока не установлена.

<a id="sym-781588"></a>

## UsdNamespaceEditor::DeletePrimAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/namespaceEditor.h, строка 95 · prototype

```
USD_API bool UsdNamespaceEditor::DeletePrimAtPath(const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-781589"></a>

## UsdNamespaceEditor::MovePrimAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/namespaceEditor.h, строка 104 · prototype

```
USD_API bool UsdNamespaceEditor::MovePrimAtPath(const SdfPath & path,const SdfPath & newPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-781590"></a>

## UsdNamespaceEditor::DeletePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/namespaceEditor.h, строка 115 · prototype

```
USD_API bool UsdNamespaceEditor::DeletePrim(const UsdPrim & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-781591"></a>

## UsdNamespaceEditor::RenamePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/namespaceEditor.h, строка 126 · prototype

```
USD_API bool UsdNamespaceEditor::RenamePrim(const UsdPrim & prim,const TfToken & newName)
```

Реализация для этой записи пока не установлена.

<a id="sym-781592"></a>

## UsdNamespaceEditor::ReparentPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/namespaceEditor.h, строка 138 · prototype

```
USD_API bool UsdNamespaceEditor::ReparentPrim(const UsdPrim & prim,const UsdPrim & newParent)
```

Реализация для этой записи пока не установлена.

<a id="sym-781593"></a>

## UsdNamespaceEditor::ReparentPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/namespaceEditor.h, строка 151 · prototype

```
USD_API bool UsdNamespaceEditor::ReparentPrim(const UsdPrim & prim,const UsdPrim & newParent,const TfToken & newName)
```

Реализация для этой записи пока не установлена.

<a id="sym-781594"></a>

## UsdNamespaceEditor::DeletePropertyAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/namespaceEditor.h, строка 162 · prototype

```
USD_API bool UsdNamespaceEditor::DeletePropertyAtPath(const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-781595"></a>

## UsdNamespaceEditor::MovePropertyAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/namespaceEditor.h, строка 172 · prototype

```
USD_API bool UsdNamespaceEditor::MovePropertyAtPath(const SdfPath & path,const SdfPath & newPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-781596"></a>

## UsdNamespaceEditor::DeleteProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/namespaceEditor.h, строка 183 · prototype

```
USD_API bool UsdNamespaceEditor::DeleteProperty(const UsdProperty & property)
```

Реализация для этой записи пока не установлена.

<a id="sym-781597"></a>

## UsdNamespaceEditor::RenameProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/namespaceEditor.h, строка 194 · prototype

```
USD_API bool UsdNamespaceEditor::RenameProperty(const UsdProperty & property,const TfToken & newName)
```

Реализация для этой записи пока не установлена.

<a id="sym-781598"></a>

## UsdNamespaceEditor::ReparentProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/namespaceEditor.h, строка 206 · prototype

```
USD_API bool UsdNamespaceEditor::ReparentProperty(const UsdProperty & property,const UsdPrim & newParent)
```

Реализация для этой записи пока не установлена.

<a id="sym-781599"></a>

## UsdNamespaceEditor::ReparentProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/namespaceEditor.h, строка 219 · prototype

```
USD_API bool UsdNamespaceEditor::ReparentProperty(const UsdProperty & property,const UsdPrim & newParent,const TfToken & newName)
```

Реализация для этой записи пока не установлена.

<a id="sym-781600"></a>

## UsdNamespaceEditor::ApplyEdits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/namespaceEditor.h, строка 232 · prototype

```
USD_API bool UsdNamespaceEditor::ApplyEdits()
```

Реализация для этой записи пока не установлена.

<a id="sym-781601"></a>

## UsdNamespaceEditor::CanApplyEdits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/namespaceEditor.h, строка 241 · prototype

```
USD_API bool UsdNamespaceEditor::CanApplyEdits(std::string * whyNot=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781602"></a>

## UsdNamespaceEditor::GetLayersToEdit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/namespaceEditor.h, строка 247 · prototype

```
USD_API SdfLayerHandleVector UsdNamespaceEditor::GetLayersToEdit()
```

Реализация для этой записи пока не установлена.

<a id="sym-781603"></a>

## UsdNamespaceEditor::_EditDescription::IsPropertyEdit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/namespaceEditor.h, строка 272 · function

```
bool UsdNamespaceEditor::_EditDescription::IsPropertyEdit() const
```

Возвращает результат oldPath.IsPrimPropertyPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–272

```
272 Возвращает oldPath.IsPrimPropertyPath()
```

<a id="sym-781604"></a>

## UsdNamespaceEditor::_ProcessedEdit::Apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/namespaceEditor.h, строка 327 · prototype

```
bool UsdNamespaceEditor::_ProcessedEdit::Apply()
```

Комментарий исходника

```
Applies this processed edit, performing the individual edits
necessary to each layer that needs to be updated.
```

<a id="sym-781605"></a>

## UsdNamespaceEditor::_ProcessedEdit::CanApply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/namespaceEditor.h, строка 330 · prototype

```
bool UsdNamespaceEditor::_ProcessedEdit::CanApply(std::string * whyNot) const
```

Комментарий исходника

```
Returns whether this processed edit can be applied.
```

<a id="sym-781606"></a>

## UsdNamespaceEditor::_AddPrimDelete

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/namespaceEditor.h, строка 334 · prototype

```
bool UsdNamespaceEditor::_AddPrimDelete(const SdfPath & oldPath)
```

Комментарий исходника

```
Adds an edit description for a prim delete operation.
```

<a id="sym-781607"></a>

## UsdNamespaceEditor::_AddPrimMove

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/namespaceEditor.h, строка 337 · prototype

```
bool UsdNamespaceEditor::_AddPrimMove(const SdfPath & oldPath,const SdfPath & newPath)
```

Комментарий исходника

```
Adds an edit description for a prim rename or reparent operation.
```

<a id="sym-781608"></a>

## UsdNamespaceEditor::_AddPropertyDelete

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/namespaceEditor.h, строка 340 · prototype

```
bool UsdNamespaceEditor::_AddPropertyDelete(const SdfPath & oldPath)
```

Комментарий исходника

```
Adds an edit description for a property delete operation.
```

<a id="sym-781609"></a>

## UsdNamespaceEditor::_AddPropertyMove

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/namespaceEditor.h, строка 343 · prototype

```
bool UsdNamespaceEditor::_AddPropertyMove(const SdfPath & oldPath,const SdfPath & newPath)
```

Комментарий исходника

```
Adds an edit description for a property rename or reparent operation.
```

<a id="sym-781610"></a>

## UsdNamespaceEditor::_ClearProcessedEdits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/namespaceEditor.h, строка 346 · prototype

```
void UsdNamespaceEditor::_ClearProcessedEdits()
```

Комментарий исходника

```
Clears the current procesed edits.
```

<a id="sym-781611"></a>

## UsdNamespaceEditor::_ProcessEditsIfNeeded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/namespaceEditor.h, строка 350 · prototype

```
void UsdNamespaceEditor::_ProcessEditsIfNeeded() const
```

Комментарий исходника

```
Processes and caches the layer edits necessary for the current edit
operation if there is no cached processecd edit.
```

<a id="sym-781612"></a>

## UsdNotice::StageNotice::StageNotice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 33 · prototype

```
USD_API UsdNotice::StageNotice::StageNotice(const UsdStageWeakPtr & stage)
```

Реализация для этой записи пока не установлена.

<a id="sym-781613"></a>

## UsdNotice::StageNotice::~StageNotice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 35 · prototype

```
USD_API UsdNotice::StageNotice::~StageNotice()
```

Реализация для этой записи пока не установлена.

<a id="sym-781614"></a>

## UsdNotice::StageNotice::GetStage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 38 · function

```
const UsdStageWeakPtr & UsdNotice::StageNotice::GetStage() const
```

Границы Ctags · строки 38–38

```
38 Возвращает _stage
```

<a id="sym-781615"></a>

## UsdNotice::StageContentsChanged::StageContentsChanged

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 58 · function

```
UsdNotice::StageContentsChanged::StageContentsChanged(const UsdStageWeakPtr & stage)
```

AST · строки 58–59

```
59 Инициализирует — : StageNotice(stage)
59 Пустое тело функции.
```

<a id="sym-781616"></a>

## UsdNotice::StageContentsChanged::~StageContentsChanged

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 60 · prototype

```
USD_API UsdNotice::StageContentsChanged::~StageContentsChanged()
```

Реализация для этой записи пока не установлена.

<a id="sym-781617"></a>

## UsdNotice::ObjectsChanged::_GetEmptyChangesMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 175 · prototype

```
const _PathsToChangesMap & UsdNotice::ObjectsChanged::_GetEmptyChangesMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-781618"></a>

## UsdNotice::ObjectsChanged::_GetEmptyNamespaceEditsInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 176 · prototype

```
const _NamespaceEditsInfo & UsdNotice::ObjectsChanged::_GetEmptyNamespaceEditsInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-781619"></a>

## UsdNotice::ObjectsChanged::ObjectsChanged

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 179 · function

```
UsdNotice::ObjectsChanged::ObjectsChanged(const UsdStageWeakPtr & stage,const _PathsToChangesMap * resyncChanges,const _PathsToChangesMap * infoChanges,const _PathsToChangesMap * assetPathChanges,const _NamespaceEditsInfo * namespaceEditsInfo)
```

AST · строки 179–188

```
184 Инициализирует — : StageNotice(stage) , _resyncChanges(resyncChanges) , _infoChanges(infoChanges) , _assetPathChanges(assetPathChanges) , _namespaceEditsInfo(namespaceEditsInfo)
188 Пустое тело функции.
```

<a id="sym-781620"></a>

## UsdNotice::ObjectsChanged::ObjectsChanged

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 190 · prototype

```
UsdNotice::ObjectsChanged::ObjectsChanged(const UsdStageWeakPtr & stage,const _PathsToChangesMap * resyncChanges)
```

Реализация для этой записи пока не установлена.

<a id="sym-781621"></a>

## UsdNotice::ObjectsChanged::~ObjectsChanged

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 194 · prototype

```
USD_API UsdNotice::ObjectsChanged::~ObjectsChanged()
```

Реализация для этой записи пока не установлена.

<a id="sym-781622"></a>

## UsdNotice::ObjectsChanged::AffectedObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 202 · function

```
bool UsdNotice::ObjectsChanged::AffectedObject(const UsdObject & obj) const
```

AST · строки 202–205

```
203 Возвращает ResyncedObject(obj) || ResolvedAssetPathsResynced(obj) || ChangedInfoOnly(obj)
```

<a id="sym-781623"></a>

## UsdNotice::ObjectsChanged::ResyncedObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 210 · prototype

```
USD_API bool UsdNotice::ObjectsChanged::ResyncedObject(const UsdObject & obj) const
```

Комментарий исходника

```
Return true if \p obj was resynced by the layer changes that
generated this notice.  This is the case if the object's path or an
ancestor path is present in GetResyncedPaths().
```

<a id="sym-781624"></a>

## UsdNotice::ObjectsChanged::ResolvedAssetPathsResynced

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 216 · prototype

```
USD_API bool UsdNotice::ObjectsChanged::ResolvedAssetPathsResynced(const UsdObject & obj) const
```

Комментарий исходника

```
Return true if asset path values in \p obj were resynced by the
layer changes that generated this notice.  This is the case if the
object's path or an ancestor path is present in
GetResolvedAssetPathsResyncedPaths().
```

<a id="sym-781625"></a>

## UsdNotice::ObjectsChanged::ChangedInfoOnly

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 221 · prototype

```
USD_API bool UsdNotice::ObjectsChanged::ChangedInfoOnly(const UsdObject & obj) const
```

Комментарий исходника

```
Return true if \p obj was changed but not resynced by the layer
changes that generated this notice. This is the case if this
object's exact path is present in GetChangedInfoOnlyPaths().
```

<a id="sym-781626"></a>

## UsdNotice::ObjectsChanged::PathRange::iterator::iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 243 · prototype

```
UsdNotice::ObjectsChanged::PathRange::iterator::iterator()
```

Явное объявление · строки 243–243

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-781627"></a>

## UsdNotice::ObjectsChanged::PathRange::iterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 244 · function

```
reference UsdNotice::ObjectsChanged::PathRange::iterator::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–244

```
244 Возвращает dereference()
```

<a id="sym-781628"></a>

## UsdNotice::ObjectsChanged::PathRange::iterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 245 · function

```
pointer UsdNotice::ObjectsChanged::PathRange::iterator::operator ->() const
```

AST · строки 245–245

```
245 Возвращает &(dereference())
```

<a id="sym-781629"></a>

## UsdNotice::ObjectsChanged::PathRange::iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 247 · function

```
iterator & UsdNotice::ObjectsChanged::PathRange::iterator::operator ++()
```

Границы Ctags · строки 247–250

```
248 Операция — ++_underlyingIterator
249 Возвращает *this
```

<a id="sym-781630"></a>

## UsdNotice::ObjectsChanged::PathRange::iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 252 · function

```
iterator UsdNotice::ObjectsChanged::PathRange::iterator::operator ++(int)
```

AST · строки 252–256

```
253 Объявляет — iterator result = *this;
254 Операция — ++_underlyingIterator
255 Возвращает result
```

<a id="sym-781631"></a>

## UsdNotice::ObjectsChanged::PathRange::iterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 258 · function

```
bool UsdNotice::ObjectsChanged::PathRange::iterator::operator ==(const iterator & other) const
```

Результат определяет оператор == для левого операнда _underlyingIterator и правого операнда other._underlyingIterator.

AST · строки 258–260

```
259 Возвращает _underlyingIterator == other._underlyingIterator
```

<a id="sym-781632"></a>

## UsdNotice::ObjectsChanged::PathRange::iterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 262 · function

```
bool UsdNotice::ObjectsChanged::PathRange::iterator::operator !=(const iterator & other) const
```

Результат определяет оператор != для левого операнда _underlyingIterator и правого операнда other._underlyingIterator.

AST · строки 262–264

```
263 Возвращает _underlyingIterator != other._underlyingIterator
```

<a id="sym-781633"></a>

## UsdNotice::ObjectsChanged::PathRange::iterator::GetChangedFields

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 270 · prototype

```
USD_API TfTokenVector UsdNotice::ObjectsChanged::PathRange::iterator::GetChangedFields() const
```

Комментарий исходника

```
Return the set of changed fields in layers that affected
the object at the path specified by this iterator.  See
UsdNotice::ObjectsChanged::GetChangedFields for more
details.
```

<a id="sym-781634"></a>

## UsdNotice::ObjectsChanged::PathRange::iterator::HasChangedFields

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 276 · prototype

```
USD_API bool UsdNotice::ObjectsChanged::PathRange::iterator::HasChangedFields() const
```

Комментарий исходника

```
Return true if the object at the path specified by this
iterator has any changed fields, false otherwise.  See
UsdNotice::ObjectsChanged::HasChangedFields for more
details.
```

<a id="sym-781635"></a>

## UsdNotice::ObjectsChanged::PathRange::iterator::GetBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 279 · function

```
_UnderlyingIterator UsdNotice::ObjectsChanged::PathRange::iterator::GetBase() const
```

AST · строки 279–281

```
280 Возвращает _underlyingIterator
```

<a id="sym-781636"></a>

## UsdNotice::ObjectsChanged::PathRange::iterator::base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 284 · function

```
_UnderlyingIterator UsdNotice::ObjectsChanged::PathRange::iterator::base() const
```

Возвращает результат GetBase без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–286

```
285 Возвращает GetBase()
```

<a id="sym-781637"></a>

## UsdNotice::ObjectsChanged::PathRange::iterator::iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 291 · function

```
UsdNotice::ObjectsChanged::PathRange::iterator::iterator(_UnderlyingIterator baseIter)
```

AST · строки 291–292

```
292 Инициализирует — : _underlyingIterator(baseIter)
292 Пустое тело функции.
```

<a id="sym-781638"></a>

## UsdNotice::ObjectsChanged::PathRange::iterator::dereference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 294 · function

```
reference UsdNotice::ObjectsChanged::PathRange::iterator::dereference() const
```

AST · строки 294–296

```
295 Возвращает _underlyingIterator->first
```

<a id="sym-781639"></a>

## UsdNotice::ObjectsChanged::PathRange::PathRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 303 · function

```
UsdNotice::ObjectsChanged::PathRange::PathRange()
```

AST · строки 303–303

```
303 Инициализирует — : _changes(nullptr)
303 Пустое тело функции.
```

<a id="sym-781640"></a>

## UsdNotice::ObjectsChanged::PathRange::operator SdfPathVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 306 · function

```
UsdNotice::ObjectsChanged::PathRange::operator SdfPathVector() const
```

Границы Ctags · строки 306–308

```
307 Возвращает SdfPathVector(begin(), end())
```

<a id="sym-781641"></a>

## UsdNotice::ObjectsChanged::PathRange::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 311 · function

```
bool UsdNotice::ObjectsChanged::PathRange::empty() const
```

AST · строки 311–313

```
312 Возвращает !_changes || _changes->empty()
```

<a id="sym-781642"></a>

## UsdNotice::ObjectsChanged::PathRange::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 316 · function

```
size_t UsdNotice::ObjectsChanged::PathRange::size() const
```

AST · строки 316–318

```
317 Возвращает _changes ? _changes->size() : 0
```

<a id="sym-781643"></a>

## UsdNotice::ObjectsChanged::PathRange::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 321 · function

```
iterator UsdNotice::ObjectsChanged::PathRange::begin() const
```

AST · строки 321–323

```
322 Возвращает iterator(_changes->cbegin())
```

<a id="sym-781644"></a>

## UsdNotice::ObjectsChanged::PathRange::cbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 326 · function

```
const_iterator UsdNotice::ObjectsChanged::PathRange::cbegin() const
```

AST · строки 326–328

```
327 Возвращает iterator(_changes->cbegin())
```

<a id="sym-781645"></a>

## UsdNotice::ObjectsChanged::PathRange::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 331 · function

```
iterator UsdNotice::ObjectsChanged::PathRange::end() const
```

AST · строки 331–333

```
332 Возвращает iterator(_changes->cend())
```

<a id="sym-781646"></a>

## UsdNotice::ObjectsChanged::PathRange::cend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 336 · function

```
const_iterator UsdNotice::ObjectsChanged::PathRange::cend() const
```

AST · строки 336–338

```
337 Возвращает iterator(_changes->cend())
```

<a id="sym-781647"></a>

## UsdNotice::ObjectsChanged::PathRange::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 343 · function

```
const_iterator UsdNotice::ObjectsChanged::PathRange::find(const SdfPath & path) const
```

AST · строки 343–345

```
344 Возвращает const_iterator(_changes->find(path))
```

<a id="sym-781648"></a>

## UsdNotice::ObjectsChanged::PathRange::PathRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 349 · function

```
UsdNotice::ObjectsChanged::PathRange::PathRange(const _PathsToChangesMap * changes)
```

AST · строки 349–351

```
350 Инициализирует — : _changes(changes)
351 Пустое тело функции.
```

<a id="sym-781649"></a>

## UsdNotice::ObjectsChanged::GetResyncedPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 370 · prototype

```
USD_API PathRange UsdNotice::ObjectsChanged::GetResyncedPaths() const
```

Комментарий исходника

```
Return the set of paths that are resynced in lexicographical order.
Resyncs imply entire subtree invalidation of all descendant prims
and properties, so this set is minimal regarding ancestors and
descendants.  For example, if the path '/foo' appears in this set,
the entire subtree at '/foo' is resynced so the path '/foo/bar' will
not appear, but it should be considered resynced.

Since object resyncs fully invalidate entire subtrees, this set of
paths subsumes all other paths. For example, if the path '/foo'
appears in this set, but an attribute value was changed at
'/foo/bar.x', this notice will only contain '/foo' in the set
returned by this path and empty sets from all other functions. This
is because the change to '/foo/bar.x' is implied by the resync of
'/foo'.
```

<a id="sym-781650"></a>

## UsdNotice::ObjectsChanged::GetChangedInfoOnlyPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 386 · prototype

```
USD_API PathRange UsdNotice::ObjectsChanged::GetChangedInfoOnlyPaths() const
```

Комментарий исходника

```
Return the set of paths that have only info changes (those that do
not affect the structure of cached UsdPrims on a UsdStage) in
lexicographical order.  Info changes do not imply entire subtree
invalidation, so this set is not minimal regarding ancestors and
descendants, as opposed to GetResyncedPaths().  For example, both
the paths '/foo' and '/foo/bar' may appear in this set.

\note
The "only" in "changed info only paths" was historically meant to
distinguish these paths from the object resync paths returned by
GetResyncedPaths, since the former is subsumed by the latter. It
is now slightly misleading; paths in "changed info only" are still
subsumed by "object resync" paths, but are *not* subsumed by other
types of changes, like "resolved asset path resyncs".
```

<a id="sym-781651"></a>

## UsdNotice::ObjectsChanged::GetResolvedAssetPathsResyncedPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 403 · prototype

```
USD_API PathRange UsdNotice::ObjectsChanged::GetResolvedAssetPathsResyncedPaths() const
```

Комментарий исходника

```
Return the set of paths affected by changes that may cause asset
path values to resolve to different locations, even though the asset
path authored in scene description has not changed.  For example,
asset paths using expression variables may be invalidated when a
variable value is modified, even though the authored asset paths
have not changed. The set of paths are returned in lexicographical
order.

Resolved asset path resyncs imply invalidation of asset paths within
entire subtrees including all descendant prims and properties, so
this set is minimal regarding ancestors and descendants.  For
example, if the path '/foo' appears in this set, all asset paths in
the entire subtree at '/foo' are invalidated, so the path '/foo/bar'
will not appear, but asset paths on that prim should be considered
invalidated.
```

<a id="sym-781652"></a>

## UsdNotice::ObjectsChanged::GetChangedFields

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 416 · prototype

```
USD_API TfTokenVector UsdNotice::ObjectsChanged::GetChangedFields(const UsdObject & obj) const
```

Комментарий исходника

```
Return the set of changed fields in layers that affected \p obj.

This set will be empty for objects whose paths are not in
GetResyncedPaths() or GetChangedInfoOnlyPaths().

If a field is present in this set, it does not necessarily mean the
composed value of that field on \p obj has changed.  For example, if
a metadata value on \p obj is overridden in a stronger layer and
is changed in a weaker layer, that field will appear in this set.
However, since the value in the stronger layer did not change,
the composed value returned by GetMetadata() will not have changed.
```

<a id="sym-781653"></a>

## UsdNotice::ObjectsChanged::GetChangedFields

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 419 · prototype

```
USD_API TfTokenVector UsdNotice::ObjectsChanged::GetChangedFields(const SdfPath & path) const
```

Комментарий исходника

```
\overload
```

<a id="sym-781654"></a>

## UsdNotice::ObjectsChanged::HasChangedFields

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 423 · prototype

```
USD_API bool UsdNotice::ObjectsChanged::HasChangedFields(const UsdObject & obj) const
```

Комментарий исходника

```
Return true if there are any changed fields that affected \p obj,
false otherwise.  See GetChangedFields for more details.
```

<a id="sym-781655"></a>

## UsdNotice::ObjectsChanged::HasChangedFields

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 426 · prototype

```
USD_API bool UsdNotice::ObjectsChanged::HasChangedFields(const SdfPath & path) const
```

Комментарий исходника

```
\overload
```

<a id="sym-781656"></a>

## UsdNotice::ObjectsChanged::GetPrimResyncType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 448 · prototype

```
USD_API PrimResyncType UsdNotice::ObjectsChanged::GetPrimResyncType(const SdfPath & primPath,SdfPath * associatedPrimPath=nullptr) const
```

Комментарий исходника

```
Returns the type of resync that has occurred for the prim at
\p primPath.

When prims are edited through the UsdNamespaceEditor we'll have
additional information about whether the prim resyncs that have
occurred are for prims that have been renamed, reparented, or
just adjusted to maintain composition without changing the prim
path itself. These are all resyncs that are expected to have no net
effect on the prim's composed contents relative to the original
prim. This function returns the the prim's resync type based on that
information.

If the prim path is the source of a rename and/or reparent operation
the returned type will be a "Source" type and the
\p associatedPrimPath, if provided, will be set to the path of the
corresponding destination prim. Likewise, if the prim path is the
destination of a rename and/or reparent operation the returned type
will be a "Destination" type and the \p associatedPrimPath, if
provided, will be set to the path of the corresponding source prim.
See PrimSyncType for more information about the other return types.
```

<a id="sym-781657"></a>

## UsdNotice::ObjectsChanged::GetRenamedProperties

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 456 · function

```
const RenamedProperties & UsdNotice::ObjectsChanged::GetRenamedProperties() const
```

Границы Ctags · строки 456–458

```
457 Возвращает _namespaceEditsInfo->renamedProperties
```

<a id="sym-781658"></a>

## UsdNotice::StageEditTargetChanged::StageEditTargetChanged

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 474 · function

```
UsdNotice::StageEditTargetChanged::StageEditTargetChanged(const UsdStageWeakPtr & stage)
```

AST · строки 474–475

```
475 Инициализирует — : StageNotice(stage)
475 Пустое тело функции.
```

<a id="sym-781659"></a>

## UsdNotice::StageEditTargetChanged::~StageEditTargetChanged

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 476 · prototype

```
USD_API UsdNotice::StageEditTargetChanged::~StageEditTargetChanged()
```

Реализация для этой записи пока не установлена.

<a id="sym-781660"></a>

## UsdNotice::LayerMutingChanged::LayerMutingChanged

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 495 · function

```
UsdNotice::LayerMutingChanged::LayerMutingChanged(const UsdStageWeakPtr & stage,const std::vector<std::string> & mutedLayers,const std::vector<std::string> & unmutedLayers)
```

AST · строки 495–500

```
498 Инициализирует — : StageNotice(stage), _mutedLayers(mutedLayers), _unMutedLayers(unmutedLayers)
500 Пустое тело функции.
```

<a id="sym-781661"></a>

## UsdNotice::LayerMutingChanged::~LayerMutingChanged

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 502 · prototype

```
USD_API UsdNotice::LayerMutingChanged::~LayerMutingChanged()
```

Реализация для этой записи пока не установлена.

<a id="sym-781662"></a>

## UsdNotice::LayerMutingChanged::GetMutedLayers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 509 · function

```
const std::vector<std::string> & UsdNotice::LayerMutingChanged::GetMutedLayers() const
```

Границы Ctags · строки 509–511

```
510 Возвращает _mutedLayers
```

<a id="sym-781663"></a>

## UsdNotice::LayerMutingChanged::GetUnmutedLayers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/notice.h, строка 518 · function

```
const std::vector<std::string> & UsdNotice::LayerMutingChanged::GetUnmutedLayers() const
```

Границы Ctags · строки 518–520

```
519 Возвращает _unMutedLayers
```

<a id="sym-781664"></a>

## TF_DECLARE_WEAK_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 29 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_WEAK_PTRS(UsdStage)
```

[Одноимённые определения макроса](macros.md#macro-1867)

<a id="sym-781665"></a>

## UsdIsSubtype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 70 · function

```
bool UsdIsSubtype(UsdObjType baseType,UsdObjType subType)
```

AST · строки 70–73

```
71 Возвращает (baseType == UsdTypeObject) || (baseType == subType) || (baseType == UsdTypeProperty && subType > UsdTypeProperty)
```

<a id="sym-781666"></a>

## UsdIsConvertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 78 · function

```
bool UsdIsConvertible(UsdObjType from,UsdObjType to)
```

Возвращает результат UsdIsSubtype с аргументами to, from. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–80

```
79 Возвращает UsdIsSubtype(to, from)
```

<a id="sym-781667"></a>

## UsdIsConcrete

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 85 · function

```
bool UsdIsConcrete(UsdObjType type)
```

AST · строки 85–89

```
86 Возвращает type == UsdTypePrim || type == UsdTypeAttribute || type == UsdTypeRelationship
```

<a id="sym-781668"></a>

## UsdObject::UsdObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 119 · function

```
UsdObject::UsdObject()
```

AST · строки 119–119

```
119 Инициализирует — : _type(UsdTypeObject)
119 Пустое тело функции.
```

<a id="sym-781669"></a>

## UsdObject::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 127 · function

```
bool UsdObject::IsValid() const
```

AST · строки 127–137

```
128 Если (!UsdIsConcrete(_type) || !_prim)
129   Возвращает false
130 Если (_type == UsdTypePrim)
131   Возвращает true
132 Объявляет — SdfSpecType specType = _GetDefiningSpecType();
133 Возвращает (_type == UsdTypeAttribute && specType == SdfSpecTypeAttribute) || (_type == UsdTypeRelationship && specType == SdfSpecTypeRelationship)
```

<a id="sym-781670"></a>

## UsdObject::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 140 · function

```
UsdObject::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 140–142

```
141 Возвращает IsValid()
```

<a id="sym-781671"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 148 · function

```
bool operator ==(const UsdObject & lhs,const UsdObject & rhs)
```

AST · строки 148–153

```
149 Возвращает lhs._type == rhs._type && lhs._prim == rhs._prim && lhs._proxyPrimPath == rhs._proxyPrimPath && lhs._propName == rhs._propName
```

<a id="sym-781672"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 157 · function

```
bool operator !=(const UsdObject & lhs,const UsdObject & rhs)
```

AST · строки 157–159

```
158 Возвращает !(lhs == rhs)
```

<a id="sym-781673"></a>

## operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 164 · function

```
bool operator <(const UsdObject & lhs,const UsdObject & rhs)
```

AST · строки 164–166

```
165 Возвращает lhs.GetPath() < rhs.GetPath()
```

<a id="sym-781674"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 169 · function

```
size_t hash_value(const UsdObject & obj)
```

AST · строки 169–171

```
170 Возвращает TfHash()(obj)
```

<a id="sym-781675"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 175 · function

```
void TfHashAppend(HashState & h,const UsdObject & obj)
```

Передаёт управление h.Append с аргументами obj._type, obj._prim, obj._proxyPrimPath, obj._propName. Сам вызов записан как отдельная инструкция.

AST · строки 175–177

```
176 Вызывает h.Append(obj._type, obj._prim, obj._proxyPrimPath, obj._propName)
```

<a id="sym-781676"></a>

## UsdObject::GetStage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 182 · prototype

```
USD_API UsdStageWeakPtr UsdObject::GetStage() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781677"></a>

## UsdObject::GetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 187 · function

```
SdfPath UsdObject::GetPath() const
```

AST · строки 187–198

```
189 Если (!_proxyPrimPath.IsEmpty())
190   Возвращает _type == UsdTypePrim ? _proxyPrimPath : _proxyPrimPath.AppendProperty(_propName)
193 Иначе
193   Если (Usd_PrimDataConstPtr p = get_pointer(_prim))
194     Возвращает _type == UsdTypePrim ? p->GetPath() : p->GetPath().AppendProperty(_propName)
197 Возвращает SdfPath()
```

<a id="sym-781678"></a>

## UsdObject::GetPrimPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 202 · function

```
const SdfPath & UsdObject::GetPrimPath() const
```

Границы Ctags · строки 202–211

```
204 Если (!_proxyPrimPath.IsEmpty())
205   Возвращает _proxyPrimPath
207 Иначе
207   Если (Usd_PrimDataConstPtr p = get_pointer(_prim))
208     Возвращает p->GetPath()
210 Возвращает SdfPath::EmptyPath()
```

<a id="sym-781679"></a>

## UsdObject::GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 215 · prototype

```
UsdPrim UsdObject::GetPrim() const
```

Комментарий исходника

```
Return this object if it is a prim, otherwise return this object's
nearest owning prim.
```

<a id="sym-781680"></a>

## UsdObject::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 222 · function

```
const TfToken & UsdObject::GetName() const
```

Границы Ctags · строки 222–224

```
223 Возвращает _type == UsdTypePrim ? GetPrimPath().GetNameToken() : _propName
```

<a id="sym-781681"></a>

## UsdObject::As

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 230 · function

```
T UsdObject::As() const
```

AST · строки 230–233

```
232 Возвращает Is<T>() ? T(_type, _prim, _proxyPrimPath, _propName) : T()
```

<a id="sym-781682"></a>

## UsdObject::Is

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 241 · function

```
bool UsdObject::Is() const
```

AST · строки 241–245

```
242 Операция — static_assert(std::is_base_of<UsdObject, T>::value, "Provided type T must derive from or be UsdObject");
244 Возвращает UsdIsConvertible(_type, _Detail::GetObjType<T>::Value)
```

<a id="sym-781683"></a>

## UsdObject::GetDescription

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 253 · prototype

```
USD_API std::string UsdObject::GetDescription() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781684"></a>

## UsdObject::GetMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 280 · prototype

```
bool UsdObject::GetMetadata(const TfToken & key,T * value) const
```

[Разбор связанной реализации](symbols-0782.md#sym-781744)

Комментарий исходника

```
Resolve the requested metadatum named \p key into \p value,
returning true on success.

\return false if \p key was not resolvable, or if \p value's
type \c T differed from that of the resolved metadatum.

\note For any composition-related metadata, as enumerated in
GetAllMetadata(), this method will return only the strongest
opinion found, not applying the composition rules used by Pcp
to process the data.  For more processed/composed views of
composition data, please refer to the specific interface classes,
such as UsdReferences, UsdInherits, UsdVariantSets, etc.

\sa \ref Usd_OM_Metadata
```

<a id="sym-781685"></a>

## UsdObject::GetMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 285 · prototype

```
USD_API bool UsdObject::GetMetadata(const TfToken & key,VtValue * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781686"></a>

## UsdObject::SetMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 294 · prototype

```
USD_API bool UsdObject::SetMetadata(const TfToken & key,VtValueRef value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781687"></a>

## UsdObject::ClearMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 306 · prototype

```
USD_API bool UsdObject::ClearMetadata(const TfToken & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781688"></a>

## UsdObject::HasMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 312 · prototype

```
USD_API bool UsdObject::HasMetadata(const TfToken & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781689"></a>

## UsdObject::HasAuthoredMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 318 · prototype

```
USD_API bool UsdObject::HasAuthoredMetadata(const TfToken & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781690"></a>

## UsdObject::GetMetadataByDictKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 336 · prototype

```
bool UsdObject::GetMetadataByDictKey(const TfToken & key,const TfToken & keyPath,T * value) const
```

[Разбор связанной реализации](symbols-0782.md#sym-781745)

Комментарий исходника

```
Resolve the requested dictionary sub-element \p keyPath of
dictionary-valued metadatum named \p key into \p value,
returning true on success.

If you know you neeed just a small number of elements from a dictionary,
accessing them element-wise using this method can be much less
expensive than fetching the entire dictionary with GetMetadata(key).

\return false if \p key was not resolvable, or if \p value's
type \c T differed from that of the resolved metadatum.

The \p keyPath is a ':'-separated path addressing an element
in subdictionaries.

\sa \ref Usd_Dictionary_Type
```

<a id="sym-781691"></a>

## UsdObject::GetMetadataByDictKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 340 · prototype

```
USD_API bool UsdObject::GetMetadataByDictKey(const TfToken & key,const TfToken & keyPath,VtValue * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781692"></a>

## UsdObject::SetMetadataByDictKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 351 · prototype

```
USD_API bool UsdObject::SetMetadataByDictKey(const TfToken & key,const TfToken & keyPath,VtValueRef value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781693"></a>

## UsdObject::ClearMetadataByDictKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 362 · prototype

```
USD_API bool UsdObject::ClearMetadataByDictKey(const TfToken & key,const TfToken & keyPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781694"></a>

## UsdObject::HasMetadataDictKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 372 · prototype

```
USD_API bool UsdObject::HasMetadataDictKey(const TfToken & key,const TfToken & keyPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781695"></a>

## UsdObject::HasAuthoredMetadataDictKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 382 · prototype

```
USD_API bool UsdObject::HasAuthoredMetadataDictKey(const TfToken & key,const TfToken & keyPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781696"></a>

## UsdObject::GetAllMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 392 · prototype

```
USD_API UsdMetadataValueMap UsdObject::GetAllMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781697"></a>

## UsdObject::GetAllAuthoredMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 401 · prototype

```
USD_API UsdMetadataValueMap UsdObject::GetAllAuthoredMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781698"></a>

## UsdObject::IsHidden

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 427 · prototype

```
USD_API bool UsdObject::IsHidden() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781699"></a>

## UsdObject::SetHidden

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 432 · prototype

```
USD_API bool UsdObject::SetHidden(bool hidden) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781700"></a>

## UsdObject::ClearHidden

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 436 · prototype

```
USD_API bool UsdObject::ClearHidden() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781701"></a>

## UsdObject::HasAuthoredHidden

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 444 · prototype

```
USD_API bool UsdObject::HasAuthoredHidden() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781702"></a>

## UsdObject::GetCustomData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 465 · prototype

```
USD_API VtDictionary UsdObject::GetCustomData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781703"></a>

## UsdObject::GetCustomDataByKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 473 · prototype

```
USD_API VtValue UsdObject::GetCustomDataByKey(const TfToken & keyPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781704"></a>

## UsdObject::SetCustomData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 478 · prototype

```
USD_API void UsdObject::SetCustomData(const VtDictionary & customData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781705"></a>

## UsdObject::SetCustomDataByKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 484 · prototype

```
USD_API void UsdObject::SetCustomDataByKey(const TfToken & keyPath,const VtValue & value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781706"></a>

## UsdObject::ClearCustomData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 490 · prototype

```
USD_API void UsdObject::ClearCustomData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781707"></a>

## UsdObject::ClearCustomDataByKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 497 · prototype

```
USD_API void UsdObject::ClearCustomDataByKey(const TfToken & keyPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781708"></a>

## UsdObject::HasCustomData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 502 · prototype

```
USD_API bool UsdObject::HasCustomData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781709"></a>

## UsdObject::HasCustomDataKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 509 · prototype

```
USD_API bool UsdObject::HasCustomDataKey(const TfToken & keyPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781710"></a>

## UsdObject::HasAuthoredCustomData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 514 · prototype

```
USD_API bool UsdObject::HasAuthoredCustomData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781711"></a>

## UsdObject::HasAuthoredCustomDataKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 521 · prototype

```
USD_API bool UsdObject::HasAuthoredCustomDataKey(const TfToken & keyPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781712"></a>

## UsdObject::GetAssetInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 537 · prototype

```
USD_API VtDictionary UsdObject::GetAssetInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781713"></a>

## UsdObject::GetAssetInfoByKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 545 · prototype

```
USD_API VtValue UsdObject::GetAssetInfoByKey(const TfToken & keyPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781714"></a>

## UsdObject::SetAssetInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 550 · prototype

```
USD_API void UsdObject::SetAssetInfo(const VtDictionary & customData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781715"></a>

## UsdObject::SetAssetInfoByKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 556 · prototype

```
USD_API void UsdObject::SetAssetInfoByKey(const TfToken & keyPath,const VtValue & value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781716"></a>

## UsdObject::ClearAssetInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 562 · prototype

```
USD_API void UsdObject::ClearAssetInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781717"></a>

## UsdObject::ClearAssetInfoByKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 569 · prototype

```
USD_API void UsdObject::ClearAssetInfoByKey(const TfToken & keyPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781718"></a>

## UsdObject::HasAssetInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 574 · prototype

```
USD_API bool UsdObject::HasAssetInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781719"></a>

## UsdObject::HasAssetInfoKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 581 · prototype

```
USD_API bool UsdObject::HasAssetInfoKey(const TfToken & keyPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781720"></a>

## UsdObject::HasAuthoredAssetInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 586 · prototype

```
USD_API bool UsdObject::HasAuthoredAssetInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781721"></a>

## UsdObject::HasAuthoredAssetInfoKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 593 · prototype

```
USD_API bool UsdObject::HasAuthoredAssetInfoKey(const TfToken & keyPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781722"></a>

## UsdObject::GetDocumentation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 599 · prototype

```
USD_API std::string UsdObject::GetDocumentation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781723"></a>

## UsdObject::SetDocumentation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 603 · prototype

```
USD_API bool UsdObject::SetDocumentation(const std::string & doc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781724"></a>

## UsdObject::ClearDocumentation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 608 · prototype

```
USD_API bool UsdObject::ClearDocumentation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781725"></a>

## UsdObject::HasAuthoredDocumentation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 613 · prototype

```
USD_API bool UsdObject::HasAuthoredDocumentation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781726"></a>

## UsdObject::GetDisplayName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 622 · prototype

```
USD_API std::string UsdObject::GetDisplayName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781727"></a>

## UsdObject::SetDisplayName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 633 · prototype

```
USD_API bool UsdObject::SetDisplayName(const std::string & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781728"></a>

## UsdObject::ClearDisplayName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 641 · prototype

```
USD_API bool UsdObject::ClearDisplayName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781729"></a>

## UsdObject::HasAuthoredDisplayName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 649 · prototype

```
USD_API bool UsdObject::HasAuthoredDisplayName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781730"></a>

## UsdObject::GetNamespaceDelimiter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 656 · function

```
char UsdObject::GetNamespaceDelimiter()
```

AST · строки 656–657

```
657 Возвращает SdfPathTokens->namespaceDelimiter.GetText()[0]
```

<a id="sym-781731"></a>

## UsdObject::_GetMetadataImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 661 · prototype

```
bool UsdObject::_GetMetadataImpl(const TfToken & key,T * value,const TfToken & keyPath=TfToken ()) const
```

[Разбор связанной реализации](symbols-0782.md#sym-781746)

<a id="sym-781732"></a>

## UsdObject::_GetMetadataImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 665 · prototype

```
bool UsdObject::_GetMetadataImpl(const TfToken & key,VtValue * value,const TfToken & keyPath=TfToken ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781733"></a>

## UsdObject::_SetMetadataImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 669 · prototype

```
bool UsdObject::_SetMetadataImpl(const TfToken & key,VtValueRef value,const TfToken & keyPath=TfToken ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781734"></a>

## UsdObject::UsdObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 677 · function

```
UsdObject::UsdObject(_Null<Derived>)
```

AST · строки 677–678

```
678 Инициализирует — : _type(_Detail::GetObjType<Derived>::Value)
678 Пустое тело функции.
```

<a id="sym-781735"></a>

## UsdObject::UsdObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 681 · function

```
UsdObject::UsdObject(const Usd_PrimDataHandle & prim,const SdfPath & proxyPrimPath)
```

AST · строки 681–688

```
683 Инициализирует — : _type(UsdTypePrim) , _prim(prim) , _proxyPrimPath(proxyPrimPath)
687 Вызывает TF_VERIFY(!_prim || _prim->GetPath() != _proxyPrimPath)
```

<a id="sym-781736"></a>

## UsdObject::UsdObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 691 · function

```
UsdObject::UsdObject(UsdObjType objType,const Usd_PrimDataHandle & prim,const SdfPath & proxyPrimPath,const TfToken & propName)
```

AST · строки 691–701

```
695 Инициализирует — : _type(objType) , _prim(prim) , _proxyPrimPath(proxyPrimPath) , _propName(propName)
700 Вызывает TF_VERIFY(!_prim || _prim->GetPath() != _proxyPrimPath)
```

<a id="sym-781737"></a>

## UsdObject::_GetStage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 704 · function

```
UsdStage * UsdObject::_GetStage() const
```

Возвращает результат _prim->GetStage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 704–704

```
704 Возвращает _prim->GetStage()
```

<a id="sym-781738"></a>

## UsdObject::_GetDefiningSpecType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 708 · prototype

```
USD_API SdfSpecType UsdObject::_GetDefiningSpecType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781739"></a>

## UsdObject::_Prim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 711 · function

```
const Usd_PrimDataHandle & UsdObject::_Prim() const
```

Границы Ctags · строки 711–711

```
711 Возвращает _prim
```

<a id="sym-781740"></a>

## UsdObject::_PropName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 714 · function

```
const TfToken & UsdObject::_PropName() const
```

Границы Ctags · строки 714–714

```
714 Возвращает _propName
```

<a id="sym-781741"></a>

## UsdObject::_ProxyPrimPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 717 · function

```
const SdfPath & UsdObject::_ProxyPrimPath() const
```

Границы Ctags · строки 717–717

```
717 Возвращает _proxyPrimPath
```

<a id="sym-781742"></a>

## UsdObject::_GetObjectDescription

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 721 · prototype

```
std::string UsdObject::_GetObjectDescription(const std::string & preface) const
```

Комментарий исходника

```
Helper for the above helper, and also for GetDescription()
```

<a id="sym-781743"></a>

## Usd_GetObjType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 725 · function

```
UsdObjType Usd_GetObjType(const UsdObject & obj)
```

AST · строки 725–727

```
726 Возвращает obj._type
```

<a id="sym-781744"></a>

## UsdObject::GetMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 739 · function

```
bool UsdObject::GetMetadata(const TfToken & key,T * value) const
```

Возвращает результат _GetMetadataImpl с аргументами key, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 739–742

```
741 Возвращает _GetMetadataImpl(key, value)
```

<a id="sym-781745"></a>

## UsdObject::GetMetadataByDictKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 747 · function

```
bool UsdObject::GetMetadataByDictKey(const TfToken & key,const TfToken & keyPath,T * value) const
```

Возвращает результат _GetMetadataImpl с аргументами key, value, keyPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 747–752

```
751 Возвращает _GetMetadataImpl(key, value, keyPath)
```

<a id="sym-781746"></a>

## UsdObject::_GetMetadataImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/object.h, строка 756 · function

```
bool UsdObject::_GetMetadataImpl(const TfToken & key,T * value,const TfToken & keyPath) const
```

AST · строки 756–762

```
760 Возвращает _GetStage()->_GetMetadata( *this, key, keyPath, /*useFallbacks=*/true, value)
```

<a id="sym-781747"></a>

## UsdPayloads::UsdPayloads

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/payloads.h, строка 29 · function

```
UsdPayloads::UsdPayloads(const UsdPrim & prim)
```

AST · строки 29–29

```
29 Инициализирует — : _prim(prim)
29 Пустое тело функции.
```

<a id="sym-781748"></a>

## UsdPayloads::AddPayload

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/payloads.h, строка 39 · prototype

```
USD_API bool UsdPayloads::AddPayload(const SdfPayload & payload,UsdListPosition position=UsdListPositionBackOfPrependList)
```

Реализация для этой записи пока не установлена.

<a id="sym-781749"></a>

## UsdPayloads::AddPayload

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/payloads.h, строка 44 · prototype

```
USD_API bool UsdPayloads::AddPayload(const std::string & identifier,const SdfPath & primPath,const SdfLayerOffset & layerOffset=SdfLayerOffset (),UsdListPosition position=UsdListPositionBackOfPrependList)
```

Реализация для этой записи пока не установлена.

<a id="sym-781750"></a>

## UsdPayloads::AddPayload

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/payloads.h, строка 52 · prototype

```
USD_API bool UsdPayloads::AddPayload(const std::string & identifier,const SdfLayerOffset & layerOffset=SdfLayerOffset (),UsdListPosition position=UsdListPositionBackOfPrependList)
```

Реализация для этой записи пока не установлена.

<a id="sym-781751"></a>

## UsdPayloads::AddInternalPayload

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/payloads.h, строка 59 · prototype

```
USD_API bool UsdPayloads::AddInternalPayload(const SdfPath & primPath,const SdfLayerOffset & layerOffset=SdfLayerOffset (),UsdListPosition position=UsdListPositionBackOfPrependList)
```

Реализация для этой записи пока не установлена.

<a id="sym-781752"></a>

## UsdPayloads::RemovePayload

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/payloads.h, строка 69 · prototype

```
USD_API bool UsdPayloads::RemovePayload(const SdfPayload & ref)
```

Реализация для этой записи пока не установлена.

<a id="sym-781753"></a>

## UsdPayloads::ClearPayloads

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/payloads.h, строка 77 · prototype

```
USD_API bool UsdPayloads::ClearPayloads()
```

Реализация для этой записи пока не установлена.

<a id="sym-781754"></a>

## UsdPayloads::SetPayloads

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/payloads.h, строка 86 · prototype

```
USD_API bool UsdPayloads::SetPayloads(const SdfPayloadVector & items)
```

Реализация для этой записи пока не установлена.

<a id="sym-781755"></a>

## UsdPayloads::GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/payloads.h, строка 89 · function

```
const UsdPrim & UsdPayloads::GetPrim() const
```

Границы Ctags · строки 89–89

```
89 Возвращает _prim
```

<a id="sym-781756"></a>

## UsdPayloads::GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/payloads.h, строка 92 · function

```
UsdPrim UsdPayloads::GetPrim()
```

AST · строки 92–92

```
92 Возвращает _prim
```

<a id="sym-781757"></a>

## UsdPayloads::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/payloads.h, строка 94 · function

```
UsdPayloads::operator bool()
```

Возвращает результат bool с аргументами _prim. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 94–94

```
94 Возвращает bool(_prim)
```

<a id="sym-781758"></a>

## UsdPrim::UsdPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 128 · function

```
UsdPrim::UsdPrim()
```

AST · строки 128–128

```
128 Инициализирует — : UsdObject(_Null<UsdPrim>())
128 Пустое тело функции.
```

<a id="sym-781759"></a>

## UsdPrim::GetPrimTypeInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 140 · function

```
const UsdPrimTypeInfo & UsdPrim::GetPrimTypeInfo() const
```

Границы Ctags · строки 140–142

```
141 Возвращает _Prim()->GetPrimTypeInfo()
```

<a id="sym-781760"></a>

## UsdPrim::GetPrimDefinition

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 147 · function

```
const UsdPrimDefinition & UsdPrim::GetPrimDefinition() const
```

Границы Ctags · строки 147–149

```
148 Возвращает _Prim()->GetPrimDefinition()
```

<a id="sym-781761"></a>

## UsdPrim::GetSpecifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 152 · function

```
SdfSpecifier UsdPrim::GetSpecifier() const
```

AST · строки 152–152

```
152 Возвращает _Prim()->GetSpecifier()
```

<a id="sym-781762"></a>

## UsdPrim::GetPrimStack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 168 · prototype

```
USD_API SdfPrimSpecHandleVector UsdPrim::GetPrimStack() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781763"></a>

## UsdPrim::GetPrimStackWithLayerOffsets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 184 · prototype

```
USD_API std::vector<std::pair<SdfPrimSpecHandle,SdfLayerOffset>> UsdPrim::GetPrimStackWithLayerOffsets() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781764"></a>

## UsdPrim::SetSpecifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 188 · function

```
bool UsdPrim::SetSpecifier(SdfSpecifier specifier) const
```

Возвращает результат SetMetadata с аргументами SdfFieldKeys->Specifier, specifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–190

```
189 Возвращает SetMetadata(SdfFieldKeys->Specifier, specifier)
```

<a id="sym-781765"></a>

## UsdPrim::GetTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 199 · function

```
const TfToken & UsdPrim::GetTypeName() const
```

Границы Ctags · строки 199–199

```
199 Возвращает _Prim()->GetTypeName()
```

<a id="sym-781766"></a>

## UsdPrim::SetTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 202 · function

```
bool UsdPrim::SetTypeName(const TfToken & typeName) const
```

Возвращает результат SetMetadata с аргументами SdfFieldKeys->TypeName, typeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–204

```
203 Возвращает SetMetadata(SdfFieldKeys->TypeName, typeName)
```

<a id="sym-781767"></a>

## UsdPrim::ClearTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 208 · function

```
bool UsdPrim::ClearTypeName() const
```

Возвращает результат ClearMetadata с аргументами SdfFieldKeys->TypeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–210

```
209 Возвращает ClearMetadata(SdfFieldKeys->TypeName)
```

<a id="sym-781768"></a>

## UsdPrim::HasAuthoredTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 213 · function

```
bool UsdPrim::HasAuthoredTypeName() const
```

Возвращает результат HasAuthoredMetadata с аргументами SdfFieldKeys->TypeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–215

```
214 Возвращает HasAuthoredMetadata(SdfFieldKeys->TypeName)
```

<a id="sym-781769"></a>

## UsdPrim::IsActive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 221 · function

```
bool UsdPrim::IsActive() const
```

AST · строки 221–221

```
221 Возвращает _Prim()->IsActive()
```

<a id="sym-781770"></a>

## UsdPrim::SetActive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 227 · function

```
bool UsdPrim::SetActive(bool active) const
```

Возвращает результат SetMetadata с аргументами SdfFieldKeys->Active, active. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–229

```
228 Возвращает SetMetadata(SdfFieldKeys->Active, active)
```

<a id="sym-781771"></a>

## UsdPrim::ClearActive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 236 · function

```
bool UsdPrim::ClearActive() const
```

Возвращает результат ClearMetadata с аргументами SdfFieldKeys->Active. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–238

```
237 Возвращает ClearMetadata(SdfFieldKeys->Active)
```

<a id="sym-781772"></a>

## UsdPrim::HasAuthoredActive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 244 · function

```
bool UsdPrim::HasAuthoredActive() const
```

Возвращает результат HasAuthoredMetadata с аргументами SdfFieldKeys->Active. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–246

```
245 Возвращает HasAuthoredMetadata(SdfFieldKeys->Active)
```

<a id="sym-781773"></a>

## UsdPrim::IsLoaded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 251 · function

```
bool UsdPrim::IsLoaded() const
```

AST · строки 251–251

```
251 Возвращает _Prim()->IsLoaded()
```

<a id="sym-781774"></a>

## UsdPrim::IsModel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 255 · function

```
bool UsdPrim::IsModel() const
```

AST · строки 255–255

```
255 Возвращает _Prim()->IsModel()
```

<a id="sym-781775"></a>

## UsdPrim::IsGroup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 263 · function

```
bool UsdPrim::IsGroup() const
```

AST · строки 263–263

```
263 Возвращает _Prim()->IsGroup()
```

<a id="sym-781776"></a>

## UsdPrim::IsComponent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 268 · function

```
bool UsdPrim::IsComponent() const
```

AST · строки 268–268

```
268 Возвращает _Prim()->IsComponent()
```

<a id="sym-781777"></a>

## UsdPrim::IsSubComponent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 277 · function

```
USD_API bool UsdPrim::IsSubComponent() const
```

AST · строки 277–277

```
277 Возвращает _Prim()->IsSubComponent()
```

<a id="sym-781778"></a>

## UsdPrim::IsAbstract

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 280 · function

```
bool UsdPrim::IsAbstract() const
```

AST · строки 280–280

```
280 Возвращает _Prim()->IsAbstract()
```

<a id="sym-781779"></a>

## UsdPrim::IsDefined

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 284 · function

```
bool UsdPrim::IsDefined() const
```

AST · строки 284–284

```
284 Возвращает _Prim()->IsDefined()
```

<a id="sym-781780"></a>

## UsdPrim::HasDefiningSpecifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 288 · function

```
bool UsdPrim::HasDefiningSpecifier() const
```

AST · строки 288–290

```
289 Возвращает _Prim()->HasDefiningSpecifier()
```

<a id="sym-781781"></a>

## UsdPrim::GetAppliedSchemas

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 302 · prototype

```
USD_API const TfTokenVector & UsdPrim::GetAppliedSchemas() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781782"></a>

## UsdPrim::GetPropertyNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 321 · prototype

```
USD_API TfTokenVector UsdPrim::GetPropertyNames(const PropertyPredicateFunc & predicate={}) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781783"></a>

## UsdPrim::GetAuthoredPropertyNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 338 · prototype

```
USD_API TfTokenVector UsdPrim::GetAuthoredPropertyNames(const PropertyPredicateFunc & predicate={}) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781784"></a>

## UsdPrim::GetProperties

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 385 · prototype

```
USD_API std::vector<UsdProperty> UsdPrim::GetProperties(const PropertyPredicateFunc & predicate={}) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781785"></a>

## UsdPrim::GetAuthoredProperties

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 402 · prototype

```
USD_API std::vector<UsdProperty> UsdPrim::GetAuthoredProperties(const PropertyPredicateFunc & predicate={}) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781786"></a>

## UsdPrim::GetPropertiesInNamespace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 418 · prototype

```
USD_API std::vector<UsdProperty> UsdPrim::GetPropertiesInNamespace(const std::vector<std::string> & namespaces) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781787"></a>

## UsdPrim::GetPropertiesInNamespace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 426 · prototype

```
USD_API std::vector<UsdProperty> UsdPrim::GetPropertiesInNamespace(const std::string & namespaces) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781788"></a>

## UsdPrim::GetAuthoredPropertiesInNamespace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 435 · prototype

```
USD_API std::vector<UsdProperty> UsdPrim::GetAuthoredPropertiesInNamespace(const std::vector<std::string> & namespaces) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781789"></a>

## UsdPrim::GetAuthoredPropertiesInNamespace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 445 · prototype

```
USD_API std::vector<UsdProperty> UsdPrim::GetAuthoredPropertiesInNamespace(const std::string & namespaces) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781790"></a>

## UsdPrim::GetPropertyOrder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 449 · prototype

```
USD_API TfTokenVector UsdPrim::GetPropertyOrder() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781791"></a>

## UsdPrim::SetPropertyOrder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 453 · function

```
void UsdPrim::SetPropertyOrder(const TfTokenVector & order) const
```

Передаёт управление SetMetadata с аргументами SdfFieldKeys->PropertyOrder, order. Сам вызов записан как отдельная инструкция.

AST · строки 453–455

```
454 Вызывает SetMetadata(SdfFieldKeys->PropertyOrder, order)
```

<a id="sym-781792"></a>

## UsdPrim::ApplyPropertyOrder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 463 · prototype

```
USD_API void UsdPrim::ApplyPropertyOrder(const TfTokenVector & order,TfTokenVector * names)
```

Реализация для этой записи пока не установлена.

<a id="sym-781793"></a>

## UsdPrim::ClearPropertyOrder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 467 · function

```
void UsdPrim::ClearPropertyOrder() const
```

Передаёт управление ClearMetadata с аргументами SdfFieldKeys->PropertyOrder. Сам вызов записан как отдельная инструкция.

AST · строки 467–469

```
468 Вызывает ClearMetadata(SdfFieldKeys->PropertyOrder)
```

<a id="sym-781794"></a>

## UsdPrim::RemoveProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 483 · prototype

```
USD_API bool UsdPrim::RemoveProperty(const TfToken & propName)
```

Реализация для этой записи пока не установлена.

<a id="sym-781795"></a>

## UsdPrim::GetProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 498 · prototype

```
USD_API UsdProperty UsdPrim::GetProperty(const TfToken & propName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781796"></a>

## UsdPrim::HasProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 503 · prototype

```
USD_API bool UsdPrim::HasProperty(const TfToken & propName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781797"></a>

## UsdPrim::GetKind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 524 · prototype

```
USD_API bool UsdPrim::GetKind(TfToken * kind) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781798"></a>

## UsdPrim::SetKind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 529 · prototype

```
USD_API bool UsdPrim::SetKind(const TfToken & kind) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781799"></a>

## UsdPrim::_IsA

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 537 · prototype

```
USD_API bool UsdPrim::_IsA(const UsdSchemaRegistry::SchemaInfo * schemaInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781800"></a>

## UsdPrim::_HasAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 540 · prototype

```
USD_API bool UsdPrim::_HasAPI(const UsdSchemaRegistry::SchemaInfo * schemaInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781801"></a>

## UsdPrim::_HasAPIInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 543 · prototype

```
USD_API bool UsdPrim::_HasAPIInstance(const UsdSchemaRegistry::SchemaInfo * schemaInfo,const TfToken & instanceName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781802"></a>

## UsdPrim::_CanApplySingleApplyAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 548 · prototype

```
USD_API bool UsdPrim::_CanApplySingleApplyAPI(const UsdSchemaRegistry::SchemaInfo & schemaInfo,std::string * whyNot) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781803"></a>

## UsdPrim::_CanApplyMultipleApplyAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 553 · prototype

```
USD_API bool UsdPrim::_CanApplyMultipleApplyAPI(const UsdSchemaRegistry::SchemaInfo & schemaInfo,const TfToken & instanceName,std::string * whyNot) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781804"></a>

## UsdPrim::_ApplySingleApplyAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 559 · prototype

```
USD_API bool UsdPrim::_ApplySingleApplyAPI(const UsdSchemaRegistry::SchemaInfo & schemaInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781805"></a>

## UsdPrim::_ApplyMultipleApplyAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 563 · prototype

```
USD_API bool UsdPrim::_ApplyMultipleApplyAPI(const UsdSchemaRegistry::SchemaInfo & schemaInfo,const TfToken & instanceName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781806"></a>

## UsdPrim::_RemoveSingleApplyAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 568 · prototype

```
USD_API bool UsdPrim::_RemoveSingleApplyAPI(const UsdSchemaRegistry::SchemaInfo & schemaInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781807"></a>

## UsdPrim::_RemoveMultipleApplyAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 572 · prototype

```
USD_API bool UsdPrim::_RemoveMultipleApplyAPI(const UsdSchemaRegistry::SchemaInfo & schemaInfo,const TfToken & instanceName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781808"></a>

## UsdPrim::IsA

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 588 · function

```
bool UsdPrim::IsA() const
```

AST · строки 588–592

```
589 Операция — static_assert(std::is_base_of<UsdSchemaBase, SchemaType>::value, "Provided type must derive UsdSchemaBase.");
591 Возвращает _IsA(UsdSchemaRegistry::FindSchemaInfo<SchemaType>())
```

<a id="sym-781809"></a>

## UsdPrim::IsA

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 596 · prototype

```
USD_API bool UsdPrim::IsA(const TfType & schemaType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781810"></a>

## UsdPrim::IsA

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 601 · prototype

```
USD_API bool UsdPrim::IsA(const TfToken & schemaIdentifier) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781811"></a>

## UsdPrim::IsA

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 606 · prototype

```
USD_API bool UsdPrim::IsA(const TfToken & schemaFamily,UsdSchemaVersion schemaVersion) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781812"></a>

## UsdPrim::IsInFamily

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 618 · prototype

```
USD_API bool UsdPrim::IsInFamily(const TfToken & schemaFamily) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781813"></a>

## UsdPrim::IsInFamily

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 624 · prototype

```
USD_API bool UsdPrim::IsInFamily(const TfToken & schemaFamily,UsdSchemaVersion schemaVersion,UsdSchemaRegistry::VersionPolicy versionPolicy) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781814"></a>

## UsdPrim::IsInFamily

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 634 · function

```
bool UsdPrim::IsInFamily(UsdSchemaRegistry::VersionPolicy versionPolicy) const
```

AST · строки 634–649

```
636 Операция — static_assert(std::is_base_of<UsdSchemaBase, SchemaType>::value, "Provided type must derive UsdSchemaBase.");
638 Объявляет — const UsdSchemaRegistry::SchemaInfo *schemaInfo = UsdSchemaRegistry::FindSchemaInfo<SchemaType>();
640 Если (!schemaInfo)
641   Вызывает TF_CODING_ERROR("Class '%s' is not correctly registered with the " "UsdSchemaRegistry as a schema type. The schema may need to be " "regenerated.", TfType::Find<SchemaType>().GetTypeName().c_str())
645   Возвращает false
647 Возвращает IsInFamily(schemaInfo->family, schemaInfo->version, versionPolicy)
```

<a id="sym-781815"></a>

## UsdPrim::IsInFamily

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 656 · prototype

```
USD_API bool UsdPrim::IsInFamily(const TfType & schemaType,UsdSchemaRegistry::VersionPolicy versionPolicy) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781816"></a>

## UsdPrim::IsInFamily

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 669 · prototype

```
USD_API bool UsdPrim::IsInFamily(const TfToken & schemaIdentifier,UsdSchemaRegistry::VersionPolicy versionPolicy) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781817"></a>

## UsdPrim::GetVersionIfIsInFamily

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 678 · prototype

```
USD_API bool UsdPrim::GetVersionIfIsInFamily(const TfToken & schemaFamily,UsdSchemaVersion * schemaVersion) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781818"></a>

## UsdPrim::HasAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 738 · function

```
bool UsdPrim::HasAPI() const
```

AST · строки 738–749

```
739 Операция — static_assert(std::is_base_of<UsdAPISchemaBase, SchemaType>::value, "Provided type must derive UsdAPISchemaBase.");
741 Операция — static_assert(!std::is_same<UsdAPISchemaBase, SchemaType>::value, "Provided type must not be UsdAPISchemaBase.");
743 Операция — static_assert( SchemaType::schemaKind == UsdSchemaKind::SingleApplyAPI || SchemaType::schemaKind == UsdSchemaKind::MultipleApplyAPI, "Provided schema type must be an applied API schema.");
748 Возвращает _HasAPI(UsdSchemaRegistry::FindSchemaInfo<SchemaType>())
```

<a id="sym-781819"></a>

## UsdPrim::HasAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 758 · function

```
bool UsdPrim::HasAPI(const TfToken & instanceName) const
```

AST · строки 758–768

```
759 Операция — static_assert(std::is_base_of<UsdAPISchemaBase, SchemaType>::value, "Provided type must derive UsdAPISchemaBase.");
761 Операция — static_assert(!std::is_same<UsdAPISchemaBase, SchemaType>::value, "Provided type must not be UsdAPISchemaBase.");
763 Операция — static_assert(SchemaType::schemaKind == UsdSchemaKind::MultipleApplyAPI, "Provided schema type must be a multi apply API schema.");
766 Возвращает _HasAPIInstance( UsdSchemaRegistry::FindSchemaInfo<SchemaType>(), instanceName)
```

<a id="sym-781820"></a>

## UsdPrim::HasAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 772 · prototype

```
USD_API bool UsdPrim::HasAPI(const TfType & schemaType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781821"></a>

## UsdPrim::HasAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 777 · prototype

```
USD_API bool UsdPrim::HasAPI(const TfType & schemaType,const TfToken & instanceName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781822"></a>

## UsdPrim::HasAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 783 · prototype

```
USD_API bool UsdPrim::HasAPI(const TfToken & schemaIdentifier) const
```

[Разбор связанной реализации](symbols-0782.md#sym-781819)

<a id="sym-781823"></a>

## UsdPrim::HasAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 789 · prototype

```
USD_API bool UsdPrim::HasAPI(const TfToken & schemaIdentifier,const TfToken & instanceName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781824"></a>

## UsdPrim::HasAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 795 · prototype

```
USD_API bool UsdPrim::HasAPI(const TfToken & schemaFamily,UsdSchemaVersion schemaVersion) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781825"></a>

## UsdPrim::HasAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 802 · prototype

```
USD_API bool UsdPrim::HasAPI(const TfToken & schemaFamily,UsdSchemaVersion schemaVersion,const TfToken & instanceName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781826"></a>

## UsdPrim::HasAPIInFamily

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 819 · prototype

```
USD_API bool UsdPrim::HasAPIInFamily(const TfToken & schemaFamily) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781827"></a>

## UsdPrim::HasAPIInFamily

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 828 · prototype

```
USD_API bool UsdPrim::HasAPIInFamily(const TfToken & schemaFamily,const TfToken & instanceName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781828"></a>

## UsdPrim::HasAPIInFamily

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 841 · prototype

```
USD_API bool UsdPrim::HasAPIInFamily(const TfToken & schemaFamily,UsdSchemaVersion schemaVersion,UsdSchemaRegistry::VersionPolicy versionPolicy) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781829"></a>

## UsdPrim::HasAPIInFamily

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 853 · prototype

```
USD_API bool UsdPrim::HasAPIInFamily(const TfToken & schemaFamily,UsdSchemaVersion schemaVersion,UsdSchemaRegistry::VersionPolicy versionPolicy,const TfToken & instanceName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781830"></a>

## UsdPrim::HasAPIInFamily

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 864 · function

```
bool UsdPrim::HasAPIInFamily(UsdSchemaRegistry::VersionPolicy versionPolicy) const
```

AST · строки 864–879

```
866 Операция — static_assert(std::is_base_of<UsdSchemaBase, SchemaType>::value, "Provided type must derive UsdSchemaBase.");
868 Объявляет — const UsdSchemaRegistry::SchemaInfo *schemaInfo = UsdSchemaRegistry::FindSchemaInfo<SchemaType>();
870 Если (!schemaInfo)
871   Вызывает TF_CODING_ERROR("Class '%s' is not correctly registered with the " "UsdSchemaRegistry as a schema type. The schema may need to be " "regenerated.", TfType::Find<SchemaType>().GetTypeName().c_str())
875   Возвращает false
877 Возвращает HasAPIInFamily(schemaInfo->family, schemaInfo->version, versionPolicy)
```

<a id="sym-781831"></a>

## UsdPrim::HasAPIInFamily

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 886 · function

```
bool UsdPrim::HasAPIInFamily(UsdSchemaRegistry::VersionPolicy versionPolicy,const TfToken & instanceName) const
```

AST · строки 886–902

```
889 Операция — static_assert(std::is_base_of<UsdSchemaBase, SchemaType>::value, "Provided type must derive UsdSchemaBase.");
891 Объявляет — const UsdSchemaRegistry::SchemaInfo *schemaInfo = UsdSchemaRegistry::FindSchemaInfo<SchemaType>();
893 Если (!schemaInfo)
894   Вызывает TF_CODING_ERROR("Class '%s' is not correctly registered with the " "UsdSchemaRegistry as a schema type. The schema may need to be " "regenerated.", TfType::Find<SchemaType>().GetTypeName().c_str())
898   Возвращает false
900 Возвращает HasAPIInFamily(schemaInfo->family, schemaInfo->version, versionPolicy, instanceName)
```

<a id="sym-781832"></a>

## UsdPrim::HasAPIInFamily

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 909 · prototype

```
USD_API bool UsdPrim::HasAPIInFamily(const TfType & schemaType,UsdSchemaRegistry::VersionPolicy versionPolicy) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781833"></a>

## UsdPrim::HasAPIInFamily

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 918 · prototype

```
USD_API bool UsdPrim::HasAPIInFamily(const TfType & schemaType,UsdSchemaRegistry::VersionPolicy versionPolicy,const TfToken & instanceName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781834"></a>

## UsdPrim::HasAPIInFamily

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 932 · prototype

```
USD_API bool UsdPrim::HasAPIInFamily(const TfToken & schemaIdentifier,UsdSchemaRegistry::VersionPolicy versionPolicy) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781835"></a>

## UsdPrim::HasAPIInFamily

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 945 · prototype

```
USD_API bool UsdPrim::HasAPIInFamily(const TfToken & schemaIdentifier,UsdSchemaRegistry::VersionPolicy versionPolicy,const TfToken & instanceName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781836"></a>

## UsdPrim::GetVersionIfHasAPIInFamily

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 965 · prototype

```
USD_API bool UsdPrim::GetVersionIfHasAPIInFamily(const TfToken & schemaFamily,UsdSchemaVersion * schemaVersion) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781837"></a>

## UsdPrim::GetVersionIfHasAPIInFamily

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 983 · prototype

```
USD_API bool UsdPrim::GetVersionIfHasAPIInFamily(const TfToken & schemaFamily,const TfToken & instanceName,UsdSchemaVersion * schemaVersion) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781838"></a>

## UsdPrim::CanApplyAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1007 · function

```
bool UsdPrim::CanApplyAPI(std::string * whyNot=nullptr) const
```

AST · строки 1007–1025

```
1008 Операция — static_assert(std::is_base_of<UsdAPISchemaBase, SchemaType>::value, "Provided type must derive UsdAPISchemaBase.");
1010 Операция — static_assert(!std::is_same<UsdAPISchemaBase, SchemaType>::value, "Provided type must not be UsdAPISchemaBase.");
1012 Операция — static_assert(SchemaType::schemaKind == UsdSchemaKind::SingleApplyAPI, "Provided schema type must be a single apply API schema.");
1015 Объявляет — const UsdSchemaRegistry::SchemaInfo *schemaInfo = UsdSchemaRegistry::FindSchemaInfo<SchemaType>();
1017 Если (!schemaInfo)
1018   Вызывает TF_CODING_ERROR("Class '%s' is not correctly registered with the " "UsdSchemaRegistry as a schema type. The schema may need to be " "regenerated.", TfType::Find<SchemaType>().GetTypeName().c_str())
1022   Возвращает false
1024 Возвращает _CanApplySingleApplyAPI(*schemaInfo, whyNot)
```

<a id="sym-781839"></a>

## UsdPrim::CanApplyAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1041 · function

```
bool UsdPrim::CanApplyAPI(const TfToken & instanceName,std::string * whyNot=nullptr) const
```

AST · строки 1041–1060

```
1043 Операция — static_assert(std::is_base_of<UsdAPISchemaBase, SchemaType>::value, "Provided type must derive UsdAPISchemaBase.");
1045 Операция — static_assert(!std::is_same<UsdAPISchemaBase, SchemaType>::value, "Provided type must not be UsdAPISchemaBase.");
1047 Операция — static_assert(SchemaType::schemaKind == UsdSchemaKind::MultipleApplyAPI, "Provided schema type must be a multiple apply API schema.");
1050 Объявляет — const UsdSchemaRegistry::SchemaInfo *schemaInfo = UsdSchemaRegistry::FindSchemaInfo<SchemaType>();
1052 Если (!schemaInfo)
1053   Вызывает TF_CODING_ERROR("Class '%s' is not correctly registered with the " "UsdSchemaRegistry as a schema type. The schema may need to be " "regenerated.", TfType::Find<SchemaType>().GetTypeName().c_str())
1057   Возвращает false
1059 Возвращает _CanApplyMultipleApplyAPI(*schemaInfo, instanceName, whyNot)
```

<a id="sym-781840"></a>

## UsdPrim::CanApplyAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1065 · prototype

```
USD_API bool UsdPrim::CanApplyAPI(const TfType & schemaType,std::string * whyNot=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781841"></a>

## UsdPrim::CanApplyAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1072 · prototype

```
USD_API bool UsdPrim::CanApplyAPI(const TfType & schemaType,const TfToken & instanceName,std::string * whyNot=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781842"></a>

## UsdPrim::CanApplyAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1079 · prototype

```
USD_API bool UsdPrim::CanApplyAPI(const TfToken & schemaIdentifier,std::string * whyNot=nullptr) const
```

[Разбор связанной реализации](symbols-0782.md#sym-781839)

<a id="sym-781843"></a>

## UsdPrim::CanApplyAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1087 · prototype

```
USD_API bool UsdPrim::CanApplyAPI(const TfToken & schemaIdentifier,const TfToken & instanceName,std::string * whyNot=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781844"></a>

## UsdPrim::CanApplyAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1094 · prototype

```
USD_API bool UsdPrim::CanApplyAPI(const TfToken & schemaFamily,UsdSchemaVersion schemaVersion,std::string * whyNot=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781845"></a>

## UsdPrim::CanApplyAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1103 · prototype

```
USD_API bool UsdPrim::CanApplyAPI(const TfToken & schemaFamily,UsdSchemaVersion schemaVersion,const TfToken & instanceName,std::string * whyNot=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781846"></a>

## UsdPrim::ApplyAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1130 · function

```
bool UsdPrim::ApplyAPI() const
```

AST · строки 1130–1148

```
1131 Операция — static_assert(std::is_base_of<UsdAPISchemaBase, SchemaType>::value, "Provided type must derive UsdAPISchemaBase.");
1133 Операция — static_assert(!std::is_same<UsdAPISchemaBase, SchemaType>::value, "Provided type must not be UsdAPISchemaBase.");
1135 Операция — static_assert(SchemaType::schemaKind == UsdSchemaKind::SingleApplyAPI, "Provided schema type must be a single apply API schema.");
1138 Объявляет — const UsdSchemaRegistry::SchemaInfo *schemaInfo = UsdSchemaRegistry::FindSchemaInfo<SchemaType>();
1140 Если (!schemaInfo)
1141   Вызывает TF_CODING_ERROR("Class '%s' is not correctly registered with the " "UsdSchemaRegistry as a schema type. The schema may need to be " "regenerated.", TfType::Find<SchemaType>().GetTypeName().c_str())
1145   Возвращает false
1147 Возвращает _ApplySingleApplyAPI(*schemaInfo)
```

<a id="sym-781847"></a>

## UsdPrim::ApplyAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1171 · function

```
bool UsdPrim::ApplyAPI(const TfToken & instanceName) const
```

AST · строки 1171–1189

```
1172 Операция — static_assert(std::is_base_of<UsdAPISchemaBase, SchemaType>::value, "Provided type must derive UsdAPISchemaBase.");
1174 Операция — static_assert(!std::is_same<UsdAPISchemaBase, SchemaType>::value, "Provided type must not be UsdAPISchemaBase.");
1176 Операция — static_assert(SchemaType::schemaKind == UsdSchemaKind::MultipleApplyAPI, "Provided schema type must be a multiple apply API schema.");
1179 Объявляет — const UsdSchemaRegistry::SchemaInfo *schemaInfo = UsdSchemaRegistry::FindSchemaInfo<SchemaType>();
1181 Если (!schemaInfo)
1182   Вызывает TF_CODING_ERROR("Class '%s' is not correctly registered with the " "UsdSchemaRegistry as a schema type. The schema may need to be " "regenerated.", TfType::Find<SchemaType>().GetTypeName().c_str())
1186   Возвращает false
1188 Возвращает _ApplyMultipleApplyAPI(*schemaInfo, instanceName)
```

<a id="sym-781848"></a>

## UsdPrim::ApplyAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1193 · prototype

```
USD_API bool UsdPrim::ApplyAPI(const TfType & schemaType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781849"></a>

## UsdPrim::ApplyAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1198 · prototype

```
USD_API bool UsdPrim::ApplyAPI(const TfType & schemaType,const TfToken & instanceName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781850"></a>

## UsdPrim::ApplyAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1204 · prototype

```
USD_API bool UsdPrim::ApplyAPI(const TfToken & schemaIdentifier) const
```

[Разбор связанной реализации](symbols-0782.md#sym-781847)

<a id="sym-781851"></a>

## UsdPrim::ApplyAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1210 · prototype

```
USD_API bool UsdPrim::ApplyAPI(const TfToken & schemaIdentifier,const TfToken & instanceName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781852"></a>

## UsdPrim::ApplyAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1216 · prototype

```
USD_API bool UsdPrim::ApplyAPI(const TfToken & schemaFamily,UsdSchemaVersion schemaVersion) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781853"></a>

## UsdPrim::ApplyAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1223 · prototype

```
USD_API bool UsdPrim::ApplyAPI(const TfToken & schemaFamily,UsdSchemaVersion schemaVersion,const TfToken & instanceName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781854"></a>

## UsdPrim::RemoveAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1250 · function

```
bool UsdPrim::RemoveAPI() const
```

AST · строки 1250–1268

```
1251 Операция — static_assert(std::is_base_of<UsdAPISchemaBase, SchemaType>::value, "Provided type must derive UsdAPISchemaBase.");
1253 Операция — static_assert(!std::is_same<UsdAPISchemaBase, SchemaType>::value, "Provided type must not be UsdAPISchemaBase.");
1255 Операция — static_assert(SchemaType::schemaKind == UsdSchemaKind::SingleApplyAPI, "Provided schema type must be a single apply API schema.");
1258 Объявляет — const UsdSchemaRegistry::SchemaInfo *schemaInfo = UsdSchemaRegistry::FindSchemaInfo<SchemaType>();
1260 Если (!schemaInfo)
1261   Вызывает TF_CODING_ERROR("Class '%s' is not correctly registered with the " "UsdSchemaRegistry as a schema type. The schema may need to be " "regenerated.", TfType::Find<SchemaType>().GetTypeName().c_str())
1265   Возвращает false
1267 Возвращает _RemoveSingleApplyAPI(*schemaInfo)
```

<a id="sym-781855"></a>

## UsdPrim::RemoveAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1292 · function

```
bool UsdPrim::RemoveAPI(const TfToken & instanceName) const
```

AST · строки 1292–1310

```
1293 Операция — static_assert(std::is_base_of<UsdAPISchemaBase, SchemaType>::value, "Provided type must derive UsdAPISchemaBase.");
1295 Операция — static_assert(!std::is_same<UsdAPISchemaBase, SchemaType>::value, "Provided type must not be UsdAPISchemaBase.");
1297 Операция — static_assert(SchemaType::schemaKind == UsdSchemaKind::MultipleApplyAPI, "Provided schema type must be a multiple apply API schema.");
1300 Объявляет — const UsdSchemaRegistry::SchemaInfo *schemaInfo = UsdSchemaRegistry::FindSchemaInfo<SchemaType>();
1302 Если (!schemaInfo)
1303   Вызывает TF_CODING_ERROR("Class '%s' is not correctly registered with the " "UsdSchemaRegistry as a schema type. The schema may need to be " "regenerated.", TfType::Find<SchemaType>().GetTypeName().c_str())
1307   Возвращает false
1309 Возвращает _RemoveMultipleApplyAPI(*schemaInfo, instanceName)
```

<a id="sym-781856"></a>

## UsdPrim::RemoveAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1314 · prototype

```
USD_API bool UsdPrim::RemoveAPI(const TfType & schemaType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781857"></a>

## UsdPrim::RemoveAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1319 · prototype

```
USD_API bool UsdPrim::RemoveAPI(const TfType & schemaType,const TfToken & instanceName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781858"></a>

## UsdPrim::RemoveAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1325 · prototype

```
USD_API bool UsdPrim::RemoveAPI(const TfToken & schemaIdentifier) const
```

[Разбор связанной реализации](symbols-0782.md#sym-781855)

<a id="sym-781859"></a>

## UsdPrim::RemoveAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1331 · prototype

```
USD_API bool UsdPrim::RemoveAPI(const TfToken & schemaIdentifier,const TfToken & instanceName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781860"></a>

## UsdPrim::RemoveAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1337 · prototype

```
USD_API bool UsdPrim::RemoveAPI(const TfToken & schemaFamily,UsdSchemaVersion schemaVersion) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781861"></a>

## UsdPrim::RemoveAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1344 · prototype

```
USD_API bool UsdPrim::RemoveAPI(const TfToken & schemaFamily,UsdSchemaVersion schemaVersion,const TfToken & instanceName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781862"></a>

## UsdPrim::AddAppliedSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1374 · prototype

```
USD_API bool UsdPrim::AddAppliedSchema(const TfToken & appliedSchemaName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781863"></a>

## UsdPrim::RemoveAppliedSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1401 · prototype

```
USD_API bool UsdPrim::RemoveAppliedSchema(const TfToken & appliedSchemaName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781864"></a>

## UsdPrim::GetChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1413 · prototype

```
USD_API UsdPrim UsdPrim::GetChild(const TfToken & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781865"></a>

## UsdPrim::GetChildren

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1423 · prototype

```
SiblingRange UsdPrim::GetChildren() const
```

Комментарий исходника

```
Return this prim's active, loaded, defined, non-abstract children as an
iterable range.  Equivalent to:
\code
GetFilteredChildren(UsdPrimDefaultPredicate)
\endcode

See \ref Usd_PrimFlags "Prim predicate flags"
and #UsdPrimDefaultPredicate for more information.
```

<a id="sym-781866"></a>

## UsdPrim::GetAllChildren

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1426 · prototype

```
SiblingRange UsdPrim::GetAllChildren() const
```

Комментарий исходника

```
Return all this prim's children as an iterable range.
```

<a id="sym-781867"></a>

## UsdPrim::GetFilteredChildren

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1448 · prototype

```
SiblingRange UsdPrim::GetFilteredChildren(const Usd_PrimFlagsPredicate & predicate) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781868"></a>

## UsdPrim::GetChildrenNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1453 · prototype

```
USD_API TfTokenVector UsdPrim::GetChildrenNames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781869"></a>

## UsdPrim::GetAllChildrenNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1458 · prototype

```
USD_API TfTokenVector UsdPrim::GetAllChildrenNames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781870"></a>

## UsdPrim::GetFilteredChildrenNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1463 · prototype

```
USD_API TfTokenVector UsdPrim::GetFilteredChildrenNames(const Usd_PrimFlagsPredicate & predicate) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781871"></a>

## UsdPrim::GetDescendants

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1478 · prototype

```
SubtreeRange UsdPrim::GetDescendants() const
```

Комментарий исходника

```
Return this prim's active, loaded, defined, non-abstract descendants as
an iterable range.  Equivalent to:
\code
GetFilteredDescendants(UsdPrimDefaultPredicate)
\endcode

\note This method is not yet available in python, pending some
refactoring to make it more feasible.

See \ref Usd_PrimFlags "Prim predicate flags" and
#UsdPrimDefaultPredicate for more information, UsdStage::Traverse(),
and \c UsdPrimRange for more general Stage traversal behaviors.
```

<a id="sym-781872"></a>

## UsdPrim::GetAllDescendants

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1488 · prototype

```
SubtreeRange UsdPrim::GetAllDescendants() const
```

Комментарий исходника

```
Return all this prim's descendants as an iterable range.

\note This method is not yet available in python, pending some
refactoring to make it more feasible.

See \ref Usd_PrimFlags "Prim predicate flags" and
#UsdPrimDefaultPredicate for more information, UsdStage::Traverse(),
and \c UsdPrimRange for more general Stage traversal behaviors.
```

<a id="sym-781873"></a>

## UsdPrim::GetFilteredDescendants

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1514 · prototype

```
SubtreeRange UsdPrim::GetFilteredDescendants(const Usd_PrimFlagsPredicate & predicate) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781874"></a>

## UsdPrim::GetChildrenReorder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1522 · prototype

```
USD_API TfTokenVector UsdPrim::GetChildrenReorder() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781875"></a>

## UsdPrim::SetChildrenReorder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1526 · function

```
void UsdPrim::SetChildrenReorder(const TfTokenVector & order) const
```

Передаёт управление SetMetadata с аргументами SdfFieldKeys->PrimOrder, order. Сам вызов записан как отдельная инструкция.

AST · строки 1526–1528

```
1527 Вызывает SetMetadata(SdfFieldKeys->PrimOrder, order)
```

<a id="sym-781876"></a>

## UsdPrim::ClearChildrenReorder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1532 · function

```
void UsdPrim::ClearChildrenReorder() const
```

Передаёт управление ClearMetadata с аргументами SdfFieldKeys->PrimOrder. Сам вызов записан как отдельная инструкция.

AST · строки 1532–1534

```
1533 Вызывает ClearMetadata(SdfFieldKeys->PrimOrder)
```

<a id="sym-781877"></a>

## UsdPrim::GetParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1543 · function

```
UsdPrim UsdPrim::GetParent() const
```

AST · строки 1543–1548

```
1544 Объявляет — Usd_PrimDataConstPtr prim = get_pointer(_Prim());
1545 Объявляет — SdfPath proxyPrimPath = _ProxyPrimPath();
1546 Вызывает Usd_MoveToParent(prim, proxyPrimPath)
1547 Возвращает UsdPrim(prim, proxyPrimPath)
```

<a id="sym-781878"></a>

## UsdPrim::GetNextSibling

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1559 · prototype

```
USD_API UsdPrim UsdPrim::GetNextSibling() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781879"></a>

## UsdPrim::GetFilteredNextSibling

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1567 · prototype

```
USD_API UsdPrim UsdPrim::GetFilteredNextSibling(const Usd_PrimFlagsPredicate & predicate) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781880"></a>

## UsdPrim::IsPseudoRoot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1577 · prototype

```
USD_API bool UsdPrim::IsPseudoRoot() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781881"></a>

## UsdPrim::GetPrimAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1582 · prototype

```
USD_API UsdPrim UsdPrim::GetPrimAtPath(const SdfPath & path) const
```

Комментарий исходника

```
Returns the prim at \p path on the same stage as this prim.
If path is is relative, it will be anchored to the path of this prim.
\sa UsdStage::GetPrimAtPath(const SdfPath&) const
```

<a id="sym-781882"></a>

## UsdPrim::GetObjectAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1587 · prototype

```
USD_API UsdObject UsdPrim::GetObjectAtPath(const SdfPath & path) const
```

Комментарий исходника

```
Returns the object at \p path on the same stage as this prim.
If path is is relative, it will be anchored to the path of this prim.
\sa UsdStage::GetObjectAtPath(const SdfPath&) const
```

<a id="sym-781883"></a>

## UsdPrim::GetPropertyAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1597 · prototype

```
USD_API UsdProperty UsdPrim::GetPropertyAtPath(const SdfPath & path) const
```

Комментарий исходника

```
Returns the property at \p path on the same stage as this prim.
If path is relative, it will be anchored to the path of this prim.

\note There is no guarantee that this method returns a property on
this prim. This is only guaranteed if path is a purely relative
property path.
\sa GetProperty(const TfToken&) const
\sa UsdStage::GetPropertyAtPath(const SdfPath&) const
```

<a id="sym-781884"></a>

## UsdPrim::GetAttributeAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1607 · prototype

```
USD_API UsdAttribute UsdPrim::GetAttributeAtPath(const SdfPath & path) const
```

Комментарий исходника

```
Returns the attribute at \p path on the same stage as this prim.
If path is relative, it will be anchored to the path of this prim.

\note There is no guarantee that this method returns an attribute on
this prim. This is only guaranteed if path is a purely relative
property path.
\sa GetAttribute(const TfToken&) const
\sa UsdStage::GetAttributeAtPath(const SdfPath&) const
```

<a id="sym-781885"></a>

## UsdPrim::GetRelationshipAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1617 · prototype

```
USD_API UsdRelationship UsdPrim::GetRelationshipAtPath(const SdfPath & path) const
```

Комментарий исходника

```
Returns the relationship at \p path on the same stage as this prim.
If path is relative, it will be anchored to the path of this prim.

\note There is no guarantee that this method returns a relationship on
this prim. This is only guaranteed if path is a purely relative
property path.
\sa GetRelationship(const TfToken&) const
\sa UsdStage::GetRelationshipAtPath(const SdfPath&) const
```

<a id="sym-781886"></a>

## UsdPrim::GetVariantSets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1629 · prototype

```
USD_API UsdVariantSets UsdPrim::GetVariantSets() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781887"></a>

## UsdPrim::GetVariantSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1639 · prototype

```
USD_API UsdVariantSet UsdPrim::GetVariantSet(const std::string & variantSetName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781888"></a>

## UsdPrim::HasVariantSets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1647 · prototype

```
USD_API bool UsdPrim::HasVariantSets() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781889"></a>

## UsdPrim::CreateAttribute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1694 · prototype

```
USD_API UsdAttribute UsdPrim::CreateAttribute(const TfToken & name,const SdfValueTypeName & typeName,bool custom,SdfVariability variability=SdfVariabilityVarying) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781890"></a>

## UsdPrim::CreateAttribute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1702 · prototype

```
USD_API UsdAttribute UsdPrim::CreateAttribute(const TfToken & name,const SdfValueTypeName & typeName,SdfVariability variability=SdfVariabilityVarying) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781891"></a>

## UsdPrim::CreateAttribute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1711 · prototype

```
USD_API UsdAttribute UsdPrim::CreateAttribute(const std::vector<std::string> & nameElts,const SdfValueTypeName & typeName,bool custom,SdfVariability variability=SdfVariabilityVarying) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781892"></a>

## UsdPrim::CreateAttribute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1720 · prototype

```
USD_API UsdAttribute UsdPrim::CreateAttribute(const std::vector<std::string> & nameElts,const SdfValueTypeName & typeName,SdfVariability variability=SdfVariabilityVarying) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781893"></a>

## UsdPrim::GetAttributes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1727 · prototype

```
USD_API std::vector<UsdAttribute> UsdPrim::GetAttributes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781894"></a>

## UsdPrim::GetAuthoredAttributes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1732 · prototype

```
USD_API std::vector<UsdAttribute> UsdPrim::GetAuthoredAttributes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781895"></a>

## UsdPrim::GetAttribute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1747 · prototype

```
USD_API UsdAttribute UsdPrim::GetAttribute(const TfToken & attrName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781896"></a>

## UsdPrim::HasAttribute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1752 · prototype

```
USD_API bool UsdPrim::HasAttribute(const TfToken & attrName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781897"></a>

## UsdPrim::FindAllAttributeConnectionPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1762 · prototype

```
USD_API SdfPathVector UsdPrim::FindAllAttributeConnectionPaths(Usd_PrimFlagsPredicate const & traversalPredicate,std::function<bool (UsdAttribute const &)> const & pred=nullptr,bool recurseOnSources=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781898"></a>

## UsdPrim::FindAllAttributeConnectionPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1772 · prototype

```
USD_API SdfPathVector UsdPrim::FindAllAttributeConnectionPaths(std::function<bool (UsdAttribute const &)> const & pred=nullptr,bool recurseOnSources=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781899"></a>

## UsdPrim::CreateRelationship

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1817 · prototype

```
USD_API UsdRelationship UsdPrim::CreateRelationship(const TfToken & relName,bool custom=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781900"></a>

## UsdPrim::CreateRelationship

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1825 · prototype

```
USD_API UsdRelationship UsdPrim::CreateRelationship(const std::vector<std::string> & nameElts,bool custom=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781901"></a>

## UsdPrim::GetRelationships

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1831 · prototype

```
USD_API std::vector<UsdRelationship> UsdPrim::GetRelationships() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781902"></a>

## UsdPrim::GetAuthoredRelationships

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1836 · prototype

```
USD_API std::vector<UsdRelationship> UsdPrim::GetAuthoredRelationships() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781903"></a>

## UsdPrim::GetRelationship

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1851 · prototype

```
USD_API UsdRelationship UsdPrim::GetRelationship(const TfToken & relName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781904"></a>

## UsdPrim::HasRelationship

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1856 · prototype

```
USD_API bool UsdPrim::HasRelationship(const TfToken & relName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781905"></a>

## UsdPrim::FindAllRelationshipTargetPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1866 · prototype

```
USD_API SdfPathVector UsdPrim::FindAllRelationshipTargetPaths(Usd_PrimFlagsPredicate const & traversalPredicate,std::function<bool (UsdRelationship const &)> const & pred=nullptr,bool recurseOnTargets=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781906"></a>

## UsdPrim::FindAllRelationshipTargetPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1876 · prototype

```
USD_API SdfPathVector UsdPrim::FindAllRelationshipTargetPaths(std::function<bool (UsdRelationship const &)> const & pred=nullptr,bool recurseOnTargets=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781907"></a>

## UsdPrim::ClearPayload

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1893 · prototype

```
USD_API bool UsdPrim::ClearPayload() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781908"></a>

## UsdPrim::HasPayload

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1900 · prototype

```
USD_API bool UsdPrim::HasPayload() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781909"></a>

## UsdPrim::SetPayload

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1908 · prototype

```
USD_API bool UsdPrim::SetPayload(const SdfPayload & payload) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781910"></a>

## UsdPrim::SetPayload

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1913 · prototype

```
USD_API bool UsdPrim::SetPayload(const std::string & assetPath,const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781911"></a>

## UsdPrim::SetPayload

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1920 · prototype

```
USD_API bool UsdPrim::SetPayload(const SdfLayerHandle & layer,const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781912"></a>

## UsdPrim::GetPayloads

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1936 · prototype

```
USD_API UsdPayloads UsdPrim::GetPayloads() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781913"></a>

## UsdPrim::HasAuthoredPayloads

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1940 · prototype

```
USD_API bool UsdPrim::HasAuthoredPayloads() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781914"></a>

## UsdPrim::Load

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1948 · prototype

```
USD_API void UsdPrim::Load(UsdLoadPolicy policy=UsdLoadWithDescendants) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781915"></a>

## UsdPrim::Unload

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1954 · prototype

```
USD_API void UsdPrim::Unload() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781916"></a>

## UsdPrim::GetReferences

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1970 · prototype

```
USD_API UsdReferences UsdPrim::GetReferences() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781917"></a>

## UsdPrim::HasAuthoredReferences

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1974 · prototype

```
USD_API bool UsdPrim::HasAuthoredReferences() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781918"></a>

## UsdPrim::GetInherits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1990 · prototype

```
USD_API UsdInherits UsdPrim::GetInherits() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781919"></a>

## UsdPrim::HasAuthoredInherits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 1994 · prototype

```
USD_API bool UsdPrim::HasAuthoredInherits() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781920"></a>

## UsdPrim::GetSpecializes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2008 · prototype

```
USD_API UsdSpecializes UsdPrim::GetSpecializes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781921"></a>

## UsdPrim::HasAuthoredSpecializes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2012 · prototype

```
USD_API bool UsdPrim::HasAuthoredSpecializes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781922"></a>

## UsdPrim::IsInstanceable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2026 · function

```
bool UsdPrim::IsInstanceable() const
```

AST · строки 2026–2030

```
2027 Объявляет — bool instanceable = false;
2028 Возвращает GetMetadata(SdfFieldKeys->Instanceable, &instanceable) && instanceable
```

<a id="sym-781923"></a>

## UsdPrim::SetInstanceable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2034 · function

```
bool UsdPrim::SetInstanceable(bool instanceable) const
```

Возвращает результат SetMetadata с аргументами SdfFieldKeys->Instanceable, instanceable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2034–2036

```
2035 Возвращает SetMetadata(SdfFieldKeys->Instanceable, instanceable)
```

<a id="sym-781924"></a>

## UsdPrim::ClearInstanceable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2040 · function

```
bool UsdPrim::ClearInstanceable() const
```

Возвращает результат ClearMetadata с аргументами SdfFieldKeys->Instanceable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2040–2042

```
2041 Возвращает ClearMetadata(SdfFieldKeys->Instanceable)
```

<a id="sym-781925"></a>

## UsdPrim::HasAuthoredInstanceable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2046 · function

```
bool UsdPrim::HasAuthoredInstanceable() const
```

Возвращает результат HasAuthoredMetadata с аргументами SdfFieldKeys->Instanceable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2046–2048

```
2047 Возвращает HasAuthoredMetadata(SdfFieldKeys->Instanceable)
```

<a id="sym-781926"></a>

## UsdPrim::IsInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2055 · function

```
bool UsdPrim::IsInstance() const
```

AST · строки 2055–2055

```
2055 Возвращает _Prim()->IsInstance()
```

<a id="sym-781927"></a>

## UsdPrim::IsInstanceProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2060 · function

```
bool UsdPrim::IsInstanceProxy() const
```

AST · строки 2060–2062

```
2061 Возвращает Usd_IsInstanceProxy(_Prim(), _ProxyPrimPath())
```

<a id="sym-781928"></a>

## UsdPrim::IsPrototypePath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2072 · prototype

```
USD_API bool UsdPrim::IsPrototypePath(const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-781929"></a>

## UsdPrim::IsPathInPrototype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2079 · prototype

```
USD_API bool UsdPrim::IsPathInPrototype(const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-781930"></a>

## UsdPrim::IsPrototype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2085 · function

```
bool UsdPrim::IsPrototype() const
```

AST · строки 2085–2085

```
2085 Возвращает _Prim()->IsPrototype()
```

<a id="sym-781931"></a>

## UsdPrim::IsInPrototype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2091 · function

```
bool UsdPrim::IsInPrototype() const
```

AST · строки 2091–2094

```
2092 Возвращает (IsInstanceProxy() ? IsPathInPrototype(GetPrimPath()) : _Prim()->IsInPrototype())
```

<a id="sym-781932"></a>

## UsdPrim::GetPrototype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2099 · prototype

```
USD_API UsdPrim UsdPrim::GetPrototype() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781933"></a>

## UsdPrim::GetPrimInPrototype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2104 · function

```
UsdPrim UsdPrim::GetPrimInPrototype() const
```

AST · строки 2104–2109

```
2105 Если (IsInstanceProxy())
2106   Возвращает UsdPrim(_Prim(), SdfPath())
2108 Возвращает UsdPrim()
```

<a id="sym-781934"></a>

## UsdPrim::GetInstances

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2117 · prototype

```
USD_API std::vector<UsdPrim> UsdPrim::GetInstances() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781935"></a>

## UsdPrim::GetPrimIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2147 · function

```
const PcpPrimIndex & UsdPrim::GetPrimIndex() const
```

Границы Ctags · строки 2147–2147

```
2147 Возвращает _Prim()->GetPrimIndex()
```

<a id="sym-781936"></a>

## UsdPrim::ComputeExpandedPrimIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2170 · prototype

```
USD_API PcpPrimIndex UsdPrim::ComputeExpandedPrimIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781937"></a>

## UsdPrim::MakeResolveTargetUpToEditTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2180 · prototype

```
USD_API UsdResolveTarget UsdPrim::MakeResolveTargetUpToEditTarget(const UsdEditTarget & editTarget) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781938"></a>

## UsdPrim::MakeResolveTargetStrongerThanEditTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2191 · prototype

```
USD_API UsdResolveTarget UsdPrim::MakeResolveTargetStrongerThanEditTarget(const UsdEditTarget & editTarget) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781939"></a>

## UsdPrim::_ProtoToInstancePathMap::MapProtoToInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2201 · prototype

```
SdfPath UsdPrim::_ProtoToInstancePathMap::MapProtoToInstance(SdfPath const & protoPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781940"></a>

## UsdPrim::UsdPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2221 · function

```
UsdPrim::UsdPrim(const Usd_PrimDataHandle & primData,const SdfPath & proxyPrimPath)
```

AST · строки 2221–2223

```
2223 Инициализирует — : UsdObject(primData, proxyPrimPath)
2223 Пустое тело функции.
```

<a id="sym-781941"></a>

## UsdPrim::UsdPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2226 · function

```
UsdPrim::UsdPrim(UsdObjType objType,const Usd_PrimDataHandle & prim,const SdfPath & proxyPrimPath,const TfToken & propName)
```

AST · строки 2226–2230

```
2230 Инициализирует — : UsdObject(objType, prim, proxyPrimPath, propName)
2230 Пустое тело функции.
```

<a id="sym-781942"></a>

## UsdPrim::_MakeSiblingRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2234 · prototype

```
SiblingRange UsdPrim::_MakeSiblingRange(const Usd_PrimFlagsPredicate & pred) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781943"></a>

## UsdPrim::_MakeDescendantsRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2238 · prototype

```
SubtreeRange UsdPrim::_MakeDescendantsRange(const Usd_PrimFlagsPredicate & pred) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781944"></a>

## UsdPrim::_MakeProperties

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2242 · prototype

```
std::vector<UsdProperty> UsdPrim::_MakeProperties(const TfTokenVector & names) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781945"></a>

## UsdPrim::_GetPropertyNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2245 · prototype

```
TfTokenVector UsdPrim::_GetPropertyNames(bool onlyAuthored,bool applyOrder=true,const PropertyPredicateFunc & predicate={}) const
```

Комментарий исходника

```
Helper for Get{Authored}{PropertyNames,Properties}
```

<a id="sym-781946"></a>

## UsdPrim::_GetPropertiesInNamespace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2252 · prototype

```
std::vector<UsdProperty> UsdPrim::_GetPropertiesInNamespace(const std::string & namespaces,bool onlyAuthored) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781947"></a>

## UsdPrim::_GetAttributes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2257 · prototype

```
std::vector<UsdAttribute> UsdPrim::_GetAttributes(bool onlyAuthored,bool applyOrder=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781948"></a>

## UsdPrim::_GetRelationships

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2261 · prototype

```
std::vector<UsdRelationship> UsdPrim::_GetRelationships(bool onlyAuthored,bool applyOrder=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781949"></a>

## UsdPrim::_GetSourcePrimIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2273 · function

```
const PcpPrimIndex & UsdPrim::_GetSourcePrimIndex() const
```

Границы Ctags · строки 2273–2274

```
2274 Возвращает _Prim()->GetSourcePrimIndex()
```

<a id="sym-781950"></a>

## UsdPrim::_MakeResolveTargetFromEditTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2279 · prototype

```
UsdResolveTarget UsdPrim::_MakeResolveTargetFromEditTarget(const UsdEditTarget & editTarget,bool makeAsStrongerThan) const
```

Реализация для этой записи пока не установлена.

<a id="sym-781951"></a>

## UsdPrim::_GetProtoToInstancePathMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2283 · prototype

```
_ProtoToInstancePathMap UsdPrim::_GetProtoToInstancePathMap() const
```

Реализация для этой записи пока не установлена.

<a id="sym-781952"></a>

## UsdPrimSiblingIterator::_PtrProxy::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2293 · function

```
UsdPrim * UsdPrimSiblingIterator::_PtrProxy::operator ->()
```

Применяет унарный оператор & к _prim и возвращает результат.

AST · строки 2293–2293

```
2293 Возвращает &_prim
```

<a id="sym-781953"></a>

## UsdPrimSiblingIterator::_PtrProxy::_PtrProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2296 · function

```
UsdPrimSiblingIterator::_PtrProxy::_PtrProxy(const UsdPrim & prim)
```

AST · строки 2296–2296

```
2296 Инициализирует — : _prim(prim)
2296 Пустое тело функции.
```

<a id="sym-781954"></a>

## UsdPrimSiblingIterator::UsdPrimSiblingIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2307 · prototype

```
UsdPrimSiblingIterator::UsdPrimSiblingIterator()
```

Явное объявление · строки 2307–2307

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-781955"></a>

## UsdPrimSiblingIterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2310 · function

```
reference UsdPrimSiblingIterator::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2310–2310

```
2310 Возвращает dereference()
```

<a id="sym-781956"></a>

## UsdPrimSiblingIterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2313 · function

```
pointer UsdPrimSiblingIterator::operator ->() const
```

AST · строки 2313–2313

```
2313 Возвращает pointer(dereference())
```

<a id="sym-781957"></a>

## UsdPrimSiblingIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2316 · function

```
UsdPrimSiblingIterator & UsdPrimSiblingIterator::operator ++()
```

Границы Ctags · строки 2316–2319

```
2317 Вызывает increment()
2318 Возвращает *this
```

<a id="sym-781958"></a>

## UsdPrimSiblingIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2322 · function

```
UsdPrimSiblingIterator UsdPrimSiblingIterator::operator ++(int)
```

AST · строки 2322–2326

```
2323 Объявляет — UsdPrimSiblingIterator result = *this;
2324 Вызывает increment()
2325 Возвращает result
```

<a id="sym-781959"></a>

## UsdPrimSiblingIterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2328 · function

```
bool UsdPrimSiblingIterator::operator ==(const UsdPrimSiblingIterator & other) const
```

Возвращает результат equal с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2328–2330

```
2329 Возвращает equal(other)
```

<a id="sym-781960"></a>

## UsdPrimSiblingIterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2332 · function

```
bool UsdPrimSiblingIterator::operator !=(const UsdPrimSiblingIterator & other) const
```

AST · строки 2332–2334

```
2333 Возвращает !equal(other)
```

<a id="sym-781961"></a>

## UsdPrimSiblingIterator::UsdPrimSiblingIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2340 · function

```
UsdPrimSiblingIterator::UsdPrimSiblingIterator(const _UnderlyingIterator & i,const SdfPath & proxyPrimPath,const Usd_PrimFlagsPredicate & predicate)
```

AST · строки 2340–2351

```
2343 Инициализирует — : _underlyingIterator(i) , _proxyPrimPath(proxyPrimPath) , _predicate(predicate)
2347 Если (_underlyingIterator && !Usd_EvalPredicate(_predicate, _underlyingIterator, _proxyPrimPath))
2350   Вызывает increment()
```

<a id="sym-781962"></a>

## UsdPrimSiblingIterator::equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2353 · function

```
bool UsdPrimSiblingIterator::equal(const UsdPrimSiblingIterator & other) const
```

AST · строки 2353–2357

```
2354 Возвращает _underlyingIterator == other._underlyingIterator && _proxyPrimPath == other._proxyPrimPath && _predicate == other._predicate
```

<a id="sym-781963"></a>

## UsdPrimSiblingIterator::increment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2359 · function

```
void UsdPrimSiblingIterator::increment()
```

AST · строки 2359–2365

```
2360 Если (Usd_MoveToNextSiblingOrParent(_underlyingIterator, _proxyPrimPath, _predicate))
2362   Записывает в _underlyingIterator значение nullptr
2363   Записывает в _proxyPrimPath значение SdfPath()
```

<a id="sym-781964"></a>

## UsdPrimSiblingIterator::dereference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2367 · function

```
reference UsdPrimSiblingIterator::dereference() const
```

Возвращает результат UsdPrim с аргументами _underlyingIterator, _proxyPrimPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2367–2369

```
2368 Возвращает UsdPrim(_underlyingIterator, _proxyPrimPath)
```

<a id="sym-781965"></a>

## UsdPrimSiblingRange::UsdPrimSiblingRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2393 · prototype

```
UsdPrimSiblingRange::UsdPrimSiblingRange()
```

Явное объявление · строки 2393–2393

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-781966"></a>

## UsdPrimSiblingRange::UsdPrimSiblingRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2396 · function

```
UsdPrimSiblingRange::UsdPrimSiblingRange(UsdPrimSiblingIterator begin,UsdPrimSiblingIterator end)
```

AST · строки 2396–2398

```
2397 Инициализирует — : _begin(begin), _end(end)
2398 Пустое тело функции.
```

<a id="sym-781967"></a>

## UsdPrimSiblingRange::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2401 · function

```
iterator UsdPrimSiblingRange::begin() const
```

AST · строки 2401–2401

```
2401 Возвращает _begin
```

<a id="sym-781968"></a>

## UsdPrimSiblingRange::cbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2404 · function

```
const_iterator UsdPrimSiblingRange::cbegin() const
```

AST · строки 2404–2404

```
2404 Возвращает _begin
```

<a id="sym-781969"></a>

## UsdPrimSiblingRange::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2407 · function

```
iterator UsdPrimSiblingRange::end() const
```

AST · строки 2407–2407

```
2407 Возвращает _end
```

<a id="sym-781970"></a>

## UsdPrimSiblingRange::cend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2410 · function

```
const_iterator UsdPrimSiblingRange::cend() const
```

AST · строки 2410–2410

```
2410 Возвращает _end
```

<a id="sym-781971"></a>

## UsdPrimSiblingRange::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2413 · function

```
UsdPrimSiblingRange::operator bool() const
```

Границы Ctags · строки 2413–2413

```
2413 Возвращает !empty()
```

<a id="sym-781972"></a>

## UsdPrimSiblingRange::equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2416 · function

```
bool UsdPrimSiblingRange::equal(const UsdPrimSiblingRange & other) const
```

AST · строки 2416–2418

```
2417 Возвращает _begin == other._begin && _end == other._end
```

<a id="sym-781973"></a>

## UsdPrimSiblingRange::front

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2421 · function

```
reference UsdPrimSiblingRange::front() const
```

AST · строки 2421–2424

```
2422 Вызывает TF_DEV_AXIOM(!empty())
2423 Возвращает *begin()
```

<a id="sym-781974"></a>

## UsdPrimSiblingRange::advance_begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2427 · function

```
UsdPrimSiblingRange & UsdPrimSiblingRange::advance_begin(difference_type n)
```

Границы Ctags · строки 2427–2430

```
2428 Вызывает std::advance(_begin, n)
2429 Возвращает *this
```

<a id="sym-781975"></a>

## UsdPrimSiblingRange::advance_end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2433 · function

```
UsdPrimSiblingRange & UsdPrimSiblingRange::advance_end(difference_type n)
```

Границы Ctags · строки 2433–2436

```
2434 Вызывает std::advance(_end, n)
2435 Возвращает *this
```

<a id="sym-781976"></a>

## UsdPrimSiblingRange::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2439 · function

```
bool UsdPrimSiblingRange::empty() const
```

AST · строки 2439–2439

```
2439 Возвращает begin() == end()
```

<a id="sym-781977"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2443 · function

```
bool operator ==(const UsdPrimSiblingRange & lhs,const UsdPrimSiblingRange & rhs)
```

Возвращает результат lhs.equal с аргументами rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2443–2446

```
2445 Возвращает lhs.equal(rhs)
```

<a id="sym-781978"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2450 · function

```
bool operator ==(const UsdPrimSiblingRange & lhs,const ForwardRange & rhs)
```

AST · строки 2450–2460

```
2452 Операция — static_assert( std::is_same<typename decltype(std::cbegin(rhs))::iterator_category, std::forward_iterator_tag>::value, "rhs must be a forward iterator." );
2457 Возвращает (std::distance(std::cbegin(lhs), std::cend(lhs)) == std::distance(std::cbegin(rhs), std::cend(rhs))) && std::equal(std::cbegin(lhs), std::cend(lhs), std::cbegin(rhs))
```

<a id="sym-781979"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2464 · function

```
bool operator ==(const ForwardRange & lhs,const UsdPrimSiblingRange & rhs)
```

Результат определяет оператор == для левого операнда rhs и правого операнда lhs.

AST · строки 2464–2467

```
2466 Возвращает rhs == lhs
```

<a id="sym-781980"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2470 · function

```
bool operator !=(const UsdPrimSiblingRange & lhs,const UsdPrimSiblingRange & rhs)
```

AST · строки 2470–2473

```
2472 Возвращает !lhs.equal(rhs)
```

<a id="sym-781981"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2477 · function

```
bool operator !=(const ForwardRange & lhs,const UsdPrimSiblingRange & rhs)
```

AST · строки 2477–2480

```
2479 Возвращает !(lhs == rhs)
```

<a id="sym-781982"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2484 · function

```
bool operator !=(const UsdPrimSiblingRange & lhs,const ForwardRange & rhs)
```

AST · строки 2484–2487

```
2486 Возвращает !(lhs == rhs)
```

<a id="sym-781983"></a>

## UsdPrim::GetFilteredChildren

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2502 · function

```
UsdPrimSiblingRange UsdPrim::GetFilteredChildren(const Usd_PrimFlagsPredicate & pred) const
```

AST · строки 2502–2506

```
2504 Возвращает _MakeSiblingRange( Usd_CreatePredicateForTraversal(_Prim(), _ProxyPrimPath(), pred))
```

<a id="sym-781984"></a>

## UsdPrim::GetAllChildren

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2509 · function

```
UsdPrimSiblingRange UsdPrim::GetAllChildren() const
```

Возвращает результат GetFilteredChildren с аргументами UsdPrimAllPrimsPredicate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2509–2512

```
2511 Возвращает GetFilteredChildren(UsdPrimAllPrimsPredicate)
```

<a id="sym-781985"></a>

## UsdPrim::GetChildren

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2515 · function

```
UsdPrimSiblingRange UsdPrim::GetChildren() const
```

Возвращает результат GetFilteredChildren с аргументами UsdPrimDefaultPredicate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2515–2518

```
2517 Возвращает GetFilteredChildren(UsdPrimDefaultPredicate)
```

<a id="sym-781986"></a>

## UsdPrim::_MakeSiblingRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2522 · function

```
UsdPrim::SiblingRange UsdPrim::_MakeSiblingRange(const Usd_PrimFlagsPredicate & pred) const
```

AST · строки 2522–2533

```
2523 Объявляет — Usd_PrimDataConstPtr firstChild = get_pointer(_Prim());
2524 Объявляет — SdfPath firstChildPath = _ProxyPrimPath();
2525 Если (!Usd_MoveToChild(firstChild, firstChildPath, pred))
2526   Записывает в firstChild значение nullptr
2527   Записывает в firstChildPath значение SdfPath()
2530 Возвращает SiblingRange( SiblingIterator(firstChild, firstChildPath, pred), SiblingIterator(nullptr, SdfPath(), pred))
```

<a id="sym-781987"></a>

## UsdPrimSubtreeIterator::_PtrProxy::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2542 · function

```
UsdPrim * UsdPrimSubtreeIterator::_PtrProxy::operator ->()
```

Применяет унарный оператор & к _prim и возвращает результат.

AST · строки 2542–2542

```
2542 Возвращает &_prim
```

<a id="sym-781988"></a>

## UsdPrimSubtreeIterator::_PtrProxy::_PtrProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2545 · function

```
UsdPrimSubtreeIterator::_PtrProxy::_PtrProxy(const UsdPrim & prim)
```

AST · строки 2545–2545

```
2545 Инициализирует — : _prim(prim)
2545 Пустое тело функции.
```

<a id="sym-781989"></a>

## UsdPrimSubtreeIterator::UsdPrimSubtreeIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2556 · prototype

```
UsdPrimSubtreeIterator::UsdPrimSubtreeIterator()
```

Явное объявление · строки 2556–2556

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-781990"></a>

## UsdPrimSubtreeIterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2559 · function

```
reference UsdPrimSubtreeIterator::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2559–2559

```
2559 Возвращает dereference()
```

<a id="sym-781991"></a>

## UsdPrimSubtreeIterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2561 · function

```
pointer UsdPrimSubtreeIterator::operator ->() const
```

AST · строки 2561–2561

```
2561 Возвращает pointer(dereference())
```

<a id="sym-781992"></a>

## UsdPrimSubtreeIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2564 · function

```
UsdPrimSubtreeIterator & UsdPrimSubtreeIterator::operator ++()
```

Границы Ctags · строки 2564–2567

```
2565 Вызывает increment()
2566 Возвращает *this
```

<a id="sym-781993"></a>

## UsdPrimSubtreeIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2570 · function

```
UsdPrimSubtreeIterator UsdPrimSubtreeIterator::operator ++(int)
```

AST · строки 2570–2574

```
2571 Объявляет — UsdPrimSubtreeIterator result;
2572 Вызывает increment()
2573 Возвращает result
```

<a id="sym-781994"></a>

## UsdPrimSubtreeIterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2577 · function

```
bool UsdPrimSubtreeIterator::operator ==(const UsdPrimSubtreeIterator & other) const
```

Возвращает результат equal с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2577–2579

```
2578 Возвращает equal(other)
```

<a id="sym-781995"></a>

## UsdPrimSubtreeIterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2582 · function

```
bool UsdPrimSubtreeIterator::operator !=(const UsdPrimSubtreeIterator & other) const
```

AST · строки 2582–2584

```
2583 Возвращает !equal(other)
```

<a id="sym-781996"></a>

## UsdPrimSubtreeIterator::UsdPrimSubtreeIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2591 · function

```
UsdPrimSubtreeIterator::UsdPrimSubtreeIterator(const _UnderlyingIterator & i,const SdfPath & proxyPrimPath,const Usd_PrimFlagsPredicate & predicate)
```

AST · строки 2591–2607

```
2594 Инициализирует — : _underlyingIterator(i) , _proxyPrimPath(proxyPrimPath) , _predicate(predicate)
2598 Если (_underlyingIterator && !Usd_EvalPredicate(_predicate, _underlyingIterator, _proxyPrimPath))
2601   Если (Usd_MoveToNextSiblingOrParent(_underlyingIterator, _proxyPrimPath, _predicate))
2603     Записывает в _underlyingIterator значение nullptr
2604     Записывает в _proxyPrimPath значение SdfPath()
```

<a id="sym-781997"></a>

## UsdPrimSubtreeIterator::equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2609 · function

```
bool UsdPrimSubtreeIterator::equal(const UsdPrimSubtreeIterator & other) const
```

AST · строки 2609–2613

```
2610 Возвращает _underlyingIterator == other._underlyingIterator && _proxyPrimPath == other._proxyPrimPath && _predicate == other._predicate
```

<a id="sym-781998"></a>

## UsdPrimSubtreeIterator::increment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2615 · function

```
void UsdPrimSubtreeIterator::increment()
```

AST · строки 2615–2622

```
2616 Если (!Usd_MoveToChild(_underlyingIterator, _proxyPrimPath, _predicate))
2618   Цикл с условием — while (Usd_MoveToNextSiblingOrParent(_underlyingIterator, _proxyPrimPath, _predicate))
```

<a id="sym-781999"></a>

## UsdPrimSubtreeIterator::dereference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2624 · function

```
reference UsdPrimSubtreeIterator::dereference() const
```

Возвращает результат UsdPrim с аргументами _underlyingIterator, _proxyPrimPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2624–2626

```
2625 Возвращает UsdPrim(_underlyingIterator, _proxyPrimPath)
```

<a id="sym-782000"></a>

## UsdPrimSubtreeRange::UsdPrimSubtreeRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/usd/prim.h, строка 2650 · prototype

```
UsdPrimSubtreeRange::UsdPrimSubtreeRange()
```

Явное объявление · строки 2650–2650

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

