# Записи 511001–512000

[По модулям](README.md) · [Предыдущий том](symbols-0511.md) · [Следующий том](symbols-0513.md)

<a id="sym-511001"></a>

## UMovieGraphValueContainer::SetValueObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 176 · function

```
bool UMovieGraphValueContainer::SetValueObject(T * InValue)
```

AST · строки 176–179

```
178 Возвращает MultiValueContainer->SetValueObject<T>(PropertyName, InValue)
```

<a id="sym-511002"></a>

## UMovieGraphValueContainer::GetValueType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 183 · prototype

```
UE_API EMovieGraphValueType UMovieGraphValueContainer::GetValueType() const
```

[Разбор связанной реализации](symbols-0511.md#sym-510959)

Комментарий исходника

```
Gets the type of the stored data.
```

<a id="sym-511003"></a>

## UMovieGraphValueContainer::SetValueType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 187 · prototype

```
UE_API void UMovieGraphValueContainer::SetValueType(EMovieGraphValueType ValueType,UObject * InValueTypeObject=nullptr)
```

[Разбор связанной реализации](symbols-0511.md#sym-510960)

Комментарий исходника

```
Sets the type of the stored data. Enums, structs, and classes must specify a value type object.
```

<a id="sym-511004"></a>

## UMovieGraphValueContainer::GetValueTypeObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 191 · prototype

```
UE_API const UObject * UMovieGraphValueContainer::GetValueTypeObject() const
```

[Разбор связанной реализации](symbols-0511.md#sym-510961)

Комментарий исходника

```
Gets the object that defines the enum, struct, or class.
```

<a id="sym-511005"></a>

## UMovieGraphValueContainer::SetValueTypeObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 195 · prototype

```
UE_API void UMovieGraphValueContainer::SetValueTypeObject(const UObject * ValueTypeObject)
```

[Разбор связанной реализации](symbols-0511.md#sym-510962)

Комментарий исходника

```
Sets the object that defines the enum, struct, or class.
```

<a id="sym-511006"></a>

## UMovieGraphValueContainer::GetValueContainerType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 199 · prototype

```
UE_API EMovieGraphContainerType UMovieGraphValueContainer::GetValueContainerType() const
```

[Разбор связанной реализации](symbols-0511.md#sym-510963)

Комментарий исходника

```
Gets the container type of the stored value.
```

<a id="sym-511007"></a>

## UMovieGraphValueContainer::SetValueContainerType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 203 · prototype

```
UE_API void UMovieGraphValueContainer::SetValueContainerType(EMovieGraphContainerType ContainerType)
```

[Разбор связанной реализации](symbols-0511.md#sym-510964)

Комментарий исходника

```
Sets the container type of the stored value.
```

<a id="sym-511008"></a>

## UMovieGraphValueContainer::GetArrayRef

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 209 · prototype

```
UE_API TValueOrError<FPropertyBagArrayRef,EPropertyBagResult> UMovieGraphValueContainer::GetArrayRef()
```

[Разбор связанной реализации](symbols-0511.md#sym-510965)

Комментарий исходника

```
Gets a reference to the array backing the value, if any. GetValueContainerType() will return
EMovieGraphContainerType::Array if the value is holding an array.
```

<a id="sym-511009"></a>

## UMovieGraphValueContainer::SetPropertyName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 215 · prototype

```
UE_API void UMovieGraphValueContainer::SetPropertyName(const FName & InName)
```

[Разбор связанной реализации](symbols-0511.md#sym-510928)

Комментарий исходника

```
Sets the name of the property that the value container holds. This is mostly unneeded unless the display name
of the property is important (eg, in the details panel).
```

<a id="sym-511010"></a>

## UMovieGraphValueContainer::GetPropertyName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 218 · prototype

```
UE_API FName UMovieGraphValueContainer::GetPropertyName() const
```

[Разбор связанной реализации](symbols-0511.md#sym-510929)

Комментарий исходника

```
Gets the name of the property that the value container holds.
```

<a id="sym-511011"></a>

## UMovieGraphValueContainer::PostLoad

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 221 · prototype

```
void UMovieGraphValueContainer::PostLoad()
```

[Разбор связанной реализации](symbols-0511.md#sym-510930)

<a id="sym-511012"></a>

## UMovieGraphValueContainer::SetFromDesc

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 229 · prototype

```
UE_API void UMovieGraphValueContainer::SetFromDesc(const FPropertyBagPropertyDesc * InDesc,const FString & InString)
```

[Разбор связанной реализации](symbols-0511.md#sym-510966)

<a id="sym-511013"></a>

## UE::MovieGraph::ValueUtils::GetTypesForFProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueUtils.h, строка 11 · prototype

```
bool UE::MovieGraph::ValueUtils::GetTypesForFProperty(const FProperty * InProperty,EMovieGraphValueType & OutValueType,TObjectPtr<UObject> & OutValueTypeObject)
```

[Разбор связанной реализации](symbols-0510.md#sym-509119)

Комментарий исходника

```
Gets the value type and value type object for a given FProperty. Returns true if the types could be determined, else false.
```

<a id="sym-511014"></a>

## FMovieGraphValueViewProperty::FMovieGraphValueViewProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 10 · function

```
FMovieGraphValueViewProperty::FMovieGraphValueViewProperty(const FName & InPropertyName,const EMovieGraphValueType ValueType,const TObjectPtr<UObject> & InValueTypeObject,const TMap<FName,FString> & InMetadata)
```

AST · строки 10–18

```
12 Инициализирует — : PropertyName(InPropertyName) , ValueType(ValueType) , ValueTypeObject(InValueTypeObject) , Metadata(InMetadata)
16 Пустое тело функции.
```

<a id="sym-511015"></a>

## UMovieGraphValueView::UMovieGraphValueView

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 20 · function

```
UMovieGraphValueView::UMovieGraphValueView(FInstancedPropertyBag * InPropertyBag)
```

Выполняет присваивание PropertyBag из InPropertyBag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–23

```
22 Записывает в PropertyBag значение InPropertyBag
```

<a id="sym-511016"></a>

## UMovieGraphValueView::ViewProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 25 · function

```
void UMovieGraphValueView::ViewProperties(FInstancedPropertyBag * InPropertyBag)
```

Выполняет присваивание PropertyBag из InPropertyBag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в PropertyBag значение InPropertyBag
```

<a id="sym-511017"></a>

## UMovieGraphValueView::IsValid

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 30 · function

```
bool UMovieGraphValueView::IsValid() const
```

AST · строки 30–33

```
32 Возвращает PropertyBag && PropertyBag->IsValid()
```

<a id="sym-511018"></a>

## UMovieGraphValueView::AddProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 35 · function

```
bool UMovieGraphValueView::AddProperty(const FName & InPropertyName,const EMovieGraphValueType ValueType,UObject * InValueTypeObject,const TMap<FName,FString> & InMetadata)
```

AST · строки 35–55

```
37 Если (!bAllowPropertyAddRemove)
39   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Adding properties via this value view is not allowed; it was marked as non-mutable.")
40   Возвращает false
43 Вызывает Modify()
45 Объявляет — FMovieGraphValueViewProperty NewProperty;
46 Записывает в NewProperty.PropertyName значение InPropertyName
47 Записывает в NewProperty.ValueType значение ValueType
48 Записывает в NewProperty.ValueTypeObject значение InValueTypeObject
49 Записывает в NewProperty.Metadata значение InMetadata
51 Объявляет — TArray<FMovieGraphValueViewProperty> NewProperties;
52 Вызывает NewProperties.Emplace(MoveTemp(NewProperty))
54 Возвращает AddProperties(NewProperties)
```

<a id="sym-511019"></a>

## UMovieGraphValueView::AddProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 57 · function

```
bool UMovieGraphValueView::AddProperties(const TArray<FMovieGraphValueViewProperty> & InProperties)
```

AST · строки 57–87

```
59 Если (!bAllowPropertyAddRemove)
61   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Adding properties via this value view is not allowed; it was marked as non-mutable.")
62   Возвращает false
65 Вызывает Modify()
67 Объявляет — TArray<FPropertyBagPropertyDesc> NewPropertyDescs;
69 Перебор — for (const FMovieGraphValueViewProperty& NewProperty : InProperties)
71   Объявляет — FPropertyBagPropertyDesc NewDesc( NewProperty.PropertyName, static_cast<EPropertyBagPropertyType>(NewProperty.ValueType), NewProperty.ValueTypeObject);
74   Записывает в NewDesc.ID значение FGuid::NewGuid()
76   Ветка препроцессора — #if WITH_EDITOR
77     Перебор — for (const TPair<FName, FString>& MetadataPair : NewProperty.Metadata)
79       Вызывает NewDesc.MetaData.Add(FPropertyBagPropertyDescMetaData(MetadataPair.Key, MetadataPair.Value))
83   Вызывает NewPropertyDescs.Add(NewDesc)
86 Возвращает PropertyBag->AddProperties(NewPropertyDescs) == EPropertyBagAlterationResult::Success
```

<a id="sym-511020"></a>

## UMovieGraphValueView::RemoveProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 89 · function

```
bool UMovieGraphValueView::RemoveProperty(const FName & InPropertyName)
```

AST · строки 89–101

```
91 Если (!bAllowPropertyAddRemove)
93   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Removing properties via this value view is not allowed; it was marked as non-mutable.")
94   Возвращает false
97 Вызывает Modify()
99 Объявляет — const EPropertyBagAlterationResult Result = PropertyBag->RemovePropertyByName(InPropertyName);
100 Возвращает Result == EPropertyBagAlterationResult::Success
```

<a id="sym-511021"></a>

## UMovieGraphValueView::RemoveAllProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 103 · function

```
void UMovieGraphValueView::RemoveAllProperties()
```

AST · строки 103–114

```
105 Если (!bAllowPropertyAddRemove)
107   Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Removing properties via this value view is not allowed; it was marked as non-mutable.")
108   Завершает вызов без значения
111 Вызывает Modify()
113 Вызывает PropertyBag->Reset()
```

<a id="sym-511022"></a>

## UMovieGraphValueView::HasProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 116 · function

```
bool UMovieGraphValueView::HasProperty(const FName & InPropertyName) const
```

AST · строки 116–119

```
118 Возвращает PropertyBag->FindPropertyDescByName(InPropertyName) != nullptr
```

<a id="sym-511023"></a>

## UMovieGraphValueView::GetNumProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 121 · function

```
int32 UMovieGraphValueView::GetNumProperties() const
```

Возвращает результат PropertyBag->GetNumPropertiesInBag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает PropertyBag->GetNumPropertiesInBag()
```

<a id="sym-511024"></a>

## UMovieGraphValueView::GetPropertyNames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 126 · function

```
TArray<FName> UMovieGraphValueView::GetPropertyNames() const
```

AST · строки 126–142

```
128 Объявляет — TArray<FName> PropertyNames;
130 Если (const UPropertyBag* Bag = PropertyBag->GetPropertyBagStruct())
132   Объявляет — TConstArrayView<FPropertyBagPropertyDesc> PropertyDescs = Bag->GetPropertyDescs();
133   Вызывает PropertyNames.Reserve(PropertyDescs.Num())
135   Перебор — for (const FPropertyBagPropertyDesc& Desc : PropertyDescs)
137     Вызывает PropertyNames.Add(Desc.Name)
141 Возвращает PropertyNames
```

<a id="sym-511025"></a>

## UMovieGraphValueView::GetPropertyMetadata

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 145 · function

```
TMap<FName,FString> UMovieGraphValueView::GetPropertyMetadata(const FName & InPropertyName) const
```

AST · строки 145–158

```
147 Объявляет — TMap<FName, FString> MetadataMap;
149 Если (const FPropertyBagPropertyDesc* Desc = PropertyBag->FindPropertyDescByName(InPropertyName))
151   Перебор — for (const FPropertyBagPropertyDescMetaData& MetadataEntry : Desc->MetaData)
153     Вызывает MetadataMap.Add(MetadataEntry.Key, MetadataEntry.Value)
157 Возвращает MetadataMap
```

<a id="sym-511026"></a>

## UMovieGraphValueView::GetValueBool

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 161 · function

```
bool UMovieGraphValueView::GetValueBool(const FName & InPropertyName,bool & bOutValue) const
```

AST · строки 161–165

```
163 Объявляет — TValueOrError<bool, EPropertyBagResult> Result = PropertyBag->GetValueBool(InPropertyName);
164 Возвращает UE::MovieGraph::Private::GetOptionalValue<bool>(Result, bOutValue)
```

<a id="sym-511027"></a>

## UMovieGraphValueView::GetValueByte

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 167 · function

```
bool UMovieGraphValueView::GetValueByte(const FName & InPropertyName,uint8 & OutValue) const
```

AST · строки 167–171

```
169 Объявляет — TValueOrError<uint8, EPropertyBagResult> Result = PropertyBag->GetValueByte(InPropertyName);
170 Возвращает UE::MovieGraph::Private::GetOptionalValue<uint8>(Result, OutValue)
```

<a id="sym-511028"></a>

## UMovieGraphValueView::GetValueInt32

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 173 · function

```
bool UMovieGraphValueView::GetValueInt32(const FName & InPropertyName,int32 & OutValue) const
```

AST · строки 173–177

```
175 Объявляет — TValueOrError<int32, EPropertyBagResult> Result = PropertyBag->GetValueInt32(InPropertyName);
176 Возвращает UE::MovieGraph::Private::GetOptionalValue<int32>(Result, OutValue)
```

<a id="sym-511029"></a>

## UMovieGraphValueView::GetValueInt64

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 179 · function

```
bool UMovieGraphValueView::GetValueInt64(const FName & InPropertyName,int64 & OutValue) const
```

AST · строки 179–183

```
181 Объявляет — TValueOrError<int64, EPropertyBagResult> Result = PropertyBag->GetValueInt64(InPropertyName);
182 Возвращает UE::MovieGraph::Private::GetOptionalValue<int64>(Result, OutValue)
```

<a id="sym-511030"></a>

## UMovieGraphValueView::GetValueFloat

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 185 · function

```
bool UMovieGraphValueView::GetValueFloat(const FName & InPropertyName,float & OutValue) const
```

AST · строки 185–189

```
187 Объявляет — TValueOrError<float, EPropertyBagResult> Result = PropertyBag->GetValueFloat(InPropertyName);
188 Возвращает UE::MovieGraph::Private::GetOptionalValue<float>(Result, OutValue)
```

<a id="sym-511031"></a>

## UMovieGraphValueView::GetValueDouble

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 191 · function

```
bool UMovieGraphValueView::GetValueDouble(const FName & InPropertyName,double & OutValue) const
```

AST · строки 191–195

```
193 Объявляет — TValueOrError<double, EPropertyBagResult> Result = PropertyBag->GetValueDouble(InPropertyName);
194 Возвращает UE::MovieGraph::Private::GetOptionalValue<double>(Result, OutValue)
```

<a id="sym-511032"></a>

## UMovieGraphValueView::GetValueName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 197 · function

```
bool UMovieGraphValueView::GetValueName(const FName & InPropertyName,FName & OutValue) const
```

AST · строки 197–201

```
199 Объявляет — TValueOrError<FName, EPropertyBagResult> Result = PropertyBag->GetValueName(InPropertyName);
200 Возвращает UE::MovieGraph::Private::GetOptionalValue<FName>(Result, OutValue)
```

<a id="sym-511033"></a>

## UMovieGraphValueView::GetValueString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 203 · function

```
bool UMovieGraphValueView::GetValueString(const FName & InPropertyName,FString & OutValue) const
```

AST · строки 203–207

```
205 Объявляет — TValueOrError<FString, EPropertyBagResult> Result = PropertyBag->GetValueString(InPropertyName);
206 Возвращает UE::MovieGraph::Private::GetOptionalValue<FString>(Result, OutValue)
```

<a id="sym-511034"></a>

## UMovieGraphValueView::GetValueText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 209 · function

```
bool UMovieGraphValueView::GetValueText(const FName & InPropertyName,FText & OutValue) const
```

AST · строки 209–213

```
211 Объявляет — TValueOrError<FText, EPropertyBagResult> Result = PropertyBag->GetValueText(InPropertyName);
212 Возвращает UE::MovieGraph::Private::GetOptionalValue<FText>(Result, OutValue)
```

<a id="sym-511035"></a>

## UMovieGraphValueView::GetValueEnum

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 215 · function

```
bool UMovieGraphValueView::GetValueEnum(const FName & InPropertyName,uint8 & OutValue,const UEnum * RequestedEnum) const
```

AST · строки 215–219

```
217 Объявляет — TValueOrError<uint8, EPropertyBagResult> Result = PropertyBag->GetValueEnum(InPropertyName, RequestedEnum);
218 Возвращает UE::MovieGraph::Private::GetOptionalValue<uint8>(Result, OutValue)
```

<a id="sym-511036"></a>

## UMovieGraphValueView::GetValueStruct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 221 · function

```
bool UMovieGraphValueView::GetValueStruct(const FName & InPropertyName,FStructView & OutValue,const UScriptStruct * RequestedStruct) const
```

AST · строки 221–225

```
223 Объявляет — TValueOrError<FStructView, EPropertyBagResult> Result = PropertyBag->GetValueStruct(InPropertyName, RequestedStruct);
224 Возвращает UE::MovieGraph::Private::GetOptionalValue<FStructView>(Result, OutValue)
```

<a id="sym-511037"></a>

## UMovieGraphValueView::GetValueObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 227 · function

```
bool UMovieGraphValueView::GetValueObject(const FName & InPropertyName,UObject * & OutValue,const UClass * RequestedClass) const
```

AST · строки 227–231

```
229 Объявляет — TValueOrError<UObject*, EPropertyBagResult> Result = PropertyBag->GetValueObject(InPropertyName, RequestedClass);
230 Возвращает UE::MovieGraph::Private::GetOptionalValue<UObject*>(Result, OutValue)
```

<a id="sym-511038"></a>

## UMovieGraphValueView::GetValueClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 233 · function

```
bool UMovieGraphValueView::GetValueClass(const FName & InPropertyName,UClass * & OutValue) const
```

AST · строки 233–237

```
235 Объявляет — TValueOrError<UClass*, EPropertyBagResult> Result = PropertyBag->GetValueClass(InPropertyName);
236 Возвращает UE::MovieGraph::Private::GetOptionalValue<UClass*>(Result, OutValue)
```

<a id="sym-511039"></a>

## UMovieGraphValueView::GetValueSerializedString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 239 · function

```
FString UMovieGraphValueView::GetValueSerializedString(const FName & InPropertyName) const
```

AST · строки 239–245

```
241 Объявляет — TValueOrError<FString, EPropertyBagResult> Result = PropertyBag->GetValueSerializedString(InPropertyName);
242 Объявляет — FString ResultString;
243 Вызывает UE::MovieGraph::Private::GetOptionalValue<FString>(Result, ResultString)
244 Возвращает ResultString
```

<a id="sym-511040"></a>

## UMovieGraphValueView::SetValueBool

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 247 · function

```
bool UMovieGraphValueView::SetValueBool(const FName & InPropertyName,const bool bInValue)
```

AST · строки 247–251

```
249 Вызывает Modify()
250 Возвращает PropertyBag->SetValueBool(InPropertyName, bInValue) == EPropertyBagResult::Success
```

<a id="sym-511041"></a>

## UMovieGraphValueView::SetValueByte

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 253 · function

```
bool UMovieGraphValueView::SetValueByte(const FName & InPropertyName,const uint8 InValue)
```

AST · строки 253–257

```
255 Вызывает Modify()
256 Возвращает PropertyBag->SetValueByte(InPropertyName, InValue) == EPropertyBagResult::Success
```

<a id="sym-511042"></a>

## UMovieGraphValueView::SetValueInt32

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 259 · function

```
bool UMovieGraphValueView::SetValueInt32(const FName & InPropertyName,const int32 InValue)
```

AST · строки 259–263

```
261 Вызывает Modify()
262 Возвращает PropertyBag->SetValueInt32(InPropertyName, InValue) == EPropertyBagResult::Success
```

<a id="sym-511043"></a>

## UMovieGraphValueView::SetValueInt64

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 265 · function

```
bool UMovieGraphValueView::SetValueInt64(const FName & InPropertyName,const int64 InValue)
```

AST · строки 265–269

```
267 Вызывает Modify()
268 Возвращает PropertyBag->SetValueInt64(InPropertyName, InValue) == EPropertyBagResult::Success
```

<a id="sym-511044"></a>

## UMovieGraphValueView::SetValueFloat

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 271 · function

```
bool UMovieGraphValueView::SetValueFloat(const FName & InPropertyName,const float InValue)
```

AST · строки 271–275

```
273 Вызывает Modify()
274 Возвращает PropertyBag->SetValueFloat(InPropertyName, InValue) == EPropertyBagResult::Success
```

<a id="sym-511045"></a>

## UMovieGraphValueView::SetValueDouble

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 277 · function

```
bool UMovieGraphValueView::SetValueDouble(const FName & InPropertyName,const double InValue)
```

AST · строки 277–281

```
279 Вызывает Modify()
280 Возвращает PropertyBag->SetValueDouble(InPropertyName, InValue) == EPropertyBagResult::Success
```

<a id="sym-511046"></a>

## UMovieGraphValueView::SetValueName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 283 · function

```
bool UMovieGraphValueView::SetValueName(const FName & InPropertyName,const FName InValue)
```

AST · строки 283–287

```
285 Вызывает Modify()
286 Возвращает PropertyBag->SetValueName(InPropertyName, InValue) == EPropertyBagResult::Success
```

<a id="sym-511047"></a>

## UMovieGraphValueView::SetValueString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 289 · function

```
bool UMovieGraphValueView::SetValueString(const FName & InPropertyName,const FString & InValue)
```

AST · строки 289–293

```
291 Вызывает Modify()
292 Возвращает PropertyBag->SetValueString(InPropertyName, InValue) == EPropertyBagResult::Success
```

<a id="sym-511048"></a>

## UMovieGraphValueView::SetValueText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 295 · function

```
bool UMovieGraphValueView::SetValueText(const FName & InPropertyName,const FText & InValue)
```

AST · строки 295–299

```
297 Вызывает Modify()
298 Возвращает PropertyBag->SetValueText(InPropertyName, InValue) == EPropertyBagResult::Success
```

<a id="sym-511049"></a>

## UMovieGraphValueView::SetValueEnum

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 301 · function

```
bool UMovieGraphValueView::SetValueEnum(const FName & InPropertyName,const uint8 InValue,const UEnum * Enum)
```

AST · строки 301–305

```
303 Вызывает Modify()
304 Возвращает PropertyBag->SetValueEnum(InPropertyName, InValue, Enum) == EPropertyBagResult::Success
```

<a id="sym-511050"></a>

## UMovieGraphValueView::SetValueStruct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 307 · function

```
bool UMovieGraphValueView::SetValueStruct(const FName & InPropertyName,FConstStructView InValue)
```

AST · строки 307–311

```
309 Вызывает Modify()
310 Возвращает PropertyBag->SetValueStruct(InPropertyName, InValue) == EPropertyBagResult::Success
```

<a id="sym-511051"></a>

## UMovieGraphValueView::SetValueObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 313 · function

```
bool UMovieGraphValueView::SetValueObject(const FName & InPropertyName,UObject * InValue)
```

AST · строки 313–317

```
315 Вызывает Modify()
316 Возвращает PropertyBag->SetValueObject(InPropertyName, InValue) == EPropertyBagResult::Success
```

<a id="sym-511052"></a>

## UMovieGraphValueView::SetValueClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 319 · function

```
bool UMovieGraphValueView::SetValueClass(const FName & InPropertyName,UClass * InValue)
```

AST · строки 319–323

```
321 Вызывает Modify()
322 Возвращает PropertyBag->SetValueClass(InPropertyName, InValue) == EPropertyBagResult::Success
```

<a id="sym-511053"></a>

## UMovieGraphValueView::SetValueSerializedString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 325 · function

```
bool UMovieGraphValueView::SetValueSerializedString(const FName & InPropertyName,const FString & NewValue)
```

AST · строки 325–329

```
327 Вызывает Modify()
328 Возвращает PropertyBag->SetValueSerializedString(InPropertyName, NewValue) == EPropertyBagResult::Success
```

<a id="sym-511054"></a>

## UMovieGraphValueView::GetValueType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 331 · function

```
EMovieGraphValueType UMovieGraphValueView::GetValueType(const FName & InPropertyName) const
```

AST · строки 331–339

```
333 Если (const FPropertyBagPropertyDesc* Desc = PropertyBag->FindPropertyDescByName(InPropertyName))
335   Возвращает static_cast<EMovieGraphValueType>(Desc->ValueType)
338 Возвращает EMovieGraphValueType::None
```

<a id="sym-511055"></a>

## UMovieGraphValueView::SetValueType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 341 · function

```
void UMovieGraphValueView::SetValueType(const FName & InPropertyName,EMovieGraphValueType ValueType,UObject * InValueTypeObject)
```

AST · строки 341–361

```
343 Если (const FPropertyBagPropertyDesc* Desc = PropertyBag->FindPropertyDescByName(InPropertyName))
345   Вызывает Modify()
347   Объявляет — constexpr bool bOverwrite = true;
350   Если (!Desc->ContainerTypes.IsEmpty())
352     Вызывает PropertyBag->AddContainerProperty( InPropertyName, Desc->ContainerTypes.GetFirstContainerType(), static_cast<EPropertyBagPropertyType>(ValueType), InValueTypeObject, bOverwrite, Desc->KeyType, Desc->KeyTypeObject)
356   Иначе
358     Вызывает PropertyBag->AddProperty(InPropertyName, static_cast<EPropertyBagPropertyType>(ValueType), InValueTypeObject, bOverwrite)
```

<a id="sym-511056"></a>

## UMovieGraphValueView::GetValueTypeObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 363 · function

```
const UObject * UMovieGraphValueView::GetValueTypeObject(const FName & InPropertyName) const
```

AST · строки 363–371

```
365 Если (const FPropertyBagPropertyDesc* Desc = PropertyBag->FindPropertyDescByName(InPropertyName))
367   Возвращает Desc->ValueTypeObject
370 Возвращает nullptr
```

<a id="sym-511057"></a>

## UMovieGraphValueView::SetValueTypeObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 373 · function

```
void UMovieGraphValueView::SetValueTypeObject(const FName & InPropertyName,const UObject * ValueTypeObject)
```

AST · строки 373–391

```
375 Если (const FPropertyBagPropertyDesc* Desc = PropertyBag->FindPropertyDescByName(InPropertyName))
377   Вызывает Modify()
379   Объявляет — constexpr bool bOverwrite = true;
381   Если (Desc->ContainerTypes.IsEmpty())
383     Вызывает PropertyBag->AddProperty(InPropertyName, Desc->ValueType, ValueTypeObject, bOverwrite)
385   Иначе
387     Вызывает PropertyBag->AddContainerProperty( InPropertyName, Desc->ContainerTypes, Desc->ValueType, ValueTypeObject, bOverwrite, Desc->KeyType, Desc->KeyTypeObject)
```

<a id="sym-511058"></a>

## UMovieGraphValueView::GetValueContainerType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 393 · function

```
EMovieGraphContainerType UMovieGraphValueView::GetValueContainerType(const FName & InPropertyName) const
```

AST · строки 393–401

```
395 Если (const FPropertyBagPropertyDesc* Desc = PropertyBag->FindPropertyDescByName(InPropertyName))
397   Возвращает static_cast<EMovieGraphContainerType>(Desc->ContainerTypes.GetFirstContainerType())
400 Возвращает EMovieGraphContainerType::None
```

<a id="sym-511059"></a>

## UMovieGraphValueView::SetValueContainerType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 403 · function

```
void UMovieGraphValueView::SetValueContainerType(const FName & InPropertyName,EMovieGraphContainerType ContainerType)
```

AST · строки 403–412

```
405 Если (const FPropertyBagPropertyDesc* Desc = PropertyBag->FindPropertyDescByName(InPropertyName))
407   Вызывает Modify()
409   Объявляет — constexpr bool bOverwrite = true;
410   Вызывает PropertyBag->AddContainerProperty(InPropertyName, static_cast<EPropertyBagContainerType>(ContainerType), Desc->ValueType, Desc->ValueTypeObject, bOverwrite)
```

<a id="sym-511060"></a>

## UMovieGraphValueView::GetArrayRef

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 414 · function

```
TValueOrError<FPropertyBagArrayRef,EPropertyBagResult> UMovieGraphValueView::GetArrayRef(const FName & InPropertyName)
```

Возвращает результат PropertyBag->GetMutableArrayRef с аргументами InPropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–417

```
416 Возвращает PropertyBag->GetMutableArrayRef(InPropertyName)
```

<a id="sym-511061"></a>

## UMovieGraphFixedValueView::UMovieGraphFixedValueView

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 421 · function

```
UMovieGraphFixedValueView::UMovieGraphFixedValueView()
```

Выполняет присваивание bAllowPropertyAddRemove из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 421–424

```
423 Записывает в bAllowPropertyAddRemove значение false
```

<a id="sym-511062"></a>

## UMovieGraphFixedValueView::UMovieGraphFixedValueView

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 426 · function

```
UMovieGraphFixedValueView::UMovieGraphFixedValueView(FInstancedPropertyBag * InPropertyBag)
```

AST · строки 426–430

```
427 Инициализирует — : Super(InPropertyBag)
429 Записывает в bAllowPropertyAddRemove значение false
```

<a id="sym-511063"></a>

## UMovieGraphMutableValueView::UMovieGraphMutableValueView

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 432 · function

```
UMovieGraphMutableValueView::UMovieGraphMutableValueView()
```

Выполняет присваивание bAllowPropertyAddRemove из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 432–435

```
434 Записывает в bAllowPropertyAddRemove значение true
```

<a id="sym-511064"></a>

## UMovieGraphMutableValueView::UMovieGraphMutableValueView

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.cpp, строка 437 · function

```
UMovieGraphMutableValueView::UMovieGraphMutableValueView(FInstancedPropertyBag * InPropertyBag)
```

AST · строки 437–441

```
438 Инициализирует — : Super(InPropertyBag)
440 Записывает в bAllowPropertyAddRemove значение true
```

<a id="sym-511065"></a>

## UE::MovieGraph::Private::GetOptionalValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 17 · function

```
bool UE::MovieGraph::Private::GetOptionalValue(TValueOrError<ReturnType,EPropertyBagResult> & PropertyBagValue,ReturnType & OutValue)
```

AST · строки 17–28

```
21 Если (PropertyBagValue.HasValue())
23   Записывает в OutValue значение PropertyBagValue.StealValue()
24   Возвращает true
27 Возвращает false
```

<a id="sym-511066"></a>

## FMovieGraphValueViewProperty::FMovieGraphValueViewProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 37 · prototype

```
FMovieGraphValueViewProperty::FMovieGraphValueViewProperty()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-511067"></a>

## FMovieGraphValueViewProperty::FMovieGraphValueViewProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 39 · prototype

```
FMovieGraphValueViewProperty::FMovieGraphValueViewProperty(const FName & InPropertyName,const EMovieGraphValueType ValueType,const TObjectPtr<UObject> & InValueTypeObject,const TMap<FName,FString> & InMetadata)
```

[Разбор связанной реализации](symbols-0512.md#sym-511014)

<a id="sym-511068"></a>

## UMovieGraphValueView::UMovieGraphValueView

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 74 · prototype

```
UMovieGraphValueView::UMovieGraphValueView()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-511069"></a>

## UMovieGraphValueView::UMovieGraphValueView

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 76 · prototype

```
UE_API UMovieGraphValueView::UMovieGraphValueView(FInstancedPropertyBag * InPropertyBag)
```

[Разбор связанной реализации](symbols-0512.md#sym-511015)

<a id="sym-511070"></a>

## UMovieGraphValueView::ViewProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 79 · prototype

```
UE_API void UMovieGraphValueView::ViewProperties(FInstancedPropertyBag * InPropertyBag)
```

[Разбор связанной реализации](symbols-0512.md#sym-511016)

Комментарий исходника

```
Update the view to use the specified property bag.
```

<a id="sym-511071"></a>

## UMovieGraphValueView::IsValid

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 83 · prototype

```
UE_API bool UMovieGraphValueView::IsValid() const
```

[Разбор связанной реализации](symbols-0512.md#sym-511017)

Комментарий исходника

```
Determines if this view is valid (meaning it points to a non-null property bag, and the bag is valid itself).
```

<a id="sym-511072"></a>

## UMovieGraphValueView::AddProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 90 · prototype

```
UE_API bool UMovieGraphValueView::AddProperty(const FName & InPropertyName,const EMovieGraphValueType ValueType,UObject * InValueTypeObject,const TMap<FName,FString> & InMetadata)
```

[Разбор связанной реализации](symbols-0512.md#sym-511018)

Комментарий исходника

```
Adds a new property to the container. If a property by the given name already exists, no add operation will occur. Returns true
on successful add, otherwise returns false.
```

<a id="sym-511073"></a>

## UMovieGraphValueView::AddProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 97 · prototype

```
UE_API bool UMovieGraphValueView::AddProperties(const TArray<FMovieGraphValueViewProperty> & InProperties)
```

[Разбор связанной реализации](symbols-0512.md#sym-511019)

Комментарий исходника

```
Bulk adds properties to the container. Much more efficient than calling AddProperty() in a loop. Returns true if all properties were
successfully added, else false.
```

<a id="sym-511074"></a>

## UMovieGraphValueView::RemoveProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 101 · prototype

```
UE_API bool UMovieGraphValueView::RemoveProperty(const FName & InPropertyName)
```

[Разбор связанной реализации](symbols-0512.md#sym-511020)

Комментарий исходника

```
Removes a property by the given name. Returns true on successful remove, otherwise returns false.
```

<a id="sym-511075"></a>

## UMovieGraphValueView::RemoveAllProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 105 · prototype

```
UE_API void UMovieGraphValueView::RemoveAllProperties()
```

[Разбор связанной реализации](symbols-0512.md#sym-511021)

Комментарий исходника

```
Removes all properties and their values, effectively resetting the property bag.
```

<a id="sym-511076"></a>

## UMovieGraphValueView::HasProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 109 · prototype

```
UE_API bool UMovieGraphValueView::HasProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0512.md#sym-511022)

Комментарий исходника

```
Returns true if a property by the given name exists in the container, else false.
```

<a id="sym-511077"></a>

## UMovieGraphValueView::GetNumProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 113 · prototype

```
UE_API int32 UMovieGraphValueView::GetNumProperties() const
```

[Разбор связанной реализации](symbols-0512.md#sym-511023)

Комментарий исходника

```
Gets the number of properties that this container holds.
```

<a id="sym-511078"></a>

## UMovieGraphValueView::GetPropertyNames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 117 · prototype

```
UE_API TArray<FName> UMovieGraphValueView::GetPropertyNames() const
```

[Разбор связанной реализации](symbols-0512.md#sym-511024)

Комментарий исходника

```
Gets the names of properties in this container.
```

<a id="sym-511079"></a>

## UMovieGraphValueView::GetPropertyMetadata

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 122 · prototype

```
UE_API TMap<FName,FString> UMovieGraphValueView::GetPropertyMetadata(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0512.md#sym-511025)

Комментарий исходника

```
Gets the metadata for the given property.
```

<a id="sym-511080"></a>

## UMovieGraphValueView::GetValueBool

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 127 · prototype

```
UE_API bool UMovieGraphValueView::GetValueBool(const FName & InPropertyName,bool & bOutValue) const
```

[Разбор связанной реализации](symbols-0512.md#sym-511026)

Комментарий исходника

```
Gets the bool value of the held data. Returns true on success, else false.
```

<a id="sym-511081"></a>

## UMovieGraphValueView::GetValueByte

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 131 · prototype

```
UE_API bool UMovieGraphValueView::GetValueByte(const FName & InPropertyName,uint8 & OutValue) const
```

[Разбор связанной реализации](symbols-0512.md#sym-511027)

Комментарий исходника

```
Gets the byte value of the held data. Returns true on success, else false.
```

<a id="sym-511082"></a>

## UMovieGraphValueView::GetValueInt32

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 135 · prototype

```
UE_API bool UMovieGraphValueView::GetValueInt32(const FName & InPropertyName,int32 & OutValue) const
```

[Разбор связанной реализации](symbols-0512.md#sym-511028)

Комментарий исходника

```
Gets the int32 value of the held data. Returns true on success, else false.
```

<a id="sym-511083"></a>

## UMovieGraphValueView::GetValueInt64

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 139 · prototype

```
UE_API bool UMovieGraphValueView::GetValueInt64(const FName & InPropertyName,int64 & OutValue) const
```

[Разбор связанной реализации](symbols-0512.md#sym-511029)

Комментарий исходника

```
Gets the int64 value of the held data. Returns true on success, else false.
```

<a id="sym-511084"></a>

## UMovieGraphValueView::GetValueFloat

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 143 · prototype

```
UE_API bool UMovieGraphValueView::GetValueFloat(const FName & InPropertyName,float & OutValue) const
```

[Разбор связанной реализации](symbols-0512.md#sym-511030)

Комментарий исходника

```
Gets the float value of the held data. Returns true on success, else false.
```

<a id="sym-511085"></a>

## UMovieGraphValueView::GetValueDouble

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 147 · prototype

```
UE_API bool UMovieGraphValueView::GetValueDouble(const FName & InPropertyName,double & OutValue) const
```

[Разбор связанной реализации](symbols-0512.md#sym-511031)

Комментарий исходника

```
Gets the double value of the held data. Returns true on success, else false.
```

<a id="sym-511086"></a>

## UMovieGraphValueView::GetValueName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 151 · prototype

```
UE_API bool UMovieGraphValueView::GetValueName(const FName & InPropertyName,FName & OutValue) const
```

[Разбор связанной реализации](symbols-0512.md#sym-511032)

Комментарий исходника

```
Gets the FName value of the held data. Returns true on success, else false.
```

<a id="sym-511087"></a>

## UMovieGraphValueView::GetValueString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 155 · prototype

```
UE_API bool UMovieGraphValueView::GetValueString(const FName & InPropertyName,FString & OutValue) const
```

[Разбор связанной реализации](symbols-0512.md#sym-511033)

Комментарий исходника

```
Gets the FString value of the held data. Returns true on success, else false.
```

<a id="sym-511088"></a>

## UMovieGraphValueView::GetValueText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 159 · prototype

```
UE_API bool UMovieGraphValueView::GetValueText(const FName & InPropertyName,FText & OutValue) const
```

[Разбор связанной реализации](symbols-0512.md#sym-511034)

Комментарий исходника

```
Gets the FText value of the held data. Returns true on success, else false.
```

<a id="sym-511089"></a>

## UMovieGraphValueView::GetValueEnum

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 163 · prototype

```
UE_API bool UMovieGraphValueView::GetValueEnum(const FName & InPropertyName,uint8 & OutValue,const UEnum * RequestedEnum=nullptr) const
```

[Разбор связанной реализации](symbols-0512.md#sym-511035)

Комментарий исходника

```
Gets the enum value (for a specific enum) of the held data. Returns true on success, else false.
```

<a id="sym-511090"></a>

## UMovieGraphValueView::GetValueStruct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 166 · prototype

```
UE_API bool UMovieGraphValueView::GetValueStruct(const FName & InPropertyName,FStructView & OutValue,const UScriptStruct * RequestedStruct=nullptr) const
```

[Разбор связанной реализации](symbols-0512.md#sym-511036)

Комментарий исходника

```
Gets the struct value (for a specific struct) of the held data. Returns true on success, else false.
```

<a id="sym-511091"></a>

## UMovieGraphValueView::GetValueObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 170 · prototype

```
UE_API bool UMovieGraphValueView::GetValueObject(const FName & InPropertyName,UObject * & OutValue,const UClass * RequestedClass=nullptr) const
```

[Разбор связанной реализации](symbols-0512.md#sym-511037)

Комментарий исходника

```
Gets the object value (for a specific class) of the held data. Returns true on success, else false.
```

<a id="sym-511092"></a>

## UMovieGraphValueView::GetValueClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 174 · prototype

```
UE_API bool UMovieGraphValueView::GetValueClass(const FName & InPropertyName,UClass * & OutValue) const
```

[Разбор связанной реализации](symbols-0512.md#sym-511038)

Комментарий исходника

```
Gets the UClass value of the held data. Returns true on success, else false.
```

<a id="sym-511093"></a>

## UMovieGraphValueView::GetValueSerializedString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 178 · prototype

```
UE_API FString UMovieGraphValueView::GetValueSerializedString(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0512.md#sym-511039)

Комментарий исходника

```
Gets the serialized string value of the held data.
```

<a id="sym-511094"></a>

## UMovieGraphValueView::GetValueEnum

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 182 · function

```
bool UMovieGraphValueView::GetValueEnum(const FName & InPropertyName,T & OutValue) const
```

AST · строки 182–186

```
184 Объявляет — TValueOrError<T, EPropertyBagResult> Result = PropertyBag->GetValueEnum<T>(InPropertyName);
185 Возвращает UE::MovieGraph::Private::GetOptionalValue<T>(Result, OutValue)
```

<a id="sym-511095"></a>

## UMovieGraphValueView::GetValueStruct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 190 · function

```
bool UMovieGraphValueView::GetValueStruct(const FName & InPropertyName,T * & OutValue) const
```

AST · строки 190–194

```
192 Объявляет — TValueOrError<T*, EPropertyBagResult> Result = PropertyBag->GetValueStruct<T*>(InPropertyName);
193 Возвращает UE::MovieGraph::Private::GetOptionalValue<T*>(Result, OutValue)
```

<a id="sym-511096"></a>

## UMovieGraphValueView::GetValueObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 198 · function

```
bool UMovieGraphValueView::GetValueObject(const FName & InPropertyName,T * & OutValue) const
```

AST · строки 198–202

```
200 Объявляет — TValueOrError<T*, EPropertyBagResult> Result = PropertyBag->GetValueObject<T*>(InPropertyName);
201 Возвращает UE::MovieGraph::Private::GetOptionalValue<T*>(Result, OutValue)
```

<a id="sym-511097"></a>

## UMovieGraphValueView::SetValueBool

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 206 · prototype

```
UE_API bool UMovieGraphValueView::SetValueBool(const FName & InPropertyName,const bool bInValue)
```

[Разбор связанной реализации](symbols-0512.md#sym-511040)

Комментарий исходника

```
Sets the bool value of the held data. Returns true on success, else false.
```

<a id="sym-511098"></a>

## UMovieGraphValueView::SetValueByte

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 210 · prototype

```
UE_API bool UMovieGraphValueView::SetValueByte(const FName & InPropertyName,const uint8 InValue)
```

[Разбор связанной реализации](symbols-0512.md#sym-511041)

Комментарий исходника

```
Sets the byte value of the held data. Returns true on success, else false.
```

<a id="sym-511099"></a>

## UMovieGraphValueView::SetValueInt32

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 214 · prototype

```
UE_API bool UMovieGraphValueView::SetValueInt32(const FName & InPropertyName,const int32 InValue)
```

[Разбор связанной реализации](symbols-0512.md#sym-511042)

Комментарий исходника

```
Sets the int32 value of the held data. Returns true on success, else false.
```

<a id="sym-511100"></a>

## UMovieGraphValueView::SetValueInt64

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 218 · prototype

```
UE_API bool UMovieGraphValueView::SetValueInt64(const FName & InPropertyName,const int64 InValue)
```

[Разбор связанной реализации](symbols-0512.md#sym-511043)

Комментарий исходника

```
Sets the int64 value of the held data. Returns true on success, else false.
```

<a id="sym-511101"></a>

## UMovieGraphValueView::SetValueFloat

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 222 · prototype

```
UE_API bool UMovieGraphValueView::SetValueFloat(const FName & InPropertyName,const float InValue)
```

[Разбор связанной реализации](symbols-0512.md#sym-511044)

Комментарий исходника

```
Sets the float value of the held data. Returns true on success, else false.
```

<a id="sym-511102"></a>

## UMovieGraphValueView::SetValueDouble

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 226 · prototype

```
UE_API bool UMovieGraphValueView::SetValueDouble(const FName & InPropertyName,const double InValue)
```

[Разбор связанной реализации](symbols-0512.md#sym-511045)

Комментарий исходника

```
Sets the double value of the held data. Returns true on success, else false.
```

<a id="sym-511103"></a>

## UMovieGraphValueView::SetValueName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 230 · prototype

```
UE_API bool UMovieGraphValueView::SetValueName(const FName & InPropertyName,const FName InValue)
```

[Разбор связанной реализации](symbols-0512.md#sym-511046)

Комментарий исходника

```
Sets the FName value of the held data. Returns true on success, else false.
```

<a id="sym-511104"></a>

## UMovieGraphValueView::SetValueString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 234 · prototype

```
UE_API bool UMovieGraphValueView::SetValueString(const FName & InPropertyName,const FString & InValue)
```

[Разбор связанной реализации](symbols-0512.md#sym-511047)

Комментарий исходника

```
Sets the FString value of the held data. Returns true on success, else false.
```

<a id="sym-511105"></a>

## UMovieGraphValueView::SetValueText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 238 · prototype

```
UE_API bool UMovieGraphValueView::SetValueText(const FName & InPropertyName,const FText & InValue)
```

[Разбор связанной реализации](symbols-0512.md#sym-511048)

Комментарий исходника

```
Sets the FText value of the held data. Returns true on success, else false.
```

<a id="sym-511106"></a>

## UMovieGraphValueView::SetValueEnum

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 242 · prototype

```
UE_API bool UMovieGraphValueView::SetValueEnum(const FName & InPropertyName,const uint8 InValue,const UEnum * Enum)
```

[Разбор связанной реализации](symbols-0512.md#sym-511049)

Комментарий исходника

```
Sets the enum value of the held data. Returns true on success, else false.
```

<a id="sym-511107"></a>

## UMovieGraphValueView::SetValueStruct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 245 · prototype

```
UE_API bool UMovieGraphValueView::SetValueStruct(const FName & InPropertyName,FConstStructView InValue)
```

[Разбор связанной реализации](symbols-0512.md#sym-511050)

Комментарий исходника

```
Sets the struct value of the held data. Returns true on success, else false.
```

<a id="sym-511108"></a>

## UMovieGraphValueView::SetValueObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 249 · prototype

```
UE_API bool UMovieGraphValueView::SetValueObject(const FName & InPropertyName,UObject * InValue)
```

[Разбор связанной реализации](symbols-0512.md#sym-511051)

Комментарий исходника

```
Sets the object value of the held data. Returns true on success, else false.
```

<a id="sym-511109"></a>

## UMovieGraphValueView::SetValueClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 253 · prototype

```
UE_API bool UMovieGraphValueView::SetValueClass(const FName & InPropertyName,UClass * InValue)
```

[Разбор связанной реализации](symbols-0512.md#sym-511052)

Комментарий исходника

```
Sets the class value of the held data. Returns true on success, else false.
```

<a id="sym-511110"></a>

## UMovieGraphValueView::SetValueSerializedString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 257 · prototype

```
UE_API bool UMovieGraphValueView::SetValueSerializedString(const FName & InPropertyName,const FString & NewValue)
```

[Разбор связанной реализации](symbols-0512.md#sym-511053)

Комментарий исходника

```
Sets the serialized value of the held data. The string should be the serialized representation of the value. Returns true on success, else false.
```

<a id="sym-511111"></a>

## UMovieGraphValueView::SetValueEnum

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 261 · function

```
bool UMovieGraphValueView::SetValueEnum(const FName & InPropertyName,const T InValue)
```

AST · строки 261–264

```
263 Возвращает PropertyBag->SetValueEnum<T>(InPropertyName, InValue) == EPropertyBagResult::Success
```

<a id="sym-511112"></a>

## UMovieGraphValueView::SetValueStruct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 268 · function

```
bool UMovieGraphValueView::SetValueStruct(const FName & InPropertyName,const T & InValue)
```

AST · строки 268–271

```
270 Возвращает PropertyBag->SetValueStruct<T>(InPropertyName, InValue) == EPropertyBagResult::Success
```

<a id="sym-511113"></a>

## UMovieGraphValueView::SetValueObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 275 · function

```
bool UMovieGraphValueView::SetValueObject(const FName & InPropertyName,T * InValue)
```

AST · строки 275–278

```
277 Возвращает PropertyBag->SetValueObject<T>(InPropertyName, InValue) == EPropertyBagResult::Success
```

<a id="sym-511114"></a>

## UMovieGraphValueView::GetValueType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 282 · prototype

```
UE_API EMovieGraphValueType UMovieGraphValueView::GetValueType(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0512.md#sym-511054)

Комментарий исходника

```
Gets the type of the stored data.
```

<a id="sym-511115"></a>

## UMovieGraphValueView::SetValueType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 286 · prototype

```
UE_API void UMovieGraphValueView::SetValueType(const FName & InPropertyName,EMovieGraphValueType ValueType,UObject * InValueTypeObject=nullptr)
```

[Разбор связанной реализации](symbols-0512.md#sym-511055)

Комментарий исходника

```
Sets the type of the stored data. Enums, structs, and classes must specify a value type object.
```

<a id="sym-511116"></a>

## UMovieGraphValueView::GetValueTypeObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 290 · prototype

```
UE_API const UObject * UMovieGraphValueView::GetValueTypeObject(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0512.md#sym-511056)

Комментарий исходника

```
Gets the object that defines the enum, struct, or class.
```

<a id="sym-511117"></a>

## UMovieGraphValueView::SetValueTypeObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 294 · prototype

```
UE_API void UMovieGraphValueView::SetValueTypeObject(const FName & InPropertyName,const UObject * ValueTypeObject)
```

[Разбор связанной реализации](symbols-0512.md#sym-511057)

Комментарий исходника

```
Sets the object that defines the enum, struct, or class.
```

<a id="sym-511118"></a>

## UMovieGraphValueView::GetValueContainerType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 298 · prototype

```
UE_API EMovieGraphContainerType UMovieGraphValueView::GetValueContainerType(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0512.md#sym-511058)

Комментарий исходника

```
Gets the container type of the stored value.
```

<a id="sym-511119"></a>

## UMovieGraphValueView::SetValueContainerType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 302 · prototype

```
UE_API void UMovieGraphValueView::SetValueContainerType(const FName & InPropertyName,EMovieGraphContainerType ContainerType)
```

[Разбор связанной реализации](symbols-0512.md#sym-511059)

Комментарий исходника

```
Sets the container type of the stored value.
```

<a id="sym-511120"></a>

## UMovieGraphValueView::GetArrayRef

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 308 · prototype

```
UE_API TValueOrError<FPropertyBagArrayRef,EPropertyBagResult> UMovieGraphValueView::GetArrayRef(const FName & InPropertyName)
```

[Разбор связанной реализации](symbols-0512.md#sym-511060)

Комментарий исходника

```
Gets a reference to the array backing the value, if any. GetValueContainerType() will return
EMovieGraphContainerType::Array if the value is holding an array.
```

<a id="sym-511121"></a>

## UMovieGraphFixedValueView::UMovieGraphFixedValueView

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 327 · prototype

```
UMovieGraphFixedValueView::UMovieGraphFixedValueView()
```

[Разбор связанной реализации](symbols-0512.md#sym-511061)

<a id="sym-511122"></a>

## UMovieGraphFixedValueView::UMovieGraphFixedValueView

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 329 · prototype

```
UE_API UMovieGraphFixedValueView::UMovieGraphFixedValueView(FInstancedPropertyBag * InPropertyBag)
```

[Разбор связанной реализации](symbols-0512.md#sym-511062)

<a id="sym-511123"></a>

## UMovieGraphFixedValueView::AddProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 334 · prototype

```
bool UMovieGraphFixedValueView::AddProperty(const FName & InPropertyName,const EMovieGraphValueType ValueType,UObject * InValueTypeObject,const TMap<FName,FString> & InMetadata)
```

Явное объявление · строки 334–334

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-511124"></a>

## UMovieGraphFixedValueView::AddProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 339 · prototype

```
bool UMovieGraphFixedValueView::AddProperties(const TArray<FMovieGraphValueViewProperty> & InProperties)
```

Явное объявление · строки 339–339

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-511125"></a>

## UMovieGraphFixedValueView::RemoveProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 340 · prototype

```
bool UMovieGraphFixedValueView::RemoveProperty(const FName & InPropertyName)
```

Явное объявление · строки 340–340

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-511126"></a>

## UMovieGraphFixedValueView::RemoveAllProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 341 · prototype

```
void UMovieGraphFixedValueView::RemoveAllProperties()
```

Явное объявление · строки 341–341

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-511127"></a>

## UMovieGraphMutableValueView::UMovieGraphMutableValueView

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 353 · prototype

```
UMovieGraphMutableValueView::UMovieGraphMutableValueView()
```

[Разбор связанной реализации](symbols-0512.md#sym-511063)

<a id="sym-511128"></a>

## UMovieGraphMutableValueView::UMovieGraphMutableValueView

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueView.h, строка 355 · prototype

```
UE_API UMovieGraphMutableValueView::UMovieGraphMutableValueView(FInstancedPropertyBag * InPropertyBag)
```

[Разбор связанной реализации](symbols-0512.md#sym-511064)

<a id="sym-511129"></a>

## UMovieRenderGraphEditorSettings::UMovieRenderGraphEditorSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieRenderGraphEditorSettings.h, строка 31 · prototype

```
UE_API UMovieRenderGraphEditorSettings::UMovieRenderGraphEditorSettings()
```

[Разбор связанной реализации](symbols-0510.md#sym-509120)

<a id="sym-511130"></a>

## UMovieRenderGraphEditorSettings::GetCategoryName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieRenderGraphEditorSettings.h, строка 33 · prototype

```
UE_API FName UMovieRenderGraphEditorSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509121)

<a id="sym-511131"></a>

## UMovieRenderGraphEditorSettings::PostEditChangeChainProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieRenderGraphEditorSettings.h, строка 36 · prototype

```
UE_API void UMovieRenderGraphEditorSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0510.md#sym-509122)

<a id="sym-511132"></a>

## UMovieGraphApplyCVarPresetNode::UMovieGraphApplyCVarPresetNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphApplyCVarPresetNode.h, строка 20 · prototype

```
UMovieGraphApplyCVarPresetNode::UMovieGraphApplyCVarPresetNode()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-511133"></a>

## UMovieGraphApplyCVarPresetNode::GetNodeInstanceName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphApplyCVarPresetNode.h, строка 22 · prototype

```
UE_API FString UMovieGraphApplyCVarPresetNode::GetNodeInstanceName() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509124)

<a id="sym-511134"></a>

## UMovieGraphApplyCVarPresetNode::GetBranchRestriction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphApplyCVarPresetNode.h, строка 23 · prototype

```
UE_API EMovieGraphBranchRestriction UMovieGraphApplyCVarPresetNode::GetBranchRestriction() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509125)

<a id="sym-511135"></a>

## UMovieGraphApplyCVarPresetNode::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphApplyCVarPresetNode.h, строка 24 · prototype

```
UE_API void UMovieGraphApplyCVarPresetNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509126)

<a id="sym-511136"></a>

## UMovieGraphApplyCVarPresetNode::GetOverrideablePropertyInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphApplyCVarPresetNode.h, строка 25 · prototype

```
UE_API TArray<FMovieGraphPropertyInfo> UMovieGraphApplyCVarPresetNode::GetOverrideablePropertyInfo() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509127)

<a id="sym-511137"></a>

## UMovieGraphApplyCVarPresetNode::GetDynamicPropertyDescriptions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphApplyCVarPresetNode.h, строка 26 · prototype

```
UE_API TArray<FPropertyBagPropertyDesc> UMovieGraphApplyCVarPresetNode::GetDynamicPropertyDescriptions() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509128)

<a id="sym-511138"></a>

## UMovieGraphApplyCVarPresetNode::GetDynamicPropertyValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphApplyCVarPresetNode.h, строка 27 · prototype

```
UE_API bool UMovieGraphApplyCVarPresetNode::GetDynamicPropertyValue(const FName PropertyName,FString & OutValue)
```

[Разбор связанной реализации](symbols-0510.md#sym-509129)

<a id="sym-511139"></a>

## UMovieGraphApplyCVarPresetNode::TogglePromotePropertyToPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphApplyCVarPresetNode.h, строка 28 · prototype

```
UE_API void UMovieGraphApplyCVarPresetNode::TogglePromotePropertyToPin(const FName & PropertyName)
```

[Разбор связанной реализации](symbols-0510.md#sym-509130)

<a id="sym-511140"></a>

## UMovieGraphApplyCVarPresetNode::PrepareForFlattening

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphApplyCVarPresetNode.h, строка 29 · prototype

```
UE_API void UMovieGraphApplyCVarPresetNode::PrepareForFlattening(const UMovieGraphSettingNode * InSourceNode)
```

[Разбор связанной реализации](symbols-0510.md#sym-509131)

<a id="sym-511141"></a>

## UMovieGraphApplyCVarPresetNode::GetConsoleVariableOverrides

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphApplyCVarPresetNode.h, строка 35 · prototype

```
UE_API TArray<TPair<FString,float>> UMovieGraphApplyCVarPresetNode::GetConsoleVariableOverrides() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509132)

Комментарий исходника

```
Gets the name and resolved value of any cvars that were overridden via promoted pins. This method only makes sense to call on a
flattened (resolved) node.
```

<a id="sym-511142"></a>

## UMovieGraphApplyCVarPresetNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphApplyCVarPresetNode.h, строка 38 · prototype

```
UE_API FText UMovieGraphApplyCVarPresetNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509133)

<a id="sym-511143"></a>

## UMovieGraphApplyCVarPresetNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphApplyCVarPresetNode.h, строка 39 · prototype

```
UE_API FText UMovieGraphApplyCVarPresetNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509134)

<a id="sym-511144"></a>

## UMovieGraphApplyCVarPresetNode::GetKeywords

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphApplyCVarPresetNode.h, строка 40 · prototype

```
UE_API FText UMovieGraphApplyCVarPresetNode::GetKeywords() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509135)

<a id="sym-511145"></a>

## UMovieGraphApplyCVarPresetNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphApplyCVarPresetNode.h, строка 41 · prototype

```
UE_API FLinearColor UMovieGraphApplyCVarPresetNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509136)

<a id="sym-511146"></a>

## UMovieGraphApplyCVarPresetNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphApplyCVarPresetNode.h, строка 42 · prototype

```
UE_API FSlateIcon UMovieGraphApplyCVarPresetNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509137)

<a id="sym-511147"></a>

## UMovieGraphApplyCVarPresetNode::PostEditChangeProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphApplyCVarPresetNode.h, строка 45 · prototype

```
UE_API void UMovieGraphApplyCVarPresetNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0510.md#sym-509138)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-511148"></a>

## UMovieGraphApplyViewportLookNode::UMovieGraphApplyViewportLookNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphApplyViewportLookNode.h, строка 25 · prototype

```
UMovieGraphApplyViewportLookNode::UMovieGraphApplyViewportLookNode()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-511149"></a>

## UMovieGraphApplyViewportLookNode::GetBranchRestriction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphApplyViewportLookNode.h, строка 28 · prototype

```
UE_API EMovieGraphBranchRestriction UMovieGraphApplyViewportLookNode::GetBranchRestriction() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509139)

Комментарий исходника

```
~ Begin UMovieGraphNode interface (not editor-only)
```

<a id="sym-511150"></a>

## UMovieGraphApplyViewportLookNode::GetViewportClient

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphApplyViewportLookNode.h, строка 33 · prototype

```
UE_API FLevelEditorViewportClient * UMovieGraphApplyViewportLookNode::GetViewportClient()
```

[Разбор связанной реализации](symbols-0510.md#sym-509140)

Комментарий исходника

```
Gets the viewport client for the currently active viewport.
```

<a id="sym-511151"></a>

## UMovieGraphApplyViewportLookNode::GetViewportInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphApplyViewportLookNode.h, строка 36 · prototype

```
UE_API bool UMovieGraphApplyViewportLookNode::GetViewportInfo(FEngineShowFlags & OutShowFlags,EViewModeIndex & OutViewModeIndex) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509141)

Комментарий исходника

```
Gets the show flags and view mode index for the currently active viewport.
```

<a id="sym-511152"></a>

## UMovieGraphApplyViewportLookNode::UpdateSceneView

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphApplyViewportLookNode.h, строка 39 · prototype

```
UE_API void UMovieGraphApplyViewportLookNode::UpdateSceneView(FSceneView * InSceneView) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509142)

Комментарий исходника

```
Updates the given scene view to be like the current viewport's scene view.
```

<a id="sym-511153"></a>

## UMovieGraphApplyViewportLookNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphApplyViewportLookNode.h, строка 42 · prototype

```
UE_API FText UMovieGraphApplyViewportLookNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509143)

Комментарий исходника

```
~ Begin UMovieGraphNode interface (editor-only)
```

<a id="sym-511154"></a>

## UMovieGraphApplyViewportLookNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphApplyViewportLookNode.h, строка 43 · prototype

```
UE_API FText UMovieGraphApplyViewportLookNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509144)

<a id="sym-511155"></a>

## UMovieGraphApplyViewportLookNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphApplyViewportLookNode.h, строка 44 · prototype

```
UE_API FLinearColor UMovieGraphApplyViewportLookNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509145)

<a id="sym-511156"></a>

## UMovieGraphApplyViewportLookNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphApplyViewportLookNode.h, строка 45 · prototype

```
UE_API FSlateIcon UMovieGraphApplyViewportLookNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509146)

<a id="sym-511157"></a>

## UMovieGraphAudioOutputNode::UMovieGraphAudioOutputNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphAudioOutputNode.h, строка 21 · prototype

```
UE_API UMovieGraphAudioOutputNode::UMovieGraphAudioOutputNode()
```

[Разбор связанной реализации](symbols-0510.md#sym-509147)

<a id="sym-511158"></a>

## UMovieGraphAudioOutputNode::BuildNewProcessCommandLineArgsImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphAudioOutputNode.h, строка 24 · prototype

```
UE_API void UMovieGraphAudioOutputNode::BuildNewProcessCommandLineArgsImpl(TArray<FString> & InOutUnrealURLParams,TArray<FString> & InOutCommandLineArgs,TArray<FString> & InOutDeviceProfileCvars,TArray<FString> & InOutExecCmds) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509148)

Комментарий исходника

```
UMovieGraphSettingNode Interface
```

<a id="sym-511159"></a>

## UMovieGraphAudioOutputNode::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphAudioOutputNode.h, строка 25 · prototype

```
UE_API void UMovieGraphAudioOutputNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509149)

<a id="sym-511160"></a>

## UMovieGraphAudioOutputNode::GetBranchRestriction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphAudioOutputNode.h, строка 29 · prototype

```
UE_API EMovieGraphBranchRestriction UMovieGraphAudioOutputNode::GetBranchRestriction() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509155)

Комментарий исходника

```
UMovieGraphNode Interface
```

<a id="sym-511161"></a>

## UMovieGraphAudioOutputNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphAudioOutputNode.h, строка 32 · prototype

```
UE_API FText UMovieGraphAudioOutputNode::GetNodeTitle(const bool bGetDescriptive) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509150)

<a id="sym-511162"></a>

## UMovieGraphAudioOutputNode::GetKeywords

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphAudioOutputNode.h, строка 33 · prototype

```
UE_API FText UMovieGraphAudioOutputNode::GetKeywords() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509151)

<a id="sym-511163"></a>

## UMovieGraphAudioOutputNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphAudioOutputNode.h, строка 34 · prototype

```
UE_API FLinearColor UMovieGraphAudioOutputNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509152)

<a id="sym-511164"></a>

## UMovieGraphAudioOutputNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphAudioOutputNode.h, строка 35 · prototype

```
UE_API FSlateIcon UMovieGraphAudioOutputNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509153)

<a id="sym-511165"></a>

## UMovieGraphAudioOutputNode::GetBasicConfigShortDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphAudioOutputNode.h, строка 39 · prototype

```
UE_API FText UMovieGraphAudioOutputNode::GetBasicConfigShortDisplayName() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509154)

Комментарий исходника

```
UMovieGraphFileOutputNode interface
```

<a id="sym-511166"></a>

## UMovieGraphAudioOutputNode::OnAllFramesSubmittedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphAudioOutputNode.h, строка 54 · prototype

```
UE_API void UMovieGraphAudioOutputNode::OnAllFramesSubmittedImpl(UMovieGraphPipeline * InPipeline,TObjectPtr<UMovieGraphEvaluatedConfig> & InPrimaryJobEvaluatedGraph)
```

[Разбор связанной реализации](symbols-0510.md#sym-509156)

Комментарий исходника

```
UMovieGraphFileOutputNode Interface
```

<a id="sym-511167"></a>

## UMovieGraphAudioOutputNode::OnAllShotFramesSubmittedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphAudioOutputNode.h, строка 55 · prototype

```
UE_API void UMovieGraphAudioOutputNode::OnAllShotFramesSubmittedImpl(UMovieGraphPipeline * InPipeline,const UMoviePipelineExecutorShot * InShot,TObjectPtr<UMovieGraphEvaluatedConfig> & InShotEvaluatedGraph,const bool bFlushToDisk)
```

[Разбор связанной реализации](symbols-0510.md#sym-509157)

<a id="sym-511168"></a>

## UMovieGraphAudioOutputNode::IsFinishedWritingToDiskImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphAudioOutputNode.h, строка 56 · prototype

```
UE_API bool UMovieGraphAudioOutputNode::IsFinishedWritingToDiskImpl() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509158)

<a id="sym-511169"></a>

## UMovieGraphAudioOutputNode::GenerateOutputPath

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphAudioOutputNode.h, строка 70 · prototype

```
UE_API FString UMovieGraphAudioOutputNode::GenerateOutputPath(const FMovieGraphRenderDataIdentifier & InRenderIdentifier,const TObjectPtr<UMoviePipelineExecutorShot> & InShot) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509159)

Комментарий исходника

```
Generate the final output path for the audio file.
```

<a id="sym-511170"></a>

## UMovieGraphAudioOutputNode::GenerateFinalAudioData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphAudioOutputNode.h, строка 73 · prototype

```
UE_API void UMovieGraphAudioOutputNode::GenerateFinalAudioData(TArray<FFinalAudioData> & OutFinalAudioData)
```

[Разбор связанной реализации](symbols-0510.md#sym-509160)

Комментарий исходника

```
Generates final audio data from all of the audio segments that were collected during render time.
```

<a id="sym-511171"></a>

## UMovieGraphAudioOutputNode::StartAudioExport

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphAudioOutputNode.h, строка 76 · prototype

```
UE_API void UMovieGraphAudioOutputNode::StartAudioExport()
```

[Разбор связанной реализации](symbols-0510.md#sym-509161)

Комментарий исходника

```
Begins the audio export process.
```

<a id="sym-511172"></a>

## UMovieGraphAudioOutputNode::NeedsPerShotFlushing

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphAudioOutputNode.h, строка 79 · prototype

```
UE_API bool UMovieGraphAudioOutputNode::NeedsPerShotFlushing() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509162)

Комментарий исходника

```
Returns true if there should be one export per shot, else false.
```

<a id="sym-511173"></a>

## UMovieGraphBranchNode::UMovieGraphBranchNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBranchNode.h, строка 22 · prototype

```
UMovieGraphBranchNode::UMovieGraphBranchNode()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-511174"></a>

## UMovieGraphBranchNode::GetInputPinProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBranchNode.h, строка 24 · prototype

```
UE_API TArray<FMovieGraphPinProperties> UMovieGraphBranchNode::GetInputPinProperties() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509164)

<a id="sym-511175"></a>

## UMovieGraphBranchNode::GetOutputPinProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBranchNode.h, строка 25 · prototype

```
UE_API TArray<FMovieGraphPinProperties> UMovieGraphBranchNode::GetOutputPinProperties() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509165)

<a id="sym-511176"></a>

## UMovieGraphBranchNode::EvaluatePinsToFollow

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBranchNode.h, строка 26 · prototype

```
UE_API TArray<UMovieGraphPin * > UMovieGraphBranchNode::EvaluatePinsToFollow(FMovieGraphEvaluationContext & InContext) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509163)

<a id="sym-511177"></a>

## UMovieGraphBranchNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBranchNode.h, строка 29 · prototype

```
UE_API FText UMovieGraphBranchNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509166)

<a id="sym-511178"></a>

## UMovieGraphBranchNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBranchNode.h, строка 30 · prototype

```
UE_API FText UMovieGraphBranchNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509167)

<a id="sym-511179"></a>

## UMovieGraphBranchNode::GetKeywords

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBranchNode.h, строка 31 · prototype

```
UE_API FText UMovieGraphBranchNode::GetKeywords() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509168)

<a id="sym-511180"></a>

## UMovieGraphBranchNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBranchNode.h, строка 32 · prototype

```
UE_API FLinearColor UMovieGraphBranchNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509169)

<a id="sym-511181"></a>

## UMovieGraphBranchNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBranchNode.h, строка 33 · prototype

```
UE_API FSlateIcon UMovieGraphBranchNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509170)

<a id="sym-511182"></a>

## UMovieGraphBurnInNode::UMovieGraphBurnInNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBurnInNode.h, строка 28 · prototype

```
UE_API UMovieGraphBurnInNode::UMovieGraphBurnInNode()
```

[Разбор связанной реализации](symbols-0510.md#sym-509171)

<a id="sym-511183"></a>

## UMovieGraphBurnInNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBurnInNode.h, строка 31 · prototype

```
UE_API FText UMovieGraphBurnInNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509172)

<a id="sym-511184"></a>

## UMovieGraphBurnInNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBurnInNode.h, строка 32 · prototype

```
UE_API FLinearColor UMovieGraphBurnInNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509173)

<a id="sym-511185"></a>

## UMovieGraphBurnInNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBurnInNode.h, строка 33 · prototype

```
UE_API FSlateIcon UMovieGraphBurnInNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509174)

<a id="sym-511186"></a>

## UMovieGraphBurnInNode::GetOrCreateBurnInWidget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBurnInNode.h, строка 40 · prototype

```
UE_API TObjectPtr<UMovieGraphBurnInWidget> UMovieGraphBurnInNode::GetOrCreateBurnInWidget(UClass * WidgetClass,UWorld * InOwner)
```

[Разбор связанной реализации](symbols-0510.md#sym-509185)

Комментарий исходника

```
Gets an existing widget instance of type WidgetClass if one has been created. Otherwise, returns a new instance
of WidgetClass with owner InOwner.
```

<a id="sym-511187"></a>

## UMovieGraphBurnInNode::FMovieGraphBurnInPass::Setup

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBurnInNode.h, строка 60 · prototype

```
void UMovieGraphBurnInNode::FMovieGraphBurnInPass::Setup(TWeakObjectPtr<UMovieGraphDefaultRenderer> InRenderer,const FMovieGraphRenderPassLayerData & InLayer)
```

[Разбор связанной реализации](symbols-0510.md#sym-509186)

<a id="sym-511188"></a>

## UMovieGraphBurnInNode::FMovieGraphBurnInPass::GetWidget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBurnInNode.h, строка 61 · prototype

```
TSharedPtr<SWidget> UMovieGraphBurnInNode::FMovieGraphBurnInPass::GetWidget(UMovieGraphWidgetRendererBaseNode * InNodeThisFrame)
```

[Разбор связанной реализации](symbols-0510.md#sym-509187)

<a id="sym-511189"></a>

## UMovieGraphBurnInNode::FMovieGraphBurnInPass::Render

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBurnInNode.h, строка 62 · prototype

```
void UMovieGraphBurnInNode::FMovieGraphBurnInPass::Render(const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData)
```

[Разбор связанной реализации](symbols-0510.md#sym-509189)

<a id="sym-511190"></a>

## UMovieGraphBurnInNode::FMovieGraphBurnInPass::GetCompositingSortOrder

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBurnInNode.h, строка 63 · prototype

```
int32 UMovieGraphBurnInNode::FMovieGraphBurnInPass::GetCompositingSortOrder() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509190)

<a id="sym-511191"></a>

## UMovieGraphBurnInNode::FMovieGraphBurnInPass::GetParentNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBurnInNode.h, строка 64 · prototype

```
UMovieGraphWidgetRendererBaseNode * UMovieGraphBurnInNode::FMovieGraphBurnInPass::GetParentNode(UMovieGraphEvaluatedConfig * InConfig) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509191)

<a id="sym-511192"></a>

## UMovieGraphBurnInNode::FMovieGraphBurnInPass::GetBurnInClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBurnInNode.h, строка 67 · prototype

```
UClass * UMovieGraphBurnInNode::FMovieGraphBurnInPass::GetBurnInClass() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509192)

Комментарий исходника

```
Gets the burn-in class that this pass will be using.
```

<a id="sym-511193"></a>

## UMovieGraphBurnInNode::FMovieGraphBurnInPass::GetBurnInWidget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBurnInNode.h, строка 70 · prototype

```
TObjectPtr<UMovieGraphBurnInWidget> UMovieGraphBurnInNode::FMovieGraphBurnInPass::GetBurnInWidget(UMovieGraphWidgetRendererBaseNode * InNodeThisFrame) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509188)

<a id="sym-511194"></a>

## UMovieGraphBurnInNode::GeneratePass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBurnInNode.h, строка 88 · prototype

```
UE_API TUniquePtr<FMovieGraphWidgetPass> UMovieGraphBurnInNode::GeneratePass()
```

Комментарий исходника

```
UMovieGraphWidgetRendererBaseNode Interface
```

<a id="sym-511195"></a>

## UMovieGraphBurnInNode::GatherOutputPassesImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBurnInNode.h, строка 92 · prototype

```
UE_API void UMovieGraphBurnInNode::GatherOutputPassesImpl(UMovieGraphEvaluatedConfig * InConfig,TArray<FMovieGraphRenderDataIdentifier> & OutExpectedPasses) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509176)

Комментарий исходника

```
UMovieGraphRenderPassNode Interface
```

<a id="sym-511196"></a>

## UMovieGraphBurnInNode::TeardownImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBurnInNode.h, строка 93 · prototype

```
UE_API void UMovieGraphBurnInNode::TeardownImpl()
```

[Разбор связанной реализации](symbols-0510.md#sym-509177)

<a id="sym-511197"></a>

## UMovieGraphOutputBurnInNode::UMovieGraphOutputBurnInNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBurnInNode.h, строка 110 · prototype

```
UMovieGraphOutputBurnInNode::UMovieGraphOutputBurnInNode()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-511198"></a>

## UMovieGraphOutputBurnInNode::GetNodeInstanceName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBurnInNode.h, строка 113 · prototype

```
FString UMovieGraphOutputBurnInNode::GetNodeInstanceName() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509178)

Комментарий исходника

```
UMovieGraphSettingNode Interface
```

<a id="sym-511199"></a>

## UMovieGraphOutputBurnInNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBurnInNode.h, строка 118 · prototype

```
FText UMovieGraphOutputBurnInNode::GetNodeTitle(const bool bGetDescriptive) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509179)

<a id="sym-511200"></a>

## UMovieGraphOutputBurnInNode::GetNodeValidationErrors

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBurnInNode.h, строка 120 · prototype

```
bool UMovieGraphOutputBurnInNode::GetNodeValidationErrors(const FName & InBranchName,const UMovieGraphEvaluatedConfig * InEvaluatedConfig,TArray<FText> & OutValidationErrors) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509184)

<a id="sym-511201"></a>

## UMovieGraphOutputBurnInNode::GetOutputTypeRestrictionsImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBurnInNode.h, строка 124 · prototype

```
TArray<FSoftClassPath> UMovieGraphOutputBurnInNode::GetOutputTypeRestrictionsImpl() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509180)

<a id="sym-511202"></a>

## UMovieGraphOutputBurnInNode::GetRendererNameImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBurnInNode.h, строка 125 · prototype

```
FString UMovieGraphOutputBurnInNode::GetRendererNameImpl() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509181)

<a id="sym-511203"></a>

## UMovieGraphOutputBurnInNode::GetFileNameFormatOverride

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBurnInNode.h, строка 128 · prototype

```
UE_API FString UMovieGraphOutputBurnInNode::GetFileNameFormatOverride() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509182)

Комментарий исходника

```
UMovieGraphWidgetRendererBaseNode Interface
```

<a id="sym-511204"></a>

## UMovieGraphOutputBurnInNode::GetLayerNameOverride

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphBurnInNode.h, строка 129 · prototype

```
UE_API FString UMovieGraphOutputBurnInNode::GetLayerNameOverride() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509183)

<a id="sym-511205"></a>

## UMovieGraphCameraSettingNode::UMovieGraphCameraSettingNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCameraNode.h, строка 18 · function

```
UMovieGraphCameraSettingNode::UMovieGraphCameraSettingNode()
```

AST · строки 18–22

```
19 Инициализирует — : ShutterTiming(EMoviePipelineShutterTiming::FrameCenter) , OverscanPercentage(0.f) , bRenderAllCameras(false)
22 Пустое тело функции.
```

<a id="sym-511206"></a>

## UMovieGraphCameraSettingNode::GetBranchRestriction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCameraNode.h, строка 24 · function

```
EMovieGraphBranchRestriction UMovieGraphCameraSettingNode::GetBranchRestriction() const
```

AST · строки 24–24

```
24 Возвращает EMovieGraphBranchRestriction::Globals
```

<a id="sym-511207"></a>

## UMovieGraphCameraSettingNode::GetFormatResolveArgs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCameraNode.h, строка 25 · prototype

```
UE_API void UMovieGraphCameraSettingNode::GetFormatResolveArgs(FMovieGraphResolveArgs & OutMergedFormatArgs,const FMovieGraphRenderDataIdentifier & InRenderDataIdentifier) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509193)

<a id="sym-511208"></a>

## UMovieGraphCameraSettingNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCameraNode.h, строка 28 · prototype

```
UE_API FText UMovieGraphCameraSettingNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509194)

<a id="sym-511209"></a>

## UMovieGraphCameraSettingNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCameraNode.h, строка 29 · prototype

```
UE_API FText UMovieGraphCameraSettingNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509195)

<a id="sym-511210"></a>

## UMovieGraphCameraSettingNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCameraNode.h, строка 30 · prototype

```
UE_API FLinearColor UMovieGraphCameraSettingNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509196)

<a id="sym-511211"></a>

## UMovieGraphCameraSettingNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCameraNode.h, строка 31 · prototype

```
UE_API FSlateIcon UMovieGraphCameraSettingNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509197)

<a id="sym-511212"></a>

## FMovieGraphPropertyReference::FMovieGraphPropertyReference

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphClassPropertyModifier.h, строка 21 · prototype

```
UE_API FMovieGraphPropertyReference::FMovieGraphPropertyReference()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-511213"></a>

## FMovieGraphPropertyReference::FMovieGraphPropertyReference

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphClassPropertyModifier.h, строка 27 · prototype

```
UE_API FMovieGraphPropertyReference::FMovieGraphPropertyReference(const TObjectPtr<UClass> & InPropertyClass,const TSubclassOf<UActorComponent> & InComponentClass,const FName & InPropertyName,FProperty * InProperty=nullptr)
```

[Разбор связанной реализации](symbols-0510.md#sym-509198)

Комментарий исходника

```
Providing the FProperty is optional. Providing it just bypasses the lookup of the FProperty that will occur if only the property name and
class/component are provided.
```

<a id="sym-511214"></a>

## FMovieGraphPropertyReference::GetValueType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphClassPropertyModifier.h, строка 34 · prototype

```
UE_API EMovieGraphValueType FMovieGraphPropertyReference::GetValueType() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509199)

Комментарий исходника

```
Gets the value type of the referenced property.
```

<a id="sym-511215"></a>

## FMovieGraphPropertyReference::GetValueTypeObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphClassPropertyModifier.h, строка 37 · prototype

```
UE_API UObject * FMovieGraphPropertyReference::GetValueTypeObject() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509200)

Комментарий исходника

```
Gets the value type object of the referenced property (for objects, structs, and enums).
```

<a id="sym-511216"></a>

## FMovieGraphPropertyReference::GetProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphClassPropertyModifier.h, строка 40 · prototype

```
UE_API FProperty * FMovieGraphPropertyReference::GetProperty() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509201)

Комментарий исходника

```
Gets the FProperty that backs this property reference.
```

<a id="sym-511217"></a>

## FMovieGraphPropertyReference::GetPropertyName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphClassPropertyModifier.h, строка 43 · prototype

```
UE_API FName FMovieGraphPropertyReference::GetPropertyName() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509202)

Комментарий исходника

```
Gets the name of the property that this reference refers to.
```

<a id="sym-511218"></a>

## FMovieGraphPropertyReference::GetPropertyClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphClassPropertyModifier.h, строка 46 · prototype

```
UE_API TSubclassOf<AActor> FMovieGraphPropertyReference::GetPropertyClass() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509203)

Комментарий исходника

```
Gets the actor class that this property exists in. If the property exists in a component, this is the class that the component belongs to.
```

<a id="sym-511219"></a>

## FMovieGraphPropertyReference::GetComponentClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphClassPropertyModifier.h, строка 49 · prototype

```
UE_API TSubclassOf<UActorComponent> FMovieGraphPropertyReference::GetComponentClass() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509204)

Комментарий исходника

```
Gets the class of the component that the property exists in. Can be nullptr if the property does not exist in a component.
```

<a id="sym-511220"></a>

## FMovieGraphPropertyReference::IsValidProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphClassPropertyModifier.h, строка 52 · prototype

```
UE_API bool FMovieGraphPropertyReference::IsValidProperty() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509205)

Комментарий исходника

```
Determines if this property reference points to a valid property.
```

<a id="sym-511221"></a>

## FMovieGraphPropertyReference::PostSerialize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphClassPropertyModifier.h, строка 55 · prototype

```
void FMovieGraphPropertyReference::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0510.md#sym-509206)

Комментарий исходника

```
Called by TStructOpsTypeTraits
```

<a id="sym-511222"></a>

## FMovieGraphPropertyReference::PopulateDerivedData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphClassPropertyModifier.h, строка 91 · prototype

```
void FMovieGraphPropertyReference::PopulateDerivedData()
```

[Разбор связанной реализации](symbols-0510.md#sym-509207)

Комментарий исходника

```
Calculates and caches property-related information so it doesn't need to be constantly re-derived.
```

<a id="sym-511223"></a>

## UMovieGraphPropertyModifier::UMovieGraphPropertyModifier

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphClassPropertyModifier.h, строка 116 · prototype

```
UE_API UMovieGraphPropertyModifier::UMovieGraphPropertyModifier()
```

[Разбор связанной реализации](symbols-0510.md#sym-509208)

<a id="sym-511224"></a>

## UMovieGraphPropertyModifier::ApplyModifier

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphClassPropertyModifier.h, строка 119 · prototype

```
UE_API void UMovieGraphPropertyModifier::ApplyModifier(const UWorld * World)
```

[Разбор связанной реализации](symbols-0510.md#sym-509209)

Комментарий исходника

```
~ Begin UMovieGraphModifierBase Interface
```

<a id="sym-511225"></a>

## UMovieGraphPropertyModifier::UndoModifier

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphClassPropertyModifier.h, строка 120 · prototype

```
UE_API void UMovieGraphPropertyModifier::UndoModifier()
```

[Разбор связанной реализации](symbols-0510.md#sym-509211)

<a id="sym-511226"></a>

## UMovieGraphPropertyModifier::GetModifierName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphClassPropertyModifier.h, строка 121 · prototype

```
UE_API FText UMovieGraphPropertyModifier::GetModifierName()
```

[Разбор связанной реализации](symbols-0510.md#sym-509212)

<a id="sym-511227"></a>

## UMovieGraphPropertyModifier::MakePropertyReference

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphClassPropertyModifier.h, строка 129 · prototype

```
UE_API FMovieGraphPropertyReference UMovieGraphPropertyModifier::MakePropertyReference(UClass * InPropertyClass,const TSubclassOf<UActorComponent> & InComponentClass,const FName & InPropertyName)
```

[Разбор связанной реализации](symbols-0510.md#sym-509213)

Комментарий исходника

```
Scripting helper that makes unreal.MovieGraphPropertyReference instances for use with this node. Little use outside of scripting. See
FMovieGraphPropertyReference documentation for further details about the property reference.
```

<a id="sym-511228"></a>

## UMovieGraphPropertyModifier::AddProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphClassPropertyModifier.h, строка 143 · prototype

```
UE_API void UMovieGraphPropertyModifier::AddProperties(const TArray<FMovieGraphPropertyReference> & InProperties)
```

[Разбор связанной реализации](symbols-0510.md#sym-509214)

Комментарий исходника

```
Adds the properties which should be modified.

The property reference can:
1) Specify an actor without its component to modify an actor's property.
2) Specify a component with an actor to modify that component's property only on specific actor types.
3) Specify a component without an actor type to modify that component property on all actors it exists on.
```

<a id="sym-511229"></a>

## UMovieGraphPropertyModifier::GetPropertyNameForSettingCustomValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphClassPropertyModifier.h, строка 147 · prototype

```
UE_API FName UMovieGraphPropertyModifier::GetPropertyNameForSettingCustomValue(const FMovieGraphPropertyReference & InPropertyReference)
```

[Разбор связанной реализации](symbols-0510.md#sym-509215)

Комментарий исходника

```
Gets the property name that needs to be used with GetPropertiesForSettingValues() to set a "Custom" property value.
```

<a id="sym-511230"></a>

## UMovieGraphPropertyModifier::GetPropertiesForSettingValues

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphClassPropertyModifier.h, строка 155 · prototype

```
UE_API UMovieGraphFixedValueView * UMovieGraphPropertyModifier::GetPropertiesForSettingValues()
```

[Разбор связанной реализации](symbols-0510.md#sym-509216)

Комментарий исходника

```
Gets a value view which allows property values to be set. Properties cannot be added/removed with this view.

Note that in order to modify a property value, you must use the property name provided by GetPropertyNameForSettingCustomValue().
```

<a id="sym-511231"></a>

## UMovieGraphPropertyModifier::GetInternalPropertyName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphClassPropertyModifier.h, строка 162 · prototype

```
FName UMovieGraphPropertyModifier::GetInternalPropertyName(const FMovieGraphPropertyReference & InPropertyReference)
```

[Разбор связанной реализации](symbols-0510.md#sym-509217)

Комментарий исходника

```
Gets the unique internal property name for the given property reference. This property name is used to track the property within the
internal property bags.
```

<a id="sym-511232"></a>

## UMovieGraphCollectionNode::UMovieGraphCollectionNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCollectionNode.h, строка 24 · prototype

```
UE_API UMovieGraphCollectionNode::UMovieGraphCollectionNode()
```

[Разбор связанной реализации](symbols-0510.md#sym-509218)

<a id="sym-511233"></a>

## UMovieGraphCollectionNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCollectionNode.h, строка 27 · prototype

```
UE_API FText UMovieGraphCollectionNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509219)

<a id="sym-511234"></a>

## UMovieGraphCollectionNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCollectionNode.h, строка 28 · prototype

```
UE_API FText UMovieGraphCollectionNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509220)

<a id="sym-511235"></a>

## UMovieGraphCollectionNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCollectionNode.h, строка 29 · prototype

```
UE_API FLinearColor UMovieGraphCollectionNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509221)

<a id="sym-511236"></a>

## UMovieGraphCollectionNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCollectionNode.h, строка 30 · prototype

```
UE_API FSlateIcon UMovieGraphCollectionNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509222)

<a id="sym-511237"></a>

## UMovieGraphCollectionNode::GetNodeInstanceName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCollectionNode.h, строка 33 · prototype

```
UE_API FString UMovieGraphCollectionNode::GetNodeInstanceName() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509223)

<a id="sym-511238"></a>

## UMovieGraphCollectionNode::RegisterDelegates

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCollectionNode.h, строка 36 · prototype

```
UE_API void UMovieGraphCollectionNode::RegisterDelegates()
```

[Разбор связанной реализации](symbols-0510.md#sym-509224)

<a id="sym-511239"></a>

## UMovieGraphCommandLineEncoderNode::UMovieGraphCommandLineEncoderNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCommandLineEncoderNode.h, строка 23 · prototype

```
UE_API UMovieGraphCommandLineEncoderNode::UMovieGraphCommandLineEncoderNode()
```

[Разбор связанной реализации](symbols-0510.md#sym-509226)

<a id="sym-511240"></a>

## UMovieGraphCommandLineEncoderNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCommandLineEncoderNode.h, строка 26 · prototype

```
UE_API FText UMovieGraphCommandLineEncoderNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509227)

<a id="sym-511241"></a>

## UMovieGraphCommandLineEncoderNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCommandLineEncoderNode.h, строка 27 · prototype

```
UE_API FText UMovieGraphCommandLineEncoderNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509228)

<a id="sym-511242"></a>

## UMovieGraphCommandLineEncoderNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCommandLineEncoderNode.h, строка 28 · prototype

```
UE_API FLinearColor UMovieGraphCommandLineEncoderNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509229)

<a id="sym-511243"></a>

## UMovieGraphCommandLineEncoderNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCommandLineEncoderNode.h, строка 29 · prototype

```
UE_API FSlateIcon UMovieGraphCommandLineEncoderNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509230)

<a id="sym-511244"></a>

## UMovieGraphCommandLineEncoderNode::GetBranchRestriction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCommandLineEncoderNode.h, строка 33 · prototype

```
UE_API EMovieGraphBranchRestriction UMovieGraphCommandLineEncoderNode::GetBranchRestriction() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509231)

Комментарий исходника

```
UMovieGraphNode interface
```

<a id="sym-511245"></a>

## UMovieGraphCommandLineEncoderNode::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCommandLineEncoderNode.h, строка 37 · prototype

```
UE_API void UMovieGraphCommandLineEncoderNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509232)

Комментарий исходника

```
UMovieGraphSettingNode interface
```

<a id="sym-511246"></a>

## UMovieGraphCommandLineEncoderNode::StartEncodingProcess

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCommandLineEncoderNode.h, строка 41 · prototype

```
UE_API void UMovieGraphCommandLineEncoderNode::StartEncodingProcess(TArray<FMovieGraphRenderOutputData> & InGeneratedData,const bool bInIsShotEncode)
```

[Разбор связанной реализации](symbols-0510.md#sym-509233)

Комментарий исходника

```
Begins the encode process (as long as there are no validation errors).
```

<a id="sym-511247"></a>

## UMovieGraphCommandLineEncoderNode::BeginExport

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCommandLineEncoderNode.h, строка 44 · prototype

```
UE_API void UMovieGraphCommandLineEncoderNode::BeginExport(UMovieGraphPipeline * InMoviePipeline,TObjectPtr<UMovieGraphEvaluatedConfig> & InPrimaryJobEvaluatedGraph)
```

[Разбор связанной реализации](symbols-0510.md#sym-509234)

Комментарий исходника

```
IMovieGraphPostRenderNode interface
```

<a id="sym-511248"></a>

## UMovieGraphCommandLineEncoderNode::BeginShotExport

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCommandLineEncoderNode.h, строка 45 · prototype

```
UE_API void UMovieGraphCommandLineEncoderNode::BeginShotExport(UMovieGraphPipeline * InMoviePipeline)
```

[Разбор связанной реализации](symbols-0510.md#sym-509235)

<a id="sym-511249"></a>

## UMovieGraphCommandLineEncoderNode::HasFinishedExporting

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCommandLineEncoderNode.h, строка 46 · prototype

```
UE_API bool UMovieGraphCommandLineEncoderNode::HasFinishedExporting()
```

[Разбор связанной реализации](symbols-0510.md#sym-509236)

<a id="sym-511250"></a>

## UMovieGraphCommandLineEncoderNode::FActiveJob::FActiveJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCommandLineEncoderNode.h, строка 135 · function

```
UMovieGraphCommandLineEncoderNode::FActiveJob::FActiveJob()
```

AST · строки 135–138

```
136 Инициализирует — : ReadPipe(nullptr) , WritePipe(nullptr)
138 Пустое тело функции.
```

<a id="sym-511251"></a>

## UMovieGraphCommandLineEncoderNode::AreSettingsValid

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCommandLineEncoderNode.h, строка 160 · prototype

```
UE_API bool UMovieGraphCommandLineEncoderNode::AreSettingsValid(TArray<FText> & OutErrors) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509237)

Комментарий исходника

```
Returns true if all project and node settings are valid. Returns false if there are validation errors (and
provides the errors in OutErrors).
```

<a id="sym-511252"></a>

## UMovieGraphCommandLineEncoderNode::OnTick

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCommandLineEncoderNode.h, строка 163 · prototype

```
UE_API void UMovieGraphCommandLineEncoderNode::OnTick()
```

[Разбор связанной реализации](symbols-0510.md#sym-509238)

Комментарий исходника

```
Manages the actively running encode jobs, potentially aborting them if pipeline needs to shut down.
```

<a id="sym-511253"></a>

## UMovieGraphCommandLineEncoderNode::NeedsPerShotFlushing

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCommandLineEncoderNode.h, строка 166 · prototype

```
UE_API bool UMovieGraphCommandLineEncoderNode::NeedsPerShotFlushing() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509239)

Комментарий исходника

```
Returns true if there should be one export per shot, else false.
```

<a id="sym-511254"></a>

## UMovieGraphCommandLineEncoderNode::GenerateRenderLayerEncoderParams

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCommandLineEncoderNode.h, строка 172 · prototype

```
UE_API TMap<FMovieGraphRenderDataIdentifier,FEncoderParams> UMovieGraphCommandLineEncoderNode::GenerateRenderLayerEncoderParams(TArray<FMovieGraphRenderOutputData> & InGeneratedData,const bool bInIsShotEncode) const
```

Комментарий исходника

```
Generates encoder parameters for each shot (using only the first render layer that's found within the shot). Will only generate one set of
params if bInIsShotEncode is set to false (ie, this is a sequence encode).
```

<a id="sym-511255"></a>

## UMovieGraphCommandLineEncoderNode::GetResolvedOutputFilename

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCommandLineEncoderNode.h, строка 175 · prototype

```
UE_API FString UMovieGraphCommandLineEncoderNode::GetResolvedOutputFilename(const FMovieGraphRenderDataIdentifier & RenderIdentifier,const TWeakObjectPtr<UMoviePipelineExecutorShot> & Shot,const FString & FileNameFormatString) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509241)

Комментарий исходника

```
Gets the path to the file that the encode process should write to.
```

<a id="sym-511256"></a>

## UMovieGraphCommandLineEncoderNode::GenerateTemporaryEncoderInputFiles

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCommandLineEncoderNode.h, строка 181 · prototype

```
UE_API void UMovieGraphCommandLineEncoderNode::GenerateTemporaryEncoderInputFiles(const FEncoderParams & InParams,TArray<FString> & OutVideoInputFilePaths,TArray<FString> & OutAudioInputFilePaths) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509242)

Комментарий исходника

```
Generates the temporary video and audio input files that will be passed to the encoder process. These inputs
typically contain a list of the files (eg, image files) that will be used in the encode process.
```

<a id="sym-511257"></a>

## UMovieGraphCommandLineEncoderNode::BuildEncoderCommand

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCommandLineEncoderNode.h, строка 184 · prototype

```
UE_API FString UMovieGraphCommandLineEncoderNode::BuildEncoderCommand(const FEncoderParams & InParams,TArray<FString> & InVideoInputFilePaths,TArray<FString> & InAudioInputFilePaths) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509243)

Комментарий исходника

```
Generates the encoder command that should be executed.
```

<a id="sym-511258"></a>

## UMovieGraphCommandLineEncoderNode::LaunchEncoder

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCommandLineEncoderNode.h, строка 187 · prototype

```
UE_API void UMovieGraphCommandLineEncoderNode::LaunchEncoder(const FEncoderParams & InParams)
```

[Разбор связанной реализации](symbols-0510.md#sym-509244)

Комментарий исходника

```
Starts the actual encoder process. After the process is started, it will be monitored in OnTick().
```

<a id="sym-511259"></a>

## UMovieGraphCommandLineEncoderNode::GetSettingOnBranch

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCommandLineEncoderNode.h, строка 191 · prototype

```
T * UMovieGraphCommandLineEncoderNode::GetSettingOnBranch(const bool bIncludeCDOs=true,const bool bExactMatch=true) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509246)

Комментарий исходника

```
Gets a setting on the branch that this node exists on.
```

<a id="sym-511260"></a>

## UMovieGraphCommandLineEncoderNode::GetEvaluatedConfig

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphCommandLineEncoderNode.h, строка 194 · prototype

```
UE_API TObjectPtr<UMovieGraphEvaluatedConfig> UMovieGraphCommandLineEncoderNode::GetEvaluatedConfig() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509245)

Комментарий исходника

```
Determines the appropriate evaluated config to use for the current context (primary job encode or shot based encode).
```

<a id="sym-511261"></a>

## UMovieGraphDebugSettingNode::UMovieGraphDebugSettingNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphDebugNode.h, строка 17 · prototype

```
UMovieGraphDebugSettingNode::UMovieGraphDebugSettingNode()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-511262"></a>

## UMovieGraphDebugSettingNode::GetBranchRestriction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphDebugNode.h, строка 19 · function

```
EMovieGraphBranchRestriction UMovieGraphDebugSettingNode::GetBranchRestriction() const
```

AST · строки 19–19

```
19 Возвращает EMovieGraphBranchRestriction::Globals
```

<a id="sym-511263"></a>

## UMovieGraphDebugSettingNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphDebugNode.h, строка 22 · prototype

```
UE_API FText UMovieGraphDebugSettingNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509247)

<a id="sym-511264"></a>

## UMovieGraphDebugSettingNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphDebugNode.h, строка 23 · prototype

```
UE_API FText UMovieGraphDebugSettingNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509248)

<a id="sym-511265"></a>

## UMovieGraphDebugSettingNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphDebugNode.h, строка 24 · prototype

```
UE_API FLinearColor UMovieGraphDebugSettingNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509249)

<a id="sym-511266"></a>

## UMovieGraphDebugSettingNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphDebugNode.h, строка 25 · prototype

```
UE_API FSlateIcon UMovieGraphDebugSettingNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509250)

<a id="sym-511267"></a>

## UMovieGraphScriptBase::OnJobStart

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphExecuteScriptNode.h, строка 80 · prototype

```
UE_API void UMovieGraphScriptBase::OnJobStart(UMoviePipelineExecutorJob * InJobCopy)
```

Явное объявление · строки 80–80

```
80 Событие UMovieGraphScriptBase::OnJobStart допускает переопределение в Blueprint. Нативная точка реализации — OnJobStart_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0512.md#sym-511268)

<a id="sym-511268"></a>

## UMovieGraphScriptBase::OnJobStart_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphExecuteScriptNode.h, строка 81 · function

```
void UMovieGraphScriptBase::OnJobStart_Implementation(UMoviePipelineExecutorJob * InJobCopy)
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-511269"></a>

## UMovieGraphScriptBase::OnJobFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphExecuteScriptNode.h, строка 107 · prototype

```
UE_API void UMovieGraphScriptBase::OnJobFinished(UMoviePipelineExecutorJob * InJobCopy,const FMoviePipelineOutputData & InOutputData)
```

Явное объявление · строки 107–107

```
107 Событие UMovieGraphScriptBase::OnJobFinished допускает переопределение в Blueprint. Нативная точка реализации — OnJobFinished_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0512.md#sym-511270)

<a id="sym-511270"></a>

## UMovieGraphScriptBase::OnJobFinished_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphExecuteScriptNode.h, строка 108 · function

```
void UMovieGraphScriptBase::OnJobFinished_Implementation(UMoviePipelineExecutorJob * InJobCopy,const FMoviePipelineOutputData & InOutputData)
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-511271"></a>

## UMovieGraphScriptBase::OnShotStart

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphExecuteScriptNode.h, строка 127 · prototype

```
UE_API void UMovieGraphScriptBase::OnShotStart(UMoviePipelineExecutorJob * InJobCopy,UMoviePipelineExecutorShot * InShotCopy)
```

Явное объявление · строки 127–127

```
127 Событие UMovieGraphScriptBase::OnShotStart допускает переопределение в Blueprint. Нативная точка реализации — OnShotStart_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0512.md#sym-511272)

<a id="sym-511272"></a>

## UMovieGraphScriptBase::OnShotStart_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphExecuteScriptNode.h, строка 128 · function

```
void UMovieGraphScriptBase::OnShotStart_Implementation(UMoviePipelineExecutorJob * InJobCopy,UMoviePipelineExecutorShot * InShotCopy)
```

AST · строки 128–128

```
128 Пустое тело функции.
```

<a id="sym-511273"></a>

## UMovieGraphScriptBase::OnShotFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphExecuteScriptNode.h, строка 150 · prototype

```
UE_API void UMovieGraphScriptBase::OnShotFinished(UMoviePipelineExecutorJob * InJobCopy,UMoviePipelineExecutorShot * InShotCopy,const FMoviePipelineOutputData & OutputData)
```

Явное объявление · строки 150–150

```
150 Событие UMovieGraphScriptBase::OnShotFinished допускает переопределение в Blueprint. Нативная точка реализации — OnShotFinished_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0512.md#sym-511274)

<a id="sym-511274"></a>

## UMovieGraphScriptBase::OnShotFinished_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphExecuteScriptNode.h, строка 151 · function

```
void UMovieGraphScriptBase::OnShotFinished_Implementation(UMoviePipelineExecutorJob * InJobCopy,UMoviePipelineExecutorShot * InShotCopy,const FMoviePipelineOutputData & OutputData)
```

AST · строки 151–151

```
151 Пустое тело функции.
```

<a id="sym-511275"></a>

## UMovieGraphScriptBase::IsPerShotCallbackNeeded

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphExecuteScriptNode.h, строка 167 · prototype

```
UE_API bool UMovieGraphScriptBase::IsPerShotCallbackNeeded() const
```

Явное объявление · строки 167–167

```
167 Событие UMovieGraphScriptBase::IsPerShotCallbackNeeded допускает переопределение в Blueprint. Нативная точка реализации — IsPerShotCallbackNeeded_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0512.md#sym-511276)

<a id="sym-511276"></a>

## UMovieGraphScriptBase::IsPerShotCallbackNeeded_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphExecuteScriptNode.h, строка 168 · function

```
bool UMovieGraphScriptBase::IsPerShotCallbackNeeded_Implementation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 168–171

```
170 Возвращает false
```

<a id="sym-511277"></a>

## UMovieGraphExecuteScriptNode::UMovieGraphExecuteScriptNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphExecuteScriptNode.h, строка 200 · prototype

```
UMovieGraphExecuteScriptNode::UMovieGraphExecuteScriptNode()
```

Явное объявление · строки 200–200

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-511278"></a>

## UMovieGraphExecuteScriptNode::GetBranchRestriction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphExecuteScriptNode.h, строка 202 · function

```
EMovieGraphBranchRestriction UMovieGraphExecuteScriptNode::GetBranchRestriction() const
```

AST · строки 202–202

```
202 Возвращает EMovieGraphBranchRestriction::Globals
```

<a id="sym-511279"></a>

## UMovieGraphExecuteScriptNode::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphExecuteScriptNode.h, строка 203 · prototype

```
UE_API void UMovieGraphExecuteScriptNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509258)

<a id="sym-511280"></a>

## UMovieGraphExecuteScriptNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphExecuteScriptNode.h, строка 206 · prototype

```
UE_API FText UMovieGraphExecuteScriptNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509251)

<a id="sym-511281"></a>

## UMovieGraphExecuteScriptNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphExecuteScriptNode.h, строка 207 · prototype

```
UE_API FText UMovieGraphExecuteScriptNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509252)

<a id="sym-511282"></a>

## UMovieGraphExecuteScriptNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphExecuteScriptNode.h, строка 208 · prototype

```
UE_API FLinearColor UMovieGraphExecuteScriptNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509253)

<a id="sym-511283"></a>

## UMovieGraphExecuteScriptNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphExecuteScriptNode.h, строка 209 · prototype

```
UE_API FSlateIcon UMovieGraphExecuteScriptNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509254)

<a id="sym-511284"></a>

## UMovieGraphExecuteScriptNode::AllocateScriptInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphExecuteScriptNode.h, строка 213 · prototype

```
UE_API UMovieGraphScriptBase * UMovieGraphExecuteScriptNode::AllocateScriptInstance() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509255)

Комментарий исходника

```
Allocates an instance of the script type specified on the node. Will return nullptr if the script type is invalid.
```

<a id="sym-511285"></a>

## UMovieGraphExecuteScriptNode::PostLoad

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphExecuteScriptNode.h, строка 217 · prototype

```
void UMovieGraphExecuteScriptNode::PostLoad()
```

[Разбор связанной реализации](symbols-0510.md#sym-509256)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-511286"></a>

## UMovieGraphExecuteScriptNode::PostEditChangeProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphExecuteScriptNode.h, строка 220 · prototype

```
void UMovieGraphExecuteScriptNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0510.md#sym-509257)

<a id="sym-511287"></a>

## UMovieGraphFileOutputNode::UMovieGraphFileOutputNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphFileOutputNode.h, строка 23 · prototype

```
UMovieGraphFileOutputNode::UMovieGraphFileOutputNode()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-511288"></a>

## UMovieGraphFileOutputNode::OnReceiveImageData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphFileOutputNode.h, строка 30 · function

```
void UMovieGraphFileOutputNode::OnReceiveImageData(UMovieGraphPipeline * InPipeline,UE::MovieGraph::FMovieGraphOutputMergerFrame * InRawFrameData,const TSet<FMovieGraphRenderDataIdentifier> & InMask)
```

Передаёт управление OnReceiveImageDataImpl с аргументами InPipeline, InRawFrameData, InMask. Сам вызов записан как отдельная инструкция.

AST · строки 30–30

```
30 Вызывает OnReceiveImageDataImpl(InPipeline, InRawFrameData, InMask)
```

<a id="sym-511289"></a>

## UMovieGraphFileOutputNode::OnAllFramesSubmitted

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphFileOutputNode.h, строка 36 · function

```
void UMovieGraphFileOutputNode::OnAllFramesSubmitted(UMovieGraphPipeline * InPipeline,TObjectPtr<UMovieGraphEvaluatedConfig> & InPrimaryJobEvaluatedGraph)
```

Передаёт управление OnAllFramesSubmittedImpl с аргументами InPipeline, InPrimaryJobEvaluatedGraph. Сам вызов записан как отдельная инструкция.

AST · строки 36–36

```
36 Вызывает OnAllFramesSubmittedImpl(InPipeline, InPrimaryJobEvaluatedGraph)
```

<a id="sym-511290"></a>

## UMovieGraphFileOutputNode::OnAllFramesFinalized

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphFileOutputNode.h, строка 41 · function

```
void UMovieGraphFileOutputNode::OnAllFramesFinalized(UMovieGraphPipeline * InPipeline,TObjectPtr<UMovieGraphEvaluatedConfig> & InPrimaryJobEvaluatedGraph)
```

Передаёт управление OnAllFramesFinalizedImpl с аргументами InPipeline, InPrimaryJobEvaluatedGraph. Сам вызов записан как отдельная инструкция.

AST · строки 41–41

```
41 Вызывает OnAllFramesFinalizedImpl(InPipeline, InPrimaryJobEvaluatedGraph)
```

<a id="sym-511291"></a>

## UMovieGraphFileOutputNode::OnAllShotFramesSubmitted

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphFileOutputNode.h, строка 48 · function

```
void UMovieGraphFileOutputNode::OnAllShotFramesSubmitted(UMovieGraphPipeline * InPipeline,const UMoviePipelineExecutorShot * InShot,TObjectPtr<UMovieGraphEvaluatedConfig> & InShotEvaluatedGraph,const bool bFlushToDisk=false)
```

Передаёт управление OnAllShotFramesSubmittedImpl с аргументами InPipeline, InShot, InShotEvaluatedGraph, bFlushToDisk. Сам вызов записан как отдельная инструкция.

AST · строки 48–48

```
48 Вызывает OnAllShotFramesSubmittedImpl(InPipeline, InShot, InShotEvaluatedGraph, bFlushToDisk)
```

<a id="sym-511292"></a>

## UMovieGraphFileOutputNode::IsFinishedWritingToDisk

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphFileOutputNode.h, строка 51 · function

```
bool UMovieGraphFileOutputNode::IsFinishedWritingToDisk() const
```

Возвращает результат IsFinishedWritingToDiskImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает IsFinishedWritingToDiskImpl()
```

<a id="sym-511293"></a>

## UMovieGraphFileOutputNode::GetInputPinProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphFileOutputNode.h, строка 54 · function

```
TArray<FMovieGraphPinProperties> UMovieGraphFileOutputNode::GetInputPinProperties() const
```

AST · строки 54–59

```
56 Объявляет — TArray<FMovieGraphPinProperties> Properties;
57 Вызывает Properties.Add(FMovieGraphPinProperties::MakeBranchProperties())
58 Возвращает Properties
```

<a id="sym-511294"></a>

## UMovieGraphFileOutputNode::GetOutputPinProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphFileOutputNode.h, строка 61 · function

```
TArray<FMovieGraphPinProperties> UMovieGraphFileOutputNode::GetOutputPinProperties() const
```

AST · строки 61–66

```
63 Объявляет — TArray<FMovieGraphPinProperties> Properties;
64 Вызывает Properties.Add(FMovieGraphPinProperties::MakeBranchProperties())
65 Возвращает Properties
```

<a id="sym-511295"></a>

## UMovieGraphFileOutputNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphFileOutputNode.h, строка 70 · function

```
FText UMovieGraphFileOutputNode::GetMenuCategory() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieGraphNodes", "FileOutputGraphNode_Category", "Output Type". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает NSLOCTEXT("MovieGraphNodes", "FileOutputGraphNode_Category", "Output Type")
```

<a id="sym-511296"></a>

## UMovieGraphFileOutputNode::GetBasicConfigShortDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphFileOutputNode.h, строка 79 · prototype

```
UE_API FText UMovieGraphFileOutputNode::GetBasicConfigShortDisplayName() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509260)

Комментарий исходника

```
Short display name for use in Basic config toggle buttons (e.g., "EXR", "PNG", etc).
Return empty FText to exclude this output type from the Basic config UI.
```

<a id="sym-511297"></a>

## UMovieGraphFileOutputNode::OnReceiveImageDataImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphFileOutputNode.h, строка 90 · function

```
void UMovieGraphFileOutputNode::OnReceiveImageDataImpl(UMovieGraphPipeline * InPipeline,UE::MovieGraph::FMovieGraphOutputMergerFrame * InRawFrameData,const TSet<FMovieGraphRenderDataIdentifier> & InMask)
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-511298"></a>

## UMovieGraphFileOutputNode::OnAllFramesSubmittedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphFileOutputNode.h, строка 91 · function

```
void UMovieGraphFileOutputNode::OnAllFramesSubmittedImpl(UMovieGraphPipeline * InPipeline,TObjectPtr<UMovieGraphEvaluatedConfig> & InPrimaryJobEvaluatedGraph)
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-511299"></a>

## UMovieGraphFileOutputNode::OnAllFramesFinalizedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphFileOutputNode.h, строка 92 · function

```
void UMovieGraphFileOutputNode::OnAllFramesFinalizedImpl(UMovieGraphPipeline * InPipeline,TObjectPtr<UMovieGraphEvaluatedConfig> & InPrimaryJobEvaluatedGraph)
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-511300"></a>

## UMovieGraphFileOutputNode::OnAllShotFramesSubmittedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphFileOutputNode.h, строка 93 · function

```
void UMovieGraphFileOutputNode::OnAllShotFramesSubmittedImpl(UMovieGraphPipeline * InPipeline,const UMoviePipelineExecutorShot * InShot,TObjectPtr<UMovieGraphEvaluatedConfig> & InShotEvaluatedGraph,const bool bFlushToDisk)
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-511301"></a>

## UMovieGraphFileOutputNode::OnAllShotFramesSubmittedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphFileOutputNode.h, строка 96 · function

```
void UMovieGraphFileOutputNode::OnAllShotFramesSubmittedImpl(UMovieGraphPipeline * InPipeline,const UMoviePipelineExecutorShot * InShot,TObjectPtr<UMovieGraphEvaluatedConfig> & InShotEvaluatedGraph)
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-511302"></a>

## UMovieGraphFileOutputNode::IsFinishedWritingToDiskImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphFileOutputNode.h, строка 98 · function

```
bool UMovieGraphFileOutputNode::IsFinishedWritingToDiskImpl() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 98–98

```
98 Возвращает true
```

<a id="sym-511303"></a>

## UMovieGraphFileOutputNode::ShouldCropOverscanImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphFileOutputNode.h, строка 101 · function

```
bool UMovieGraphFileOutputNode::ShouldCropOverscanImpl() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 101–101

```
101 Возвращает true
```

<a id="sym-511304"></a>

## UMovieGraphFileOutputNode::GetNumFileOutputNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphFileOutputNode.h, строка 104 · prototype

```
UE_API int32 UMovieGraphFileOutputNode::GetNumFileOutputNodes(const UMovieGraphEvaluatedConfig & InEvaluatedConfig,const FName & InBranchName)
```

[Разбор связанной реализации](symbols-0510.md#sym-509261)

Комментарий исходника

```
Returns the number of evaluated (active) file nodes on the specified branch.
```

<a id="sym-511305"></a>

## UMovieGraphFileOutputNode::DisambiguateFilename

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphFileOutputNode.h, строка 108 · prototype

```
UE_API void UMovieGraphFileOutputNode::DisambiguateFilename(FString & InOutFilenameFormatString,const UE::MovieGraph::FMovieGraphOutputMergerFrame * InRawFrameData,const FName & InNodeName,const FMovieGraphPassData & InRenderData)
```

[Разбор связанной реализации](symbols-0510.md#sym-509262)

Комментарий исходника

```
Updates InOutFilenameFormatString to include tokens (like {layer_name}) that will disambiguate the output if multiple outputs are attempting to write to the same file.
```

<a id="sym-511306"></a>

## UMovieGraphFileOutputNode::DisambiguateFilename

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphFileOutputNode.h, строка 111 · prototype

```
UE_API void UMovieGraphFileOutputNode::DisambiguateFilename(FString & InOutFilenameFormatString,const UE::MovieGraph::FMovieGraphOutputMergerFrame * InRawFrameData,const UMovieGraphFileOutputNode * InParentNode,const FMovieGraphPassData & InRenderData)
```

[Разбор связанной реализации](symbols-0510.md#sym-509263)

Комментарий исходника

```
Updates InOutFilenameFormatString to include tokens (like {layer_name}) that will disambiguate the output if multiple outputs are attempting to write to the same file.
```

<a id="sym-511307"></a>

## UMovieGraphFileOutputNode::GetCompositedPasses

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphFileOutputNode.h, строка 114 · prototype

```
UE_API TArray<FMovieGraphPassData> UMovieGraphFileOutputNode::GetCompositedPasses(UE::MovieGraph::FMovieGraphOutputMergerFrame * InRawFrameData)
```

[Разбор связанной реализации](symbols-0510.md#sym-509266)

Комментарий исходника

```
Convenience function to get the list of active composite passes from render data.
```

<a id="sym-511308"></a>

## UMovieGraphGlobalGameOverridesNode::UMovieGraphGlobalGameOverridesNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphGlobalGameOverrides.h, строка 30 · prototype

```
UE_API UMovieGraphGlobalGameOverridesNode::UMovieGraphGlobalGameOverridesNode()
```

[Разбор связанной реализации](symbols-0510.md#sym-509268)

<a id="sym-511309"></a>

## UMovieGraphGlobalGameOverridesNode::GetBranchRestriction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphGlobalGameOverrides.h, строка 33 · function

```
EMovieGraphBranchRestriction UMovieGraphGlobalGameOverridesNode::GetBranchRestriction() const
```

AST · строки 33–33

```
33 Возвращает EMovieGraphBranchRestriction::Globals
```

<a id="sym-511310"></a>

## UMovieGraphGlobalGameOverridesNode::BuildNewProcessCommandLineArgsImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphGlobalGameOverrides.h, строка 37 · prototype

```
UE_API void UMovieGraphGlobalGameOverridesNode::BuildNewProcessCommandLineArgsImpl(TArray<FString> & InOutUnrealURLParams,TArray<FString> & InOutCommandLineArgs,TArray<FString> & InOutDeviceProfileCvars,TArray<FString> & InOutExecCmds) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509269)

Комментарий исходника

```
UMovieGraphSettingNode interface
```

<a id="sym-511311"></a>

## UMovieGraphGlobalGameOverridesNode::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphGlobalGameOverrides.h, строка 38 · prototype

```
UE_API void UMovieGraphGlobalGameOverridesNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509271)

<a id="sym-511312"></a>

## UMovieGraphGlobalGameOverridesNode::PostLoad

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphGlobalGameOverrides.h, строка 42 · prototype

```
UE_API void UMovieGraphGlobalGameOverridesNode::PostLoad()
```

[Разбор связанной реализации](symbols-0510.md#sym-509270)

Комментарий исходника

```
UObject interface
```

<a id="sym-511313"></a>

## UMovieGraphGlobalGameOverridesNode::ApplySettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphGlobalGameOverrides.h, строка 50 · prototype

```
UE_API void UMovieGraphGlobalGameOverridesNode::ApplySettings(const bool bOverrideValues,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0510.md#sym-509272)

Комментарий исходника

```
Applies any cvars, scalability settings, etc. to reflect the properties set on the node. Remembers what the
settings are before they are set, so bOverrideValues can be set to false to revert them to their original
values. The world needs to be provided as context for any commands that are executed.
```

<a id="sym-511314"></a>

## UMovieGraphGlobalGameOverridesNode::GetGameModeOverride

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphGlobalGameOverrides.h, строка 56 · prototype

```
UE_API TSubclassOf<AGameModeBase> UMovieGraphGlobalGameOverridesNode::GetGameModeOverride(const UMoviePipelineExecutorJob * InJob)
```

[Разбор связанной реализации](symbols-0510.md#sym-509273)

Комментарий исходника

```
Gets the game mode override if the job specified is using a graph configuration, otherwise gets the game mode
override from the legacy non-graph config system.
```

<a id="sym-511315"></a>

## UMovieGraphGlobalGameOverridesNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphGlobalGameOverrides.h, строка 59 · prototype

```
UE_API FText UMovieGraphGlobalGameOverridesNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509275)

<a id="sym-511316"></a>

## UMovieGraphGlobalGameOverridesNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphGlobalGameOverrides.h, строка 60 · prototype

```
UE_API FText UMovieGraphGlobalGameOverridesNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509276)

<a id="sym-511317"></a>

## UMovieGraphGlobalGameOverridesNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphGlobalGameOverrides.h, строка 61 · prototype

```
UE_API FLinearColor UMovieGraphGlobalGameOverridesNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509277)

<a id="sym-511318"></a>

## UMovieGraphGlobalGameOverridesNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphGlobalGameOverrides.h, строка 62 · prototype

```
UE_API FSlateIcon UMovieGraphGlobalGameOverridesNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509278)

<a id="sym-511319"></a>

## FMovieGraphSequencePlaybackRangeBound::FMovieGraphSequencePlaybackRangeBound

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphGlobalOutputSettingNode.h, строка 50 · function

```
FMovieGraphSequencePlaybackRangeBound::FMovieGraphSequencePlaybackRangeBound()
```

AST · строки 50–53

```
51 Инициализирует — : Type(EMovieGraphSequenceRangeType::Custom) , Value(0)
53 Пустое тело функции.
```

<a id="sym-511320"></a>

## UMovieGraphGlobalOutputSettingNode::UMovieGraphGlobalOutputSettingNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphGlobalOutputSettingNode.h, строка 118 · prototype

```
UE_API UMovieGraphGlobalOutputSettingNode::UMovieGraphGlobalOutputSettingNode()
```

[Разбор связанной реализации](symbols-0510.md#sym-509279)

<a id="sym-511321"></a>

## UMovieGraphGlobalOutputSettingNode::PostLoad

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphGlobalOutputSettingNode.h, строка 121 · prototype

```
UE_API void UMovieGraphGlobalOutputSettingNode::PostLoad()
```

[Разбор связанной реализации](symbols-0510.md#sym-509288)

Комментарий исходника

```
UObject Interface
```

<a id="sym-511322"></a>

## UMovieGraphGlobalOutputSettingNode::GetFormatResolveArgs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphGlobalOutputSettingNode.h, строка 125 · prototype

```
UE_API void UMovieGraphGlobalOutputSettingNode::GetFormatResolveArgs(FMovieGraphResolveArgs & OutMergedFormatArgs,const FMovieGraphRenderDataIdentifier & InRenderDataIdentifier) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509280)

Комментарий исходника

```
UMovieGraphSettingNode Interface
```

<a id="sym-511323"></a>

## UMovieGraphGlobalOutputSettingNode::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphGlobalOutputSettingNode.h, строка 126 · prototype

```
UE_API void UMovieGraphGlobalOutputSettingNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509281)

<a id="sym-511324"></a>

## UMovieGraphGlobalOutputSettingNode::PostFlatten

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphGlobalOutputSettingNode.h, строка 127 · prototype

```
UE_API void UMovieGraphGlobalOutputSettingNode::PostFlatten()
```

[Разбор связанной реализации](symbols-0510.md#sym-509289)

<a id="sym-511325"></a>

## UMovieGraphGlobalOutputSettingNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphGlobalOutputSettingNode.h, строка 129 · prototype

```
UE_API FText UMovieGraphGlobalOutputSettingNode::GetNodeTitle(const bool bGetDescriptive) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509282)

<a id="sym-511326"></a>

## UMovieGraphGlobalOutputSettingNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphGlobalOutputSettingNode.h, строка 130 · prototype

```
UE_API FText UMovieGraphGlobalOutputSettingNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509283)

<a id="sym-511327"></a>

## UMovieGraphGlobalOutputSettingNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphGlobalOutputSettingNode.h, строка 131 · prototype

```
UE_API FLinearColor UMovieGraphGlobalOutputSettingNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509284)

<a id="sym-511328"></a>

## UMovieGraphGlobalOutputSettingNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphGlobalOutputSettingNode.h, строка 132 · prototype

```
UE_API FSlateIcon UMovieGraphGlobalOutputSettingNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509285)

<a id="sym-511329"></a>

## UMovieGraphGlobalOutputSettingNode::GetBranchRestriction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphGlobalOutputSettingNode.h, строка 133 · prototype

```
UE_API EMovieGraphBranchRestriction UMovieGraphGlobalOutputSettingNode::GetBranchRestriction() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509286)

<a id="sym-511330"></a>

## UMovieGraphGlobalOutputSettingNode::GetCustomPromotionDefaultValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphGlobalOutputSettingNode.h, строка 135 · prototype

```
UE_API bool UMovieGraphGlobalOutputSettingNode::GetCustomPromotionDefaultValue(const FMovieGraphPropertyInfo & InPropertyInfo,FString & OutSerializedValue) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509287)

<a id="sym-511331"></a>

## UMovieGraphGlobalOutputSettingNode::ApplyPostLoadPropertyConversions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphGlobalOutputSettingNode.h, строка 145 · prototype

```
UE_API void UMovieGraphGlobalOutputSettingNode::ApplyPostLoadPropertyConversions(bool bEmitWarning)
```

[Разбор связанной реализации](symbols-0510.md#sym-509290)

Комментарий исходника

```
This is called from PostLoad and when the UMovieGraphPipeline is initialized to convert any legacy properties. We do it this way to preserve
existing code that may be configuring assets after loading them but before rendering them.

@param bEmitWarning - If true, a warning will be printed that the conversion took place and the users need to update their scripts.
```

<a id="sym-511332"></a>

## UMovieGraphInputNode::UMovieGraphInputNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphInputNode.h, строка 18 · prototype

```
UE_API UMovieGraphInputNode::UMovieGraphInputNode()
```

[Разбор связанной реализации](symbols-0510.md#sym-509291)

<a id="sym-511333"></a>

## UMovieGraphInputNode::GetOutputPinProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphInputNode.h, строка 21 · prototype

```
UE_API TArray<FMovieGraphPinProperties> UMovieGraphInputNode::GetOutputPinProperties() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509292)

Комментарий исходника

```
~ Begin UMovieGraphNode interface
```

<a id="sym-511334"></a>

## UMovieGraphInputNode::EvaluatePinsToFollow

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphInputNode.h, строка 22 · prototype

```
UE_API TArray<UMovieGraphPin * > UMovieGraphInputNode::EvaluatePinsToFollow(FMovieGraphEvaluationContext & InContext) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509293)

<a id="sym-511335"></a>

## UMovieGraphInputNode::GetResolvedValueForOutputPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphInputNode.h, строка 23 · prototype

```
UE_API FString UMovieGraphInputNode::GetResolvedValueForOutputPin(const FName & InPinName,const FMovieGraphTraversalContext * InContext) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509294)

<a id="sym-511336"></a>

## UMovieGraphInputNode::CanBeDisabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphInputNode.h, строка 24 · prototype

```
UE_API bool UMovieGraphInputNode::CanBeDisabled() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509295)

<a id="sym-511337"></a>

## UMovieGraphInputNode::CanBeAddedByUser

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphInputNode.h, строка 26 · function

```
bool UMovieGraphInputNode::CanBeAddedByUser() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-511338"></a>

## UMovieGraphInputNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphInputNode.h, строка 29 · prototype

```
UE_API FText UMovieGraphInputNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509296)

<a id="sym-511339"></a>

## UMovieGraphInputNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphInputNode.h, строка 30 · prototype

```
UE_API FText UMovieGraphInputNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509297)

<a id="sym-511340"></a>

## UMovieGraphInputNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphInputNode.h, строка 31 · prototype

```
UE_API FLinearColor UMovieGraphInputNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509298)

<a id="sym-511341"></a>

## UMovieGraphInputNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphInputNode.h, строка 32 · prototype

```
UE_API FSlateIcon UMovieGraphInputNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509299)

<a id="sym-511342"></a>

## UMovieGraphInputNode::RegisterDelegates

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphInputNode.h, строка 37 · prototype

```
UE_API void UMovieGraphInputNode::RegisterDelegates()
```

[Разбор связанной реализации](symbols-0510.md#sym-509300)

<a id="sym-511343"></a>

## UMovieGraphInputNode::RegisterInputDelegates

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphInputNode.h, строка 40 · prototype

```
UE_API void UMovieGraphInputNode::RegisterInputDelegates(UMovieGraphInput * Input)
```

[Разбор связанной реализации](symbols-0510.md#sym-509301)

Комментарий исходника

```
Register delegates for the provided input member.
```

<a id="sym-511344"></a>

## UMovieGraphInputNode::UpdateExistingPins

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphInputNode.h, строка 43 · prototype

```
UE_API void UMovieGraphInputNode::UpdateExistingPins(UMovieGraphMember * ChangedVariable) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509302)

Комментарий исходника

```
Update data (name, etc) on all existing output pins on this node to reflect the input members on the graph.
```

<a id="sym-511345"></a>

## UMovieGraphLightModifierNode::UMovieGraphLightModifierNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphLightModifierNode.h, строка 42 · prototype

```
UE_API UMovieGraphLightModifierNode::UMovieGraphLightModifierNode()
```

[Разбор связанной реализации](symbols-0510.md#sym-509303)

<a id="sym-511346"></a>

## UMovieGraphLightModifierNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphLightModifierNode.h, строка 46 · prototype

```
UE_API FText UMovieGraphLightModifierNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509304)

Комментарий исходника

```
~ Begin UMovieGraphNode interface
```

<a id="sym-511347"></a>

## UMovieGraphLightModifierNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphLightModifierNode.h, строка 47 · prototype

```
UE_API FText UMovieGraphLightModifierNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509305)

<a id="sym-511348"></a>

## UMovieGraphLightModifierNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphLightModifierNode.h, строка 48 · prototype

```
UE_API FLinearColor UMovieGraphLightModifierNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509306)

<a id="sym-511349"></a>

## UMovieGraphLightModifierNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphLightModifierNode.h, строка 49 · prototype

```
UE_API FSlateIcon UMovieGraphLightModifierNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509307)

<a id="sym-511350"></a>

## UMovieGraphLightModifierNode::PostEditChangeProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphLightModifierNode.h, строка 53 · prototype

```
UE_API void UMovieGraphLightModifierNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0510.md#sym-509308)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-511351"></a>

## UMovieGraphLightModifierNode::GetDynamicPropertyDescriptions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphLightModifierNode.h, строка 58 · prototype

```
UE_API TArray<FPropertyBagPropertyDesc> UMovieGraphLightModifierNode::GetDynamicPropertyDescriptions() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509309)

Комментарий исходника

```
~ Begin UMovieGraphNode interface
```

<a id="sym-511352"></a>

## UMovieGraphLightModifierNode::GetOverrideablePropertyInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphLightModifierNode.h, строка 59 · prototype

```
UE_API TArray<FMovieGraphPropertyInfo> UMovieGraphLightModifierNode::GetOverrideablePropertyInfo() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509311)

<a id="sym-511353"></a>

## UMovieGraphLightModifierNode::GetAllModifiers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphLightModifierNode.h, строка 63 · prototype

```
UE_API TArray<UMovieGraphModifierBase * > UMovieGraphLightModifierNode::GetAllModifiers() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509314)

Комментарий исходника

```
~ Begin IMovieGraphModifierNodeInterface interface
```

<a id="sym-511354"></a>

## UMovieGraphLightModifierNode::SupportsCollections

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphLightModifierNode.h, строка 64 · prototype

```
UE_API bool UMovieGraphLightModifierNode::SupportsCollections() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509319)

<a id="sym-511355"></a>

## UMovieGraphLightModifierNode::GetAllCollections

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphLightModifierNode.h, строка 65 · prototype

```
UE_API TArray<FName> UMovieGraphLightModifierNode::GetAllCollections() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509320)

<a id="sym-511356"></a>

## UMovieGraphLightModifierNode::AddCollection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphLightModifierNode.h, строка 66 · prototype

```
UE_API void UMovieGraphLightModifierNode::AddCollection(const FName & InCollectionName)
```

[Разбор связанной реализации](symbols-0510.md#sym-509321)

<a id="sym-511357"></a>

## UMovieGraphLightModifierNode::RemoveCollection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphLightModifierNode.h, строка 67 · prototype

```
UE_API bool UMovieGraphLightModifierNode::RemoveCollection(const FName & InCollectionName)
```

[Разбор связанной реализации](symbols-0510.md#sym-509322)

<a id="sym-511358"></a>

## UMovieGraphLightModifierNode::GetNodeInstanceName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphLightModifierNode.h, строка 71 · prototype

```
UE_API FString UMovieGraphLightModifierNode::GetNodeInstanceName() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509323)

Комментарий исходника

```
~ Begin UMovieGraphSettingNode interface
```

<a id="sym-511359"></a>

## UMovieGraphLightModifierNode::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphLightModifierNode.h, строка 72 · prototype

```
UE_API void UMovieGraphLightModifierNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509324)

<a id="sym-511360"></a>

## UMovieGraphLightModifierNode::PrepareForFlattening

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphLightModifierNode.h, строка 73 · prototype

```
UE_API void UMovieGraphLightModifierNode::PrepareForFlattening(const UMovieGraphSettingNode * InSourceNode)
```

[Разбор связанной реализации](symbols-0510.md#sym-509313)

<a id="sym-511361"></a>

## UMovieGraphLightModifierNode::AddCustomLightProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphLightModifierNode.h, строка 83 · prototype

```
UE_API bool UMovieGraphLightModifierNode::AddCustomLightProperty(UClass * InLightComponentClass,const FProperty * InLightProperty)
```

[Разбор связанной реализации](symbols-0510.md#sym-509325)

Комментарий исходника

```
Adds the property from the specified class to the "Custom" lighting properties. Does nothing if the Custom properties already contains it.
Returns true on success, else false.

Adding a custom property does not immediately make it take effect. Its override state needs to be set to "true" via
UpdateCustomLightPropertyOverrideState().
```

<a id="sym-511362"></a>

## UMovieGraphLightModifierNode::AddCustomLightProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphLightModifierNode.h, строка 93 · prototype

```
UE_API bool UMovieGraphLightModifierNode::AddCustomLightProperty(UClass * InLightComponentClass,const FName & InPropertyName)
```

[Разбор связанной реализации](symbols-0510.md#sym-509326)

Комментарий исходника

```
Adds the property from the specified class to the "Custom" lighting properties. Does nothing if the Custom properties already contains it.
Returns true on success, else false.

Adding a custom property does not immediately make it take effect. Its override state needs to be set to "true" via
UpdateCustomLightPropertyOverrideState().
```

<a id="sym-511363"></a>

## UMovieGraphLightModifierNode::RemoveCustomLightProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphLightModifierNode.h, строка 99 · prototype

```
UE_API bool UMovieGraphLightModifierNode::RemoveCustomLightProperty(const UClass * InLightComponentClass,const FProperty * InLightProperty)
```

[Разбор связанной реализации](symbols-0510.md#sym-509327)

Комментарий исходника

```
Removes the property in the specified class from the "Custom" lighting properties. Does nothing if the Custom properties don't contain the
property. Returns true on success, else false.
```

<a id="sym-511364"></a>

## UMovieGraphLightModifierNode::RemoveCustomLightProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphLightModifierNode.h, строка 106 · prototype

```
UE_API bool UMovieGraphLightModifierNode::RemoveCustomLightProperty(const UClass * InLightComponentClass,const FName & InPropertyName)
```

[Разбор связанной реализации](symbols-0510.md#sym-509328)

Комментарий исходника

```
Removes the property in the specified class from the "Custom" lighting properties. Does nothing if the Custom properties don't contain the
property. Returns true on success, else false.
```

<a id="sym-511365"></a>

## UMovieGraphLightModifierNode::HasCustomLightProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphLightModifierNode.h, строка 109 · prototype

```
UE_API bool UMovieGraphLightModifierNode::HasCustomLightProperty(const UClass * InLightComponentClass,const FProperty * InLightProperty) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509329)

Комментарий исходника

```
Determines if the given property exists within the "Custom" lighting properties.
```

<a id="sym-511366"></a>

## UMovieGraphLightModifierNode::HasCustomLightProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphLightModifierNode.h, строка 113 · prototype

```
UE_API bool UMovieGraphLightModifierNode::HasCustomLightProperty(const UClass * InLightComponentClass,const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509330)

Комментарий исходника

```
Determines if the given property exists within the "Custom" lighting properties.
```

<a id="sym-511367"></a>

## UMovieGraphLightModifierNode::IsCustomLightPropertyOverridden

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphLightModifierNode.h, строка 120 · prototype

```
UE_API bool UMovieGraphLightModifierNode::IsCustomLightPropertyOverridden(const UClass * InLightComponentClass,const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509331)

Комментарий исходника

```
Determines if the given "Custom" light property has been marked as overridden. A custom property MUST be marked as overridden in
order to take effect. The override state is visualized as the checkbox in front of the property name the UI.
```

<a id="sym-511368"></a>

## UMovieGraphLightModifierNode::UpdateCustomLightPropertyOverrideState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphLightModifierNode.h, строка 127 · prototype

```
UE_API bool UMovieGraphLightModifierNode::UpdateCustomLightPropertyOverrideState(const UClass * InLightComponentClass,const FName & InPropertyName,const bool bIsOverridden)
```

[Разбор связанной реализации](symbols-0510.md#sym-509332)

Комментарий исходника

```
Updates the override state for a "Custom" light property. A custom property MUST be marked as overridden in order to take effect. Returns true
on success, else false.
```

<a id="sym-511369"></a>

## UMovieGraphLightModifierNode::GetNumCustomLightProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphLightModifierNode.h, строка 131 · prototype

```
UE_API int32 UMovieGraphLightModifierNode::GetNumCustomLightProperties() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509335)

Комментарий исходника

```
Gets how many "Custom" lighting properties have been added.
```

<a id="sym-511370"></a>

## UMovieGraphLightModifierNode::GetLightingPropertyName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphLightModifierNode.h, строка 316 · prototype

```
UE_API FName UMovieGraphLightModifierNode::GetLightingPropertyName(const UClass * InLightComponentClass,const FProperty * InLightProperty)
```

[Разбор связанной реализации](symbols-0510.md#sym-509333)

Комментарий исходника

```
Gets the property name used for the given property within the DynamicProperties property bag.
```

<a id="sym-511371"></a>

## UMovieGraphLightModifierNode::GetLightingOverridePropertyName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphLightModifierNode.h, строка 322 · prototype

```
UE_API FName UMovieGraphLightModifierNode::GetLightingOverridePropertyName(const FName & InMainPropertyName)
```

[Разбор связанной реализации](symbols-0510.md#sym-509334)

Комментарий исходника

```
Gets the bOverride_* property name used for the given property within the DynamicProperties property bag. The "main" property name
is the property name returned by GetLightingPropertyName().
```

<a id="sym-511372"></a>

## UMovieGraphMaterialParameterCollectionModifier::ApplyModifier

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphMaterialParameterCollectionModifier.h, строка 23 · prototype

```
UE_API void UMovieGraphMaterialParameterCollectionModifier::ApplyModifier(const UWorld * World)
```

[Разбор связанной реализации](symbols-0510.md#sym-509336)

Комментарий исходника

```
~ Begin UMovieGraphModifierBase Interface
```

<a id="sym-511373"></a>

## UMovieGraphMaterialParameterCollectionModifier::UndoModifier

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphMaterialParameterCollectionModifier.h, строка 24 · prototype

```
UE_API void UMovieGraphMaterialParameterCollectionModifier::UndoModifier()
```

[Разбор связанной реализации](symbols-0510.md#sym-509337)

<a id="sym-511374"></a>

## UMovieGraphMaterialParameterCollectionModifier::GetModifierName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphMaterialParameterCollectionModifier.h, строка 25 · prototype

```
UE_API FText UMovieGraphMaterialParameterCollectionModifier::GetModifierName()
```

[Разбор связанной реализации](symbols-0510.md#sym-509338)

<a id="sym-511375"></a>

## UMovieGraphMaterialParameterCollectionModifier::ClearParameterValues

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphMaterialParameterCollectionModifier.h, строка 30 · prototype

```
UE_API void UMovieGraphMaterialParameterCollectionModifier::ClearParameterValues()
```

[Разбор связанной реализации](symbols-0510.md#sym-509339)

Комментарий исходника

```
Clear the scalar and vector parameter values that have been set on this modifier.
```

<a id="sym-511376"></a>

## UMovieGraphMaterialParameterCollectionModifier::ApplyScalarAndVectorValues

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphMaterialParameterCollectionModifier.h, строка 50 · prototype

```
void UMovieGraphMaterialParameterCollectionModifier::ApplyScalarAndVectorValues(const TMap<FName,float> & InScalarValues,const TMap<FName,FLinearColor> & InVectorValues,const bool bCacheCurrentValues=false)
```

[Разбор связанной реализации](symbols-0510.md#sym-509340)

Комментарий исходника

```
Applies the given scalar and vector values to the Material Parameter Collection associated with this modifier.
Optionally, the current values can be cached for later restoration.
```

<a id="sym-511377"></a>

## UMovieGraphMaterialParameterCollectionModifierNode::UMovieGraphMaterialParameterCollectionModifierNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphMaterialParameterCollectionModifierNode.h, строка 24 · prototype

```
UE_API UMovieGraphMaterialParameterCollectionModifierNode::UMovieGraphMaterialParameterCollectionModifierNode()
```

[Разбор связанной реализации](symbols-0510.md#sym-509341)

<a id="sym-511378"></a>

## UMovieGraphMaterialParameterCollectionModifierNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphMaterialParameterCollectionModifierNode.h, строка 28 · prototype

```
UE_API FText UMovieGraphMaterialParameterCollectionModifierNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509342)

Комментарий исходника

```
~ Begin UMovieGraphNode interface
```

<a id="sym-511379"></a>

## UMovieGraphMaterialParameterCollectionModifierNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphMaterialParameterCollectionModifierNode.h, строка 29 · prototype

```
UE_API FText UMovieGraphMaterialParameterCollectionModifierNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509343)

<a id="sym-511380"></a>

## UMovieGraphMaterialParameterCollectionModifierNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphMaterialParameterCollectionModifierNode.h, строка 30 · prototype

```
UE_API FLinearColor UMovieGraphMaterialParameterCollectionModifierNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509344)

<a id="sym-511381"></a>

## UMovieGraphMaterialParameterCollectionModifierNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphMaterialParameterCollectionModifierNode.h, строка 31 · prototype

```
UE_API FSlateIcon UMovieGraphMaterialParameterCollectionModifierNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509345)

<a id="sym-511382"></a>

## UMovieGraphMaterialParameterCollectionModifierNode::PostEditChangeProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphMaterialParameterCollectionModifierNode.h, строка 35 · prototype

```
UE_API void UMovieGraphMaterialParameterCollectionModifierNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0510.md#sym-509346)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-511383"></a>

## UMovieGraphMaterialParameterCollectionModifierNode::PostLoad

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphMaterialParameterCollectionModifierNode.h, строка 36 · prototype

```
UE_API void UMovieGraphMaterialParameterCollectionModifierNode::PostLoad()
```

[Разбор связанной реализации](symbols-0510.md#sym-509347)

<a id="sym-511384"></a>

## UMovieGraphMaterialParameterCollectionModifierNode::GetDynamicPropertyDescriptions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphMaterialParameterCollectionModifierNode.h, строка 41 · prototype

```
UE_API TArray<FPropertyBagPropertyDesc> UMovieGraphMaterialParameterCollectionModifierNode::GetDynamicPropertyDescriptions() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509348)

Комментарий исходника

```
~ Begin UMovieGraphNode interface
```

<a id="sym-511385"></a>

## UMovieGraphMaterialParameterCollectionModifierNode::GetDynamicPropertyValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphMaterialParameterCollectionModifierNode.h, строка 42 · prototype

```
UE_API bool UMovieGraphMaterialParameterCollectionModifierNode::GetDynamicPropertyValue(const FName PropertyName,FString & OutValue)
```

[Разбор связанной реализации](symbols-0510.md#sym-509350)

<a id="sym-511386"></a>

## UMovieGraphMaterialParameterCollectionModifierNode::GetOverrideablePropertyInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphMaterialParameterCollectionModifierNode.h, строка 43 · prototype

```
UE_API TArray<FMovieGraphPropertyInfo> UMovieGraphMaterialParameterCollectionModifierNode::GetOverrideablePropertyInfo() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509351)

<a id="sym-511387"></a>

## UMovieGraphMaterialParameterCollectionModifierNode::GetAllModifiers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphMaterialParameterCollectionModifierNode.h, строка 47 · prototype

```
UE_API TArray<UMovieGraphModifierBase * > UMovieGraphMaterialParameterCollectionModifierNode::GetAllModifiers() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509353)

Комментарий исходника

```
~ Begin IMovieGraphModifierNodeInterface interface
```

<a id="sym-511388"></a>

## UMovieGraphMaterialParameterCollectionModifierNode::SupportsCollections

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphMaterialParameterCollectionModifierNode.h, строка 48 · prototype

```
UE_API bool UMovieGraphMaterialParameterCollectionModifierNode::SupportsCollections() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509354)

<a id="sym-511389"></a>

## UMovieGraphMaterialParameterCollectionModifierNode::GetNodeInstanceName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphMaterialParameterCollectionModifierNode.h, строка 52 · prototype

```
UE_API FString UMovieGraphMaterialParameterCollectionModifierNode::GetNodeInstanceName() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509355)

Комментарий исходника

```
~ Begin UMovieGraphSettingNode interface
```

<a id="sym-511390"></a>

## UMovieGraphMaterialParameterCollectionModifierNode::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphMaterialParameterCollectionModifierNode.h, строка 53 · prototype

```
UE_API void UMovieGraphMaterialParameterCollectionModifierNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509356)

<a id="sym-511391"></a>

## UMovieGraphMaterialParameterCollectionModifierNode::PrepareForFlattening

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphMaterialParameterCollectionModifierNode.h, строка 54 · prototype

```
UE_API void UMovieGraphMaterialParameterCollectionModifierNode::PrepareForFlattening(const UMovieGraphSettingNode * InSourceNode)
```

[Разбор связанной реализации](symbols-0510.md#sym-509357)

<a id="sym-511392"></a>

## UMovieGraphMaterialParameterCollectionModifierNode::OnObjectPropertyChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphMaterialParameterCollectionModifierNode.h, строка 66 · prototype

```
void UMovieGraphMaterialParameterCollectionModifierNode::OnObjectPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0510.md#sym-509358)

<a id="sym-511393"></a>

## UMovieGraphMergeableModifierContainer::Merge

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphModifierNode.h, строка 21 · prototype

```
void UMovieGraphMergeableModifierContainer::Merge(const IMovieGraphTraversableObject * InSourceObject)
```

[Разбор связанной реализации](symbols-0510.md#sym-509359)

Комментарий исходника

```
IMovieGraphTraversableObject interface
```

<a id="sym-511394"></a>

## UMovieGraphMergeableModifierContainer::GetMergedProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphModifierNode.h, строка 22 · prototype

```
TArray<TPair<FString,FString>> UMovieGraphMergeableModifierContainer::GetMergedProperties() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509360)

<a id="sym-511395"></a>

## UMovieGraphMergeableModifierContainer::MergeProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphModifierNode.h, строка 26 · prototype

```
void UMovieGraphMergeableModifierContainer::MergeProperties(const TObjectPtr<UMovieGraphCollectionModifier> & InDestModifier,const TObjectPtr<UMovieGraphCollectionModifier> & InSourceModifier)
```

[Разбор связанной реализации](symbols-0510.md#sym-509361)

<a id="sym-511396"></a>

## IMovieGraphModifierNodeInterface::GetAllModifiers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphModifierNode.h, строка 55 · function

```
TArray<UMovieGraphModifierBase * > IMovieGraphModifierNodeInterface::GetAllModifiers() const
```

AST · строки 55–58

```
57 Возвращает {}
```

<a id="sym-511397"></a>

## IMovieGraphModifierNodeInterface::SupportsCollections

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphModifierNode.h, строка 62 · function

```
bool IMovieGraphModifierNodeInterface::SupportsCollections() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–65

```
64 Возвращает true
```

<a id="sym-511398"></a>

## IMovieGraphModifierNodeInterface::IsCollectionEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphModifierNode.h, строка 69 · function

```
bool IMovieGraphModifierNodeInterface::IsCollectionEnabled(const FName & InCollectionName) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 69–72

```
71 Возвращает true
```

<a id="sym-511399"></a>

## IMovieGraphModifierNodeInterface::SetCollectionEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphModifierNode.h, строка 79 · function

```
void IMovieGraphModifierNodeInterface::SetCollectionEnabled(const FName & InCollectionName,const bool bIsCollectionEnabled)
```

AST · строки 79–82

```
80 Пустое тело функции.
```

<a id="sym-511400"></a>

## IMovieGraphModifierNodeInterface::GetAllCollections

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphModifierNode.h, строка 86 · function

```
TArray<FName> IMovieGraphModifierNodeInterface::GetAllCollections() const
```

AST · строки 86–89

```
88 Возвращает {}
```

<a id="sym-511401"></a>

## IMovieGraphModifierNodeInterface::AddCollection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphModifierNode.h, строка 93 · function

```
void IMovieGraphModifierNodeInterface::AddCollection(const FName & InCollectionName)
```

AST · строки 93–96

```
94 Пустое тело функции.
```

<a id="sym-511402"></a>

## IMovieGraphModifierNodeInterface::RemoveCollection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphModifierNode.h, строка 100 · function

```
bool IMovieGraphModifierNodeInterface::RemoveCollection(const FName & InCollectionName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 100–103

```
102 Возвращает false
```

<a id="sym-511403"></a>

## UMovieGraphModifierNode::UMovieGraphModifierNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphModifierNode.h, строка 115 · prototype

```
UE_API UMovieGraphModifierNode::UMovieGraphModifierNode()
```

[Разбор связанной реализации](symbols-0510.md#sym-509362)

<a id="sym-511404"></a>

## UMovieGraphModifierNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphModifierNode.h, строка 119 · prototype

```
UE_API FText UMovieGraphModifierNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509363)

Комментарий исходника

```
~ Begin UMovieGraphNode interface
```

<a id="sym-511405"></a>

## UMovieGraphModifierNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphModifierNode.h, строка 120 · prototype

```
UE_API FText UMovieGraphModifierNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509364)

<a id="sym-511406"></a>

## UMovieGraphModifierNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphModifierNode.h, строка 121 · prototype

```
UE_API FLinearColor UMovieGraphModifierNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509365)

<a id="sym-511407"></a>

## UMovieGraphModifierNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphModifierNode.h, строка 122 · prototype

```
UE_API FSlateIcon UMovieGraphModifierNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509366)

<a id="sym-511408"></a>

## UMovieGraphModifierNode::PostEditChangeProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphModifierNode.h, строка 126 · prototype

```
UE_API void UMovieGraphModifierNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0510.md#sym-509367)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-511409"></a>

## UMovieGraphModifierNode::GetNodeInstanceName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphModifierNode.h, строка 131 · prototype

```
UE_API FString UMovieGraphModifierNode::GetNodeInstanceName() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509368)

Комментарий исходника

```
~ Begin UMovieGraphSettingNode interface
```

<a id="sym-511410"></a>

## UMovieGraphModifierNode::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphModifierNode.h, строка 132 · prototype

```
UE_API void UMovieGraphModifierNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509369)

<a id="sym-511411"></a>

## UMovieGraphModifierNode::GetAllModifiers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphModifierNode.h, строка 136 · prototype

```
UE_API TArray<UMovieGraphModifierBase * > UMovieGraphModifierNode::GetAllModifiers() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509373)

Комментарий исходника

```
~ Begin IMovieGraphModifierNodeInterface
```

<a id="sym-511412"></a>

## UMovieGraphModifierNode::AddCollection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphModifierNode.h, строка 137 · prototype

```
UE_API void UMovieGraphModifierNode::AddCollection(const FName & InCollectionName)
```

[Разбор связанной реализации](symbols-0510.md#sym-509378)

<a id="sym-511413"></a>

## UMovieGraphModifierNode::RemoveCollection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphModifierNode.h, строка 138 · prototype

```
UE_API bool UMovieGraphModifierNode::RemoveCollection(const FName & InCollectionName)
```

[Разбор связанной реализации](symbols-0510.md#sym-509379)

<a id="sym-511414"></a>

## UMovieGraphModifierNode::GetAllCollections

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphModifierNode.h, строка 139 · prototype

```
UE_API TArray<FName> UMovieGraphModifierNode::GetAllCollections() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509381)

<a id="sym-511415"></a>

## UMovieGraphModifierNode::SupportsCollections

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphModifierNode.h, строка 140 · prototype

```
UE_API bool UMovieGraphModifierNode::SupportsCollections() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509382)

<a id="sym-511416"></a>

## UMovieGraphModifierNode::SetCollectionEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphModifierNode.h, строка 141 · prototype

```
UE_API void UMovieGraphModifierNode::SetCollectionEnabled(const FName & InCollectionName,const bool bIsCollectionEnabled)
```

[Разбор связанной реализации](symbols-0510.md#sym-509383)

<a id="sym-511417"></a>

## UMovieGraphModifierNode::IsCollectionEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphModifierNode.h, строка 142 · prototype

```
UE_API bool UMovieGraphModifierNode::IsCollectionEnabled(const FName & InCollectionName) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509384)

<a id="sym-511418"></a>

## UMovieGraphModifierNode::GetModifier

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphModifierNode.h, строка 147 · prototype

```
UE_API UMovieGraphCollectionModifier * UMovieGraphModifierNode::GetModifier(TSubclassOf<UMovieGraphCollectionModifier> ModifierType) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509370)

Комментарий исходника

```
Gets the modifier of the specified type, or nullptr if one does not exist on this node.
```

<a id="sym-511419"></a>

## UMovieGraphModifierNode::GetModifiers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphModifierNode.h, строка 152 · prototype

```
UE_API const TArray<UMovieGraphCollectionModifier * > & UMovieGraphModifierNode::GetModifiers() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509372)

Комментарий исходника

```
Gets all modifiers currently added to the node.
```

<a id="sym-511420"></a>

## UMovieGraphModifierNode::AddModifier

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphModifierNode.h, строка 159 · prototype

```
UE_API UMovieGraphCollectionModifier * UMovieGraphModifierNode::AddModifier(TSubclassOf<UMovieGraphCollectionModifier> ModifierType)
```

[Разбор связанной реализации](symbols-0510.md#sym-509374)

Комментарий исходника

```
Adds a new modifier of the specified type. Returns a pointer to the new modifier, or nullptr if a modifier of the specified type already
exists on this node (only one modifier of each type can be added to the node).
```

<a id="sym-511421"></a>

## UMovieGraphModifierNode::RemoveModifier

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphModifierNode.h, строка 163 · prototype

```
UE_API bool UMovieGraphModifierNode::RemoveModifier(TSubclassOf<UMovieGraphCollectionModifier> ModifierType)
```

[Разбор связанной реализации](symbols-0510.md#sym-509376)

Комментарий исходника

```
Removes the modifier of the specified type. Returns true on success, or false if a modifier of the specified type does not exist on the node.
```

<a id="sym-511422"></a>

## UMovieGraphModifierNode::GetCollections

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphModifierNode.h, строка 168 · prototype

```
UE_API const TArray<FName> & UMovieGraphModifierNode::GetCollections() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509380)

Комментарий исходника

```
Gets all collections that will be affected by the modifiers on this node.
```

<a id="sym-511423"></a>

## UMovieGraphOutputNode::UMovieGraphOutputNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphOutputNode.h, строка 18 · prototype

```
UE_API UMovieGraphOutputNode::UMovieGraphOutputNode()
```

[Разбор связанной реализации](symbols-0510.md#sym-509385)

<a id="sym-511424"></a>

## UMovieGraphOutputNode::GetInputPinProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphOutputNode.h, строка 20 · prototype

```
UE_API TArray<FMovieGraphPinProperties> UMovieGraphOutputNode::GetInputPinProperties() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509386)

<a id="sym-511425"></a>

## UMovieGraphOutputNode::CanBeDisabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphOutputNode.h, строка 21 · prototype

```
UE_API bool UMovieGraphOutputNode::CanBeDisabled() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509387)

<a id="sym-511426"></a>

## UMovieGraphOutputNode::CanBeAddedByUser

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphOutputNode.h, строка 23 · function

```
bool UMovieGraphOutputNode::CanBeAddedByUser() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–23

```
23 Возвращает false
```

<a id="sym-511427"></a>

## UMovieGraphOutputNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphOutputNode.h, строка 26 · prototype

```
UE_API FText UMovieGraphOutputNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509388)

<a id="sym-511428"></a>

## UMovieGraphOutputNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphOutputNode.h, строка 27 · prototype

```
UE_API FText UMovieGraphOutputNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509389)

<a id="sym-511429"></a>

## UMovieGraphOutputNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphOutputNode.h, строка 28 · prototype

```
UE_API FLinearColor UMovieGraphOutputNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509390)

<a id="sym-511430"></a>

## UMovieGraphOutputNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphOutputNode.h, строка 29 · prototype

```
UE_API FSlateIcon UMovieGraphOutputNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509391)

<a id="sym-511431"></a>

## UMovieGraphOutputNode::RegisterDelegates

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphOutputNode.h, строка 33 · prototype

```
UE_API void UMovieGraphOutputNode::RegisterDelegates()
```

[Разбор связанной реализации](symbols-0510.md#sym-509392)

<a id="sym-511432"></a>

## UMovieGraphOutputNode::RegisterOutputDelegates

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphOutputNode.h, строка 36 · prototype

```
UE_API void UMovieGraphOutputNode::RegisterOutputDelegates(UMovieGraphOutput * Output)
```

[Разбор связанной реализации](symbols-0510.md#sym-509393)

Комментарий исходника

```
Register delegates for the provided output member.
```

<a id="sym-511433"></a>

## UMovieGraphOutputNode::UpdateExistingPins

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphOutputNode.h, строка 39 · prototype

```
UE_API void UMovieGraphOutputNode::UpdateExistingPins(UMovieGraphMember * ChangedVariable) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509394)

Комментарий исходника

```
Update data (name, etc) on all existing input pins on this node to reflect the output members on the graph.
```

<a id="sym-511434"></a>

## UMovieGraphRemoveRenderSettingNode::UMovieGraphRemoveRenderSettingNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRemoveRenderSettingNode.h, строка 19 · prototype

```
UMovieGraphRemoveRenderSettingNode::UMovieGraphRemoveRenderSettingNode()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-511435"></a>

## UMovieGraphRemoveRenderSettingNode::GetInputPinProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRemoveRenderSettingNode.h, строка 21 · prototype

```
UE_API TArray<FMovieGraphPinProperties> UMovieGraphRemoveRenderSettingNode::GetInputPinProperties() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509395)

<a id="sym-511436"></a>

## UMovieGraphRemoveRenderSettingNode::GetOutputPinProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRemoveRenderSettingNode.h, строка 22 · prototype

```
UE_API TArray<FMovieGraphPinProperties> UMovieGraphRemoveRenderSettingNode::GetOutputPinProperties() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509396)

<a id="sym-511437"></a>

## UMovieGraphRemoveRenderSettingNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRemoveRenderSettingNode.h, строка 25 · prototype

```
UE_API FText UMovieGraphRemoveRenderSettingNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509397)

<a id="sym-511438"></a>

## UMovieGraphRemoveRenderSettingNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRemoveRenderSettingNode.h, строка 26 · prototype

```
UE_API FText UMovieGraphRemoveRenderSettingNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509398)

<a id="sym-511439"></a>

## UMovieGraphRemoveRenderSettingNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRemoveRenderSettingNode.h, строка 27 · prototype

```
UE_API FLinearColor UMovieGraphRemoveRenderSettingNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509399)

<a id="sym-511440"></a>

## UMovieGraphRemoveRenderSettingNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRemoveRenderSettingNode.h, строка 28 · prototype

```
UE_API FSlateIcon UMovieGraphRemoveRenderSettingNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509400)

<a id="sym-511441"></a>

## UMovieGraphRemoveRenderSettingNode::PostEditChangeProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRemoveRenderSettingNode.h, строка 31 · prototype

```
UE_API void UMovieGraphRemoveRenderSettingNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0510.md#sym-509401)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-511442"></a>

## UMovieGraphRenderLayerNode::UMovieGraphRenderLayerNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderLayerNode.h, строка 15 · prototype

```
UE_API UMovieGraphRenderLayerNode::UMovieGraphRenderLayerNode()
```

[Разбор связанной реализации](symbols-0510.md#sym-509402)

<a id="sym-511443"></a>

## UMovieGraphRenderLayerNode::GetRenderLayerName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderLayerNode.h, строка 17 · function

```
FString UMovieGraphRenderLayerNode::GetRenderLayerName() const
```

AST · строки 17–17

```
17 Возвращает LayerName
```

<a id="sym-511444"></a>

## UMovieGraphRenderLayerNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderLayerNode.h, строка 20 · prototype

```
UE_API FText UMovieGraphRenderLayerNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509403)

<a id="sym-511445"></a>

## UMovieGraphRenderLayerNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderLayerNode.h, строка 21 · prototype

```
UE_API FText UMovieGraphRenderLayerNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509404)

<a id="sym-511446"></a>

## UMovieGraphRenderLayerNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderLayerNode.h, строка 22 · prototype

```
UE_API FLinearColor UMovieGraphRenderLayerNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509405)

<a id="sym-511447"></a>

## UMovieGraphRenderLayerNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderLayerNode.h, строка 23 · prototype

```
UE_API FSlateIcon UMovieGraphRenderLayerNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509406)

<a id="sym-511448"></a>

## UMovieGraphRenderLayerNode::PostEditChangeProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderLayerNode.h, строка 26 · prototype

```
UE_API void UMovieGraphRenderLayerNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0510.md#sym-509407)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-511449"></a>

## UMovieGraphRenderLayerNode::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderLayerNode.h, строка 30 · prototype

```
UE_API void UMovieGraphRenderLayerNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509408)

<a id="sym-511450"></a>

## UMovieGraphRenderPassNode::UMovieGraphRenderPassNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 32 · function

```
UMovieGraphRenderPassNode::UMovieGraphRenderPassNode()
```

AST · строки 32–36

```
34 Записывает в RendererName значение TEXT("UnnamedRenderPass")
35 Записывает в RendererSubName значение TEXT("beauty")
```

<a id="sym-511451"></a>

## UMovieGraphRenderPassNode::GetRendererName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 39 · function

```
FString UMovieGraphRenderPassNode::GetRendererName() const
```

Возвращает результат GetRendererNameImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает GetRendererNameImpl()
```

<a id="sym-511452"></a>

## UMovieGraphRenderPassNode::GetRendererSubName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 45 · function

```
FString UMovieGraphRenderPassNode::GetRendererSubName() const
```

Возвращает результат GetRendererSubNameImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает GetRendererSubNameImpl()
```

<a id="sym-511453"></a>

## UMovieGraphRenderPassNode::CreateRenderCameraSource

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 51 · function

```
TSharedPtr<FMovieGraphRenderCameraSource> UMovieGraphRenderPassNode::CreateRenderCameraSource(const UMovieGraphPipeline * InPipeline,const UMovieGraphEvaluatedConfig * EvaluatedConfig)
```

Возвращает результат CreateRenderCameraSourceImpl с аргументами InPipeline, EvaluatedConfig. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает CreateRenderCameraSourceImpl(InPipeline, EvaluatedConfig)
```

<a id="sym-511454"></a>

## UMovieGraphRenderPassNode::GetRenderCameraSource

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 57 · function

```
TSharedPtr<FMovieGraphRenderCameraSource> UMovieGraphRenderPassNode::GetRenderCameraSource() const
```

Возвращает результат GetRenderCameraSourceImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает GetRenderCameraSourceImpl()
```

<a id="sym-511455"></a>

## UMovieGraphRenderPassNode::GatherRenderCameraSources

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 64 · function

```
void UMovieGraphRenderPassNode::GatherRenderCameraSources(TArray<TSharedRef<FMovieGraphRenderCameraSource>> & InOutSources) const
```

Передаёт управление GatherRenderCameraSourcesImpl с аргументами InOutSources. Сам вызов записан как отдельная инструкция.

AST · строки 64–64

```
64 Вызывает GatherRenderCameraSourcesImpl(InOutSources)
```

<a id="sym-511456"></a>

## UMovieGraphRenderPassNode::Setup

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 67 · function

```
void UMovieGraphRenderPassNode::Setup(const FMovieGraphRenderPassSetupData & InSetupData)
```

Передаёт управление SetupImpl с аргументами InSetupData. Сам вызов записан как отдельная инструкция.

AST · строки 67–67

```
67 Вызывает SetupImpl(InSetupData)
```

<a id="sym-511457"></a>

## UMovieGraphRenderPassNode::Teardown

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 70 · function

```
void UMovieGraphRenderPassNode::Teardown()
```

Передаёт управление TeardownImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 70–70

```
70 Вызывает TeardownImpl()
```

<a id="sym-511458"></a>

## UMovieGraphRenderPassNode::Render

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 73 · function

```
void UMovieGraphRenderPassNode::Render(const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData)
```

Передаёт управление RenderImpl с аргументами InFrameTraversalContext, InTimeData. Сам вызов записан как отдельная инструкция.

AST · строки 73–73

```
73 Вызывает RenderImpl(InFrameTraversalContext, InTimeData)
```

<a id="sym-511459"></a>

## UMovieGraphRenderPassNode::GatherOutputPasses

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 81 · function

```
void UMovieGraphRenderPassNode::GatherOutputPasses(UMovieGraphEvaluatedConfig * InConfig,TArray<FMovieGraphRenderDataIdentifier> & OutExpectedPasses) const
```

Передаёт управление GatherOutputPassesImpl с аргументами InConfig, OutExpectedPasses. Сам вызов записан как отдельная инструкция.

AST · строки 81–81

```
81 Вызывает GatherOutputPassesImpl(InConfig, OutExpectedPasses)
```

<a id="sym-511460"></a>

## UMovieGraphRenderPassNode::UpdateRenderPassTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 84 · function

```
void UMovieGraphRenderPassNode::UpdateRenderPassTelemetry(FMoviePipelineEndShotRenderTelemetryContext & InOutTelemetry) const
```

Передаёт управление UpdateRenderPassTelemetryImpl с аргументами InOutTelemetry. Сам вызов записан как отдельная инструкция.

AST · строки 84–84

```
84 Вызывает UpdateRenderPassTelemetryImpl(InOutTelemetry)
```

<a id="sym-511461"></a>

## UMovieGraphRenderPassNode::GetNumSceneViewsRendered

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 88 · function

```
int32 UMovieGraphRenderPassNode::GetNumSceneViewsRendered() const
```

Возвращает результат GetNumSceneViewsRenderedImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает GetNumSceneViewsRenderedImpl()
```

<a id="sym-511462"></a>

## UMovieGraphRenderPassNode::GetPreviewBannerMessages

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 95 · function

```
void UMovieGraphRenderPassNode::GetPreviewBannerMessages(const FMovieGraphRenderDataIdentifier & InIdentifier,TArray<FMovieGraphPreviewBannerMessage> & OutMessages) const
```

Передаёт управление GetPreviewBannerMessagesImpl с аргументами InIdentifier, OutMessages. Сам вызов записан как отдельная инструкция.

AST · строки 95–95

```
95 Вызывает GetPreviewBannerMessagesImpl(InIdentifier, OutMessages)
```

<a id="sym-511463"></a>

## UMovieGraphRenderPassNode::GetCoolingDownFrameCount

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 100 · function

```
int32 UMovieGraphRenderPassNode::GetCoolingDownFrameCount() const
```

AST · строки 100–100

```
100 Возвращает 0
```

<a id="sym-511464"></a>

## UMovieGraphRenderPassNode::GetOutputTypeRestrictions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 106 · function

```
TArray<FSoftClassPath> UMovieGraphRenderPassNode::GetOutputTypeRestrictions() const
```

Возвращает результат GetOutputTypeRestrictionsImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает GetOutputTypeRestrictionsImpl()
```

<a id="sym-511465"></a>

## UMovieGraphRenderPassNode::ResolveTokenContainingProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 108 · function

```
void UMovieGraphRenderPassNode::ResolveTokenContainingProperties(TFunction<void (FString &)> & ResolveFunc,const FMovieGraphTokenResolveContext & InContext)
```

AST · строки 108–114

```
110 Вызывает Super::ResolveTokenContainingProperties(ResolveFunc, InContext)
112 Вызывает ResolveFunc(RendererName)
113 Вызывает ResolveFunc(RendererSubName)
```

<a id="sym-511466"></a>

## UMovieGraphRenderPassNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 117 · function

```
FText UMovieGraphRenderPassNode::GetMenuCategory() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieGraphNodes", "RenderPassGraphNode_Category", "Rendering". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает NSLOCTEXT("MovieGraphNodes", "RenderPassGraphNode_Category", "Rendering")
```

<a id="sym-511467"></a>

## UMovieGraphRenderPassNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 122 · function

```
FLinearColor UMovieGraphRenderPassNode::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.572f, 0.274f, 1.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает FLinearColor(0.572f, 0.274f, 1.f)
```

<a id="sym-511468"></a>

## UMovieGraphRenderPassNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 127 · function

```
FSlateIcon UMovieGraphRenderPassNode::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 127–132

```
129 Объявляет — static const FSlateIcon DeferredRendererIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "SequenceRecorder.TabIcon");
130 Записывает в OutColor значение FLinearColor::White
131 Возвращает DeferredRendererIcon
```

<a id="sym-511469"></a>

## UMovieGraphRenderPassNode::GetRendererNameImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 151 · function

```
FString UMovieGraphRenderPassNode::GetRendererNameImpl() const
```

AST · строки 151–151

```
151 Возвращает RendererName
```

<a id="sym-511470"></a>

## UMovieGraphRenderPassNode::GetRendererSubNameImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 152 · function

```
FString UMovieGraphRenderPassNode::GetRendererSubNameImpl() const
```

AST · строки 152–152

```
152 Возвращает RendererSubName
```

<a id="sym-511471"></a>

## UMovieGraphRenderPassNode::SetupImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 153 · function

```
void UMovieGraphRenderPassNode::SetupImpl(const FMovieGraphRenderPassSetupData & InSetupData)
```

AST · строки 153–153

```
153 Пустое тело функции.
```

<a id="sym-511472"></a>

## UMovieGraphRenderPassNode::TeardownImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 154 · function

```
void UMovieGraphRenderPassNode::TeardownImpl()
```

AST · строки 154–154

```
154 Пустое тело функции.
```

<a id="sym-511473"></a>

## UMovieGraphRenderPassNode::RenderImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 155 · function

```
void UMovieGraphRenderPassNode::RenderImpl(const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData)
```

AST · строки 155–155

```
155 Пустое тело функции.
```

<a id="sym-511474"></a>

## UMovieGraphRenderPassNode::GatherOutputPassesImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 156 · function

```
void UMovieGraphRenderPassNode::GatherOutputPassesImpl(UMovieGraphEvaluatedConfig * InConfig,TArray<FMovieGraphRenderDataIdentifier> & OutExpectedPasses) const
```

AST · строки 156–156

```
156 Пустое тело функции.
```

<a id="sym-511475"></a>

## UMovieGraphRenderPassNode::UpdateRenderPassTelemetryImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 157 · function

```
void UMovieGraphRenderPassNode::UpdateRenderPassTelemetryImpl(FMoviePipelineEndShotRenderTelemetryContext & InOutTelemetry) const
```

AST · строки 157–157

```
157 Пустое тело функции.
```

<a id="sym-511476"></a>

## UMovieGraphRenderPassNode::GetNumSceneViewsRenderedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 158 · function

```
int32 UMovieGraphRenderPassNode::GetNumSceneViewsRenderedImpl() const
```

AST · строки 158–158

```
158 Возвращает 0
```

<a id="sym-511477"></a>

## UMovieGraphRenderPassNode::GetPreviewBannerMessagesImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 159 · function

```
void UMovieGraphRenderPassNode::GetPreviewBannerMessagesImpl(const FMovieGraphRenderDataIdentifier & InIdentifier,TArray<FMovieGraphPreviewBannerMessage> & OutMessages) const
```

AST · строки 159–159

```
159 Пустое тело функции.
```

<a id="sym-511478"></a>

## UMovieGraphRenderPassNode::GetOutputTypeRestrictionsImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 160 · function

```
TArray<FSoftClassPath> UMovieGraphRenderPassNode::GetOutputTypeRestrictionsImpl() const
```

AST · строки 160–160

```
160 Возвращает {}
```

<a id="sym-511479"></a>

## UMovieGraphRenderPassNode::CreateRenderCameraSourceImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 161 · function

```
TSharedPtr<FMovieGraphRenderCameraSource> UMovieGraphRenderPassNode::CreateRenderCameraSourceImpl(const UMovieGraphPipeline * InMovieGraphPipeline,const UMovieGraphEvaluatedConfig * InEvaluatedConfig)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 161–161

```
161 Возвращает nullptr
```

<a id="sym-511480"></a>

## UMovieGraphRenderPassNode::GetRenderCameraSourceImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 162 · function

```
TSharedPtr<FMovieGraphRenderCameraSource> UMovieGraphRenderPassNode::GetRenderCameraSourceImpl() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 162–162

```
162 Возвращает nullptr
```

<a id="sym-511481"></a>

## UMovieGraphRenderPassNode::GatherRenderCameraSourcesImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRenderPassNode.h, строка 163 · function

```
void UMovieGraphRenderPassNode::GatherRenderCameraSourcesImpl(TArray<TSharedRef<FMovieGraphRenderCameraSource>> & InOutSources) const
```

Границы Ctags · строки 163–163

```
163 Пустое тело функции.
```

<a id="sym-511482"></a>

## UMovieGraphRerouteNode::UMovieGraphRerouteNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRerouteNode.h, строка 17 · prototype

```
UE_API UMovieGraphRerouteNode::UMovieGraphRerouteNode()
```

[Разбор связанной реализации](symbols-0510.md#sym-509409)

<a id="sym-511483"></a>

## UMovieGraphRerouteNode::GetInputPinProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRerouteNode.h, строка 20 · prototype

```
UE_API TArray<FMovieGraphPinProperties> UMovieGraphRerouteNode::GetInputPinProperties() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509410)

Комментарий исходника

```
~ UMovieGraphNode Interface
```

<a id="sym-511484"></a>

## UMovieGraphRerouteNode::GetOutputPinProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRerouteNode.h, строка 21 · prototype

```
UE_API TArray<FMovieGraphPinProperties> UMovieGraphRerouteNode::GetOutputPinProperties() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509411)

<a id="sym-511485"></a>

## UMovieGraphRerouteNode::CanBeDisabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRerouteNode.h, строка 22 · prototype

```
UE_API bool UMovieGraphRerouteNode::CanBeDisabled() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509412)

<a id="sym-511486"></a>

## UMovieGraphRerouteNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRerouteNode.h, строка 24 · prototype

```
UE_API FText UMovieGraphRerouteNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509413)

<a id="sym-511487"></a>

## UMovieGraphRerouteNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRerouteNode.h, строка 25 · prototype

```
UE_API FText UMovieGraphRerouteNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509414)

<a id="sym-511488"></a>

## UMovieGraphRerouteNode::GetPassThroughPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRerouteNode.h, строка 30 · prototype

```
UE_API UMovieGraphPin * UMovieGraphRerouteNode::GetPassThroughPin(const UMovieGraphPin * InFromPin) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509415)

Комментарий исходника

```
Gets the pin opposite to the specified InFromPin.
```

<a id="sym-511489"></a>

## UMovieGraphRerouteNode::GetPinProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRerouteNode.h, строка 34 · prototype

```
UE_API FMovieGraphPinProperties UMovieGraphRerouteNode::GetPinProperties() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509416)

Комментарий исходника

```
Sets the pin properties for this reroute node. Note that this applies to both the input and output pin.
```

<a id="sym-511490"></a>

## UMovieGraphRerouteNode::SetPinProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphRerouteNode.h, строка 41 · prototype

```
UE_API void UMovieGraphRerouteNode::SetPinProperties(const FMovieGraphPinProperties & InPinProperties)
```

[Разбор связанной реализации](symbols-0510.md#sym-509417)

Комментарий исходника

```
Sets the pin properties for this reroute node (both the input and output pin have the same properties). This generally should not be called
unless you know what you're doing; normal connection/disconnection should handle setting the properties correctly.
```

<a id="sym-511491"></a>

## UMovieGraphSamplingMethodNode::UMovieGraphSamplingMethodNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSamplingMethodNode.h, строка 18 · prototype

```
UE_API UMovieGraphSamplingMethodNode::UMovieGraphSamplingMethodNode()
```

[Разбор связанной реализации](symbols-0510.md#sym-509418)

<a id="sym-511492"></a>

## UMovieGraphSamplingMethodNode::GetBranchRestriction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSamplingMethodNode.h, строка 20 · prototype

```
UE_API EMovieGraphBranchRestriction UMovieGraphSamplingMethodNode::GetBranchRestriction() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509419)

<a id="sym-511493"></a>

## UMovieGraphSamplingMethodNode::GetFormatResolveArgs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSamplingMethodNode.h, строка 21 · prototype

```
UE_API void UMovieGraphSamplingMethodNode::GetFormatResolveArgs(FMovieGraphResolveArgs & OutMergedFormatArgs,const FMovieGraphRenderDataIdentifier & InRenderDataIdentifier) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509420)

<a id="sym-511494"></a>

## UMovieGraphSamplingMethodNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSamplingMethodNode.h, строка 24 · prototype

```
UE_API FText UMovieGraphSamplingMethodNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509421)

<a id="sym-511495"></a>

## UMovieGraphSamplingMethodNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSamplingMethodNode.h, строка 25 · prototype

```
UE_API FText UMovieGraphSamplingMethodNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509422)

<a id="sym-511496"></a>

## UMovieGraphSamplingMethodNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSamplingMethodNode.h, строка 26 · prototype

```
UE_API FLinearColor UMovieGraphSamplingMethodNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509423)

<a id="sym-511497"></a>

## UMovieGraphSamplingMethodNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSamplingMethodNode.h, строка 27 · prototype

```
UE_API FSlateIcon UMovieGraphSamplingMethodNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509424)

<a id="sym-511498"></a>

## UMovieGraphSamplingMethodNode::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSamplingMethodNode.h, строка 30 · prototype

```
UE_API void UMovieGraphSamplingMethodNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509425)

<a id="sym-511499"></a>

## UMovieGraphSelectNode::UMovieGraphSelectNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSelectNode.h, строка 18 · prototype

```
UE_API UMovieGraphSelectNode::UMovieGraphSelectNode()
```

[Разбор связанной реализации](symbols-0510.md#sym-509426)

<a id="sym-511500"></a>

## UMovieGraphSelectNode::GetInputPinProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSelectNode.h, строка 20 · prototype

```
UE_API TArray<FMovieGraphPinProperties> UMovieGraphSelectNode::GetInputPinProperties() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509427)

<a id="sym-511501"></a>

## UMovieGraphSelectNode::GetOutputPinProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSelectNode.h, строка 21 · prototype

```
UE_API TArray<FMovieGraphPinProperties> UMovieGraphSelectNode::GetOutputPinProperties() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509428)

<a id="sym-511502"></a>

## UMovieGraphSelectNode::EvaluatePinsToFollow

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSelectNode.h, строка 22 · prototype

```
UE_API TArray<UMovieGraphPin * > UMovieGraphSelectNode::EvaluatePinsToFollow(FMovieGraphEvaluationContext & InContext) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509429)

<a id="sym-511503"></a>

## UMovieGraphSelectNode::SetDataType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSelectNode.h, строка 28 · prototype

```
UE_API void UMovieGraphSelectNode::SetDataType(const EMovieGraphValueType ValueType,UObject * InValueTypeObject=nullptr)
```

[Разбор связанной реализации](symbols-0510.md#sym-509430)

Комментарий исходника

```
Sets the data type for the select options and selected option (note that their data will be reset when this
is called). For structs, enums, and objects, the value type object needs to be provided.
```

<a id="sym-511504"></a>

## UMovieGraphSelectNode::GetValueType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSelectNode.h, строка 31 · prototype

```
UE_API EMovieGraphValueType UMovieGraphSelectNode::GetValueType() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509431)

Комментарий исходника

```
Gets the data type that the select node is currently using.
```

<a id="sym-511505"></a>

## UMovieGraphSelectNode::GetValueTypeObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSelectNode.h, строка 34 · prototype

```
UE_API const UObject * UMovieGraphSelectNode::GetValueTypeObject() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509432)

Комментарий исходника

```
Gets the value type object associated with the value type currently set (if any).
```

<a id="sym-511506"></a>

## UMovieGraphSelectNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSelectNode.h, строка 37 · prototype

```
UE_API FText UMovieGraphSelectNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509433)

<a id="sym-511507"></a>

## UMovieGraphSelectNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSelectNode.h, строка 38 · prototype

```
UE_API FText UMovieGraphSelectNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509434)

<a id="sym-511508"></a>

## UMovieGraphSelectNode::GetKeywords

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSelectNode.h, строка 39 · prototype

```
UE_API FText UMovieGraphSelectNode::GetKeywords() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509435)

<a id="sym-511509"></a>

## UMovieGraphSelectNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSelectNode.h, строка 40 · prototype

```
UE_API FLinearColor UMovieGraphSelectNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509436)

<a id="sym-511510"></a>

## UMovieGraphSelectNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSelectNode.h, строка 41 · prototype

```
UE_API FSlateIcon UMovieGraphSelectNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509437)

<a id="sym-511511"></a>

## UMovieGraphSelectNode::PostEditChangeProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSelectNode.h, строка 44 · prototype

```
UE_API void UMovieGraphSelectNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0510.md#sym-509438)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-511512"></a>

## UMovieGraphSetCVarValueNode::UMovieGraphSetCVarValueNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetCVarValueNode.h, строка 17 · prototype

```
UMovieGraphSetCVarValueNode::UMovieGraphSetCVarValueNode()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-511513"></a>

## UMovieGraphSetCVarValueNode::GetNodeInstanceName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetCVarValueNode.h, строка 19 · prototype

```
UE_API FString UMovieGraphSetCVarValueNode::GetNodeInstanceName() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509439)

<a id="sym-511514"></a>

## UMovieGraphSetCVarValueNode::GetBranchRestriction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetCVarValueNode.h, строка 20 · prototype

```
UE_API EMovieGraphBranchRestriction UMovieGraphSetCVarValueNode::GetBranchRestriction() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509440)

<a id="sym-511515"></a>

## UMovieGraphSetCVarValueNode::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetCVarValueNode.h, строка 21 · prototype

```
UE_API void UMovieGraphSetCVarValueNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509441)

<a id="sym-511516"></a>

## UMovieGraphSetCVarValueNode::GetOverrideablePropertyInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetCVarValueNode.h, строка 22 · prototype

```
UE_API TArray<FMovieGraphPropertyInfo> UMovieGraphSetCVarValueNode::GetOverrideablePropertyInfo() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509442)

<a id="sym-511517"></a>

## UMovieGraphSetCVarValueNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetCVarValueNode.h, строка 25 · prototype

```
UE_API FText UMovieGraphSetCVarValueNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509444)

<a id="sym-511518"></a>

## UMovieGraphSetCVarValueNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetCVarValueNode.h, строка 26 · prototype

```
UE_API FText UMovieGraphSetCVarValueNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509445)

<a id="sym-511519"></a>

## UMovieGraphSetCVarValueNode::GetKeywords

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetCVarValueNode.h, строка 27 · prototype

```
UE_API FText UMovieGraphSetCVarValueNode::GetKeywords() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509446)

<a id="sym-511520"></a>

## UMovieGraphSetCVarValueNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetCVarValueNode.h, строка 28 · prototype

```
UE_API FLinearColor UMovieGraphSetCVarValueNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509447)

<a id="sym-511521"></a>

## UMovieGraphSetCVarValueNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetCVarValueNode.h, строка 29 · prototype

```
UE_API FSlateIcon UMovieGraphSetCVarValueNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509448)

<a id="sym-511522"></a>

## UMovieGraphSetCVarValueNode::PostEditChangeProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetCVarValueNode.h, строка 32 · prototype

```
UE_API void UMovieGraphSetCVarValueNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0510.md#sym-509449)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-511523"></a>

## FMovieGraphMetadataAttribute::FMovieGraphMetadataAttribute

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetMetadataAttributesNode.h, строка 20 · function

```
FMovieGraphMetadataAttribute::FMovieGraphMetadataAttribute(const FString & InName,const FString & InValue,const bool bInIsEnabled=true)
```

AST · строки 20–25

```
21 Инициализирует — : Name(InName) , Value(InValue) , bIsEnabled(bInIsEnabled)
24 Пустое тело функции.
```

<a id="sym-511524"></a>

## FMovieGraphMetadataAttribute::FMovieGraphMetadataAttribute

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetMetadataAttributesNode.h, строка 27 · function

```
FMovieGraphMetadataAttribute::FMovieGraphMetadataAttribute()
```

AST · строки 27–30

```
28 Инициализирует — : bIsEnabled(true)
29 Пустое тело функции.
```

<a id="sym-511525"></a>

## UMovieGraphMetadataAttributeCollection::Merge

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetMetadataAttributesNode.h, строка 58 · prototype

```
UE_API void UMovieGraphMetadataAttributeCollection::Merge(const IMovieGraphTraversableObject * InSourceObject)
```

[Разбор связанной реализации](symbols-0510.md#sym-509450)

Комментарий исходника

```
IMovieGraphTraversableObject interface
```

<a id="sym-511526"></a>

## UMovieGraphMetadataAttributeCollection::GetMergedProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetMetadataAttributesNode.h, строка 59 · prototype

```
UE_API TArray<TPair<FString,FString>> UMovieGraphMetadataAttributeCollection::GetMergedProperties() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509451)

<a id="sym-511527"></a>

## UMovieGraphSetMetadataAttributesNode::UMovieGraphSetMetadataAttributesNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetMetadataAttributesNode.h, строка 70 · prototype

```
UE_API UMovieGraphSetMetadataAttributesNode::UMovieGraphSetMetadataAttributesNode()
```

[Разбор связанной реализации](symbols-0510.md#sym-509452)

<a id="sym-511528"></a>

## UMovieGraphSetMetadataAttributesNode::GetFormatResolveArgs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetMetadataAttributesNode.h, строка 72 · prototype

```
UE_API void UMovieGraphSetMetadataAttributesNode::GetFormatResolveArgs(FMovieGraphResolveArgs & OutMergedFormatArgs,const FMovieGraphRenderDataIdentifier & InRenderDataIdentifier) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509453)

<a id="sym-511529"></a>

## UMovieGraphSetMetadataAttributesNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetMetadataAttributesNode.h, строка 75 · prototype

```
UE_API FText UMovieGraphSetMetadataAttributesNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509454)

<a id="sym-511530"></a>

## UMovieGraphSetMetadataAttributesNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetMetadataAttributesNode.h, строка 76 · prototype

```
UE_API FText UMovieGraphSetMetadataAttributesNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509455)

<a id="sym-511531"></a>

## UMovieGraphSetMetadataAttributesNode::GetKeywords

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetMetadataAttributesNode.h, строка 77 · prototype

```
UE_API FText UMovieGraphSetMetadataAttributesNode::GetKeywords() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509456)

<a id="sym-511532"></a>

## UMovieGraphSetMetadataAttributesNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetMetadataAttributesNode.h, строка 78 · prototype

```
UE_API FLinearColor UMovieGraphSetMetadataAttributesNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509457)

<a id="sym-511533"></a>

## UMovieGraphSetMetadataAttributesNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetMetadataAttributesNode.h, строка 79 · prototype

```
UE_API FSlateIcon UMovieGraphSetMetadataAttributesNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509458)

<a id="sym-511534"></a>

## UMovieGraphSetMetadataAttributesNode::PostEditChangeProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetMetadataAttributesNode.h, строка 82 · prototype

```
UE_API void UMovieGraphSetMetadataAttributesNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0510.md#sym-509459)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-511535"></a>

## UMovieGraphStartEndConsoleCommands::Merge

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetStartEndConsoleCommandsNode.h, строка 39 · prototype

```
UE_API void UMovieGraphStartEndConsoleCommands::Merge(const IMovieGraphTraversableObject * InSourceObject)
```

[Разбор связанной реализации](symbols-0510.md#sym-509460)

Комментарий исходника

```
IMovieGraphTraversableObject interface
```

<a id="sym-511536"></a>

## UMovieGraphStartEndConsoleCommands::GetMergedProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetStartEndConsoleCommandsNode.h, строка 40 · prototype

```
UE_API TArray<TPair<FString,FString>> UMovieGraphStartEndConsoleCommands::GetMergedProperties() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509461)

<a id="sym-511537"></a>

## UMovieGraphSetStartEndConsoleCommandsNode::UMovieGraphSetStartEndConsoleCommandsNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetStartEndConsoleCommandsNode.h, строка 50 · prototype

```
UE_API UMovieGraphSetStartEndConsoleCommandsNode::UMovieGraphSetStartEndConsoleCommandsNode()
```

[Разбор связанной реализации](symbols-0510.md#sym-509462)

<a id="sym-511538"></a>

## UMovieGraphSetStartEndConsoleCommandsNode::GetBranchRestriction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetStartEndConsoleCommandsNode.h, строка 53 · prototype

```
UE_API EMovieGraphBranchRestriction UMovieGraphSetStartEndConsoleCommandsNode::GetBranchRestriction() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509463)

Комментарий исходника

```
~ Begin UMovieGraphNode interface
```

<a id="sym-511539"></a>

## UMovieGraphSetStartEndConsoleCommandsNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetStartEndConsoleCommandsNode.h, строка 58 · prototype

```
UE_API FText UMovieGraphSetStartEndConsoleCommandsNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509464)

Комментарий исходника

```
~ Begin UMovieGraphNode interface
```

<a id="sym-511540"></a>

## UMovieGraphSetStartEndConsoleCommandsNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetStartEndConsoleCommandsNode.h, строка 59 · prototype

```
UE_API FText UMovieGraphSetStartEndConsoleCommandsNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509465)

<a id="sym-511541"></a>

## UMovieGraphSetStartEndConsoleCommandsNode::GetKeywords

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetStartEndConsoleCommandsNode.h, строка 60 · prototype

```
UE_API FText UMovieGraphSetStartEndConsoleCommandsNode::GetKeywords() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509466)

<a id="sym-511542"></a>

## UMovieGraphSetStartEndConsoleCommandsNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetStartEndConsoleCommandsNode.h, строка 61 · prototype

```
UE_API FLinearColor UMovieGraphSetStartEndConsoleCommandsNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509467)

<a id="sym-511543"></a>

## UMovieGraphSetStartEndConsoleCommandsNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetStartEndConsoleCommandsNode.h, строка 62 · prototype

```
UE_API FSlateIcon UMovieGraphSetStartEndConsoleCommandsNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509468)

<a id="sym-511544"></a>

## UMovieGraphSetStartEndConsoleCommandsNode::PostEditChangeProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSetStartEndConsoleCommandsNode.h, строка 66 · prototype

```
UE_API void UMovieGraphSetStartEndConsoleCommandsNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0510.md#sym-509469)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-511545"></a>

## UMovieGraphSubgraphNode::UMovieGraphSubgraphNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSubgraphNode.h, строка 23 · prototype

```
UE_API UMovieGraphSubgraphNode::UMovieGraphSubgraphNode()
```

[Разбор связанной реализации](symbols-0510.md#sym-509473)

<a id="sym-511546"></a>

## UMovieGraphSubgraphNode::GetInputPinProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSubgraphNode.h, строка 26 · prototype

```
UE_API TArray<FMovieGraphPinProperties> UMovieGraphSubgraphNode::GetInputPinProperties() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509474)

Комментарий исходника

```
~ Begin UMovieGraphNode interface
```

<a id="sym-511547"></a>

## UMovieGraphSubgraphNode::GetOutputPinProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSubgraphNode.h, строка 27 · prototype

```
UE_API TArray<FMovieGraphPinProperties> UMovieGraphSubgraphNode::GetOutputPinProperties() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509476)

<a id="sym-511548"></a>

## UMovieGraphSubgraphNode::EvaluatePinsToFollow

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSubgraphNode.h, строка 28 · prototype

```
UE_API TArray<UMovieGraphPin * > UMovieGraphSubgraphNode::EvaluatePinsToFollow(FMovieGraphEvaluationContext & InContext) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509478)

<a id="sym-511549"></a>

## UMovieGraphSubgraphNode::GetResolvedValueForOutputPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSubgraphNode.h, строка 29 · prototype

```
UE_API FString UMovieGraphSubgraphNode::GetResolvedValueForOutputPin(const FName & InPinName,const FMovieGraphTraversalContext * InContext) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509479)

<a id="sym-511550"></a>

## UMovieGraphSubgraphNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSubgraphNode.h, строка 32 · prototype

```
UE_API FText UMovieGraphSubgraphNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509481)

<a id="sym-511551"></a>

## UMovieGraphSubgraphNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSubgraphNode.h, строка 33 · prototype

```
UE_API FText UMovieGraphSubgraphNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509482)

<a id="sym-511552"></a>

## UMovieGraphSubgraphNode::PostEditChangeProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSubgraphNode.h, строка 39 · prototype

```
UE_API void UMovieGraphSubgraphNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0510.md#sym-509480)

<a id="sym-511553"></a>

## UMovieGraphSubgraphNode::SetSubGraphAsset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSubgraphNode.h, строка 45 · prototype

```
UE_API void UMovieGraphSubgraphNode::SetSubGraphAsset(const TSoftObjectPtr<UMovieGraphConfig> & InSubgraphAsset)
```

[Разбор связанной реализации](symbols-0510.md#sym-509483)

Комментарий исходника

```
Sets the graph asset this subgraph points to.
```

<a id="sym-511554"></a>

## UMovieGraphSubgraphNode::GetSubgraphAsset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSubgraphNode.h, строка 49 · prototype

```
UE_API UMovieGraphConfig * UMovieGraphSubgraphNode::GetSubgraphAsset() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509484)

Комментарий исходника

```
Gets the graph asset this subgraph points to.
```

<a id="sym-511555"></a>

## UMovieGraphSubgraphNode::RefreshOnSubgraphAssetSaved

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphSubgraphNode.h, строка 53 · prototype

```
UE_API void UMovieGraphSubgraphNode::RefreshOnSubgraphAssetSaved()
```

[Разбор связанной реализации](symbols-0510.md#sym-509485)

Комментарий исходника

```
Update the subgraph to reflect the subgraph asset when the subgraph asset is saved.
```

<a id="sym-511556"></a>

## UMovieGraphUIRendererNode::UMovieGraphUIRendererNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphUIRendererNode.h, строка 24 · prototype

```
UMovieGraphUIRendererNode::UMovieGraphUIRendererNode()
```

[Разбор связанной реализации](symbols-0510.md#sym-509487)

<a id="sym-511557"></a>

## UMovieGraphUIRendererNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphUIRendererNode.h, строка 27 · prototype

```
UE_API FText UMovieGraphUIRendererNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509488)

<a id="sym-511558"></a>

## UMovieGraphUIRendererNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphUIRendererNode.h, строка 28 · prototype

```
UE_API FLinearColor UMovieGraphUIRendererNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509489)

<a id="sym-511559"></a>

## UMovieGraphUIRendererNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphUIRendererNode.h, строка 29 · prototype

```
UE_API FSlateIcon UMovieGraphUIRendererNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509490)

<a id="sym-511560"></a>

## UMovieGraphUIRendererNode::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphUIRendererNode.h, строка 32 · prototype

```
UE_API void UMovieGraphUIRendererNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509491)

<a id="sym-511561"></a>

## UMovieGraphUIRendererNode::FMovieGraphUIPass::Setup

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphUIRendererNode.h, строка 42 · prototype

```
void UMovieGraphUIRendererNode::FMovieGraphUIPass::Setup(TWeakObjectPtr<UMovieGraphDefaultRenderer> InRenderer,const FMovieGraphRenderPassLayerData & InLayer)
```

[Разбор связанной реализации](symbols-0510.md#sym-509492)

<a id="sym-511562"></a>

## UMovieGraphUIRendererNode::FMovieGraphUIPass::GetWidget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphUIRendererNode.h, строка 43 · prototype

```
TSharedPtr<SWidget> UMovieGraphUIRendererNode::FMovieGraphUIPass::GetWidget(UMovieGraphWidgetRendererBaseNode * InNodeThisFrame)
```

[Разбор связанной реализации](symbols-0510.md#sym-509493)

<a id="sym-511563"></a>

## UMovieGraphUIRendererNode::FMovieGraphUIPass::GetCompositingSortOrder

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphUIRendererNode.h, строка 44 · prototype

```
int32 UMovieGraphUIRendererNode::FMovieGraphUIPass::GetCompositingSortOrder() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509494)

<a id="sym-511564"></a>

## UMovieGraphUIRendererNode::GeneratePass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphUIRendererNode.h, строка 48 · prototype

```
UE_API TUniquePtr<FMovieGraphWidgetPass> UMovieGraphUIRendererNode::GeneratePass()
```

Комментарий исходника

```
UMovieGraphWidgetRendererBaseNode Interface
```

<a id="sym-511565"></a>

## UMovieGraphVariableNode::UMovieGraphVariableNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVariableNode.h, строка 21 · prototype

```
UMovieGraphVariableNode::UMovieGraphVariableNode()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-511566"></a>

## UMovieGraphVariableNode::PostEditImport

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVariableNode.h, строка 24 · prototype

```
UE_API void UMovieGraphVariableNode::PostEditImport()
```

[Разбор связанной реализации](symbols-0510.md#sym-509496)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-511567"></a>

## UMovieGraphVariableNode::GetOutputPinProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVariableNode.h, строка 27 · prototype

```
UE_API TArray<FMovieGraphPinProperties> UMovieGraphVariableNode::GetOutputPinProperties() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509497)

<a id="sym-511568"></a>

## UMovieGraphVariableNode::GetResolvedValueForOutputPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVariableNode.h, строка 28 · prototype

```
UE_API FString UMovieGraphVariableNode::GetResolvedValueForOutputPin(const FName & InPinName,const FMovieGraphTraversalContext * InContext) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509498)

<a id="sym-511569"></a>

## UMovieGraphVariableNode::GetResolvedValueForOutputPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVariableNode.h, строка 29 · prototype

```
UE_API bool UMovieGraphVariableNode::GetResolvedValueForOutputPin(const FName & InPinName,const FMovieGraphTraversalContext * InContext,TObjectPtr<UMovieGraphValueContainer> & OutValueContainer) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509499)

<a id="sym-511570"></a>

## UMovieGraphVariableNode::GetVariable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVariableNode.h, строка 33 · prototype

```
UE_API UMovieGraphVariable * UMovieGraphVariableNode::GetVariable() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509500)

Комментарий исходника

```
Gets the variable that this node represents.
```

<a id="sym-511571"></a>

## UMovieGraphVariableNode::SetVariable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVariableNode.h, строка 37 · prototype

```
UE_API void UMovieGraphVariableNode::SetVariable(UMovieGraphVariable * InVariable)
```

[Разбор связанной реализации](symbols-0510.md#sym-509501)

Комментарий исходника

```
Sets the variable that this node represents.
```

<a id="sym-511572"></a>

## UMovieGraphVariableNode::IsGlobalVariable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVariableNode.h, строка 41 · prototype

```
UE_API bool UMovieGraphVariableNode::IsGlobalVariable() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509502)

Комментарий исходника

```
Returns true if this node represents a global variable, else false.
```

<a id="sym-511573"></a>

## UMovieGraphVariableNode::GetResolvedVariableValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVariableNode.h, строка 47 · prototype

```
UE_API bool UMovieGraphVariableNode::GetResolvedVariableValue(const TObjectPtr<UMovieGraphVariable> InGraphVariable,const FMovieGraphTraversalContext * InContext,TObjectPtr<UMovieGraphValueContainer> & OutValueContainer)
```

[Разбор связанной реализации](symbols-0510.md#sym-509503)

Комментарий исходника

```
Resolves the provided variable, given a specific traversal context (needed in order to account for job-level overrides). If the variable value
could be resolved, returns true and provides the value in OutValueContainer, otherwise returns false.
```

<a id="sym-511574"></a>

## UMovieGraphVariableNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVariableNode.h, строка 50 · prototype

```
UE_API FText UMovieGraphVariableNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509504)

<a id="sym-511575"></a>

## UMovieGraphVariableNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVariableNode.h, строка 51 · prototype

```
UE_API FText UMovieGraphVariableNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509505)

<a id="sym-511576"></a>

## UMovieGraphVariableNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVariableNode.h, строка 52 · prototype

```
UE_API FLinearColor UMovieGraphVariableNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509506)

<a id="sym-511577"></a>

## UMovieGraphVariableNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVariableNode.h, строка 53 · prototype

```
UE_API FSlateIcon UMovieGraphVariableNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509507)

<a id="sym-511578"></a>

## UMovieGraphVariableNode::RegisterDelegates

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVariableNode.h, строка 57 · prototype

```
UE_API void UMovieGraphVariableNode::RegisterDelegates()
```

[Разбор связанной реализации](symbols-0510.md#sym-509508)

<a id="sym-511579"></a>

## UMovieGraphVariableNode::UpdateOutputPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVariableNode.h, строка 60 · prototype

```
UE_API void UMovieGraphVariableNode::UpdateOutputPin(UMovieGraphMember * ChangedVariable) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509509)

Комментарий исходника

```
Updates the output pin on the node to match the provided variable.
```

<a id="sym-511580"></a>

## UMovieGraphVariableNode::ContextHasEnabledAssignmentForVariable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVariableNode.h, строка 63 · prototype

```
UE_API bool UMovieGraphVariableNode::ContextHasEnabledAssignmentForVariable(const TObjectPtr<UMovieGraphVariable> InGraphVariable,const FMovieGraphTraversalContext * InContext,TObjectPtr<UMovieJobVariableAssignmentContainer> & OutVariableAssignment)
```

[Разбор связанной реализации](symbols-0510.md#sym-509510)

Комментарий исходника

```
Determines if the job in the given context has a valid, enabled variable assignment for the provided variable. Sets OutVariableAssignment if it does.
```

<a id="sym-511581"></a>

## MovieRenderGraph::Audio::WriteShotAudioSamples

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVideoOutputNode.h, строка 56 · prototype

```
UE_API void MovieRenderGraph::Audio::WriteShotAudioSamples(const MoviePipeline::FAudioState & InAudioData,const TMap<int32,IVideoCodecWriter::FLightweightSourceData> & InLightweightSourceData,const FFrameRate & InOutputFrameRate,TFunctionRef<void (TArrayView<int16>)> InWriteSampleCallback)
```

[Разбор связанной реализации](symbols-0510.md#sym-509511)

Комментарий исходника

```
Resolves per-shot audio recordings from the audio renderer into shot-aligned int16 buffers and invokes
InWriteSampleCallback once per shot, in increasing shot-index order.

The main submix has ~24 ms of recording latency, so each shot's recording is offset: shot 0 is short by L,
and shot N>0's first L samples are actually shot (N-1)'s tail. This helper redistributes samples from
shot[N+1]'s head onto shot[N]'s tail until each shot matches its expected length, then truncates each shot
to its expected length before passing it to InWriteSampleCallback. The deficit accumulates onto the last
shot, which ends ~24 ms early.

@param InAudioData              Audio state captured by the audio renderer (provides per-shot FinishedSegments).
@param InLightweightSourceData  Per-shot writer source data (provides SubmittedFrameCount).
@param InOutputFrameRate        Video frame rate used to size each shot's expected sample count.
@param InWriteSampleCallback    Invoked once per shot with the channel-interleaved int16 buffer.
```

<a id="sym-511582"></a>

## UMovieGraphVideoOutputNode::UMovieGraphVideoOutputNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVideoOutputNode.h, строка 73 · prototype

```
UE_API UMovieGraphVideoOutputNode::UMovieGraphVideoOutputNode()
```

[Разбор связанной реализации](symbols-0510.md#sym-509512)

<a id="sym-511583"></a>

## UMovieGraphVideoOutputNode::OnReceiveImageDataImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVideoOutputNode.h, строка 89 · prototype

```
UE_API void UMovieGraphVideoOutputNode::OnReceiveImageDataImpl(UMovieGraphPipeline * InPipeline,UE::MovieGraph::FMovieGraphOutputMergerFrame * InRawFrameData,const TSet<FMovieGraphRenderDataIdentifier> & InMask)
```

[Разбор связанной реализации](symbols-0510.md#sym-509514)

Комментарий исходника

```
UMovieGraphFileOutputNode Interface
```

<a id="sym-511584"></a>

## UMovieGraphVideoOutputNode::OnAllFramesSubmittedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVideoOutputNode.h, строка 90 · prototype

```
UE_API void UMovieGraphVideoOutputNode::OnAllFramesSubmittedImpl(UMovieGraphPipeline * InPipeline,TObjectPtr<UMovieGraphEvaluatedConfig> & InPrimaryJobEvaluatedGraph)
```

[Разбор связанной реализации](symbols-0510.md#sym-509517)

<a id="sym-511585"></a>

## UMovieGraphVideoOutputNode::OnAllFramesFinalizedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVideoOutputNode.h, строка 91 · prototype

```
UE_API void UMovieGraphVideoOutputNode::OnAllFramesFinalizedImpl(UMovieGraphPipeline * InPipeline,TObjectPtr<UMovieGraphEvaluatedConfig> & InPrimaryJobEvaluatedGraph)
```

[Разбор связанной реализации](symbols-0510.md#sym-509518)

<a id="sym-511586"></a>

## UMovieGraphVideoOutputNode::OnAllShotFramesSubmittedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVideoOutputNode.h, строка 92 · prototype

```
UE_API void UMovieGraphVideoOutputNode::OnAllShotFramesSubmittedImpl(UMovieGraphPipeline * InPipeline,const UMoviePipelineExecutorShot * InShot,TObjectPtr<UMovieGraphEvaluatedConfig> & InShotEvaluatedGraph,const bool bFlushToDisk)
```

[Разбор связанной реализации](symbols-0510.md#sym-509513)

<a id="sym-511587"></a>

## UMovieGraphVideoOutputNode::IsFinishedWritingToDiskImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVideoOutputNode.h, строка 93 · prototype

```
UE_API bool UMovieGraphVideoOutputNode::IsFinishedWritingToDiskImpl() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509516)

<a id="sym-511588"></a>

## UMovieGraphVideoOutputNode::Initialize_GameThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVideoOutputNode.h, строка 96 · prototype

```
TUniquePtr<MovieRenderGraph::IVideoCodecWriter> UMovieGraphVideoOutputNode::Initialize_GameThread(const FMovieGraphVideoNodeInitializationContext & InInitializationContext)
```

Явное объявление · строки 96–96

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-511589"></a>

## UMovieGraphVideoOutputNode::Initialize_EncodeThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVideoOutputNode.h, строка 97 · prototype

```
bool UMovieGraphVideoOutputNode::Initialize_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter)
```

Явное объявление · строки 97–97

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-511590"></a>

## UMovieGraphVideoOutputNode::WriteFrame_EncodeThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVideoOutputNode.h, строка 98 · prototype

```
void UMovieGraphVideoOutputNode::WriteFrame_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter,FImagePixelData * InPixelData,TArray<FMovieGraphPassData> && InCompositePasses,TObjectPtr<UMovieGraphEvaluatedConfig> InEvaluatedConfig,const FString & InBranchName)
```

Явное объявление · строки 98–98

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-511591"></a>

## UMovieGraphVideoOutputNode::BeginFinalize_EncodeThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVideoOutputNode.h, строка 99 · prototype

```
void UMovieGraphVideoOutputNode::BeginFinalize_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter)
```

Явное объявление · строки 99–99

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-511592"></a>

## UMovieGraphVideoOutputNode::Finalize_EncodeThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVideoOutputNode.h, строка 100 · prototype

```
void UMovieGraphVideoOutputNode::Finalize_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter)
```

Явное объявление · строки 100–100

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-511593"></a>

## UMovieGraphVideoOutputNode::GetFilenameExtension

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVideoOutputNode.h, строка 101 · prototype

```
const TCHAR * UMovieGraphVideoOutputNode::GetFilenameExtension() const
```

Явное объявление · строки 101–101

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-511594"></a>

## UMovieGraphVideoOutputNode::IsAudioSupported

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVideoOutputNode.h, строка 102 · prototype

```
bool UMovieGraphVideoOutputNode::IsAudioSupported() const
```

Явное объявление · строки 102–102

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-511595"></a>

## UMovieGraphVideoOutputNode::FMovieGraphCodecWriterWithPromise::FMovieGraphCodecWriterWithPromise

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVideoOutputNode.h, строка 107 · prototype

```
UMovieGraphVideoOutputNode::FMovieGraphCodecWriterWithPromise::FMovieGraphCodecWriterWithPromise(TUniquePtr<MovieRenderGraph::IVideoCodecWriter> && InWriter,TPromise<bool> && InPromise,UClass * InNodeType)
```

[Разбор связанной реализации](symbols-0510.md#sym-509520)

<a id="sym-511596"></a>

## UMovieGraphVideoOutputNode::GetOutputFilePaths

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVideoOutputNode.h, строка 124 · prototype

```
UE_API void UMovieGraphVideoOutputNode::GetOutputFilePaths(const UMovieGraphPipeline * InPipeline,const UE::MovieGraph::FMovieGraphOutputMergerFrame * InRawFrameData,FMovieGraphPassData & InRenderPassData,const TArray<FMovieGraphPassData> & InCompositedPasses,FString & OutFinalFilePath,FString & OutStableFilePath)
```

[Разбор связанной реализации](symbols-0510.md#sym-509521)

Комментарий исходника

```
Generates a "stable" and "final" filename for a writer. The stable filename has not been put through a de-duplication procedure (ie, it
might reference an existing file on disk). The final filename is what will be written to disk and will not reference an existing filename
on disk (unless the user has specified that overwriting existing files is ok).
```

<a id="sym-511597"></a>

## UMovieGraphVideoOutputNode::GetOrCreateOutputWriter

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphVideoOutputNode.h, строка 130 · prototype

```
UE_API FMovieGraphCodecWriterWithPromise * UMovieGraphVideoOutputNode::GetOrCreateOutputWriter(UMovieGraphPipeline * InPipeline,const UE::MovieGraph::FMovieGraphOutputMergerFrame * InRawFrameData,FMovieGraphPassData & InRenderPassData,const TArray<FMovieGraphPassData> & InCompositedPasses)
```

[Разбор связанной реализации](symbols-0510.md#sym-509522)

Комментарий исходника

```
Generates the writer that is responsible for doing the encoding work. The writer will be added to AllWriters. If there was a problem creating
the writer, nullptr will be returned and an error will be sent to the log.
```

<a id="sym-511598"></a>

## UMovieGraphWarmUpSettingNode::UMovieGraphWarmUpSettingNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphWarmUpSettingNode.h, строка 16 · prototype

```
UE_API UMovieGraphWarmUpSettingNode::UMovieGraphWarmUpSettingNode()
```

[Разбор связанной реализации](symbols-0510.md#sym-509523)

<a id="sym-511599"></a>

## UMovieGraphWarmUpSettingNode::GetBranchRestriction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphWarmUpSettingNode.h, строка 19 · prototype

```
UE_API EMovieGraphBranchRestriction UMovieGraphWarmUpSettingNode::GetBranchRestriction() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509524)

Комментарий исходника

```
UMovieGraphSettingNode Interface
```

<a id="sym-511600"></a>

## UMovieGraphWarmUpSettingNode::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphWarmUpSettingNode.h, строка 20 · prototype

```
UE_API void UMovieGraphWarmUpSettingNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509525)

<a id="sym-511601"></a>

## UMovieGraphWarmUpSettingNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphWarmUpSettingNode.h, строка 22 · prototype

```
UE_API FText UMovieGraphWarmUpSettingNode::GetNodeTitle(const bool bGetDescriptive) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509526)

<a id="sym-511602"></a>

## UMovieGraphWarmUpSettingNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphWarmUpSettingNode.h, строка 23 · prototype

```
UE_API FText UMovieGraphWarmUpSettingNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509527)

<a id="sym-511603"></a>

## UMovieGraphWarmUpSettingNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphWarmUpSettingNode.h, строка 24 · prototype

```
UE_API FLinearColor UMovieGraphWarmUpSettingNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509528)

<a id="sym-511604"></a>

## UMovieGraphWarmUpSettingNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphWarmUpSettingNode.h, строка 25 · prototype

```
UE_API FSlateIcon UMovieGraphWarmUpSettingNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509529)

<a id="sym-511605"></a>

## UMovieGraphWidgetRendererBaseNode::FMovieGraphWidgetPass::~FMovieGraphWidgetPass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphWidgetRendererBaseNode.h, строка 39 · prototype

```
UMovieGraphWidgetRendererBaseNode::FMovieGraphWidgetPass::~FMovieGraphWidgetPass()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-511606"></a>

## UMovieGraphWidgetRendererBaseNode::FMovieGraphWidgetPass::Setup

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphWidgetRendererBaseNode.h, строка 41 · prototype

```
void UMovieGraphWidgetRendererBaseNode::FMovieGraphWidgetPass::Setup(TWeakObjectPtr<UMovieGraphDefaultRenderer> InRenderer,const FMovieGraphRenderPassLayerData & InLayer)
```

[Разбор связанной реализации](symbols-0510.md#sym-509536)

<a id="sym-511607"></a>

## UMovieGraphWidgetRendererBaseNode::FMovieGraphWidgetPass::Teardown

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphWidgetRendererBaseNode.h, строка 42 · prototype

```
void UMovieGraphWidgetRendererBaseNode::FMovieGraphWidgetPass::Teardown()
```

[Разбор связанной реализации](symbols-0510.md#sym-509537)

<a id="sym-511608"></a>

## UMovieGraphWidgetRendererBaseNode::FMovieGraphWidgetPass::GetWidget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphWidgetRendererBaseNode.h, строка 43 · prototype

```
TSharedPtr<SWidget> UMovieGraphWidgetRendererBaseNode::FMovieGraphWidgetPass::GetWidget(UMovieGraphWidgetRendererBaseNode * InNodeThisFrame)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-511609"></a>

## UMovieGraphWidgetRendererBaseNode::FMovieGraphWidgetPass::Render

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphWidgetRendererBaseNode.h, строка 44 · prototype

```
void UMovieGraphWidgetRendererBaseNode::FMovieGraphWidgetPass::Render(const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData)
```

[Разбор связанной реализации](symbols-0510.md#sym-509539)

<a id="sym-511610"></a>

## UMovieGraphWidgetRendererBaseNode::FMovieGraphWidgetPass::GatherOutputPasses

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphWidgetRendererBaseNode.h, строка 45 · prototype

```
void UMovieGraphWidgetRendererBaseNode::FMovieGraphWidgetPass::GatherOutputPasses(TArray<FMovieGraphRenderDataIdentifier> & OutExpectedPasses) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509541)

<a id="sym-511611"></a>

## UMovieGraphWidgetRendererBaseNode::FMovieGraphWidgetPass::GetCompositingSortOrder

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphWidgetRendererBaseNode.h, строка 46 · prototype

```
int32 UMovieGraphWidgetRendererBaseNode::FMovieGraphWidgetPass::GetCompositingSortOrder() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-511612"></a>

## UMovieGraphWidgetRendererBaseNode::FMovieGraphWidgetPass::GetParentNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphWidgetRendererBaseNode.h, строка 47 · prototype

```
UMovieGraphWidgetRendererBaseNode * UMovieGraphWidgetRendererBaseNode::FMovieGraphWidgetPass::GetParentNode(UMovieGraphEvaluatedConfig * InConfig) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509538)

<a id="sym-511613"></a>

## UMovieGraphWidgetRendererBaseNode::GeneratePass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphWidgetRendererBaseNode.h, строка 67 · prototype

```
TUniquePtr<FMovieGraphWidgetPass> UMovieGraphWidgetRendererBaseNode::GeneratePass()
```

Явное объявление · строки 67–67

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-511614"></a>

## UMovieGraphWidgetRendererBaseNode::GetFileNameFormatOverride

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphWidgetRendererBaseNode.h, строка 70 · prototype

```
UE_API FString UMovieGraphWidgetRendererBaseNode::GetFileNameFormatOverride() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509530)

Комментарий исходника

```
Gets the file name that the render will write to if not performing a composite.
```

<a id="sym-511615"></a>

## UMovieGraphWidgetRendererBaseNode::GetLayerNameOverride

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphWidgetRendererBaseNode.h, строка 73 · prototype

```
UE_API FString UMovieGraphWidgetRendererBaseNode::GetLayerNameOverride() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509531)

Комментарий исходника

```
Gets the layer name this render will use when writing to multi-layer formats. An empty string means no override, and the default will be used .
```

<a id="sym-511616"></a>

## UMovieGraphWidgetRendererBaseNode::SetupImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphWidgetRendererBaseNode.h, строка 76 · prototype

```
UE_API void UMovieGraphWidgetRendererBaseNode::SetupImpl(const FMovieGraphRenderPassSetupData & InSetupData)
```

[Разбор связанной реализации](symbols-0510.md#sym-509532)

Комментарий исходника

```
UMovieGraphRenderPassNode Interface
```

<a id="sym-511617"></a>

## UMovieGraphWidgetRendererBaseNode::TeardownImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphWidgetRendererBaseNode.h, строка 77 · prototype

```
UE_API void UMovieGraphWidgetRendererBaseNode::TeardownImpl()
```

[Разбор связанной реализации](symbols-0510.md#sym-509533)

<a id="sym-511618"></a>

## UMovieGraphWidgetRendererBaseNode::RenderImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphWidgetRendererBaseNode.h, строка 78 · prototype

```
UE_API void UMovieGraphWidgetRendererBaseNode::RenderImpl(const FMovieGraphTraversalContext & InFrameTraversalContext,const FMovieGraphTimeStepData & InTimeData)
```

[Разбор связанной реализации](symbols-0510.md#sym-509534)

<a id="sym-511619"></a>

## UMovieGraphWidgetRendererBaseNode::GatherOutputPassesImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphWidgetRendererBaseNode.h, строка 79 · prototype

```
UE_API void UMovieGraphWidgetRendererBaseNode::GatherOutputPassesImpl(UMovieGraphEvaluatedConfig * InConfig,TArray<FMovieGraphRenderDataIdentifier> & OutExpectedPasses) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509535)

<a id="sym-511620"></a>

## UMovieGraphWidgetRendererBaseNode::GetOrCreateVirtualWindow

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Nodes/MovieGraphWidgetRendererBaseNode.h, строка 88 · prototype

```
UE_API TSharedPtr<SVirtualWindow> UMovieGraphWidgetRendererBaseNode::GetOrCreateVirtualWindow(const FIntPoint & InResolution)
```

[Разбор связанной реализации](symbols-0510.md#sym-509542)

Комментарий исходника

```
Gets an existing virtual window with the specified resolution, or creates a new one if one does not exist yet.
```

<a id="sym-511621"></a>

## UMovieGraphShowFlags::UMovieGraphShowFlags

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Renderers/MovieGraphShowFlags.h, строка 25 · prototype

```
UE_API UMovieGraphShowFlags::UMovieGraphShowFlags()
```

[Разбор связанной реализации](symbols-0510.md#sym-509543)

<a id="sym-511622"></a>

## UMovieGraphShowFlags::GetShowFlags

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Renderers/MovieGraphShowFlags.h, строка 28 · prototype

```
UE_API FEngineShowFlags UMovieGraphShowFlags::GetShowFlags() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509544)

Комментарий исходника

```
Gets a copy of the show flags. If they need to be modified, use one of the Set*() methods.
```

<a id="sym-511623"></a>

## UMovieGraphShowFlags::IsShowFlagEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Renderers/MovieGraphShowFlags.h, строка 31 · prototype

```
UE_API bool UMovieGraphShowFlags::IsShowFlagEnabled(const uint32 ShowFlagIndex) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509545)

Комментарий исходника

```
Gets the enable/disable state for a specific show flag.
```

<a id="sym-511624"></a>

## UMovieGraphShowFlags::SetShowFlagEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Renderers/MovieGraphShowFlags.h, строка 34 · prototype

```
UE_API void UMovieGraphShowFlags::SetShowFlagEnabled(const uint32 ShowFlagIndex,const bool bIsShowFlagEnabled)
```

[Разбор связанной реализации](symbols-0510.md#sym-509546)

Комментарий исходника

```
Sets the enable/disable state for a specific show flag. The flag must be marked as overridden for this to have an effect.
```

<a id="sym-511625"></a>

## UMovieGraphShowFlags::IsShowFlagOverridden

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Renderers/MovieGraphShowFlags.h, строка 37 · prototype

```
UE_API bool UMovieGraphShowFlags::IsShowFlagOverridden(const uint32 ShowFlagIndex) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509547)

Комментарий исходника

```
Gets the override state for a specific show flag.
```

<a id="sym-511626"></a>

## UMovieGraphShowFlags::SetShowFlagOverridden

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Renderers/MovieGraphShowFlags.h, строка 40 · prototype

```
UE_API void UMovieGraphShowFlags::SetShowFlagOverridden(const uint32 ShowFlagIndex,const bool bIsOverridden)
```

[Разбор связанной реализации](symbols-0510.md#sym-509548)

Комментарий исходника

```
Sets the override state for a specific show flag.
```

<a id="sym-511627"></a>

## UMovieGraphShowFlags::GetOverriddenShowFlags

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Renderers/MovieGraphShowFlags.h, строка 43 · prototype

```
UE_API const TSet<uint32> & UMovieGraphShowFlags::GetOverriddenShowFlags() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509549)

Комментарий исходника

```
Gets the indices of all show flags that have been overridden.
```

<a id="sym-511628"></a>

## UMovieGraphShowFlags::IsShowFlagSetToDefaultValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Renderers/MovieGraphShowFlags.h, строка 46 · prototype

```
UE_API bool UMovieGraphShowFlags::IsShowFlagSetToDefaultValue(const uint32 ShowFlagIndex) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509550)

Комментарий исходника

```
Determines if the provided show flag is set to a non-default value. The override state does not impact the value returned.
```

<a id="sym-511629"></a>

## UMovieGraphShowFlags::RevertShowFlagToDefaultValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Renderers/MovieGraphShowFlags.h, строка 49 · prototype

```
UE_API void UMovieGraphShowFlags::RevertShowFlagToDefaultValue(const uint32 ShowFlagIndex)
```

[Разбор связанной реализации](symbols-0510.md#sym-509551)

Комментарий исходника

```
Reverts the provided show flag to its default value. Does not impact the override state for the flag.
```

<a id="sym-511630"></a>

## UMovieGraphShowFlags::ApplyDefaultShowFlagValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Renderers/MovieGraphShowFlags.h, строка 56 · prototype

```
UE_API void UMovieGraphShowFlags::ApplyDefaultShowFlagValue(const uint32 ShowFlagIndex,const bool bShowFlagState)
```

[Разбор связанной реализации](symbols-0510.md#sym-509552)

Комментарий исходника

```
Applies a default value to the show flags. However, the default will not be applied if a user has already
specified an override for the flag. This should generally only be called from renderers in order for them to
specify defaults that are relevant.
```

<a id="sym-511631"></a>

## UMovieGraphShowFlags::Merge

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Renderers/MovieGraphShowFlags.h, строка 59 · prototype

```
UE_API void UMovieGraphShowFlags::Merge(const IMovieGraphTraversableObject * InSourceObject)
```

[Разбор связанной реализации](symbols-0510.md#sym-509553)

Комментарий исходника

```
IMovieGraphTraversableObject interface
```

<a id="sym-511632"></a>

## UMovieGraphShowFlags::GetMergedProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Renderers/MovieGraphShowFlags.h, строка 60 · prototype

```
UE_API TArray<TPair<FString,FString>> UMovieGraphShowFlags::GetMergedProperties() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509554)

<a id="sym-511633"></a>

## UMovieGraphShowFlags::CopyOverridesToShowFlags

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/Renderers/MovieGraphShowFlags.h, строка 65 · prototype

```
UE_API void UMovieGraphShowFlags::CopyOverridesToShowFlags(FEngineShowFlags & InEngineShowFlags) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509556)

Комментарий исходника

```
Copies the overrides from ShowFlagEnableState to InEngineShowFlags.
```

<a id="sym-511634"></a>

## UMovieJobVariableAssignmentContainer::UMovieJobVariableAssignmentContainer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 28 · prototype

```
UMovieJobVariableAssignmentContainer::UMovieJobVariableAssignmentContainer()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-511635"></a>

## UMovieJobVariableAssignmentContainer::SetGraphConfig

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 34 · prototype

```
UE_API void UMovieJobVariableAssignmentContainer::SetGraphConfig(const TSoftObjectPtr<UMovieGraphConfig> & InGraphConfig)
```

[Разбор связанной реализации](symbols-0510.md#sym-509557)

Комментарий исходника

```
Sets the graph config associated with the variable assignments.
```

<a id="sym-511636"></a>

## UMovieJobVariableAssignmentContainer::GetGraphConfig

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 38 · prototype

```
UE_API TSoftObjectPtr<UMovieGraphConfig> UMovieJobVariableAssignmentContainer::GetGraphConfig() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509558)

Комментарий исходника

```
Gets the graph that is associated with this container.
```

<a id="sym-511637"></a>

## UMovieJobVariableAssignmentContainer::GetNumAssignments

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 41 · prototype

```
UE_API uint32 UMovieJobVariableAssignmentContainer::GetNumAssignments() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509559)

Комментарий исходника

```
Gets the number of variable assignments present in this container. Assignments that are disabled are counted.
```

<a id="sym-511638"></a>

## UMovieJobVariableAssignmentContainer::GetValueBool

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 45 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::GetValueBool(const UMovieGraphVariable * InGraphVariable,bool & bOutValue) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509560)

Комментарий исходника

```
Gets the bool value of the specified property. Returns true on success, else false.
```

<a id="sym-511639"></a>

## UMovieJobVariableAssignmentContainer::GetValueByte

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 49 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::GetValueByte(const UMovieGraphVariable * InGraphVariable,uint8 & OutValue) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509561)

Комментарий исходника

```
Gets the byte value of the specified property. Returns true on success, else false.
```

<a id="sym-511640"></a>

## UMovieJobVariableAssignmentContainer::GetValueInt32

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 53 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::GetValueInt32(const UMovieGraphVariable * InGraphVariable,int32 & OutValue) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509562)

Комментарий исходника

```
Gets the int32 value of the specified property. Returns true on success, else false.
```

<a id="sym-511641"></a>

## UMovieJobVariableAssignmentContainer::GetValueInt64

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 57 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::GetValueInt64(const UMovieGraphVariable * InGraphVariable,int64 & OutValue) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509563)

Комментарий исходника

```
Gets the int64 value of the specified property. Returns true on success, else false.
```

<a id="sym-511642"></a>

## UMovieJobVariableAssignmentContainer::GetValueFloat

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 61 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::GetValueFloat(const UMovieGraphVariable * InGraphVariable,float & OutValue) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509564)

Комментарий исходника

```
Gets the float value of the specified property. Returns true on success, else false.
```

<a id="sym-511643"></a>

## UMovieJobVariableAssignmentContainer::GetValueDouble

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 65 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::GetValueDouble(const UMovieGraphVariable * InGraphVariable,double & OutValue) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509565)

Комментарий исходника

```
Gets the double value of the specified property. Returns true on success, else false.
```

<a id="sym-511644"></a>

## UMovieJobVariableAssignmentContainer::GetValueName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 69 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::GetValueName(const UMovieGraphVariable * InGraphVariable,FName & OutValue) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509566)

Комментарий исходника

```
Gets the FName value of the specified property. Returns true on success, else false.
```

<a id="sym-511645"></a>

## UMovieJobVariableAssignmentContainer::GetValueString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 73 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::GetValueString(const UMovieGraphVariable * InGraphVariable,FString & OutValue) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509567)

Комментарий исходника

```
Gets the FString value of the specified property. Returns true on success, else false.
```

<a id="sym-511646"></a>

## UMovieJobVariableAssignmentContainer::GetValueText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 77 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::GetValueText(const UMovieGraphVariable * InGraphVariable,FText & OutValue) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509568)

Комментарий исходника

```
Gets the FText value of the specified property. Returns true on success, else false.
```

<a id="sym-511647"></a>

## UMovieJobVariableAssignmentContainer::GetValueEnum

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 81 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::GetValueEnum(const UMovieGraphVariable * InGraphVariable,uint8 & OutValue,const UEnum * RequestedEnum=nullptr) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509569)

Комментарий исходника

```
Gets the enum value (for a specific enum) of the specified property. Returns true on success, else false.
```

<a id="sym-511648"></a>

## UMovieJobVariableAssignmentContainer::GetValueStruct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 84 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::GetValueStruct(const UMovieGraphVariable * InGraphVariable,FStructView & OutValue,const UScriptStruct * RequestedStruct=nullptr) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509570)

Комментарий исходника

```
Gets the struct value (for a specific struct) of the specified property. Returns true on success, else false.
```

<a id="sym-511649"></a>

## UMovieJobVariableAssignmentContainer::GetValueObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 88 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::GetValueObject(const UMovieGraphVariable * InGraphVariable,UObject * & OutValue,const UClass * RequestedClass=nullptr) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509571)

Комментарий исходника

```
Gets the object value (for a specific class) of the specified property. Returns true on success, else false.
```

<a id="sym-511650"></a>

## UMovieJobVariableAssignmentContainer::GetValueClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 92 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::GetValueClass(const UMovieGraphVariable * InGraphVariable,UClass * & OutValue) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509572)

Комментарий исходника

```
Gets the UClass value of the specified property. Returns true on success, else false.
```

<a id="sym-511651"></a>

## UMovieJobVariableAssignmentContainer::GetValueSerializedString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 96 · prototype

```
UE_API FString UMovieJobVariableAssignmentContainer::GetValueSerializedString(const UMovieGraphVariable * InGraphVariable)
```

[Разбор связанной реализации](symbols-0510.md#sym-509573)

Комментарий исходника

```
Gets the serialized string value of the specified property.
```

<a id="sym-511652"></a>

## UMovieJobVariableAssignmentContainer::GetValueEnum

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 100 · function

```
bool UMovieJobVariableAssignmentContainer::GetValueEnum(const UMovieGraphVariable * InGraphVariable,T & OutValue) const
```

AST · строки 100–104

```
102 Объявляет — TValueOrError<T, EPropertyBagResult> Result = Value.GetValueEnum<T>(ConvertVariableToInternalName(InGraphVariable));
103 Возвращает UE::MovieGraph::Private::GetOptionalValue<T>(Result, OutValue)
```

<a id="sym-511653"></a>

## UMovieJobVariableAssignmentContainer::GetValueStruct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 108 · function

```
bool UMovieJobVariableAssignmentContainer::GetValueStruct(const UMovieGraphVariable * InGraphVariable,T * & OutValue) const
```

AST · строки 108–112

```
110 Объявляет — TValueOrError<T*, EPropertyBagResult> Result = Value.GetValueStruct<T*>(ConvertVariableToInternalName(InGraphVariable));
111 Возвращает UE::MovieGraph::Private::GetOptionalValue<T*>(Result, OutValue)
```

<a id="sym-511654"></a>

## UMovieJobVariableAssignmentContainer::GetValueObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 116 · function

```
bool UMovieJobVariableAssignmentContainer::GetValueObject(const UMovieGraphVariable * InGraphVariable,T * & OutValue) const
```

AST · строки 116–120

```
118 Объявляет — TValueOrError<T*, EPropertyBagResult> Result = Value.GetValueObject<T*>(ConvertVariableToInternalName(InGraphVariable));
119 Возвращает UE::MovieGraph::Private::GetOptionalValue<T*>(Result, OutValue)
```

<a id="sym-511655"></a>

## UMovieJobVariableAssignmentContainer::SetValueBool

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 124 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::SetValueBool(const UMovieGraphVariable * InGraphVariable,const bool bInValue)
```

[Разбор связанной реализации](symbols-0510.md#sym-509574)

Комментарий исходника

```
Sets the bool value of the specified property. Returns true on success, else false.
```

<a id="sym-511656"></a>

## UMovieJobVariableAssignmentContainer::SetValueByte

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 128 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::SetValueByte(const UMovieGraphVariable * InGraphVariable,const uint8 InValue)
```

[Разбор связанной реализации](symbols-0510.md#sym-509575)

Комментарий исходника

```
Sets the byte value of the specified property. Returns true on success, else false.
```

<a id="sym-511657"></a>

## UMovieJobVariableAssignmentContainer::SetValueInt32

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 132 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::SetValueInt32(const UMovieGraphVariable * InGraphVariable,const int32 InValue)
```

[Разбор связанной реализации](symbols-0510.md#sym-509576)

Комментарий исходника

```
Sets the int32 value of the specified property. Returns true on success, else false.
```

<a id="sym-511658"></a>

## UMovieJobVariableAssignmentContainer::SetValueInt64

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 136 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::SetValueInt64(const UMovieGraphVariable * InGraphVariable,const int64 InValue)
```

[Разбор связанной реализации](symbols-0510.md#sym-509577)

Комментарий исходника

```
Sets the int64 value of the specified property. Returns true on success, else false.
```

<a id="sym-511659"></a>

## UMovieJobVariableAssignmentContainer::SetValueFloat

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 140 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::SetValueFloat(const UMovieGraphVariable * InGraphVariable,const float InValue)
```

[Разбор связанной реализации](symbols-0510.md#sym-509578)

Комментарий исходника

```
Sets the float value of the specified property. Returns true on success, else false.
```

<a id="sym-511660"></a>

## UMovieJobVariableAssignmentContainer::SetValueDouble

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 144 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::SetValueDouble(const UMovieGraphVariable * InGraphVariable,const double InValue)
```

[Разбор связанной реализации](symbols-0510.md#sym-509579)

Комментарий исходника

```
Sets the double value of the specified property. Returns true on success, else false.
```

<a id="sym-511661"></a>

## UMovieJobVariableAssignmentContainer::SetValueName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 148 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::SetValueName(const UMovieGraphVariable * InGraphVariable,const FName InValue)
```

[Разбор связанной реализации](symbols-0510.md#sym-509580)

Комментарий исходника

```
Sets the FName value of the specified property. Returns true on success, else false.
```

<a id="sym-511662"></a>

## UMovieJobVariableAssignmentContainer::SetValueString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 152 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::SetValueString(const UMovieGraphVariable * InGraphVariable,const FString & InValue)
```

[Разбор связанной реализации](symbols-0510.md#sym-509581)

Комментарий исходника

```
Sets the FString value of the specified property. Returns true on success, else false.
```

<a id="sym-511663"></a>

## UMovieJobVariableAssignmentContainer::SetValueText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 156 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::SetValueText(const UMovieGraphVariable * InGraphVariable,const FText & InValue)
```

[Разбор связанной реализации](symbols-0510.md#sym-509582)

Комментарий исходника

```
Sets the FText value of the specified property. Returns true on success, else false.
```

<a id="sym-511664"></a>

## UMovieJobVariableAssignmentContainer::SetValueEnum

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 160 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::SetValueEnum(const UMovieGraphVariable * InGraphVariable,const uint8 InValue,const UEnum * Enum)
```

[Разбор связанной реализации](symbols-0510.md#sym-509583)

Комментарий исходника

```
Sets the enum value of the specified property. Returns true on success, else false.
```

<a id="sym-511665"></a>

## UMovieJobVariableAssignmentContainer::SetValueStruct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 163 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::SetValueStruct(const UMovieGraphVariable * InGraphVariable,FConstStructView InValue)
```

[Разбор связанной реализации](symbols-0510.md#sym-509584)

Комментарий исходника

```
Sets the struct value of the specified property. Returns true on success, else false.
```

<a id="sym-511666"></a>

## UMovieJobVariableAssignmentContainer::SetValueObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 167 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::SetValueObject(const UMovieGraphVariable * InGraphVariable,UObject * InValue)
```

[Разбор связанной реализации](symbols-0510.md#sym-509585)

Комментарий исходника

```
Sets the object value of the specified property. Returns true on success, else false.
```

<a id="sym-511667"></a>

## UMovieJobVariableAssignmentContainer::SetValueClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 171 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::SetValueClass(const UMovieGraphVariable * InGraphVariable,UClass * InValue)
```

[Разбор связанной реализации](symbols-0510.md#sym-509586)

Комментарий исходника

```
Sets the class value of the specified property. Returns true on success, else false.
```

<a id="sym-511668"></a>

## UMovieJobVariableAssignmentContainer::SetValueSerializedString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 175 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::SetValueSerializedString(const UMovieGraphVariable * InGraphVariable,const FString & NewValue)
```

[Разбор связанной реализации](symbols-0510.md#sym-509587)

Комментарий исходника

```
Sets the serialized value of this member. The string should be the serialized representation of the value. Returns true on success, else false.
```

<a id="sym-511669"></a>

## UMovieJobVariableAssignmentContainer::SetValueEnum

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 179 · function

```
bool UMovieJobVariableAssignmentContainer::SetValueEnum(const UMovieGraphVariable * InGraphVariable,const T InValue)
```

AST · строки 179–182

```
181 Возвращает Value.SetValueEnum<T>(ConvertVariableToInternalName(InGraphVariable), InValue) == EPropertyBagResult::Success
```

<a id="sym-511670"></a>

## UMovieJobVariableAssignmentContainer::SetValueStruct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 186 · function

```
bool UMovieJobVariableAssignmentContainer::SetValueStruct(const UMovieGraphVariable * InGraphVariable,const T & InValue)
```

AST · строки 186–189

```
188 Возвращает Value.SetValueStruct<T>(ConvertVariableToInternalName(InGraphVariable), InValue) == EPropertyBagResult::Success
```

<a id="sym-511671"></a>

## UMovieJobVariableAssignmentContainer::SetValueObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 193 · function

```
bool UMovieJobVariableAssignmentContainer::SetValueObject(const UMovieGraphVariable * InGraphVariable,T * InValue)
```

AST · строки 193–196

```
195 Возвращает Value.SetValueObject<T>(ConvertVariableToInternalName(InGraphVariable), InValue) == EPropertyBagResult::Success
```

<a id="sym-511672"></a>

## UMovieJobVariableAssignmentContainer::GetValueType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 200 · prototype

```
UE_API EMovieGraphValueType UMovieJobVariableAssignmentContainer::GetValueType(const UMovieGraphVariable * InGraphVariable) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509588)

Комментарий исходника

```
Gets the type of the value stored in the specified property.
```

<a id="sym-511673"></a>

## UMovieJobVariableAssignmentContainer::GetValueTypeObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 204 · prototype

```
UE_API const UObject * UMovieJobVariableAssignmentContainer::GetValueTypeObject(const UMovieGraphVariable * InGraphVariable) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509589)

Комментарий исходника

```
Gets the object that defines the enum, struct, or class stored in the specified property.
```

<a id="sym-511674"></a>

## UMovieJobVariableAssignmentContainer::GetValueContainerType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 208 · prototype

```
UE_API EMovieGraphContainerType UMovieJobVariableAssignmentContainer::GetValueContainerType(const UMovieGraphVariable * InGraphVariable) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509590)

Комментарий исходника

```
Gets the container type of the stored value in the specified property.
```

<a id="sym-511675"></a>

## UMovieJobVariableAssignmentContainer::GetValueContainer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 214 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::GetValueContainer(const UMovieGraphVariable * InGraphVariable,TObjectPtr<UMovieGraphValueContainer> & OutValueContainer)
```

[Разбор связанной реализации](symbols-0510.md#sym-509591)

Комментарий исходника

```
Gets a value container object rather than a strongly-typed value. Useful if the type of the value is not known
ahead of time. If no property for the specified variable exists, OutValueContainer will not be modified.
```

<a id="sym-511676"></a>

## UMovieJobVariableAssignmentContainer::SetVariableAssignmentEnableState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 221 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::SetVariableAssignmentEnableState(const UMovieGraphVariable * InGraphVariable,bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0510.md#sym-509607)

Комментарий исходника

```
Updates an existing variable assignment for the provided graph variable to a new enable state, or adds a new
assignment and updates its enable state. Returns true on success, else false.
```

<a id="sym-511677"></a>

## UMovieJobVariableAssignmentContainer::GetVariableAssignmentEnableState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 228 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::GetVariableAssignmentEnableState(const UMovieGraphVariable * InGraphVariable,bool & bOutIsEnabled)
```

[Разбор связанной реализации](symbols-0510.md#sym-509608)

Комментарий исходника

```
Gets the enable state of the variable assignment for the provided graph variable. The enable state is provided
via bOutIsEnabled. Returns true if an enable state was set on the variable and bOutIsEnabled was changed, else false.
```

<a id="sym-511678"></a>

## UMovieJobVariableAssignmentContainer::UpdateGraphVariableOverrides

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 238 · prototype

```
UE_API void UMovieJobVariableAssignmentContainer::UpdateGraphVariableOverrides()
```

[Разбор связанной реализации](symbols-0510.md#sym-509594)

Комментарий исходника

```
Updates the stored variable overrides to reflect the graph preset. Existing overrides will be updated to match
the graph variable name, value type, object type, and container type. Additionally, stale overrides that have no
corresponding graph variable will be removed, and overrides will be created for graph variables which do not have
existing overrides.
```

<a id="sym-511679"></a>

## UMovieJobVariableAssignmentContainer::AddVariableAssignment

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 246 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::AddVariableAssignment(const UMovieGraphVariable * InGraphVariable)
```

[Разбор связанной реализации](symbols-0510.md#sym-509606)

Комментарий исходника

```
Add a variable assignment for the graph. Returns true if the variable was added or it already exists,
else false.
```

<a id="sym-511680"></a>

## UMovieJobVariableAssignmentContainer::FindOrGenerateVariableOverride

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 252 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::FindOrGenerateVariableOverride(const UMovieGraphVariable * InGraphVariable,FPropertyBagPropertyDesc * OutPropDesc=nullptr,FPropertyBagPropertyDesc * OutEditConditionPropDesc=nullptr,bool bGenerateIfNotExists=true)
```

[Разбор связанной реализации](symbols-0510.md#sym-509592)

Комментарий исходника

```
Finds a variable assignment for the provided variable, or adds one if one does not already exist (and
bAddIfNotExists is set to true). Returns nullptr if the operation failed.
```

<a id="sym-511681"></a>

## UMovieJobVariableAssignmentContainer::GenerateVariableOverride

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 256 · prototype

```
UE_API bool UMovieJobVariableAssignmentContainer::GenerateVariableOverride(const UMovieGraphVariable * InGraphVariable,FPropertyBagPropertyDesc * OutPropDesc=nullptr,FPropertyBagPropertyDesc * OutEditConditionPropDesc=nullptr)
```

[Разбор связанной реализации](symbols-0510.md#sym-509593)

Комментарий исходника

```
Generates a variable override for the provided variable, as well as the associated EditCondition for it.
```

<a id="sym-511682"></a>

## UMovieJobVariableAssignmentContainer::ConvertVariableToInternalName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieJobVariableAssignmentContainer.h, строка 260 · prototype

```
UE_API FName UMovieJobVariableAssignmentContainer::ConvertVariableToInternalName(const UMovieGraphVariable * InGraphVariable) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509609)

Комментарий исходника

```
Given a graph variable, retrieve the hidden internal name used by our actual property bag.
```

<a id="sym-511683"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 38 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FMoviePipelineFinishedNative,UMoviePipeline *,bool)
```

Явное объявление · строки 38–38

```
Объявляет многоадресный делегат. Аргументы объявления — (FMoviePipelineFinishedNative,UMoviePipeline *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-511684"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 40 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FMoviePipelineFinished,UMoviePipeline *,MoviePipeline,bool,bFatalError)
```

Явное объявление · строки 40–40

```
Объявляет многоадресный делегат. Аргументы объявления — (FMoviePipelineFinished,UMoviePipeline *,MoviePipeline,bool,bFatalError). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-511685"></a>

## UMoviePipeline::UMoviePipeline

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 48 · prototype

```
UMoviePipeline::UMoviePipeline()
```

[Разбор связанной реализации](symbols-0510.md#sym-509610)

<a id="sym-511686"></a>

## UMoviePipeline::Initialize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 55 · prototype

```
void UMoviePipeline::Initialize(UMoviePipelineExecutorJob * InJob)
```

[Разбор связанной реализации](symbols-0510.md#sym-509612)

Комментарий исходника

```
Initialize the movie pipeline with the specified settings. This kicks off the rendering process. 
@param InJob	- This contains settings and sequence to render this Movie Pipeline with.
```

<a id="sym-511687"></a>

## UMoviePipeline::RequestShutdownImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 58 · prototype

```
void UMoviePipeline::RequestShutdownImpl(bool bIsError)
```

[Разбор связанной реализации](symbols-0510.md#sym-509615)

Комментарий исходника

```
UMoviePipelineBase Interface
```

<a id="sym-511688"></a>

## UMoviePipeline::ShutdownImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 59 · prototype

```
void UMoviePipeline::ShutdownImpl(bool bError)
```

[Разбор связанной реализации](symbols-0510.md#sym-509616)

<a id="sym-511689"></a>

## UMoviePipeline::IsShutdownRequestedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 60 · function

```
bool UMoviePipeline::IsShutdownRequestedImpl() const
```

AST · строки 60–60

```
60 Возвращает bShutdownRequested
```

<a id="sym-511690"></a>

## UMoviePipeline::GetPipelineStateImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 61 · function

```
EMovieRenderPipelineState UMoviePipeline::GetPipelineStateImpl() const
```

AST · строки 61–61

```
61 Возвращает PipelineState
```

<a id="sym-511691"></a>

## UMoviePipeline::IsPostShotCallbackNeeded

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 62 · function

```
bool UMoviePipeline::IsPostShotCallbackNeeded() const
```

Возвращает результат IsFlushDiskWritesPerShot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает IsFlushDiskWritesPerShot()
```

<a id="sym-511692"></a>

## UMoviePipeline::GetInitializationTime

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 69 · function

```
FDateTime UMoviePipeline::GetInitializationTime() const
```

AST · строки 69–69

```
69 Возвращает InitializationTime
```

<a id="sym-511693"></a>

## UMoviePipeline::GetInitializationTimeOffset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 77 · function

```
FTimespan UMoviePipeline::GetInitializationTimeOffset() const
```

AST · строки 77–77

```
77 Возвращает InitializationTimeOffset
```

<a id="sym-511694"></a>

## UMoviePipeline::SetInitializationTime

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 89 · function

```
void UMoviePipeline::SetInitializationTime(const FDateTime & InDateTime)
```

AST · строки 89–89

```
89 Записывает в InitializationTime значение InDateTime
89 Записывает в InitializationTimeOffset значение FTimespan()
```

<a id="sym-511695"></a>

## UMoviePipeline::GetPipelinePrimaryConfig

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 96 · prototype

```
UMoviePipelinePrimaryConfig * UMoviePipeline::GetPipelinePrimaryConfig() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509652)

Комментарий исходника

```
Get the Primary Configuration used to render this shot. This contains the global settings for the shot, as well as per-shot
configurations which can contain their own settings.
```

<a id="sym-511696"></a>

## UMoviePipeline::GetTargetSequence

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 99 · function

```
ULevelSequence * UMoviePipeline::GetTargetSequence() const
```

AST · строки 99–99

```
99 Возвращает TargetSequence
```

<a id="sym-511697"></a>

## UMoviePipeline::GetPreviewTexture

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 102 · function

```
UTexture * UMoviePipeline::GetPreviewTexture() const
```

AST · строки 102–102

```
102 Возвращает PreviewTexture
```

<a id="sym-511698"></a>

## UMoviePipeline::SetPreviewTexture

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 104 · function

```
void UMoviePipeline::SetPreviewTexture(UTexture * InTexture)
```

Выполняет присваивание PreviewTexture из InTexture. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–104

```
104 Записывает в PreviewTexture значение InTexture
```

<a id="sym-511699"></a>

## UMoviePipeline::GetActiveShotList

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 106 · function

```
const TArray<UMoviePipelineExecutorShot * > & UMoviePipeline::GetActiveShotList() const
```

Границы Ctags · строки 106–106

```
106 Возвращает ActiveShotList
```

<a id="sym-511700"></a>

## UMoviePipeline::GetCurrentShotIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 108 · function

```
int32 UMoviePipeline::GetCurrentShotIndex() const
```

AST · строки 108–108

```
108 Возвращает CurrentShotIndex
```

<a id="sym-511701"></a>

## UMoviePipeline::GetOutputState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 109 · function

```
const FMoviePipelineFrameOutputState & UMoviePipeline::GetOutputState() const
```

Границы Ctags · строки 109–109

```
109 Возвращает CachedOutputState
```

<a id="sym-511702"></a>

## UMoviePipeline::GetCurrentJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 112 · function

```
UMoviePipelineExecutorJob * UMoviePipeline::GetCurrentJob() const
```

AST · строки 112–112

```
112 Возвращает CurrentJob
```

<a id="sym-511703"></a>

## UMoviePipeline::GetOutputDataParams

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 114 · prototype

```
FMoviePipelineOutputData UMoviePipeline::GetOutputDataParams()
```

[Разбор связанной реализации](symbols-0510.md#sym-509657)

<a id="sym-511704"></a>

## UMoviePipeline::GetSidecarCameraData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 116 · prototype

```
void UMoviePipeline::GetSidecarCameraData(UMoviePipelineExecutorShot * InShot,int32 InCameraIndex,FMinimalViewInfo & OutViewInfo,class UCameraComponent ** OutCameraComponent) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509662)

<a id="sym-511705"></a>

## UMoviePipeline::GetSidecarCameraViewPoints

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 117 · prototype

```
bool UMoviePipeline::GetSidecarCameraViewPoints(UMoviePipelineExecutorShot * InShot,TArray<FVector> & OutSidecarViewLocations,TArray<FRotator> & OutSidecarViewRotations) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509663)

<a id="sym-511706"></a>

## UMoviePipeline::GetCachedCameraOverscan

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 120 · prototype

```
float UMoviePipeline::GetCachedCameraOverscan(int32 InCameraIndex) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509664)

Комментарий исходника

```
Gets any cached overscan for the specified camera, or 0 if no cached overscan was found
```

<a id="sym-511707"></a>

## UMoviePipeline::HasCachedCameraOverscan

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 123 · prototype

```
bool UMoviePipeline::HasCachedCameraOverscan(int32 InCameraIndex) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509665)

Комментарий исходника

```
Gets whether there is a cached overscan value for the specified camera
```

<a id="sym-511708"></a>

## UMoviePipeline::CacheCameraOverscan

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 126 · prototype

```
void UMoviePipeline::CacheCameraOverscan(int32 InCameraIndex,float InCameraOverscan)
```

[Разбор связанной реализации](symbols-0510.md#sym-509666)

Комментарий исходника

```
Caches the provided overscan value for the specified camera
```

<a id="sym-511709"></a>

## UMoviePipeline::WarnAboutAnimatedOverscan

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 130 · prototype

```
void UMoviePipeline::WarnAboutAnimatedOverscan(float InInitialOverscan)
```

[Разбор связанной реализации](symbols-0510.md#sym-509667)

Комментарий исходника

```
Outputs a warning message regarding animated overscan to the MRQ log if one has not already been output
```

<a id="sym-511710"></a>

## UMoviePipeline::GetOutputMetadata

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 133 · function

```
const FMovieSceneExportMetadata & UMoviePipeline::GetOutputMetadata() const
```

Границы Ctags · строки 133–133

```
133 Возвращает OutputMetadata
```

<a id="sym-511711"></a>

## UMoviePipeline::AddFrameToOutputMetadata

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 138 · prototype

```
void UMoviePipeline::AddFrameToOutputMetadata(const FString & ClipName,const FString & ImageSequenceFileName,const FMoviePipelineFrameOutputState & FrameOutputState,const FString & Extension,const bool bHasAlpha)
```

[Разбор связанной реализации](symbols-0510.md#sym-509892)

<a id="sym-511712"></a>

## UMoviePipeline::AddOutputFuture

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 140 · prototype

```
void UMoviePipeline::AddOutputFuture(TFuture<bool> && OutputFuture,const MoviePipeline::FMoviePipelineOutputFutureData & InData)
```

[Разбор связанной реализации](symbols-0510.md#sym-509893)

<a id="sym-511713"></a>

## UMoviePipeline::ProcessOutstandingFinishedFrames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 142 · prototype

```
void UMoviePipeline::ProcessOutstandingFinishedFrames()
```

[Разбор связанной реализации](symbols-0510.md#sym-509894)

<a id="sym-511714"></a>

## UMoviePipeline::ProcessOutstandingFutures

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 143 · prototype

```
void UMoviePipeline::ProcessOutstandingFutures()
```

[Разбор связанной реализации](symbols-0510.md#sym-509931)

<a id="sym-511715"></a>

## UMoviePipeline::OnSampleRendered

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 144 · prototype

```
void UMoviePipeline::OnSampleRendered(TUniquePtr<FImagePixelData> && OutputSample)
```

[Разбор связанной реализации](symbols-0510.md#sym-509895)

<a id="sym-511716"></a>

## UMoviePipeline::GetAudioState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 145 · function

```
const MoviePipeline::FAudioState & UMoviePipeline::GetAudioState() const
```

Границы Ctags · строки 145–145

```
145 Возвращает AudioState
```

<a id="sym-511717"></a>

## UMoviePipeline::SetFlushDiskWritesPerShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 146 · function

```
void UMoviePipeline::SetFlushDiskWritesPerShot(const bool bFlushWrites)
```

Выполняет присваивание bFlushDiskWritesPerShot из bFlushWrites. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–146

```
146 Записывает в bFlushDiskWritesPerShot значение bFlushWrites
```

<a id="sym-511718"></a>

## UMoviePipeline::IsFlushDiskWritesPerShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 147 · function

```
bool UMoviePipeline::IsFlushDiskWritesPerShot() const
```

AST · строки 147–147

```
147 Возвращает bFlushDiskWritesPerShot
```

<a id="sym-511719"></a>

## UMoviePipeline::FindOrAddSettingForShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 150 · function

```
SettingType * UMoviePipeline::FindOrAddSettingForShot(const UMoviePipelineExecutorShot * InShot) const
```

AST · строки 150–153

```
152 Возвращает (SettingType*)UMoviePipelineBlueprintLibrary::FindOrGetDefaultSettingForShot(SettingType::StaticClass(), GetPipelinePrimaryConfig(), InShot)
```

<a id="sym-511720"></a>

## UMoviePipeline::FindSettingsForShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 156 · function

```
TArray<SettingType * > UMoviePipeline::FindSettingsForShot(const UMoviePipelineExecutorShot * InShot) const
```

AST · строки 156–166

```
158 Объявляет — TArray<SettingType*> Result;
159 Объявляет — TArray<UMoviePipelineSetting*> FoundSettings = FindSettingsForShot(SettingType::StaticClass(), InShot);
160 Вызывает Result.Reserve(FoundSettings.Num())
161 Перебор — for (UMoviePipelineSetting* Setting : FoundSettings)
163   Вызывает Result.Add(CastChecked<SettingType>(Setting))
165 Возвращает Result
```

<a id="sym-511721"></a>

## UMoviePipeline::FindSettingsForShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 168 · prototype

```
TArray<UMoviePipelineSetting * > UMoviePipeline::FindSettingsForShot(TSubclassOf<UMoviePipelineSetting> InSetting,const UMoviePipelineExecutorShot * InShot) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509653)

<a id="sym-511722"></a>

## UMoviePipeline::ResolveFilenameFormatArguments

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 182 · prototype

```
void UMoviePipeline::ResolveFilenameFormatArguments(const FString & InFormatString,const TMap<FString,FString> & InFormatOverrides,FString & OutFinalPath,FMoviePipelineFormatArgs & OutFinalFormatArgs,const FMoviePipelineFrameOutputState * InOutputState=nullptr,const int32 InFrameNumberOffset=0) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509655)

Комментарий исходника

```
Resolves the provided InFormatString by converting {format_strings} into settings provided by the primary config.
@param	InFormatString		A format string (in the form of "{format_key1}_{format_key2}") to resolve.
@param	InFormatOverrides	A series of Key/Value pairs to override particular format keys. Useful for things that
							change based on the caller such as filename extensions.
@return	OutFinalPath			The final filepath based on a combination of the format string, the format overrides, and the current output state.
@return	OutFinalFormatArgs	The format arguments that were actually used to fill the format string (including file metadata)

@param	InOutputState		(optional) The output state for frame information.
@param	InFrameNumberOffset	(optional) Frame offset of the frame we want the filename for, if not the current frame
							as specified in InOutputState
```

<a id="sym-511723"></a>

## UMoviePipeline::SetViewportInitArgs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 188 · function

```
void UMoviePipeline::SetViewportInitArgs(const UE::MoviePipeline::FViewportArgs & InArgs)
```

Выполняет присваивание ViewportInitArgs из InArgs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 188–188

```
188 Записывает в ViewportInitArgs значение InArgs
```

<a id="sym-511724"></a>

## UMoviePipeline::OnMoviePipelineFinishedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 195 · prototype

```
void UMoviePipeline::OnMoviePipelineFinishedImpl()
```

[Разбор связанной реализации](symbols-0510.md#sym-509658)

Комментарий исходника

```
This function should be called by the Executor when execution has finished (this should still be called in the event of an error)
```

<a id="sym-511725"></a>

## UMoviePipeline::LoadDebugWidget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 199 · prototype

```
void UMoviePipeline::LoadDebugWidget()
```

[Разбор связанной реализации](symbols-0510.md#sym-509649)

Комментарий исходника

```
Instantiate our Debug UI Widget and initialize it to ourself.
```

<a id="sym-511726"></a>

## UMoviePipeline::OnEngineTickBeginFrame

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 202 · prototype

```
void UMoviePipeline::OnEngineTickBeginFrame()
```

[Разбор связанной реализации](symbols-0510.md#sym-509620)

Комментарий исходника

```
Called before the Engine ticks for the given frame. We use this to calculate delta times that the frame should use.
```

<a id="sym-511727"></a>

## UMoviePipeline::OnEngineTickEndFrame

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 205 · prototype

```
void UMoviePipeline::OnEngineTickEndFrame()
```

[Разбор связанной реализации](symbols-0510.md#sym-509622)

Комментарий исходника

```
Called after the Engine has ticked for a given frame. Everything in the world has been updated by now so we can submit things to render.
```

<a id="sym-511728"></a>

## UMoviePipeline::ValidateSequenceAndSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 207 · prototype

```
void UMoviePipeline::ValidateSequenceAndSettings() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509611)

<a id="sym-511729"></a>

## UMoviePipeline::TickProducingFrames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 211 · prototype

```
void UMoviePipeline::TickProducingFrames()
```

[Разбор связанной реализации](symbols-0510.md#sym-509932)

Комментарий исходника

```
Runs the per-tick logic when doing the ProducingFrames state.
```

<a id="sym-511730"></a>

## UMoviePipeline::ProcessEndOfCameraCut

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 213 · prototype

```
void UMoviePipeline::ProcessEndOfCameraCut(UMoviePipelineExecutorShot * InCameraCut)
```

[Разбор связанной реализации](symbols-0510.md#sym-509623)

<a id="sym-511731"></a>

## UMoviePipeline::BeginFinalize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 217 · prototype

```
void UMoviePipeline::BeginFinalize()
```

[Разбор связанной реализации](symbols-0510.md#sym-509624)

Комментарий исходника

```
Called once when first moving to the Finalize state.
```

<a id="sym-511732"></a>

## UMoviePipeline::BeginExport

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 219 · prototype

```
void UMoviePipeline::BeginExport()
```

[Разбор связанной реализации](symbols-0510.md#sym-509626)

Комментарий исходника

```
Called once when first moving to the Export state.
```

<a id="sym-511733"></a>

## UMoviePipeline::StartUnrealInsightsCapture

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 222 · prototype

```
void UMoviePipeline::StartUnrealInsightsCapture()
```

[Разбор связанной реализации](symbols-0510.md#sym-509660)

Комментарий исходника

```
Attempts to start an Unreal Insights capture to a file on disk adjacent to the movie output.
```

<a id="sym-511734"></a>

## UMoviePipeline::StopUnrealInsightsCapture

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 224 · prototype

```
void UMoviePipeline::StopUnrealInsightsCapture()
```

[Разбор связанной реализации](symbols-0510.md#sym-509661)

Комментарий исходника

```
Attempts to stop an already started Unreal Insights capture.
```

<a id="sym-511735"></a>

## UMoviePipeline::TickFinalizeOutputContainers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 231 · prototype

```
void UMoviePipeline::TickFinalizeOutputContainers(const bool bInForceFinish)
```

[Разбор связанной реализации](symbols-0510.md#sym-509628)

Комментарий исходника

```
Runs the per-tick logic when doing the Finalize state.

@param bInForceFinish		If true, this function will not return until all Output Containers say they have finalized.
```

<a id="sym-511736"></a>

## UMoviePipeline::TickPostFinalizeExport

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 238 · prototype

```
void UMoviePipeline::TickPostFinalizeExport(const bool bInForceFinish)
```

[Разбор связанной реализации](symbols-0510.md#sym-509630)

Комментарий исходника

```
Runs the per-tick logic when doing the Export state. This is spread over multiple ticks to allow non-blocking background 
processes (such as extra encoding).

@param bInForceFinish		If true, this function will not return until all exports say they have finished.
```

<a id="sym-511737"></a>

## UMoviePipeline::DebugFrameStepPreTick

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 241 · prototype

```
bool UMoviePipeline::DebugFrameStepPreTick()
```

[Разбор связанной реализации](symbols-0510.md#sym-509648)

Комментарий исходника

```
Return true if we should early out of the TickProducingFrames function. Decrements the remaining number of steps when false.
```

<a id="sym-511738"></a>

## UMoviePipeline::IsDebugFrameStepIdling

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 243 · prototype

```
bool UMoviePipeline::IsDebugFrameStepIdling() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509647)

Комментарий исходника

```
Returns true if we are idling because of debug frame stepping.
```

<a id="sym-511739"></a>

## UMoviePipeline::OnSequenceEvaluated

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 246 · prototype

```
void UMoviePipeline::OnSequenceEvaluated(const UMovieSceneSequencePlayer & Player,FFrameTime CurrentTime,FFrameTime PreviousTime)
```

[Разбор связанной реализации](symbols-0510.md#sym-509621)

Комментарий исходника

```
Debugging/Information. Don't hinge any logic on this as it will get called multiple times per frame in some cases.
```

<a id="sym-511740"></a>

## UMoviePipeline::InitializeShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 249 · prototype

```
void UMoviePipeline::InitializeShot(UMoviePipelineExecutorShot * InShot)
```

[Разбор связанной реализации](symbols-0510.md#sym-509638)

Комментарий исходника

```
Set up per-shot state for the specific shot, tearing down old state (if it exists)
```

<a id="sym-511741"></a>

## UMoviePipeline::TeardownShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 250 · prototype

```
void UMoviePipeline::TeardownShot(UMoviePipelineExecutorShot * InShot)
```

[Разбор связанной реализации](symbols-0510.md#sym-509641)

<a id="sym-511742"></a>

## UMoviePipeline::SetupRenderingPipelineForShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 253 · prototype

```
void UMoviePipeline::SetupRenderingPipelineForShot(UMoviePipelineExecutorShot * InShot)
```

[Разбор связанной реализации](symbols-0510.md#sym-509888)

Комментарий исходника

```
Initialize the rendering pipeline for the given shot. This should not get called if rendering work is still in progress for a previous shot.
```

<a id="sym-511743"></a>

## UMoviePipeline::TeardownRenderingPipelineForShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 255 · prototype

```
void UMoviePipeline::TeardownRenderingPipelineForShot(UMoviePipelineExecutorShot * InShot)
```

[Разбор связанной реализации](symbols-0510.md#sym-509889)

Комментарий исходника

```
Deinitialize the rendering pipeline for the given shot.
```

<a id="sym-511744"></a>

## UMoviePipeline::FlushAsyncEngineSystems

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 258 · prototype

```
void UMoviePipeline::FlushAsyncEngineSystems()
```

[Разбор связанной реализации](symbols-0510.md#sym-509896)

Комментарий исходника

```
Flush any async resources in the engine that need to be finalized before submitting anything to the GPU, ie: Streaming Levels and Shaders
```

<a id="sym-511745"></a>

## UMoviePipeline::PrintVerboseLogForFiles

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 261 · prototype

```
void UMoviePipeline::PrintVerboseLogForFiles(const TArray<FMoviePipelineShotOutputData> & InOutputData) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509659)

Комментарий исходника

```
If the log verbosity is high enough, prints out the files specified in the shot output data.
```

<a id="sym-511746"></a>

## UMoviePipeline::StartAudioRecording

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 264 · prototype

```
void UMoviePipeline::StartAudioRecording()
```

[Разбор связанной реализации](symbols-0510.md#sym-509675)

Комментарий исходника

```
Tell our submixes to start capturing the data they are generating. Should only be called once output frames are being produced.
```

<a id="sym-511747"></a>

## UMoviePipeline::StopAudioRecording

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 266 · prototype

```
void UMoviePipeline::StopAudioRecording()
```

[Разбор связанной реализации](symbols-0510.md#sym-509676)

Комментарий исходника

```
Tell our submixes to stop capturing the data, and then store a copy of it.
```

<a id="sym-511748"></a>

## UMoviePipeline::ProcessAudioTick

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 268 · prototype

```
void UMoviePipeline::ProcessAudioTick()
```

[Разбор связанной реализации](symbols-0510.md#sym-509677)

Комментарий исходника

```
Attempt to process the audio thread work. This is complicated by our non-linear time steps
```

<a id="sym-511749"></a>

## UMoviePipeline::SetupAudioRendering

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 269 · prototype

```
void UMoviePipeline::SetupAudioRendering()
```

[Разбор связанной реализации](symbols-0510.md#sym-509673)

<a id="sym-511750"></a>

## UMoviePipeline::TeardownAudioRendering

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 270 · prototype

```
void UMoviePipeline::TeardownAudioRendering()
```

[Разбор связанной реализации](symbols-0510.md#sym-509674)

<a id="sym-511751"></a>

## UMoviePipeline::RenderFrame

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 278 · prototype

```
void UMoviePipeline::RenderFrame()
```

[Разбор связанной реализации](symbols-0510.md#sym-509890)

Комментарий исходника

```
Renders the next frame in the Pipeline. This updates/ticks all scene view render states
and produces data. This may not result in an output frame due to multiple renders 
accumulating together to produce an output. frame.
Should not be called if we're idling (debug), not initialized yet, or finalizing/exporting.
```

<a id="sym-511752"></a>

## UMoviePipeline::ModifySequenceViaExtensions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 281 · prototype

```
void UMoviePipeline::ModifySequenceViaExtensions(ULevelSequence * InSequence)
```

[Разбор связанной реализации](symbols-0510.md#sym-509635)

Комментарий исходника

```
Allow any Settings to modify the (already duplicated) sequence. This allows inserting automatic pre-roll, etc.
```

<a id="sym-511753"></a>

## UMoviePipeline::SetProgressWidgetVisible

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 286 · prototype

```
void UMoviePipeline::SetProgressWidgetVisible(bool bVisible)
```

[Разбор связанной реализации](symbols-0510.md#sym-509656)

Комментарий исходника

```
Should the Progress UI be visible on the player's screen?
```

<a id="sym-511754"></a>

## UMoviePipeline::GetAllRenderPasses

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 289 · prototype

```
TArray<UMoviePipelineRenderPass * > UMoviePipeline::GetAllRenderPasses(const UMoviePipelineExecutorShot * InShot)
```

Комментарий исходника

```
Returns list of render passes for a given shot
```

<a id="sym-511755"></a>

## UMoviePipeline::RestoreTargetSequenceToOriginalState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 294 · prototype

```
void UMoviePipeline::RestoreTargetSequenceToOriginalState()
```

[Разбор связанной реализации](symbols-0510.md#sym-509614)

Комментарий исходника

```
Iterates through the changes we've made to a shot and applies the original settings.
```

<a id="sym-511756"></a>

## UMoviePipeline::InitializeLevelSequenceActor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 297 · prototype

```
void UMoviePipeline::InitializeLevelSequenceActor()
```

[Разбор связанной реализации](symbols-0510.md#sym-509636)

Комментарий исходника

```
Initialize a new Level Sequence Actor to evaluate our target sequence. Disables any existing Level Sequences pointed at our original sequence.
```

<a id="sym-511757"></a>

## UMoviePipeline::BuildShotListFromSequence

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 300 · prototype

```
void UMoviePipeline::BuildShotListFromSequence()
```

[Разбор связанной реализации](symbols-0510.md#sym-509637)

Комментарий исходника

```
This builds the shot list from the target sequence, and expands Playback Bounds to cover any future evaluation we may need.
```

<a id="sym-511758"></a>

## UMoviePipeline::SetSoloShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 306 · prototype

```
void UMoviePipeline::SetSoloShot(UMoviePipelineExecutorShot * InShot)
```

[Разбор связанной реализации](symbols-0510.md#sym-509645)

Комментарий исходника

```
Modifies the TargetSequence to ensure that only the specified Shot has it's associated Cinematic Shot Section enabled.
This way when Handle Frames are enabled and the sections are expanded, we don't end up evaluating the previous shot.
```

<a id="sym-511759"></a>

## UMoviePipeline::ExpandShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 309 · prototype

```
void UMoviePipeline::ExpandShot(UMoviePipelineExecutorShot * InShot,const int32 InNumHandleFrames,const bool bIsPrePass)
```

[Разбор связанной реализации](symbols-0510.md#sym-509646)

Комментарий исходника

```
Expands the specified shot (and contained camera cuts)'s ranges for the given settings.
```

<a id="sym-511760"></a>

## UMoviePipeline::CalculateShotFrameMetrics

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 312 · prototype

```
MoviePipeline::FFrameConstantMetrics UMoviePipeline::CalculateShotFrameMetrics(const UMoviePipelineExecutorShot * InShot) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509651)

Комментарий исходника

```
Calculates lots of useful numbers used in timing based off of the current shot. These are constant for a given shot.
```

<a id="sym-511761"></a>

## UMoviePipeline::CalculateFrameNumbersForOutputState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 315 · prototype

```
void UMoviePipeline::CalculateFrameNumbersForOutputState(const MoviePipeline::FFrameConstantMetrics & InFrameMetrics,const UMoviePipelineExecutorShot * InCameraCut,FMoviePipelineFrameOutputState & InOutOutputState) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509933)

Комментарий исходника

```
It can be useful to know where the data we're generating was relative to the original Timeline, so this calculates that.
```

<a id="sym-511762"></a>

## UMoviePipeline::TransitionToState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 318 · prototype

```
void UMoviePipeline::TransitionToState(const EMovieRenderPipelineState InNewState)
```

[Разбор связанной реализации](symbols-0510.md#sym-509617)

Комментарий исходника

```
Handles transitioning between states, preventing reentrancy. Normal state flow should be respected, does not handle arbitrary x to y transitions.
```

<a id="sym-511763"></a>

## UMoviePipelineCustomTimeStep::Initialize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 460 · function

```
bool UMoviePipelineCustomTimeStep::Initialize(UEngine * InEngine)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 460–460

```
460 Возвращает true
```

<a id="sym-511764"></a>

## UMoviePipelineCustomTimeStep::Shutdown

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 461 · function

```
void UMoviePipelineCustomTimeStep::Shutdown(UEngine * InEngine)
```

AST · строки 461–461

```
461 Пустое тело функции.
```

<a id="sym-511765"></a>

## UMoviePipelineCustomTimeStep::UpdateTimeStep

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 462 · prototype

```
bool UMoviePipelineCustomTimeStep::UpdateTimeStep(UEngine * InEngine)
```

[Разбор связанной реализации](symbols-0510.md#sym-509631)

<a id="sym-511766"></a>

## UMoviePipelineCustomTimeStep::GetSynchronizationState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 463 · function

```
ECustomTimeStepSynchronizationState UMoviePipelineCustomTimeStep::GetSynchronizationState() const
```

AST · строки 463–463

```
463 Возвращает ECustomTimeStepSynchronizationState::Synchronized
```

<a id="sym-511767"></a>

## UMoviePipelineCustomTimeStep::SetCachedFrameTiming

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 466 · prototype

```
void UMoviePipelineCustomTimeStep::SetCachedFrameTiming(const MoviePipeline::FFrameTimeStepCache & InTimeCache)
```

[Разбор связанной реализации](symbols-0510.md#sym-509634)

<a id="sym-511768"></a>

## UMoviePipelineCustomTimeStep::CacheWorldSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 469 · prototype

```
void UMoviePipelineCustomTimeStep::CacheWorldSettings()
```

[Разбор связанной реализации](symbols-0510.md#sym-509632)

Комментарий исходника

```
Cache and Restore some of the World Settings settings, as rendering with MRQ in a runtime world needs to restore any changes made to World Settings.
```

<a id="sym-511769"></a>

## UMoviePipelineCustomTimeStep::RestoreCachedWorldSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 470 · prototype

```
void UMoviePipelineCustomTimeStep::RestoreCachedWorldSettings()
```

[Разбор связанной реализации](symbols-0510.md#sym-509633)

<a id="sym-511770"></a>

## FMoviePipelineTimeController::OnRequestCurrentTime

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 482 · prototype

```
FFrameTime FMoviePipelineTimeController::OnRequestCurrentTime(const FQualifiedFrameTime & InCurrentTime,float InPlayRate)
```

[Разбор связанной реализации](symbols-0510.md#sym-509650)

<a id="sym-511771"></a>

## FMoviePipelineTimeController::SetCachedFrameTiming

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipeline.h, строка 483 · function

```
void FMoviePipelineTimeController::SetCachedFrameTiming(const FQualifiedFrameTime & InTimeCache)
```

Выполняет присваивание TimeCache из InTimeCache. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 483–483

```
483 Записывает в TimeCache значение InTimeCache
```

<a id="sym-511772"></a>

## UMoviePipelineAntiAliasingSetting::UMoviePipelineAntiAliasingSetting

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineAntiAliasingSetting.h, строка 17 · function

```
UMoviePipelineAntiAliasingSetting::UMoviePipelineAntiAliasingSetting()
```

AST · строки 17–28

```
18 Инициализирует — : SpatialSampleCount(1) , TemporalSampleCount(1) , bOverrideAntiAliasing(false) , AntiAliasingMethod(EAntiAliasingMethod::AAM_None) , RenderWarmUpCount(32) , bUseCameraCutForWarmUp(false) , EngineWarmUpCount(0) , bRenderWarmUpFrames(false) , AccumulationGamma(1.f)
27 Пустое тело функции.
```

<a id="sym-511773"></a>

## UMoviePipelineAntiAliasingSetting::GetDisplayText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineAntiAliasingSetting.h, строка 31 · function

```
FText UMoviePipelineAntiAliasingSetting::GetDisplayText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "AntiAliasingSettingDisplayName", "Anti-aliasing". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает NSLOCTEXT("MovieRenderPipeline", "AntiAliasingSettingDisplayName", "Anti-aliasing")
```

<a id="sym-511774"></a>

## UMoviePipelineAntiAliasingSetting::IsValidOnShots

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineAntiAliasingSetting.h, строка 35 · function

```
bool UMoviePipelineAntiAliasingSetting::IsValidOnShots() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-511775"></a>

## UMoviePipelineAntiAliasingSetting::IsValidOnPrimary

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineAntiAliasingSetting.h, строка 36 · function

```
bool UMoviePipelineAntiAliasingSetting::IsValidOnPrimary() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-511776"></a>

## UMoviePipelineAntiAliasingSetting::ValidateStateImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineAntiAliasingSetting.h, строка 37 · prototype

```
UE_API void UMoviePipelineAntiAliasingSetting::ValidateStateImpl()
```

[Разбор связанной реализации](symbols-0510.md#sym-509668)

<a id="sym-511777"></a>

## UMoviePipelineAntiAliasingSetting::GetFormatArguments

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineAntiAliasingSetting.h, строка 38 · prototype

```
UE_API void UMoviePipelineAntiAliasingSetting::GetFormatArguments(FMoviePipelineFormatArgs & InOutFormatArgs) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509669)

<a id="sym-511778"></a>

## UMoviePipelineAntiAliasingSetting::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineAntiAliasingSetting.h, строка 39 · prototype

```
UE_API void UMoviePipelineAntiAliasingSetting::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509670)

<a id="sym-511779"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBase.h, строка 8 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FMoviePipelineWorkFinishedNative,FMoviePipelineOutputData)
```

Явное объявление · строки 8–8

```
Объявляет многоадресный делегат. Аргументы объявления — (FMoviePipelineWorkFinishedNative,FMoviePipelineOutputData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-511780"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBase.h, строка 9 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FMoviePipelineWorkFinished,FMoviePipelineOutputData,Results)
```

Явное объявление · строки 9–9

```
Объявляет многоадресный делегат. Аргументы объявления — (FMoviePipelineWorkFinished,FMoviePipelineOutputData,Results). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-511781"></a>

## UMoviePipelineBase::RequestShutdown

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBase.h, строка 28 · function

```
void UMoviePipelineBase::RequestShutdown(bool bIsError=false)
```

Передаёт управление RequestShutdownImpl с аргументами bIsError. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает RequestShutdownImpl(bIsError)
```

<a id="sym-511782"></a>

## UMoviePipelineBase::Shutdown

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBase.h, строка 43 · function

```
void UMoviePipelineBase::Shutdown(bool bIsError=false)
```

Передаёт управление ShutdownImpl с аргументами bIsError. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает ShutdownImpl(bIsError)
```

<a id="sym-511783"></a>

## UMoviePipelineBase::IsShutdownRequested

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBase.h, строка 52 · function

```
bool UMoviePipelineBase::IsShutdownRequested() const
```

Возвращает результат IsShutdownRequestedImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает IsShutdownRequestedImpl()
```

<a id="sym-511784"></a>

## UMoviePipelineBase::GetPipelineState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBase.h, строка 58 · function

```
EMovieRenderPipelineState UMoviePipelineBase::GetPipelineState() const
```

Возвращает результат GetPipelineStateImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает GetPipelineStateImpl()
```

<a id="sym-511785"></a>

## UMoviePipelineBase::OnMoviePipelineWorkFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBase.h, строка 71 · function

```
FMoviePipelineWorkFinishedNative & UMoviePipelineBase::OnMoviePipelineWorkFinished()
```

Возвращает результат OnMoviePipelineWorkFinishedImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 71–71

```
71 Возвращает OnMoviePipelineWorkFinishedImpl()
```

<a id="sym-511786"></a>

## UMoviePipelineBase::OnMoviePipelineShotWorkFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBase.h, строка 79 · function

```
FMoviePipelineWorkFinishedNative & UMoviePipelineBase::OnMoviePipelineShotWorkFinished()
```

Возвращает результат OnMoviePipelineShotWorkFinishedImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 79–79

```
79 Возвращает OnMoviePipelineShotWorkFinishedImpl()
```

<a id="sym-511787"></a>

## UMoviePipelineBase::RequestShutdownImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBase.h, строка 107 · function

```
void UMoviePipelineBase::RequestShutdownImpl(bool bIsError)
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-511788"></a>

## UMoviePipelineBase::ShutdownImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBase.h, строка 108 · function

```
void UMoviePipelineBase::ShutdownImpl(bool bIsError)
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-511789"></a>

## UMoviePipelineBase::IsShutdownRequestedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBase.h, строка 109 · function

```
bool UMoviePipelineBase::IsShutdownRequestedImpl() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 109–109

```
109 Возвращает false
```

<a id="sym-511790"></a>

## UMoviePipelineBase::GetPipelineStateImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBase.h, строка 110 · function

```
EMovieRenderPipelineState UMoviePipelineBase::GetPipelineStateImpl() const
```

AST · строки 110–110

```
110 Возвращает EMovieRenderPipelineState::Uninitialized
```

<a id="sym-511791"></a>

## UMoviePipelineBase::OnMoviePipelineWorkFinishedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBase.h, строка 111 · function

```
FMoviePipelineWorkFinishedNative & UMoviePipelineBase::OnMoviePipelineWorkFinishedImpl()
```

Границы Ctags · строки 111–111

```
111 Возвращает OnMoviePipelineWorkFinishedDelegateNative
```

<a id="sym-511792"></a>

## UMoviePipelineBase::OnMoviePipelineShotWorkFinishedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBase.h, строка 112 · function

```
FMoviePipelineWorkFinishedNative & UMoviePipelineBase::OnMoviePipelineShotWorkFinishedImpl()
```

Границы Ctags · строки 112–112

```
112 Возвращает OnMoviePipelineShotWorkFinishedDelegateNative
```

<a id="sym-511793"></a>

## UMoviePipelineBase::IsPostShotCallbackNeeded

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBase.h, строка 113 · function

```
bool UMoviePipelineBase::IsPostShotCallbackNeeded() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 113–113

```
113 Возвращает false
```

<a id="sym-511794"></a>

## UMoviePipelineBasicConfig::UMoviePipelineBasicConfig

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBasicConfig.h, строка 37 · prototype

```
UE_API UMoviePipelineBasicConfig::UMoviePipelineBasicConfig()
```

[Разбор связанной реализации](symbols-0510.md#sym-509681)

<a id="sym-511795"></a>

## UMoviePipelineBasicConfig::MergeOverrides

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBasicConfig.h, строка 43 · prototype

```
UE_API void UMoviePipelineBasicConfig::MergeOverrides(const UMoviePipelineBasicConfig * InShotOverrides,UMoviePipelineBasicConfig & OutMerged) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509685)

Комментарий исходника

```
Merge a shot's basic config with this config, providing the result in "OutMerged".
For each bOverride_* that is true within InShotOverrides, use the shot's value; otherwise, use the value from this config.
```

<a id="sym-511796"></a>

## UMoviePipelineBasicConfig::GenerateGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBasicConfig.h, строка 49 · prototype

```
UE_API UMovieGraphConfig * UMoviePipelineBasicConfig::GenerateGraph(UMoviePipelineBasicConfig * InConfig,UObject * InOuter)
```

[Разбор связанной реализации](symbols-0510.md#sym-509686)

Комментарий исходника

```
Generate a UMovieGraphConfig from this config (or a merged config).
Note that EnforceInvariants() will be called on InConfig to ensure the generated graph is valid.
```

<a id="sym-511797"></a>

## UMoviePipelineBasicConfig::HasAnyOverrides

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBasicConfig.h, строка 54 · prototype

```
UE_API bool UMoviePipelineBasicConfig::HasAnyOverrides() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509682)

Комментарий исходника

```
Returns true if at least one bOverride_* flag is set on this config.
```

<a id="sym-511798"></a>

## UMoviePipelineBasicConfig::EnforceInvariants

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBasicConfig.h, строка 61 · prototype

```
UE_API void UMoviePipelineBasicConfig::EnforceInvariants()
```

[Разбор связанной реализации](symbols-0510.md#sym-509683)

Комментарий исходника

```
Enforce minimum-valid-state invariants:
  - At least one renderer (Deferred or Path Traced) must be enabled; if neither is, Deferred is re-enabled.
  - EnabledOutputTypes must be non-empty; if it is, PNG is restored as the default.
```

<a id="sym-511799"></a>

## UMoviePipelineBasicConfig::PostEditChangeProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBasicConfig.h, строка 64 · prototype

```
UE_API void UMoviePipelineBasicConfig::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0510.md#sym-509684)

<a id="sym-511800"></a>

## UMoviePipelineBasicConfig::SaveAsDefault

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBasicConfig.h, строка 67 · prototype

```
UE_API void UMoviePipelineBasicConfig::SaveAsDefault(const UMoviePipelineBasicConfig * InConfig)
```

[Разбор связанной реализации](symbols-0510.md#sym-509690)

Комментарий исходника

```
Save InConfig as the user's default Basic config (persisted to a local uasset in the project).
```

<a id="sym-511801"></a>

## UMoviePipelineBasicConfig::GetSavedDefault

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBasicConfig.h, строка 71 · prototype

```
UE_API const UMoviePipelineBasicConfig * UMoviePipelineBasicConfig::GetSavedDefault()
```

[Разбор связанной реализации](symbols-0510.md#sym-509689)

Комментарий исходника

```
Return the user's saved default Basic config, or nullptr if none exists.
```

<a id="sym-511802"></a>

## UMoviePipelineBlueprintLibrary::DuplicateSequence

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 41 · prototype

```
UE_API UMovieSceneSequence * UMoviePipelineBlueprintLibrary::DuplicateSequence(UObject * Outer,UMovieSceneSequence * InSequence)
```

[Разбор связанной реализации](symbols-0510.md#sym-509700)

Комментарий исходника

```
Duplicates the specified sequence using a medium depth copy. Standard duplication will only duplicate
the top level Sequence (since shots and sub-sequences are other standalone assets) so this function
recursively duplicates the given sequence, shot and subsequence and then fixes up the references to
point to newly duplicated sequences.

Use at your own risk. Some features may not work when duplicated (complex object binding arrangements,
blueprint GetSequenceBinding nodes, etc.) but can be useful when wanting to create a bunch of variations
with minor differences (such as swapping out an actor, track, etc.)

This does not duplicate any assets that the sequence points to outside of Shots/Subsequences.

@param	Outer		- The Outer of the newly duplicated object. Leave null for TransientPackage();
@param	InSequence	- The sequence to recursively duplicate.
@return				- The duplicated sequence, or null if no sequence was provided to duplicate.
```

<a id="sym-511803"></a>

## UMoviePipelineBlueprintLibrary::ResolveFilenameFormatArguments

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 53 · prototype

```
UE_API void UMoviePipelineBlueprintLibrary::ResolveFilenameFormatArguments(const FString & InFormatString,const FMoviePipelineFilenameResolveParams & InParams,FString & OutFinalPath,FMoviePipelineFormatArgs & OutMergedFormatArgs)
```

[Разбор связанной реализации](symbols-0510.md#sym-509727)

Комментарий исходника

```
Resolves the provided InFormatString by converting {format_strings} into settings provided by the primary config.
@param	InFormatString		A format string (in the form of "{format_key1}_{format_key2}") to resolve.
@param	InParams			The parameters to resolve the format string with. See FMoviePipelineFilenameResolveParams properties for details. 
							Expected that you fill out all of the parameters so that they can be used to resolve strings, otherwise default
							values may be used.
@param	OutFinalPath		The final filepath based on a combination of the format string and the Resolve Params.
@return	OutMergedFormatArgs	A merged set of Key/Value pairs for both Filename Arguments and Metadata that merges all the sources.
```

<a id="sym-511804"></a>

## UMoviePipelineBlueprintLibrary::GetEstimatedTimeRemaining

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 66 · prototype

```
UE_API bool UMoviePipelineBlueprintLibrary::GetEstimatedTimeRemaining(const UMoviePipeline * InPipeline,FTimespan & OutEstimate)
```

[Разбор связанной реализации](symbols-0510.md#sym-509701)

Комментарий исходника

```
Get the estimated amount of time remaining for the current pipeline. Based on looking at the total
amount of samples to render vs. how many have been completed so far. Inaccurate when Time Dilation
is used, and gets more accurate over the course of the render.

@param	InPipeline	The pipeline to get the time estimate from.
@param	OutEstimate	The resulting estimate, or FTimespan() if estimate is not valid.
@return				True if a valid estimate can be calculated, or false if it is not ready yet (ie: not enough samples rendered)
```

<a id="sym-511805"></a>

## UMoviePipelineBlueprintLibrary::GetJobInitializationTime

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 69 · prototype

```
UE_API FDateTime UMoviePipelineBlueprintLibrary::GetJobInitializationTime(const UMoviePipeline * InMoviePipeline)
```

[Разбор связанной реализации](symbols-0510.md#sym-509697)

<a id="sym-511806"></a>

## UMoviePipelineBlueprintLibrary::GetPipelineState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 78 · prototype

```
UE_API EMovieRenderPipelineState UMoviePipelineBlueprintLibrary::GetPipelineState(const UMoviePipeline * InPipeline)
```

[Разбор связанной реализации](symbols-0510.md#sym-509691)

Комментарий исходника

```
Get the current state of the specified Pipeline. See EMovieRenderPipelineState for more detail about each state.

@param	InPipeline	The pipeline to get the state for.
@return				Current State.
```

<a id="sym-511807"></a>

## UMoviePipelineBlueprintLibrary::GetCurrentSegmentState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 81 · prototype

```
UE_API EMovieRenderShotState UMoviePipelineBlueprintLibrary::GetCurrentSegmentState(UMoviePipeline * InMoviePipeline)
```

[Разбор связанной реализации](symbols-0510.md#sym-509692)

<a id="sym-511808"></a>

## UMoviePipelineBlueprintLibrary::GetJobName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 84 · prototype

```
UE_API FText UMoviePipelineBlueprintLibrary::GetJobName(UMoviePipeline * InMoviePipeline)
```

[Разбор связанной реализации](symbols-0510.md#sym-509693)

<a id="sym-511809"></a>

## UMoviePipelineBlueprintLibrary::GetJobAuthor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 87 · prototype

```
UE_API FText UMoviePipelineBlueprintLibrary::GetJobAuthor(UMoviePipeline * InMoviePipeline)
```

[Разбор связанной реализации](symbols-0510.md#sym-509694)

<a id="sym-511810"></a>

## UMoviePipelineBlueprintLibrary::GetOverallOutputFrames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 91 · prototype

```
UE_API void UMoviePipelineBlueprintLibrary::GetOverallOutputFrames(const UMoviePipeline * InMoviePipeline,int32 & OutCurrentIndex,int32 & OutTotalCount)
```

[Разбор связанной реализации](symbols-0510.md#sym-509695)

<a id="sym-511811"></a>

## UMoviePipelineBlueprintLibrary::GetCurrentSegmentName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 94 · prototype

```
UE_API void UMoviePipelineBlueprintLibrary::GetCurrentSegmentName(UMoviePipeline * InMoviePipeline,FText & OutOuterName,FText & OutInnerName)
```

[Разбор связанной реализации](symbols-0510.md#sym-509696)

<a id="sym-511812"></a>

## UMoviePipelineBlueprintLibrary::GetOverallSegmentCounts

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 97 · prototype

```
UE_API void UMoviePipelineBlueprintLibrary::GetOverallSegmentCounts(const UMoviePipeline * InMoviePipeline,int32 & OutCurrentIndex,int32 & OutTotalCount)
```

[Разбор связанной реализации](symbols-0510.md#sym-509699)

<a id="sym-511813"></a>

## UMoviePipelineBlueprintLibrary::GetCurrentSegmentWorkMetrics

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 100 · prototype

```
UE_API FMoviePipelineSegmentWorkMetrics UMoviePipelineBlueprintLibrary::GetCurrentSegmentWorkMetrics(const UMoviePipeline * InMoviePipeline)
```

[Разбор связанной реализации](symbols-0510.md#sym-509698)

<a id="sym-511814"></a>

## UMoviePipelineBlueprintLibrary::GetCompletionPercentage

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 104 · prototype

```
UE_API float UMoviePipelineBlueprintLibrary::GetCompletionPercentage(const UMoviePipeline * InPipeline)
```

[Разбор связанной реализации](symbols-0510.md#sym-509702)

Комментарий исходника

```
Gets the completion percent of the Pipeline in 0-1
```

<a id="sym-511815"></a>

## UMoviePipelineBlueprintLibrary::GetRootTimecode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 107 · prototype

```
UE_API FTimecode UMoviePipelineBlueprintLibrary::GetRootTimecode(const UMoviePipeline * InMoviePipeline)
```

[Разбор связанной реализации](symbols-0510.md#sym-509703)

<a id="sym-511816"></a>

## UMoviePipelineBlueprintLibrary::GetRootFrameNumber

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 110 · prototype

```
UE_API FFrameNumber UMoviePipelineBlueprintLibrary::GetRootFrameNumber(const UMoviePipeline * InMoviePipeline)
```

[Разбор связанной реализации](symbols-0510.md#sym-509704)

<a id="sym-511817"></a>

## UMoviePipelineBlueprintLibrary::GetCurrentShotTimecode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 113 · prototype

```
UE_API FTimecode UMoviePipelineBlueprintLibrary::GetCurrentShotTimecode(const UMoviePipeline * InMoviePipeline)
```

[Разбор связанной реализации](symbols-0510.md#sym-509705)

<a id="sym-511818"></a>

## UMoviePipelineBlueprintLibrary::GetCurrentShotFrameNumber

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 116 · prototype

```
UE_API FFrameNumber UMoviePipelineBlueprintLibrary::GetCurrentShotFrameNumber(const UMoviePipeline * InMoviePipeline)
```

[Разбор связанной реализации](symbols-0510.md#sym-509706)

<a id="sym-511819"></a>

## UMoviePipelineBlueprintLibrary::GetCurrentFocusDistance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 119 · prototype

```
UE_API float UMoviePipelineBlueprintLibrary::GetCurrentFocusDistance(const UMoviePipeline * InMoviePipeline)
```

[Разбор связанной реализации](symbols-0510.md#sym-509707)

<a id="sym-511820"></a>

## UMoviePipelineBlueprintLibrary::GetCurrentFocalLength

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 122 · prototype

```
UE_API float UMoviePipelineBlueprintLibrary::GetCurrentFocalLength(const UMoviePipeline * InMoviePipeline)
```

[Разбор связанной реализации](symbols-0510.md#sym-509708)

<a id="sym-511821"></a>

## UMoviePipelineBlueprintLibrary::GetCurrentAperture

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 125 · prototype

```
UE_API float UMoviePipelineBlueprintLibrary::GetCurrentAperture(const UMoviePipeline * InMoviePipeline)
```

[Разбор связанной реализации](symbols-0510.md#sym-509709)

<a id="sym-511822"></a>

## UMoviePipelineBlueprintLibrary::GetMapPackageName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 129 · prototype

```
UE_API FString UMoviePipelineBlueprintLibrary::GetMapPackageName(UMoviePipelineExecutorJob * InJob)
```

[Разбор связанной реализации](symbols-0510.md#sym-509710)

Комментарий исходника

```
Get the package name for the map in this job. The level travel command requires the package path and not the asset path.
```

<a id="sym-511823"></a>

## UMoviePipelineBlueprintLibrary::LoadManifestFileFromString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 133 · prototype

```
UE_API class UMoviePipelineQueue * UMoviePipelineBlueprintLibrary::LoadManifestFileFromString(const FString & InManifestFilePath)
```

[Разбор связанной реализации](symbols-0510.md#sym-509711)

Комментарий исходника

```
Loads the specified manifest file and converts it into an UMoviePipelineQueue. Use in combination with SaveQueueToManifestFile.
```

<a id="sym-511824"></a>

## UMoviePipelineBlueprintLibrary::UpdateJobShotListFromSequence

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 137 · prototype

```
UE_API void UMoviePipelineBlueprintLibrary::UpdateJobShotListFromSequence(ULevelSequence * InSequence,UMoviePipelineExecutorJob * InJob,bool & bShotsChanged)
```

[Разбор связанной реализации](symbols-0510.md#sym-509712)

Комментарий исходника

```
Scan the provided sequence in the job to see which camera cut sections we would try to render and update the job's shotlist.
```

<a id="sym-511825"></a>

## UMoviePipelineBlueprintLibrary::ResolveVersionNumber

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 141 · prototype

```
UE_API int32 UMoviePipelineBlueprintLibrary::ResolveVersionNumber(FMoviePipelineFilenameResolveParams InParams,bool bGetNextVersion=true)
```

[Разбор связанной реализации](symbols-0510.md#sym-509718)

Комментарий исходника

```
If version number is manually specified by the Job, returns that. Otherwise search the Output Directory for the highest version already existing (and increment it by one if bGetNextVersion is true).
```

<a id="sym-511826"></a>

## UMoviePipelineBlueprintLibrary::GetCurrentVersionNumber

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 150 · prototype

```
UE_API int32 UMoviePipelineBlueprintLibrary::GetCurrentVersionNumber(const UMoviePipeline * InMoviePipeline)
```

[Разбор связанной реализации](symbols-0510.md#sym-509719)

Комментарий исходника

```
Retrieves the cached version number calculated for the current shot, which depends on where the version token was used in the File Name Output
ie: If {version} comes before {shot_name} then all shots will use the same version number, but if it comes afterwards then each shot may
have a different version (which is the highest number found of that particular shot). This function should retrieve what is used in the
filename writing step either way.
```

<a id="sym-511827"></a>

## UMoviePipelineBlueprintLibrary::GetEffectiveOutputResolution

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 155 · prototype

```
UE_API FIntPoint UMoviePipelineBlueprintLibrary::GetEffectiveOutputResolution(UMoviePipelinePrimaryConfig * InPrimaryConfig,UMoviePipelineExecutorShot * InPipelineExecutorShot,float DefaultOverscan=0.0f)
```

[Разбор связанной реализации](symbols-0510.md#sym-509720)

Комментарий исходника

```
In case of Overscan percentage being higher than 0 we render additional pixels. This function returns the resolution with overscan taken into account.
```

<a id="sym-511828"></a>

## UMoviePipelineBlueprintLibrary::GetDesiredOutputResolution

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 163 · prototype

```
UE_API FIntPoint UMoviePipelineBlueprintLibrary::GetDesiredOutputResolution(const UMoviePipelinePrimaryConfig * InPrimaryConfig)
```

[Разбор связанной реализации](symbols-0510.md#sym-509721)

Комментарий исходника

```
Gets the desired output resolution for the movie render queue as specified by the user. Does not include overscan, tiling, or aspect ratio constraints,
and is the target resolution that the pipeline will generally output (e.g. when cropping overscan in non-EXR formats). Use GetOverscannedResolution or
GetBackbufferResolution to get resolutions that factor in overscan and tiling, respectively
```

<a id="sym-511829"></a>

## UMoviePipelineBlueprintLibrary::GetOverscannedResolution

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 167 · prototype

```
UE_API FIntPoint UMoviePipelineBlueprintLibrary::GetOverscannedResolution(const UMoviePipelinePrimaryConfig * InPrimaryConfig,const UMoviePipelineExecutorShot * InPipelineExecutorShot,float InDefaultOverscan=0.0f)
```

[Разбор связанной реализации](symbols-0510.md#sym-509722)

Комментарий исходника

```
Gets the overscanned resolution, which is the target output resolution scaled by any configured overscan amount
```

<a id="sym-511830"></a>

## UMoviePipelineBlueprintLibrary::GetBackbufferResolution

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 171 · prototype

```
UE_API FIntPoint UMoviePipelineBlueprintLibrary::GetBackbufferResolution(const UMoviePipelinePrimaryConfig * InPrimaryConfig,const UMoviePipelineExecutorShot * InPipelineExecutorShot,float InDefaultOverscan=0.0f)
```

[Разбор связанной реализации](symbols-0510.md#sym-509723)

Комментарий исходника

```
Gets the resolution that will be used by the engine when rendering a frame. Includes overscan and tiling
```

<a id="sym-511831"></a>

## UMoviePipelineBlueprintLibrary::GetOverscanCropRectangle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 181 · prototype

```
UE_API FIntRect UMoviePipelineBlueprintLibrary::GetOverscanCropRectangle(const UMoviePipelinePrimaryConfig * InPrimaryConfig,const UMoviePipelineExecutorShot * InPipelineExecutorShot,float DefaultOverscan=0.0f)
```

[Разбор связанной реализации](symbols-0510.md#sym-509724)

Комментарий исходника

```
Gets a rectangle that will crop out any overscan applied to the scene. If there is no overscan, the rectangle returned will match the backbuffer rectangle
@param InPrimaryConfig			- The pipeline configuration that will provide context for resolving the resolution
@param InPipelineExecutorShot	- The shot that is being generated by the pipeline
@param DefaultOverscan			- The default overscan to use if there are no camera settings that provide an overscan override value, from 0.0 to 1.0
@return							- The crop rectangle, which will have a resolution matching the requested output resolution
```

<a id="sym-511832"></a>

## UMoviePipelineBlueprintLibrary::FindOrGetDefaultSettingForShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 185 · prototype

```
UE_API UMoviePipelineSetting * UMoviePipelineBlueprintLibrary::FindOrGetDefaultSettingForShot(TSubclassOf<UMoviePipelineSetting> InSettingType,const UMoviePipelinePrimaryConfig * InPrimaryConfig,const UMoviePipelineExecutorShot * InShot)
```

[Разбор связанной реализации](symbols-0510.md#sym-509726)

Комментарий исходника

```
Allows access to a setting of provided type for specific shot.
```

<a id="sym-511833"></a>

## UMoviePipelineBlueprintLibrary::GetCurrentSequence

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 188 · prototype

```
UE_API ULevelSequence * UMoviePipelineBlueprintLibrary::GetCurrentSequence(const UMoviePipeline * InMoviePipeline)
```

[Разбор связанной реализации](symbols-0510.md#sym-509728)

<a id="sym-511834"></a>

## UMoviePipelineBlueprintLibrary::GetCurrentExecutorShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 191 · prototype

```
UE_API UMoviePipelineExecutorShot * UMoviePipelineBlueprintLibrary::GetCurrentExecutorShot(const UMoviePipeline * InMoviePipeline)
```

[Разбор связанной реализации](symbols-0510.md#sym-509729)

<a id="sym-511835"></a>

## UMoviePipelineBlueprintLibrary::GetMoviePipelineEngineChangelistLabel

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 195 · prototype

```
UE_API FText UMoviePipelineBlueprintLibrary::GetMoviePipelineEngineChangelistLabel(const UMoviePipeline * InMoviePipeline)
```

[Разбор связанной реализации](symbols-0510.md#sym-509730)

Комментарий исходника

```
Get a string to represent the Changelist Number for the burn in. This can be driven by a Modular Feature if you want to permanently replace it with different information.
```

<a id="sym-511836"></a>

## UMoviePipelineBlueprintLibrary::Utility_GetCurrentCineCamera

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineBlueprintLibrary.h, строка 203 · prototype

```
UE_API UCineCameraComponent * UMoviePipelineBlueprintLibrary::Utility_GetCurrentCineCamera(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0510.md#sym-509725)

Комментарий исходника

```
Get the current cine camera in use, or nullptr if there is none.
```

<a id="sym-511837"></a>

## UMoviePipelineCameraSetting::UMoviePipelineCameraSetting

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineCameraSetting.h, строка 16 · function

```
UMoviePipelineCameraSetting::UMoviePipelineCameraSetting()
```

AST · строки 16–18

```
17 Инициализирует — : ShutterTiming(EMoviePipelineShutterTiming::FrameCenter)
18 Пустое тело функции.
```

<a id="sym-511838"></a>

## UMoviePipelineCameraSetting::GetDisplayText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineCameraSetting.h, строка 22 · function

```
FText UMoviePipelineCameraSetting::GetDisplayText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "CameraSettingDisplayName", "Camera". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает NSLOCTEXT("MovieRenderPipeline", "CameraSettingDisplayName", "Camera")
```

<a id="sym-511839"></a>

## UMoviePipelineCameraSetting::IsValidOnShots

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineCameraSetting.h, строка 25 · function

```
bool UMoviePipelineCameraSetting::IsValidOnShots() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-511840"></a>

## UMoviePipelineCameraSetting::IsValidOnPrimary

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineCameraSetting.h, строка 26 · function

```
bool UMoviePipelineCameraSetting::IsValidOnPrimary() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-511841"></a>

## UMoviePipelineCameraSetting::GetFormatArguments

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineCameraSetting.h, строка 28 · prototype

```
UE_API void UMoviePipelineCameraSetting::GetFormatArguments(FMoviePipelineFormatArgs & InOutFormatArgs) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509731)

<a id="sym-511842"></a>

## UMoviePipelineCameraSetting::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineCameraSetting.h, строка 29 · prototype

```
UE_API void UMoviePipelineCameraSetting::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509732)

<a id="sym-511843"></a>

## UMoviePipelineColorSetting::UMoviePipelineColorSetting

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineColorSetting.h, строка 18 · prototype

```
UE_API UMoviePipelineColorSetting::UMoviePipelineColorSetting()
```

[Разбор связанной реализации](symbols-0510.md#sym-509733)

<a id="sym-511844"></a>

## UMoviePipelineColorSetting::GetDisplayText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineColorSetting.h, строка 21 · function

```
FText UMoviePipelineColorSetting::GetDisplayText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "ColorSetting", "Color Output". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает NSLOCTEXT("MovieRenderPipeline", "ColorSetting", "Color Output")
```

<a id="sym-511845"></a>

## UMoviePipelineColorSetting::CanEditChange

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineColorSetting.h, строка 22 · prototype

```
UE_API bool UMoviePipelineColorSetting::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509734)

<a id="sym-511846"></a>

## UMoviePipelineColorSetting::IsValidOnShots

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineColorSetting.h, строка 24 · function

```
bool UMoviePipelineColorSetting::IsValidOnShots() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-511847"></a>

## UMoviePipelineColorSetting::IsValidOnPrimary

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineColorSetting.h, строка 25 · function

```
bool UMoviePipelineColorSetting::IsValidOnPrimary() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-511848"></a>

## UMoviePipelineCommandLineEncoder::UMoviePipelineCommandLineEncoder

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineCommandLineEncoder.h, строка 32 · prototype

```
UE_API UMoviePipelineCommandLineEncoder::UMoviePipelineCommandLineEncoder()
```

[Разбор связанной реализации](symbols-0510.md#sym-509737)

<a id="sym-511849"></a>

## UMoviePipelineCommandLineEncoder::StartEncodingProcess

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineCommandLineEncoder.h, строка 33 · prototype

```
UE_API void UMoviePipelineCommandLineEncoder::StartEncodingProcess(TArray<FMoviePipelineShotOutputData> & InOutData,const bool bInIsShotEncode)
```

[Разбор связанной реализации](symbols-0510.md#sym-509740)

<a id="sym-511850"></a>

## UMoviePipelineCommandLineEncoder::GetDisplayText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineCommandLineEncoder.h, строка 36 · function

```
FText UMoviePipelineCommandLineEncoder::GetDisplayText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "CommandLineEncode_DisplayText", "Command Line Encoder". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает NSLOCTEXT("MovieRenderPipeline", "CommandLineEncode_DisplayText", "Command Line Encoder")
```

<a id="sym-511851"></a>

## UMoviePipelineCommandLineEncoder::GetCategoryText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineCommandLineEncoder.h, строка 37 · function

```
FText UMoviePipelineCommandLineEncoder::GetCategoryText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "ExportsCategoryName_Text", "Exports". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает NSLOCTEXT("MovieRenderPipeline", "ExportsCategoryName_Text", "Exports")
```

<a id="sym-511852"></a>

## UMoviePipelineCommandLineEncoder::CanBeDisabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineCommandLineEncoder.h, строка 38 · function

```
bool UMoviePipelineCommandLineEncoder::CanBeDisabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-511853"></a>

## UMoviePipelineCommandLineEncoder::SetupForPipelineImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineCommandLineEncoder.h, строка 40 · prototype

```
UE_API void UMoviePipelineCommandLineEncoder::SetupForPipelineImpl(UMoviePipeline * InPipeline)
```

[Разбор связанной реализации](symbols-0510.md#sym-509744)

<a id="sym-511854"></a>

## UMoviePipelineCommandLineEncoder::ValidateStateImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineCommandLineEncoder.h, строка 41 · prototype

```
UE_API void UMoviePipelineCommandLineEncoder::ValidateStateImpl()
```

[Разбор связанной реализации](symbols-0510.md#sym-509749)

<a id="sym-511855"></a>

## UMoviePipelineCommandLineEncoder::IsValidOnShots

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineCommandLineEncoder.h, строка 42 · function

```
bool UMoviePipelineCommandLineEncoder::IsValidOnShots() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–42

```
42 Возвращает false
```

<a id="sym-511856"></a>

## UMoviePipelineCommandLineEncoder::IsValidOnPrimary

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineCommandLineEncoder.h, строка 43 · function

```
bool UMoviePipelineCommandLineEncoder::IsValidOnPrimary() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-511857"></a>

## UMoviePipelineCommandLineEncoder::HasFinishedExportingImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineCommandLineEncoder.h, строка 44 · prototype

```
UE_API bool UMoviePipelineCommandLineEncoder::HasFinishedExportingImpl()
```

[Разбор связанной реализации](symbols-0510.md#sym-509738)

<a id="sym-511858"></a>

## UMoviePipelineCommandLineEncoder::BeginExportImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineCommandLineEncoder.h, строка 45 · prototype

```
UE_API void UMoviePipelineCommandLineEncoder::BeginExportImpl()
```

[Разбор связанной реализации](symbols-0510.md#sym-509739)

<a id="sym-511859"></a>

## UMoviePipelineCommandLineEncoder::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineCommandLineEncoder.h, строка 46 · prototype

```
UE_API void UMoviePipelineCommandLineEncoder::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509745)

<a id="sym-511860"></a>

## UMoviePipelineCommandLineEncoder::NeedsPerShotFlushing

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineCommandLineEncoder.h, строка 49 · prototype

```
UE_API bool UMoviePipelineCommandLineEncoder::NeedsPerShotFlushing() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509743)

<a id="sym-511861"></a>

## UMoviePipelineCommandLineEncoder::LaunchEncoder

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineCommandLineEncoder.h, строка 50 · prototype

```
UE_API void UMoviePipelineCommandLineEncoder::LaunchEncoder(const FEncoderParams & InParams)
```

[Разбор связанной реализации](symbols-0510.md#sym-509741)

<a id="sym-511862"></a>

## UMoviePipelineCommandLineEncoder::OnTick

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineCommandLineEncoder.h, строка 51 · prototype

```
UE_API void UMoviePipelineCommandLineEncoder::OnTick()
```

[Разбор связанной реализации](symbols-0510.md#sym-509742)

<a id="sym-511863"></a>

## UMoviePipelineCommandLineEncoder::GetQualitySettingString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineCommandLineEncoder.h, строка 52 · prototype

```
UE_API FString UMoviePipelineCommandLineEncoder::GetQualitySettingString() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509746)

<a id="sym-511864"></a>

## UMoviePipelineCommandLineEncoder::FActiveJob::FActiveJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineCommandLineEncoder.h, строка 87 · function

```
UMoviePipelineCommandLineEncoder::FActiveJob::FActiveJob()
```

AST · строки 87–90

```
88 Инициализирует — : ReadPipe(nullptr) , WritePipe(nullptr)
90 Пустое тело функции.
```

<a id="sym-511865"></a>

## UMoviePipelineCommandLineEncoderSettings::UMoviePipelineCommandLineEncoderSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineCommandLineEncoderSettings.h, строка 13 · function

```
UMoviePipelineCommandLineEncoderSettings::UMoviePipelineCommandLineEncoderSettings()
```

AST · строки 13–24

```
14 Инициализирует — : Super()
16 Записывает в CodecHelpText значение NSLOCTEXT("MovieRenderPipeline", "CommandLineEncode_HelpText", "Run 'MovieRenderPipeline.DumpCLIEncoderCodecs' in Console to see available codecs.")
17 Записывает в EncodeSettings_Low значение TEXT("-crf 28")
18 Записывает в EncodeSettings_Med значение TEXT("-crf 23")
19 Записывает в EncodeSettings_High значение TEXT("-crf 20")
20 Записывает в EncodeSettings_Epic значение TEXT("-crf 16")
21 Записывает в CommandLineFormat значение TEXT("-hide_banner -y -loglevel error {AdditionalLocalArgs} {VideoInputs} {AudioInputs} -acodec {AudioCodec} -vcodec {VideoCodec} {Quality} \"{OutputPath}\"")
22 Записывает в VideoInputStringFormat значение TEXT("-f concat -safe 0 -i \"{InputFile}\" -r {FrameRate}")
23 Записывает в AudioInputStringFormat значение TEXT("-f concat -safe 0 -i \"{InputFile}\"")
```

<a id="sym-511866"></a>

## UMoviePipelineCommandLineEncoderSettings::GetContainerName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineCommandLineEncoderSettings.h, строка 27 · function

```
FName UMoviePipelineCommandLineEncoderSettings::GetContainerName() const
```

Возвращает результат FName с аргументами "Project". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает FName("Project")
```

<a id="sym-511867"></a>

## UMoviePipelineCommandLineEncoderSettings::GetCategoryName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineCommandLineEncoderSettings.h, строка 29 · function

```
FName UMoviePipelineCommandLineEncoderSettings::GetCategoryName() const
```

Возвращает результат FName с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает FName("Plugins")
```

<a id="sym-511868"></a>

## UMoviePipelineConfigBase::UMoviePipelineConfigBase

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineConfigBase.h, строка 18 · function

```
UMoviePipelineConfigBase::UMoviePipelineConfigBase()
```

AST · строки 18–22

```
20 Записывает в SettingsSerialNumber значение -1
21 Записывает в DisplayName значение TEXT("Unsaved Config")
```

<a id="sym-511869"></a>

## UMoviePipelineConfigBase::PostRename

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineConfigBase.h, строка 24 · function

```
void UMoviePipelineConfigBase::PostRename(UObject * OldOuter,const FName OldName)
```

AST · строки 24–28

```
26 Записывает в DisplayName значение GetFName().ToString()
27 Вызывает Super::PostRename(OldOuter, OldName)
```

<a id="sym-511870"></a>

## UMoviePipelineConfigBase::PostDuplicate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineConfigBase.h, строка 30 · function

```
void UMoviePipelineConfigBase::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 30–34

```
32 Записывает в DisplayName значение GetFName().ToString()
33 Вызывает Super::PostDuplicate(bDuplicateForPIE)
```

<a id="sym-511871"></a>

## UMoviePipelineConfigBase::RemoveSetting

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineConfigBase.h, строка 39 · prototype

```
UE_API void UMoviePipelineConfigBase::RemoveSetting(UMoviePipelineSetting * InSetting)
```

[Разбор связанной реализации](symbols-0510.md#sym-509751)

Комментарий исходника

```
Removes the specific instance from our Setting list.
```

<a id="sym-511872"></a>

## UMoviePipelineConfigBase::CopyFrom

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineConfigBase.h, строка 43 · prototype

```
UE_API void UMoviePipelineConfigBase::CopyFrom(UMoviePipelineConfigBase * InConfig)
```

[Разбор связанной реализации](symbols-0510.md#sym-509752)

Комментарий исходника

```
Copy this configuration from another existing configuration.
```

<a id="sym-511873"></a>

## UMoviePipelineConfigBase::GetSettingsSerialNumber

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineConfigBase.h, строка 45 · function

```
int32 UMoviePipelineConfigBase::GetSettingsSerialNumber() const
```

AST · строки 45–45

```
45 Возвращает SettingsSerialNumber
```

<a id="sym-511874"></a>

## UMoviePipelineConfigBase::GetUserSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineConfigBase.h, строка 49 · function

```
TArray<UMoviePipelineSetting * > UMoviePipelineConfigBase::GetUserSettings() const
```

AST · строки 49–49

```
49 Возвращает Settings
```

<a id="sym-511875"></a>

## UMoviePipelineConfigBase::GetConfigOrigin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineConfigBase.h, строка 56 · function

```
UMoviePipelineConfigBase * UMoviePipelineConfigBase::GetConfigOrigin() const
```

Возвращает результат ConfigOrigin.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает ConfigOrigin.LoadSynchronous()
```

<a id="sym-511876"></a>

## UMoviePipelineConfigBase::SetConfigOrigin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineConfigBase.h, строка 62 · function

```
void UMoviePipelineConfigBase::SetConfigOrigin(UMoviePipelineConfigBase * InConfig)
```

Выполняет присваивание ConfigOrigin из InConfig. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–62

```
62 Записывает в ConfigOrigin значение InConfig
```

<a id="sym-511877"></a>

## UMoviePipelineConfigBase::FindSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineConfigBase.h, строка 66 · function

```
TArray<SettingType * > UMoviePipelineConfigBase::FindSettings(const bool bIncludeDisabledSettings=false) const
```

AST · строки 66–80

```
68 Объявляет — TArray<UMoviePipelineSetting*> AllSettings = GetUserSettings();
69 Объявляет — TArray<SettingType*> FoundSettings;
71 Перебор — for (UMoviePipelineSetting* Setting : AllSettings)
73   Если (Setting && Setting->IsA<SettingType>() && (Setting->IsEnabled() || bIncludeDisabledSettings))
75     Вызывает FoundSettings.Add(Cast<SettingType>(Setting))
79 Возвращает FoundSettings
```

<a id="sym-511878"></a>

## UMoviePipelineConfigBase::FindSetting

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineConfigBase.h, строка 83 · function

```
SettingType * UMoviePipelineConfigBase::FindSetting(const bool bIncludeDisabledSettings=false) const
```

AST · строки 83–86

```
85 Возвращает Cast<SettingType>(FindSettingByClass(SettingType::StaticClass(), bIncludeDisabledSettings))
```

<a id="sym-511879"></a>

## UMoviePipelineConfigBase::FindSettingsByClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineConfigBase.h, строка 96 · function

```
TArray<UMoviePipelineSetting * > UMoviePipelineConfigBase::FindSettingsByClass(TSubclassOf<UMoviePipelineSetting> InClass,const bool bIncludeDisabledSettings=false,const bool bExactMatch=false) const
```

AST · строки 96–115

```
98 Объявляет — TArray<UMoviePipelineSetting*> AllSettings = GetUserSettings();
99 Объявляет — TArray<UMoviePipelineSetting*> MatchingSettings;
100 Перебор — for (UMoviePipelineSetting* Setting : AllSettings)
102   Если (!Setting)
104     Переходит к следующей итерации — continue;
107   Объявляет — const bool IsTypeMatch = bExactMatch ? (InClass.Get() == Setting->GetClass()) : Setting->IsA(InClass.Get());
108   Если (IsTypeMatch && (Setting->IsEnabled() || bIncludeDisabledSettings))
110     Вызывает MatchingSettings.Add(Setting)
114 Возвращает MatchingSettings
```

<a id="sym-511880"></a>

## UMoviePipelineConfigBase::FindSettingByClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineConfigBase.h, строка 125 · function

```
UMoviePipelineSetting * UMoviePipelineConfigBase::FindSettingByClass(TSubclassOf<UMoviePipelineSetting> InClass,const bool bIncludeDisabledSettings=false,const bool bExactMatch=false) const
```

AST · строки 125–134

```
127 Объявляет — TArray<UMoviePipelineSetting*> AllInstances = FindSettingsByClass(InClass, bIncludeDisabledSettings, bExactMatch);
128 Если (AllInstances.Num() > 0)
130   Возвращает AllInstances[0]
133 Возвращает nullptr
```

<a id="sym-511881"></a>

## UMoviePipelineConfigBase::FindOrAddSettingByClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineConfigBase.h, строка 145 · function

```
UMoviePipelineSetting * UMoviePipelineConfigBase::FindOrAddSettingByClass(TSubclassOf<UMoviePipelineSetting> InClass,const bool bIncludeDisabledSettings=false,const bool bExactMatch=false)
```

AST · строки 145–168

```
147 Объявляет — UMoviePipelineSetting* Found = FindSettingByClass(InClass, bIncludeDisabledSettings, bExactMatch);
148 Если (!Found)
150   Вызывает Modify()
152   Записывает в Found значение NewObject<UMoviePipelineSetting>(this, InClass)
154   Если (CanSettingBeAdded(Found))
156     Вызывает Settings.Add(Found)
157     Вызывает OnSettingAdded(Found)
158     Операция — ++SettingsSerialNumber
160   Иначе
162     Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Setting %s is not compatible with this Config Type and was not added."), *InClass->GetName()), ELogVerbosity::Error)
163     Возвращает nullptr
167 Возвращает Found
```

<a id="sym-511882"></a>

## UMoviePipelineConfigBase::CanSettingBeAdded

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineConfigBase.h, строка 173 · prototype

```
bool UMoviePipelineConfigBase::CanSettingBeAdded(const UMoviePipelineSetting * InSetting) const
```

Явное объявление · строки 173–173

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-511883"></a>

## UMoviePipelineConfigBase::OnSettingAdded

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineConfigBase.h, строка 176 · function

```
void UMoviePipelineConfigBase::OnSettingAdded(UMoviePipelineSetting * InSetting)
```

Передаёт управление InSetting->ValidateState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 176–176

```
176 Вызывает InSetting->ValidateState()
```

<a id="sym-511884"></a>

## UMoviePipelineConfigBase::OnSettingRemoved

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineConfigBase.h, строка 177 · function

```
void UMoviePipelineConfigBase::OnSettingRemoved(UMoviePipelineSetting * InSetting)
```

AST · строки 177–177

```
177 Пустое тело функции.
```

<a id="sym-511885"></a>

## UMoviePipelineDebugSettings::UMoviePipelineDebugSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineDebugSettings.h, строка 16 · prototype

```
UE_API UMoviePipelineDebugSettings::UMoviePipelineDebugSettings()
```

[Разбор связанной реализации](symbols-0510.md#sym-509753)

<a id="sym-511886"></a>

## UMoviePipelineDebugSettings::GetDisplayText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineDebugSettings.h, строка 19 · function

```
FText UMoviePipelineDebugSettings::GetDisplayText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "DebugSettingDisplayName", "Debug Options". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает NSLOCTEXT("MovieRenderPipeline", "DebugSettingDisplayName", "Debug Options")
```

<a id="sym-511887"></a>

## UMoviePipelineDebugSettings::GetFooterText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineDebugSettings.h, строка 20 · prototype

```
UE_API FText UMoviePipelineDebugSettings::GetFooterText(UMoviePipelineExecutorJob * InJob) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509754)

<a id="sym-511888"></a>

## UMoviePipelineDebugSettings::CanBeDisabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineDebugSettings.h, строка 21 · function

```
bool UMoviePipelineDebugSettings::CanBeDisabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-511889"></a>

## UMoviePipelineDebugSettings::CanEditChange

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineDebugSettings.h, строка 22 · prototype

```
UE_API bool UMoviePipelineDebugSettings::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509755)

<a id="sym-511890"></a>

## UMoviePipelineDebugSettings::IsValidOnShots

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineDebugSettings.h, строка 24 · function

```
bool UMoviePipelineDebugSettings::IsValidOnShots() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-511891"></a>

## UMoviePipelineDebugSettings::IsValidOnPrimary

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineDebugSettings.h, строка 25 · function

```
bool UMoviePipelineDebugSettings::IsValidOnPrimary() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-511892"></a>

## UMoviePipelineDebugSettings::IsRenderDocEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineDebugSettings.h, строка 35 · function

```
bool UMoviePipelineDebugSettings::IsRenderDocEnabled() const
```

AST · строки 35–35

```
35 Возвращает bIsRenderDebugCaptureAvailable && bCaptureFramesWithRenderDoc
```

<a id="sym-511893"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 21 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnMoviePipelineExecutorFinishedNative,UMoviePipelineExecutorBase *,bool)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMoviePipelineExecutorFinishedNative,UMoviePipelineExecutorBase *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-511894"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 22 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnMoviePipelineExecutorFinished,UMoviePipelineExecutorBase *,PipelineExecutor,bool,bSuccess)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMoviePipelineExecutorFinished,UMoviePipelineExecutorBase *,PipelineExecutor,bool,bSuccess). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-511895"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 24 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnMoviePipelineExecutorErroredNative,UMoviePipelineExecutorBase *,UMoviePipeline *,bool,FText)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMoviePipelineExecutorErroredNative,UMoviePipelineExecutorBase *,UMoviePipeline *,bool,FText). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-511896"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_FourParams

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 25 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_FourParams(FOnMoviePipelineExecutorErrored,UMoviePipelineExecutorBase *,PipelineExecutor,UMoviePipeline *,PipelineWithError,bool,bIsFatal,FText,ErrorText)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMoviePipelineExecutorErrored,UMoviePipelineExecutorBase *,PipelineExecutor,UMoviePipeline *,PipelineWithError,bool,bIsFatal,FText,ErrorText). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:80  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name))
```

<a id="sym-511897"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 28 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FMoviePipelineSocketMessageRecieved,const FString &,Message)
```

Явное объявление · строки 28–28

```
Объявляет многоадресный делегат. Аргументы объявления — (FMoviePipelineSocketMessageRecieved,const FString &,Message). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-511898"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 31 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FMoviePipelineHttpResponseRecieved,int32,RequestIndex,int32,ResponseCode,const FString &,Message)
```

Явное объявление · строки 31–31

```
Объявляет многоадресный делегат. Аргументы объявления — (FMoviePipelineHttpResponseRecieved,int32,RequestIndex,int32,ResponseCode,const FString &,Message). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-511899"></a>

## UMoviePipelineExecutorBase::UMoviePipelineExecutorBase

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 50 · function

```
UMoviePipelineExecutorBase::UMoviePipelineExecutorBase()
```

AST · строки 50–62

```
51 Инициализирует — : bAnyJobHadFatalError(false) , PostRenderActionType(EMoviePipelinePostRenderActionType::DoNothing) , TargetPipelineClass(nullptr) , ExternalSocket(nullptr) , RecvMessageDataRemaining(0)
58 Если (!HasAnyFlags(RF_ArchetypeObject))
60   Вызывает FCoreDelegates::OnBeginFrame.AddUObject(this, &UMoviePipelineExecutorBase::OnBeginFrame)
```

<a id="sym-511900"></a>

## UMoviePipelineExecutorBase::Execute

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 78 · prototype

```
UE_API void UMoviePipelineExecutorBase::Execute(UMoviePipelineQueue * InPipelineQueue)
```

Явное объявление · строки 78–78

```
78 Событие UMoviePipelineExecutorBase::Execute допускает переопределение в Blueprint. Нативная точка реализации — Execute_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-511901"></a>

## UMoviePipelineExecutorBase::IsRendering

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 92 · prototype

```
UE_API bool UMoviePipelineExecutorBase::IsRendering() const
```

Явное объявление · строки 92–92

```
92 Событие UMoviePipelineExecutorBase::IsRendering допускает переопределение в Blueprint. Нативная точка реализации — IsRendering_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-511902"></a>

## UMoviePipelineExecutorBase::OnBeginFrame

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 105 · prototype

```
UE_API void UMoviePipelineExecutorBase::OnBeginFrame()
```

Явное объявление · строки 105–105

```
105 Событие UMoviePipelineExecutorBase::OnBeginFrame допускает переопределение в Blueprint. Нативная точка реализации — OnBeginFrame_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0510.md#sym-509763)

<a id="sym-511903"></a>

## UMoviePipelineExecutorBase::SetStatusMessage

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 121 · prototype

```
UE_API void UMoviePipelineExecutorBase::SetStatusMessage(const FString & InStatus)
```

Явное объявление · строки 121–121

```
121 Событие UMoviePipelineExecutorBase::SetStatusMessage допускает переопределение в Blueprint. Нативная точка реализации — SetStatusMessage_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0512.md#sym-511922)

<a id="sym-511904"></a>

## UMoviePipelineExecutorBase::GetStatusMessage

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 133 · prototype

```
UE_API FString UMoviePipelineExecutorBase::GetStatusMessage() const
```

Явное объявление · строки 133–133

```
133 Событие UMoviePipelineExecutorBase::GetStatusMessage допускает переопределение в Blueprint. Нативная точка реализации — GetStatusMessage_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0512.md#sym-511924)

<a id="sym-511905"></a>

## UMoviePipelineExecutorBase::SetStatusProgress

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 152 · prototype

```
UE_API void UMoviePipelineExecutorBase::SetStatusProgress(const float InProgress)
```

Явное объявление · строки 152–152

```
152 Событие UMoviePipelineExecutorBase::SetStatusProgress допускает переопределение в Blueprint. Нативная точка реализации — SetStatusProgress_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0512.md#sym-511923)

<a id="sym-511906"></a>

## UMoviePipelineExecutorBase::GetStatusProgress

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 164 · prototype

```
UE_API float UMoviePipelineExecutorBase::GetStatusProgress() const
```

Явное объявление · строки 164–164

```
164 Событие UMoviePipelineExecutorBase::GetStatusProgress допускает переопределение в Blueprint. Нативная точка реализации — GetStatusProgress_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0512.md#sym-511925)

<a id="sym-511907"></a>

## UMoviePipelineExecutorBase::CancelCurrentJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 170 · prototype

```
UE_API void UMoviePipelineExecutorBase::CancelCurrentJob()
```

Явное объявление · строки 170–170

```
170 Событие UMoviePipelineExecutorBase::CancelCurrentJob допускает переопределение в Blueprint. Нативная точка реализации — CancelCurrentJob_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-511908"></a>

## UMoviePipelineExecutorBase::CancelAllJobs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 176 · prototype

```
UE_API void UMoviePipelineExecutorBase::CancelAllJobs()
```

Явное объявление · строки 176–176

```
176 Событие UMoviePipelineExecutorBase::CancelAllJobs допускает переопределение в Blueprint. Нативная точка реализации — CancelAllJobs_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-511909"></a>

## UMoviePipelineExecutorBase::SetPostRenderAction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 187 · prototype

```
UE_API void UMoviePipelineExecutorBase::SetPostRenderAction(const EMoviePipelinePostRenderActionType PostRenderAction)
```

Явное объявление · строки 187–187

```
187 Событие UMoviePipelineExecutorBase::SetPostRenderAction допускает переопределение в Blueprint. Нативная точка реализации — SetPostRenderAction_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0510.md#sym-509764)

<a id="sym-511910"></a>

## UMoviePipelineExecutorBase::GetPostRenderAction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 198 · prototype

```
UE_API EMoviePipelinePostRenderActionType UMoviePipelineExecutorBase::GetPostRenderAction()
```

Явное объявление · строки 198–198

```
198 Событие UMoviePipelineExecutorBase::GetPostRenderAction допускает переопределение в Blueprint. Нативная точка реализации — GetPostRenderAction_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0512.md#sym-511929)

<a id="sym-511911"></a>

## UMoviePipelineExecutorBase::GetSupportsPostRenderActions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 212 · prototype

```
UE_API bool UMoviePipelineExecutorBase::GetSupportsPostRenderActions()
```

Явное объявление · строки 212–212

```
212 Событие UMoviePipelineExecutorBase::GetSupportsPostRenderActions допускает переопределение в Blueprint. Нативная точка реализации — GetSupportsPostRenderActions_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0512.md#sym-511930)

<a id="sym-511912"></a>

## UMoviePipelineExecutorBase::SetMoviePipelineClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 218 · function

```
void UMoviePipelineExecutorBase::SetMoviePipelineClass(UClass * InPipelineClass)
```

Выполняет присваивание TargetPipelineClass из InPipelineClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 218–221

```
220 Записывает в TargetPipelineClass значение InPipelineClass
```

<a id="sym-511913"></a>

## UMoviePipelineExecutorBase::OnExecutorFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 224 · function

```
FOnMoviePipelineExecutorFinishedNative & UMoviePipelineExecutorBase::OnExecutorFinished()
```

Границы Ctags · строки 224–227

```
226 Возвращает OnExecutorFinishedDelegateNative
```

<a id="sym-511914"></a>

## UMoviePipelineExecutorBase::OnExecutorErrored

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 229 · function

```
FOnMoviePipelineExecutorErroredNative & UMoviePipelineExecutorBase::OnExecutorErrored()
```

Границы Ctags · строки 229–232

```
231 Возвращает OnExecutorErroredDelegateNative
```

<a id="sym-511915"></a>

## UMoviePipelineExecutorBase::BeginDestroy

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 236 · function

```
void UMoviePipelineExecutorBase::BeginDestroy()
```

AST · строки 236–240

```
238 Вызывает DisconnectSocket()
239 Вызывает Super::BeginDestroy()
```

<a id="sym-511916"></a>

## UMoviePipelineExecutorBase::OnExecutorFinishedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 255 · function

```
void UMoviePipelineExecutorBase::OnExecutorFinishedImpl()
```

AST · строки 255–260

```
258 Вызывает OnExecutorFinishedDelegateNative.Broadcast(this, !bAnyJobHadFatalError)
259 Вызывает OnExecutorFinishedDelegate.Broadcast(this, !bAnyJobHadFatalError)
```

<a id="sym-511917"></a>

## UMoviePipelineExecutorBase::OnExecutorErroredImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 263 · function

```
void UMoviePipelineExecutorBase::OnExecutorErroredImpl(UMoviePipeline * ErroredPipeline,bool bFatal,FText ErrorReason)
```

AST · строки 263–273

```
265 Если (bFatal)
267   Записывает в bAnyJobHadFatalError значение true
271 Вызывает OnExecutorFinishedDelegateNative.Broadcast(this, !bAnyJobHadFatalError)
272 Вызывает OnExecutorFinishedDelegate.Broadcast(this, !bAnyJobHadFatalError)
```

<a id="sym-511918"></a>

## UMoviePipelineExecutorBase::IsAnyJobErrored

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 275 · function

```
bool UMoviePipelineExecutorBase::IsAnyJobErrored() const
```

AST · строки 275–275

```
275 Возвращает bAnyJobHadFatalError
```

<a id="sym-511919"></a>

## UMoviePipelineExecutorBase::Execute_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 278 · prototype

```
void UMoviePipelineExecutorBase::Execute_Implementation(UMoviePipelineQueue * InPipelineQueue)
```

Явное объявление · строки 278–278

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-511920"></a>

## UMoviePipelineExecutorBase::IsRendering_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 279 · prototype

```
bool UMoviePipelineExecutorBase::IsRendering_Implementation() const
```

Явное объявление · строки 279–279

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-511921"></a>

## UMoviePipelineExecutorBase::OnBeginFrame_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 280 · prototype

```
UE_API void UMoviePipelineExecutorBase::OnBeginFrame_Implementation()
```

[Разбор связанной реализации](symbols-0510.md#sym-509763)

<a id="sym-511922"></a>

## UMoviePipelineExecutorBase::SetStatusMessage_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 281 · function

```
void UMoviePipelineExecutorBase::SetStatusMessage_Implementation(const FString & InMessage)
```

Выполняет присваивание StatusMessage из InMessage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 281–281

```
281 Записывает в StatusMessage значение InMessage
```

<a id="sym-511923"></a>

## UMoviePipelineExecutorBase::SetStatusProgress_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 282 · function

```
void UMoviePipelineExecutorBase::SetStatusProgress_Implementation(const float InProgress)
```

Выполняет присваивание StatusProgress из InProgress. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 282–282

```
282 Записывает в StatusProgress значение InProgress
```

<a id="sym-511924"></a>

## UMoviePipelineExecutorBase::GetStatusMessage_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 283 · function

```
FString UMoviePipelineExecutorBase::GetStatusMessage_Implementation() const
```

AST · строки 283–283

```
283 Возвращает StatusMessage
```

<a id="sym-511925"></a>

## UMoviePipelineExecutorBase::GetStatusProgress_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 284 · function

```
float UMoviePipelineExecutorBase::GetStatusProgress_Implementation() const
```

AST · строки 284–284

```
284 Возвращает StatusProgress
```

<a id="sym-511926"></a>

## UMoviePipelineExecutorBase::CancelCurrentJob_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 285 · prototype

```
void UMoviePipelineExecutorBase::CancelCurrentJob_Implementation()
```

Явное объявление · строки 285–285

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-511927"></a>

## UMoviePipelineExecutorBase::CancelAllJobs_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 286 · prototype

```
void UMoviePipelineExecutorBase::CancelAllJobs_Implementation()
```

Явное объявление · строки 286–286

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-511928"></a>

## UMoviePipelineExecutorBase::SetPostRenderAction_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 287 · prototype

```
UE_API void UMoviePipelineExecutorBase::SetPostRenderAction_Implementation(const EMoviePipelinePostRenderActionType PostRenderAction)
```

[Разбор связанной реализации](symbols-0510.md#sym-509764)

<a id="sym-511929"></a>

## UMoviePipelineExecutorBase::GetPostRenderAction_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 288 · function

```
EMoviePipelinePostRenderActionType UMoviePipelineExecutorBase::GetPostRenderAction_Implementation()
```

AST · строки 288–288

```
288 Возвращает PostRenderActionType
```

<a id="sym-511930"></a>

## UMoviePipelineExecutorBase::GetSupportsPostRenderActions_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 289 · function

```
bool UMoviePipelineExecutorBase::GetSupportsPostRenderActions_Implementation()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 289–289

```
289 Возвращает false
```

<a id="sym-511931"></a>

## UMoviePipelineExecutorBase::ConnectSocket

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 332 · prototype

```
UE_API bool UMoviePipelineExecutorBase::ConnectSocket(const FString & InHostName,const int32 InPort)
```

[Разбор связанной реализации](symbols-0510.md#sym-509756)

Комментарий исходника

```
Attempts to connect a socket to the specified host and port. This is a blocking call.
@param InHostName	The host name as to connect to such as "127.0.0.1"
@param InPort		The port to attempt to connect to the host on.
@return True if the socket was succesfully connected to the given host and port.
```

<a id="sym-511932"></a>

## UMoviePipelineExecutorBase::DisconnectSocket

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 338 · prototype

```
UE_API void UMoviePipelineExecutorBase::DisconnectSocket()
```

[Разбор связанной реализации](symbols-0510.md#sym-509757)

Комментарий исходника

```
Disconnects the socket (if currently connected.)
```

<a id="sym-511933"></a>

## UMoviePipelineExecutorBase::SendSocketMessage

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 348 · prototype

```
UE_API bool UMoviePipelineExecutorBase::SendSocketMessage(const FString & InMessage)
```

[Разбор связанной реализации](symbols-0510.md#sym-509758)

Комментарий исходника

```
Sends a socket message if the socket is currently connected. Messages back will happen in the OnSocketMessageRecieved event.
@param InMessage	The message to send. This will be sent over the socket (if connected) with a 4 byte (int32) size prefix on the
message so the recieving end knows how much data to recieve before considering it done. This prevents accidentally
chopping json strings in half.
@return True if the message was sent succesfully.
```

<a id="sym-511934"></a>

## UMoviePipelineExecutorBase::IsSocketConnected

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 352 · prototype

```
UE_API bool UMoviePipelineExecutorBase::IsSocketConnected() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509759)

Комментарий исходника

```
Returns true if the socket is currently connected, false otherwise. Call ConnectSocket to attempt a connection.
```

<a id="sym-511935"></a>

## UMoviePipelineExecutorBase::SendHTTPRequest

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 375 · prototype

```
UE_API int32 UMoviePipelineExecutorBase::SendHTTPRequest(const FString & InURL,const FString & InVerb,const FString & InMessage,const TMap<FString,FString> & InHeaders)
```

[Разбор связанной реализации](symbols-0510.md#sym-509765)

Комментарий исходника

```
Sends a asynchronous HTTP request. Responses will be returned in the the OnHTTPResponseRecieved event.

@param InURL		The URL to send the request to.
@param InVerb		The HTTP verb for the request. GET, PUT, POST, etc.
@param InMessage	The content of the request.
@param InHeaders	Headers that should be set on the request.

@return Returns an index for the request. This index will be provided in the OnHTTPResponseRecieved event so you can
	  make multiple HTTP requests at once and tell them apart when you recieve them, even if they come out of order.
```

<a id="sym-511936"></a>

## UMoviePipelineExecutorBase::BlockingSendSocketMessageImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 382 · prototype

```
UE_API bool UMoviePipelineExecutorBase::BlockingSendSocketMessageImpl(const uint8 * Data,int32 BytesToSend)
```

[Разбор связанной реализации](symbols-0510.md#sym-509760)

<a id="sym-511937"></a>

## UMoviePipelineExecutorBase::OnHttpRequestCompletedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 383 · prototype

```
UE_API void UMoviePipelineExecutorBase::OnHttpRequestCompletedImpl(FHttpRequestPtr InRequest,FHttpResponsePtr InResponse,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0510.md#sym-509766)

<a id="sym-511938"></a>

## UMoviePipelineExecutorBase::ProcessIncomingSocketData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 384 · prototype

```
UE_API bool UMoviePipelineExecutorBase::ProcessIncomingSocketData()
```

[Разбор связанной реализации](symbols-0510.md#sym-509761)

<a id="sym-511939"></a>

## UMoviePipelineExecutorBase::SetViewportInitArgs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 392 · function

```
void UMoviePipelineExecutorBase::SetViewportInitArgs(const UE::MoviePipeline::FViewportArgs & InArgs)
```

Выполняет присваивание ViewportInitArgs из InArgs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 392–392

```
392 Записывает в ViewportInitArgs значение InArgs
```

<a id="sym-511940"></a>

## UMoviePipelineExecutorBase::FOutstandingRequest::FOutstandingRequest

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineExecutor.h, строка 424 · function

```
UMoviePipelineExecutorBase::FOutstandingRequest::FOutstandingRequest()
```

AST · строки 424–427

```
425 Инициализирует — : RequestIndex(-1) , Request(nullptr)
427 Пустое тело функции.
```

<a id="sym-511941"></a>

## UMoviePipelineFCPXMLExporter::UMoviePipelineFCPXMLExporter

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineFCPXMLExporterSetting.h, строка 22 · function

```
UMoviePipelineFCPXMLExporter::UMoviePipelineFCPXMLExporter()
```

AST · строки 22–25

```
23 Инициализирует — : DataSource(FCPXMLExportDataSource::SequenceData) , bHasFinishedExporting(false)
25 Пустое тело функции.
```

<a id="sym-511942"></a>

## UMoviePipelineFCPXMLExporter::GetDisplayText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineFCPXMLExporterSetting.h, строка 29 · function

```
FText UMoviePipelineFCPXMLExporter::GetDisplayText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "FCPXMLExporterDisplayName", "Final Cut Pro XML". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает NSLOCTEXT("MovieRenderPipeline", "FCPXMLExporterDisplayName", "Final Cut Pro XML")
```

<a id="sym-511943"></a>

## UMoviePipelineFCPXMLExporter::HasFinishedExportingImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineFCPXMLExporterSetting.h, строка 32 · function

```
bool UMoviePipelineFCPXMLExporter::HasFinishedExportingImpl()
```

AST · строки 32–32

```
32 Возвращает bHasFinishedExporting
```

<a id="sym-511944"></a>

## UMoviePipelineFCPXMLExporter::BeginExportImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineFCPXMLExporterSetting.h, строка 33 · prototype

```
UE_API void UMoviePipelineFCPXMLExporter::BeginExportImpl()
```

[Разбор связанной реализации](symbols-0510.md#sym-509767)

<a id="sym-511945"></a>

## UMoviePipelineFCPXMLExporter::EnsureWritableFile

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineFCPXMLExporterSetting.h, строка 35 · prototype

```
UE_API bool UMoviePipelineFCPXMLExporter::EnsureWritableFile()
```

[Разбор связанной реализации](symbols-0510.md#sym-509768)

<a id="sym-511946"></a>

## AMoviePipelineGameMode::BeginPlay

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineGameMode.h, строка 14 · function

```
void AMoviePipelineGameMode::BeginPlay()
```

AST · строки 14–26

```
16 Объявляет — APlayerController* PlayerController = UGameplayStatics::GetPlayerController(this, 0);
17 Если (PlayerController)
19   Объявляет — const bool bCinematicMode = true;
20   Объявляет — const bool bHidePlayer = true;
21   Объявляет — const bool bHideHUD = true;
22   Объявляет — const bool bPreventMovement = true;
23   Объявляет — const bool bPreventTurning = true;
24   Вызывает PlayerController->SetCinematicMode(bCinematicMode, bHidePlayer, bHideHUD, bPreventMovement, bPreventTurning)
```

<a id="sym-511947"></a>

## UMoviePipelineGameOverrideSetting::UMoviePipelineGameOverrideSetting

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineGameOverrideSetting.h, строка 29 · function

```
UMoviePipelineGameOverrideSetting::UMoviePipelineGameOverrideSetting()
```

Границы Ctags · строки 29–53

```
52 Пустое тело функции.
```

<a id="sym-511948"></a>

## UMoviePipelineGameOverrideSetting::GetDisplayText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineGameOverrideSetting.h, строка 57 · function

```
FText UMoviePipelineGameOverrideSetting::GetDisplayText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "GameOverrideSettingDisplayName", "Game Overrides". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает NSLOCTEXT("MovieRenderPipeline", "GameOverrideSettingDisplayName", "Game Overrides")
```

<a id="sym-511949"></a>

## UMoviePipelineGameOverrideSetting::IsValidOnShots

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineGameOverrideSetting.h, строка 59 · function

```
bool UMoviePipelineGameOverrideSetting::IsValidOnShots() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 59–59

```
59 Возвращает false
```

<a id="sym-511950"></a>

## UMoviePipelineGameOverrideSetting::IsValidOnPrimary

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineGameOverrideSetting.h, строка 60 · function

```
bool UMoviePipelineGameOverrideSetting::IsValidOnPrimary() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–60

```
60 Возвращает true
```

<a id="sym-511951"></a>

## UMoviePipelineGameOverrideSetting::BuildNewProcessCommandLineArgsImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineGameOverrideSetting.h, строка 61 · prototype

```
UE_API void UMoviePipelineGameOverrideSetting::BuildNewProcessCommandLineArgsImpl(TArray<FString> & InOutUnrealURLParams,TArray<FString> & InOutCommandLineArgs,TArray<FString> & InOutDeviceProfileCvars,TArray<FString> & InOutExecCmds) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509774)

<a id="sym-511952"></a>

## UMoviePipelineGameOverrideSetting::SetupForPipelineImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineGameOverrideSetting.h, строка 62 · prototype

```
UE_API void UMoviePipelineGameOverrideSetting::SetupForPipelineImpl(UMoviePipeline * InPipeline)
```

[Разбор связанной реализации](symbols-0510.md#sym-509769)

<a id="sym-511953"></a>

## UMoviePipelineGameOverrideSetting::TeardownForPipelineImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineGameOverrideSetting.h, строка 63 · prototype

```
UE_API void UMoviePipelineGameOverrideSetting::TeardownForPipelineImpl(UMoviePipeline * InPipeline)
```

[Разбор связанной реализации](symbols-0510.md#sym-509770)

<a id="sym-511954"></a>

## UMoviePipelineGameOverrideSetting::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineGameOverrideSetting.h, строка 64 · prototype

```
UE_API void UMoviePipelineGameOverrideSetting::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509771)

<a id="sym-511955"></a>

## UMoviePipelineGameOverrideSetting::IgnoreTransientFilters

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineGameOverrideSetting.h, строка 66 · function

```
bool UMoviePipelineGameOverrideSetting::IgnoreTransientFilters() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–66

```
66 Возвращает true
```

<a id="sym-511956"></a>

## UMoviePipelineGameOverrideSetting::PostLoad

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineGameOverrideSetting.h, строка 69 · prototype

```
UE_API void UMoviePipelineGameOverrideSetting::PostLoad()
```

[Разбор связанной реализации](symbols-0510.md#sym-509772)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-511957"></a>

## UMoviePipelineGameOverrideSetting::ApplyCVarSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineGameOverrideSetting.h, строка 73 · prototype

```
UE_API void UMoviePipelineGameOverrideSetting::ApplyCVarSettings(const bool bOverrideValues)
```

[Разбор связанной реализации](symbols-0510.md#sym-509773)

<a id="sym-511958"></a>

## UMoviePipelineHighResSetting::UMoviePipelineHighResSetting

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineHighResSetting.h, строка 19 · function

```
UMoviePipelineHighResSetting::UMoviePipelineHighResSetting()
```

AST · строки 19–28

```
20 Инициализирует — : TileCount(1) , TextureSharpnessBias(0.f) , OverlapRatio(0.f) , bOverrideSubSurfaceScattering(false) , BurleySampleCount(64) , bAllocateHistoryPerTile(true) , bPageToSystemMemory(false)
27 Пустое тело функции.
```

<a id="sym-511959"></a>

## UMoviePipelineHighResSetting::CalculatePaddedBackbufferSize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineHighResSetting.h, строка 30 · function

```
FIntPoint UMoviePipelineHighResSetting::CalculatePaddedBackbufferSize(const FIntPoint & InTileSize) const
```

AST · строки 30–36

```
32 Объявляет — int32 OverlappedPadX = FMath::CeilToInt(InTileSize.X * OverlapRatio);
33 Объявляет — int32 OverlappedPadY = FMath::CeilToInt(InTileSize.Y * OverlapRatio);
35 Возвращает InTileSize + FIntPoint(2 * OverlappedPadX, 2 * OverlappedPadY)
```

<a id="sym-511960"></a>

## UMoviePipelineHighResSetting::GetDisplayText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineHighResSetting.h, строка 40 · function

```
FText UMoviePipelineHighResSetting::GetDisplayText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "HighResSettingDisplayName", "High Resolution". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает NSLOCTEXT("MovieRenderPipeline", "HighResSettingDisplayName", "High Resolution")
```

<a id="sym-511961"></a>

## UMoviePipelineHighResSetting::IsValidOnShots

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineHighResSetting.h, строка 42 · function

```
bool UMoviePipelineHighResSetting::IsValidOnShots() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-511962"></a>

## UMoviePipelineHighResSetting::IsValidOnPrimary

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineHighResSetting.h, строка 43 · function

```
bool UMoviePipelineHighResSetting::IsValidOnPrimary() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-511963"></a>

## UMoviePipelineHighResSetting::ValidateStateImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineHighResSetting.h, строка 44 · function

```
void UMoviePipelineHighResSetting::ValidateStateImpl()
```

AST · строки 44–57

```
46 Вызывает Super::ValidateStateImpl()
48 Если (TileCount > 1)
50   Вызывает ValidationResults.Add(NSLOCTEXT("MovieRenderPipeline", "HighRes_UnsupportedFeatures", "Tiling does not support all rendering features (bloom, some screen-space effects). Additionally, TAA is not supported and will be forced off when rendering. Use Spatial/Temporal sampling instead. Tiling does not support reference motion blur with the Path Tracer."))
51   Если (FMath::IsNearlyEqual(OverlapRatio, 0.f))
53     Вызывает ValidationResults.Add(NSLOCTEXT("MovieRenderPipeline", "HighRes_OverlapNeeded", "Increase the overlap amount to avoid seams in the final image. More overlap results in longer renders so start at 0.1 and increase as needed."))
55   Записывает в ValidationState значение EMoviePipelineValidationState::Warnings
```

<a id="sym-511964"></a>

## UMoviePipelineHighResSetting::GetFormatArguments

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineHighResSetting.h, строка 59 · function

```
void UMoviePipelineHighResSetting::GetFormatArguments(FMoviePipelineFormatArgs & InOutFormatArgs) const
```

AST · строки 59–67

```
61 Вызывает Super::GetFormatArguments(InOutFormatArgs)
63 Вызывает InOutFormatArgs.FilenameArguments.Add(TEXT("tile_count"), FString::FromInt(TileCount))
64 Вызывает InOutFormatArgs.FilenameArguments.Add(TEXT("overlap_percent"), FString::SanitizeFloat(OverlapRatio))
65 Вызывает InOutFormatArgs.FileMetadata.Add(TEXT("unreal/highres/tileCount"), FString::FromInt(TileCount))
66 Вызывает InOutFormatArgs.FileMetadata.Add(TEXT("unreal/highres/overlapPercent"), FString::SanitizeFloat(OverlapRatio))
```

<a id="sym-511965"></a>

## UMoviePipelineHighResSetting::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineHighResSetting.h, строка 69 · function

```
void UMoviePipelineHighResSetting::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

Выполняет присваивание InTelemetry->bUsesHighResTiling из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–72

```
71 Записывает в InTelemetry->bUsesHighResTiling значение true
```

<a id="sym-511966"></a>

## UMoviePipelineHighResSetting::GetFooterText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineHighResSetting.h, строка 75 · function

```
FText UMoviePipelineHighResSetting::GetFooterText(UMoviePipelineExecutorJob * InJob) const
```

AST · строки 75–148

```
77 Если (!InJob || !InJob->GetConfiguration())
79   Возвращает FText()
82 Если (TileCount > 1)
86   Объявляет — UMoviePipelineConfigBase* OwningConfig = GetTypedOuter<UMoviePipelineConfigBase>();
87   Если (OwningConfig)
89     Объявляет — UMoviePipelineOutputSetting* OutputSettings = OwningConfig->FindSetting<UMoviePipelineOutputSetting>();
90     Объявляет — UMoviePipelineAntiAliasingSetting* AASettings = OwningConfig->FindSetting<UMoviePipelineAntiAliasingSetting>();
95     Если (!OutputSettings)
97       Если (!InJob || !InJob->GetConfiguration())
99         Возвращает FText()
102       Объявляет — UMoviePipelinePrimaryConfig* PrimaryConfig = InJob->GetConfiguration();
103       Если (!OutputSettings)
105         Записывает в OutputSettings значение PrimaryConfig->FindSetting<UMoviePipelineOutputSetting>()
107       Если (!AASettings)
109         Записывает в AASettings значение PrimaryConfig->FindSetting<UMoviePipelineAntiAliasingSetting>()
114     Если (!OutputSettings)
116       Возвращает FText()
119     Объявляет — int32 NumTiles = TileCount * TileCount;
120     Объявляет — int32 NumSamplesPerTick = 1;
121     Объявляет — int32 NumSamplesPerTemporal = 1;
123     Если (AASettings)
125       Записывает в NumSamplesPerTick значение AASettings->SpatialSampleCount
126       Записывает в NumSamplesPerTemporal значение AASettings->TemporalSampleCount
129     Объявляет — FIntPoint TileResolution = FIntPoint( FMath::CeilToInt((float)OutputSettings->OutputResolution.X / (float)TileCount), FMath::CeilToInt((float)OutputSettings->OutputResolution.Y / (float)TileCount));
133     Записывает в TileResolution значение CalculatePaddedBackbufferSize(TileResolution)
135     Объявляет — FFormatNamedArguments FormatArgs;
136     Записывает в FormatArgs.Add(TEXT("NumTiles")) значение NumTiles
137     Записывает в FormatArgs.Add(TEXT("NumPerFrameSamples")) значение NumTiles * NumSamplesPerTick
138     Записывает в FormatArgs.Add(TEXT("NumTotalFrameSamples")) значение NumTiles * NumSamplesPerTick * NumSamplesPerTemporal
139     Записывает в FormatArgs.Add(TEXT("ResolutionX")) значение TileResolution.X
140     Записывает в FormatArgs.Add(TEXT("ResolutionY")) значение TileResolution.Y
142     Объявляет — FText OutputFormatString = NSLOCTEXT("MovieRenderPipeline", "HighRes_OutputInfoFmt", "This will render {NumTiles} tiles, each with an individual resolution of {ResolutionX}x{ResolutionY}. There will be a total of {NumPerFrameSamples} renders per tick, and {NumTotalFrameSamples} renders per output frame. Large per-tick sample counts may freeze the editor for long periods of time.");
143     Возвращает FText::Format(OutputFormatString, FormatArgs)
147 Возвращает FText()
```

<a id="sym-511967"></a>

## UMoviePipelineHighResSetting::SetupForPipelineImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineHighResSetting.h, строка 151 · function

```
void UMoviePipelineHighResSetting::SetupForPipelineImpl(UMoviePipeline * InPipeline)
```

AST · строки 151–155

```
153 Объявляет — int32 NumSamples = bOverrideSubSurfaceScattering ? BurleySampleCount : 0;
154 Вызывает MOVIEPIPELINE_STORE_AND_OVERRIDE_CVAR_INT(PrevBurleyOverride, TEXT("r.SSS.Burley.NumSamplesOverride"), NumSamples, true)
```

<a id="sym-511968"></a>

## UMoviePipelineHighResSetting::TeardownForPipelineImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineHighResSetting.h, строка 157 · function

```
void UMoviePipelineHighResSetting::TeardownForPipelineImpl(UMoviePipeline * InPipeline)
```

AST · строки 157–161

```
159 Объявляет — int32 NumSamples = 0;
160 Вызывает MOVIEPIPELINE_STORE_AND_OVERRIDE_CVAR_INT(PrevBurleyOverride, TEXT("r.SSS.Burley.NumSamplesOverride"), NumSamples, false)
```

<a id="sym-511969"></a>

## UE::MoviePipeline::QuantizeImagePixelDataToBitDepth

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineImageQuantization.h, строка 10 · prototype

```
TUniquePtr<FImagePixelData> UE::MoviePipeline::QuantizeImagePixelDataToBitDepth(const FImagePixelData * InData,const int32 TargetBitDepth,FImagePixelPayloadPtr InPayload=nullptr,bool bConvertToSrgb=true)
```

[Разбор связанной реализации](symbols-0510.md#sym-509786)

<a id="sym-511970"></a>

## UMoviePipelineInProcessExecutor::UMoviePipelineInProcessExecutor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineInProcessExecutor.h, строка 25 · function

```
UMoviePipelineInProcessExecutor::UMoviePipelineInProcessExecutor()
```

AST · строки 25–30

```
26 Инициализирует — : UMoviePipelineLinearExecutorBase() , bUseCurrentLevel(false) , RemainingInitializationFrames(-1)
29 Пустое тело функции.
```

<a id="sym-511971"></a>

## UMoviePipelineInProcessExecutor::OnIndividualJobFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineInProcessExecutor.h, строка 36 · function

```
FMoviePipelineWorkFinishedNative & UMoviePipelineInProcessExecutor::OnIndividualJobFinished()
```

Границы Ctags · строки 36–39

```
38 Возвращает OnIndividualJobFinishedDelegateNative
```

<a id="sym-511972"></a>

## UMoviePipelineInProcessExecutor::Start

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineInProcessExecutor.h, строка 42 · prototype

```
UE_API void UMoviePipelineInProcessExecutor::Start(const UMoviePipelineExecutorJob * InJob)
```

[Разбор связанной реализации](symbols-0510.md#sym-509787)

<a id="sym-511973"></a>

## UMoviePipelineInProcessExecutor::CancelAllJobs_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineInProcessExecutor.h, строка 43 · prototype

```
UE_API void UMoviePipelineInProcessExecutor::CancelAllJobs_Implementation()
```

[Разбор связанной реализации](symbols-0510.md#sym-509795)

<a id="sym-511974"></a>

## UMoviePipelineInProcessExecutor::CancelCurrentJob_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineInProcessExecutor.h, строка 44 · prototype

```
UE_API void UMoviePipelineInProcessExecutor::CancelCurrentJob_Implementation()
```

[Разбор связанной реализации](symbols-0510.md#sym-509796)

<a id="sym-511975"></a>

## UMoviePipelineInProcessExecutor::OnMapLoadFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineInProcessExecutor.h, строка 46 · prototype

```
UE_API void UMoviePipelineInProcessExecutor::OnMapLoadFinished(UWorld * NewWorld)
```

[Разбор связанной реализации](symbols-0510.md#sym-509788)

<a id="sym-511976"></a>

## UMoviePipelineInProcessExecutor::OnMoviePipelineFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineInProcessExecutor.h, строка 47 · prototype

```
UE_API void UMoviePipelineInProcessExecutor::OnMoviePipelineFinished(FMoviePipelineOutputData InOutputData)
```

[Разбор связанной реализации](symbols-0510.md#sym-509791)

<a id="sym-511977"></a>

## UMoviePipelineInProcessExecutor::OnApplicationQuit

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineInProcessExecutor.h, строка 48 · prototype

```
UE_API void UMoviePipelineInProcessExecutor::OnApplicationQuit()
```

[Разбор связанной реализации](symbols-0510.md#sym-509790)

<a id="sym-511978"></a>

## UMoviePipelineInProcessExecutor::OnTick

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineInProcessExecutor.h, строка 49 · prototype

```
UE_API void UMoviePipelineInProcessExecutor::OnTick()
```

[Разбор связанной реализации](symbols-0510.md#sym-509789)

<a id="sym-511979"></a>

## UMoviePipelineInProcessExecutor::BackupState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineInProcessExecutor.h, строка 51 · prototype

```
UE_API void UMoviePipelineInProcessExecutor::BackupState()
```

[Разбор связанной реализации](symbols-0510.md#sym-509792)

<a id="sym-511980"></a>

## UMoviePipelineInProcessExecutor::ModifyState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineInProcessExecutor.h, строка 52 · prototype

```
UE_API void UMoviePipelineInProcessExecutor::ModifyState(const UMoviePipelineExecutorJob * InJob)
```

[Разбор связанной реализации](symbols-0510.md#sym-509793)

<a id="sym-511981"></a>

## UMoviePipelineInProcessExecutor::RestoreState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineInProcessExecutor.h, строка 53 · prototype

```
UE_API void UMoviePipelineInProcessExecutor::RestoreState()
```

[Разбор связанной реализации](symbols-0510.md#sym-509794)

<a id="sym-511982"></a>

## UMoviePipelineInProcessExecutorSettings::UMoviePipelineInProcessExecutorSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineInProcessExecutorSettings.h, строка 18 · function

```
UMoviePipelineInProcessExecutorSettings::UMoviePipelineInProcessExecutorSettings()
```

AST · строки 18–37

```
19 Инициализирует — : Super()
21 Записывает в bCloseEditor значение false
25 Записывает в AdditionalCommandLineArguments значение TEXT("-NoLoadingScreen -FixedSeed -log -Unattended -MRQInstance -deterministicaudio -audiomixer -AudioCallbackBufferFrameSize=32 -AudioNumBuffersToEnqueue=2")
26 Записывает в InitialDelayFrameCount значение 0
29 Объявляет — TArray<FString> Tokens, Switches;
30 Вызывает FCommandLine::Parse(FCommandLine::Get(), Tokens, Switches)
31 Перебор — for (auto& Switch : Switches)
33   Вызывает InheritedCommandLineArguments.AppendChar('-')
34   Вызывает InheritedCommandLineArguments.Append(Switch)
35   Вызывает InheritedCommandLineArguments.AppendChar(' ')
```

<a id="sym-511983"></a>

## UMoviePipelineInProcessExecutorSettings::GetContainerName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineInProcessExecutorSettings.h, строка 40 · function

```
FName UMoviePipelineInProcessExecutorSettings::GetContainerName() const
```

Возвращает результат FName с аргументами "Project". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает FName("Project")
```

<a id="sym-511984"></a>

## UMoviePipelineInProcessExecutorSettings::GetCategoryName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineInProcessExecutorSettings.h, строка 42 · function

```
FName UMoviePipelineInProcessExecutorSettings::GetCategoryName() const
```

Возвращает результат FName с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает FName("Plugins")
```

<a id="sym-511985"></a>

## UMoviePipelineLinearExecutorBase::UMoviePipelineLinearExecutorBase

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineLinearExecutor.h, строка 25 · function

```
UMoviePipelineLinearExecutorBase::UMoviePipelineLinearExecutorBase()
```

AST · строки 25–31

```
26 Инициализирует — : UMoviePipelineExecutorBase() , CurrentPipelineIndex(0) , JobsStarted(0) , bIsRendering(false)
30 Пустое тело функции.
```

<a id="sym-511986"></a>

## UMoviePipelineLinearExecutorBase::Execute_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineLinearExecutor.h, строка 35 · prototype

```
UE_API void UMoviePipelineLinearExecutorBase::Execute_Implementation(UMoviePipelineQueue * InPipelineQueue)
```

[Разбор связанной реализации](symbols-0510.md#sym-509797)

Комментарий исходника

```
UMoviePipelineExecutorBase Interface
```

<a id="sym-511987"></a>

## UMoviePipelineLinearExecutorBase::IsRendering_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineLinearExecutor.h, строка 36 · function

```
bool UMoviePipelineLinearExecutorBase::IsRendering_Implementation() const
```

AST · строки 36–36

```
36 Возвращает bIsRendering
```

<a id="sym-511988"></a>

## UMoviePipelineLinearExecutorBase::StartPipelineByIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineLinearExecutor.h, строка 39 · prototype

```
UE_API void UMoviePipelineLinearExecutorBase::StartPipelineByIndex(int32 InPipelineIndex)
```

[Разбор связанной реализации](symbols-0510.md#sym-509798)

<a id="sym-511989"></a>

## UMoviePipelineLinearExecutorBase::Start

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineLinearExecutor.h, строка 40 · function

```
void UMoviePipelineLinearExecutorBase::Start(const UMoviePipelineExecutorJob * InJob)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-511990"></a>

## UMoviePipelineLinearExecutorBase::GetWindowTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineLinearExecutor.h, строка 41 · prototype

```
UE_API FText UMoviePipelineLinearExecutorBase::GetWindowTitle()
```

[Разбор связанной реализации](symbols-0510.md#sym-509802)

<a id="sym-511991"></a>

## UMoviePipelineLinearExecutorBase::GetCompletionPercentageFromActivePipeline

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineLinearExecutor.h, строка 42 · prototype

```
UE_API float UMoviePipelineLinearExecutorBase::GetCompletionPercentageFromActivePipeline()
```

[Разбор связанной реализации](symbols-0510.md#sym-509803)

<a id="sym-511992"></a>

## UMoviePipelineLinearExecutorBase::OnIndividualPipelineFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineLinearExecutor.h, строка 45 · prototype

```
UE_API void UMoviePipelineLinearExecutorBase::OnIndividualPipelineFinished(UMoviePipeline *)
```

[Разбор связанной реализации](symbols-0510.md#sym-509799)

Комментарий исходника

```
Note: When using a Movie Graph Pipeline this pointer will always be null.
```

<a id="sym-511993"></a>

## UMoviePipelineLinearExecutorBase::OnExecutorFinishedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineLinearExecutor.h, строка 46 · prototype

```
UE_API void UMoviePipelineLinearExecutorBase::OnExecutorFinishedImpl()
```

[Разбор связанной реализации](symbols-0510.md#sym-509801)

<a id="sym-511994"></a>

## UMoviePipelineLinearExecutorBase::OnPipelineErrored

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineLinearExecutor.h, строка 48 · prototype

```
UE_API void UMoviePipelineLinearExecutorBase::OnPipelineErrored(UMoviePipeline * InPipeline,bool bIsFatal,FText ErrorText)
```

[Разбор связанной реализации](symbols-0510.md#sym-509800)

Комментарий исходника

```
Note: When using a Movie Graph Pipeline InPipeline will always be null.
```

<a id="sym-511995"></a>

## UMoviePipelineLinearExecutorBase::CancelCurrentJob_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineLinearExecutor.h, строка 50 · prototype

```
UE_API void UMoviePipelineLinearExecutorBase::CancelCurrentJob_Implementation()
```

[Разбор связанной реализации](symbols-0510.md#sym-509804)

<a id="sym-511996"></a>

## UMoviePipelineLinearExecutorBase::CancelAllJobs_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineLinearExecutor.h, строка 51 · prototype

```
UE_API void UMoviePipelineLinearExecutorBase::CancelAllJobs_Implementation()
```

[Разбор связанной реализации](symbols-0510.md#sym-509805)

<a id="sym-511997"></a>

## UMoviePipelineOutputBase::OnReceiveImageData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputBase.h, строка 27 · function

```
void UMoviePipelineOutputBase::OnReceiveImageData(FMoviePipelineMergerOutputFrame * InMergedOutputFrame)
```

Передаёт управление OnReceiveImageDataImpl с аргументами InMergedOutputFrame. Сам вызов записан как отдельная инструкция.

AST · строки 27–27

```
27 Вызывает OnReceiveImageDataImpl(InMergedOutputFrame)
```

<a id="sym-511998"></a>

## UMoviePipelineOutputBase::BeginFinalize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputBase.h, строка 34 · function

```
void UMoviePipelineOutputBase::BeginFinalize()
```

Передаёт управление BeginFinalizeImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–34

```
34 Вызывает BeginFinalizeImpl()
```

<a id="sym-511999"></a>

## UMoviePipelineOutputBase::HasFinishedProcessing

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputBase.h, строка 40 · function

```
bool UMoviePipelineOutputBase::HasFinishedProcessing()
```

Возвращает результат HasFinishedProcessingImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает HasFinishedProcessingImpl()
```

<a id="sym-512000"></a>

## UMoviePipelineOutputBase::Finalize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputBase.h, строка 45 · function

```
void UMoviePipelineOutputBase::Finalize()
```

Передаёт управление FinalizeImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–45

```
45 Вызывает FinalizeImpl()
```

