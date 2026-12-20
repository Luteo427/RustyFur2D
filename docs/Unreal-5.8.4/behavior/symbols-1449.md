# Записи 1448001–1449000

[По модулям](README.md) · [Предыдущий том](symbols-1448.md) · [Следующий том](symbols-1450.md)

<a id="sym-1448001"></a>

## UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttribute_Int32

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeUserDefinedAttribute.h, строка 107 · prototype

```
bool UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttribute_Int32(const UInterchangeBaseNode * InterchangeNode,const FString & UserDefinedAttributeName,int32 & OutValue,FString & OutPayloadKey)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447108)

<a id="sym-1448002"></a>

## UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttribute_FString

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeUserDefinedAttribute.h, строка 110 · prototype

```
bool UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttribute_FString(const UInterchangeBaseNode * InterchangeNode,const FString & UserDefinedAttributeName,FString & OutValue,FString & OutPayloadKey)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447109)

<a id="sym-1448003"></a>

## UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttributeInfos

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeUserDefinedAttribute.h, строка 112 · prototype

```
TArray<FInterchangeUserDefinedAttributeInfo> UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttributeInfos(const UInterchangeBaseNode * InterchangeNode)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447110)

<a id="sym-1448004"></a>

## UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttributeInfos

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeUserDefinedAttribute.h, строка 115 · prototype

```
void UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttributeInfos(const UInterchangeBaseNode * InterchangeNode,TArray<FInterchangeUserDefinedAttributeInfo> & UserDefinedAttributeInfos)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447111)

<a id="sym-1448005"></a>

## UInterchangeUserDefinedAttributesAPI::DuplicateAllUserDefinedAttribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeUserDefinedAttribute.h, строка 118 · prototype

```
void UInterchangeUserDefinedAttributesAPI::DuplicateAllUserDefinedAttribute(const UInterchangeBaseNode * InterchangeSourceNode,UInterchangeBaseNode * InterchangeDestinationNode,bool bAddSourceNodeName)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447112)

<a id="sym-1448006"></a>

## UInterchangeUserDefinedAttributesAPI::AddApplyAndFillDelegatesToFactory

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeUserDefinedAttribute.h, строка 120 · prototype

```
void UInterchangeUserDefinedAttributesAPI::AddApplyAndFillDelegatesToFactory(UInterchangeFactoryBaseNode * InterchangeFactoryNode,UClass * ParentClass)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447113)

<a id="sym-1448007"></a>

## UInterchangeUserDefinedAttributesAPI::MakeUserDefinedPropertyValueKey

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeUserDefinedAttribute.h, строка 122 · prototype

```
UE::Interchange::FAttributeKey UInterchangeUserDefinedAttributesAPI::MakeUserDefinedPropertyValueKey(const FStringView UserDefinedAttributeName,bool RequiresDelegate)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447114)

<a id="sym-1448008"></a>

## UInterchangeUserDefinedAttributesAPI::MakeUserDefinedPropertyValueKey

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeUserDefinedAttribute.h, строка 123 · prototype

```
UE::Interchange::FAttributeKey UInterchangeUserDefinedAttributesAPI::MakeUserDefinedPropertyValueKey(const FString & UserDefinedAttributeName,bool RequiresDelegate)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447115)

<a id="sym-1448009"></a>

## UInterchangeUserDefinedAttributesAPI::MakeUserDefinedPropertyPayloadKey

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeUserDefinedAttribute.h, строка 125 · prototype

```
UE::Interchange::FAttributeKey UInterchangeUserDefinedAttributesAPI::MakeUserDefinedPropertyPayloadKey(const FStringView UserDefinedAttributeName,bool RequiresDelegate)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447116)

<a id="sym-1448010"></a>

## UInterchangeUserDefinedAttributesAPI::MakeUserDefinedPropertyPayloadKey

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeUserDefinedAttribute.h, строка 126 · prototype

```
UE::Interchange::FAttributeKey UInterchangeUserDefinedAttributesAPI::MakeUserDefinedPropertyPayloadKey(const FString & UserDefinedAttributeName,bool RequiresDelegate)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447117)

<a id="sym-1448011"></a>

## UInterchangeUserDefinedAttributesAPI::HasAttribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeUserDefinedAttribute.h, строка 129 · prototype

```
bool UInterchangeUserDefinedAttributesAPI::HasAttribute(const UInterchangeBaseNode * InterchangeSourceNode,const FString & InUserDefinedAttributeName,bool GeneratePayloadKey,bool & OutRequiresDelegate)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447118)

<a id="sym-1448012"></a>

## UInterchangeUserDefinedAttributesAPI::MakeUserDefinedPropertyKey

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeUserDefinedAttribute.h, строка 130 · prototype

```
UE::Interchange::FAttributeKey UInterchangeUserDefinedAttributesAPI::MakeUserDefinedPropertyKey(const FStringView UserDefinedAttributeName,bool RequiresDelegate,bool GeneratePayloadKey=false)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447119)

<a id="sym-1448013"></a>

## UInterchangeUserDefinedAttributesAPI::MakeUserDefinedPropertyKey

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeUserDefinedAttribute.h, строка 131 · prototype

```
UE::Interchange::FAttributeKey UInterchangeUserDefinedAttributesAPI::MakeUserDefinedPropertyKey(const FString & UserDefinedAttributeName,bool RequiresDelegate,bool GeneratePayloadKey=false)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447120)

<a id="sym-1448014"></a>

## UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeUserDefinedAttribute.h, строка 141 · function

```
bool UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute(UInterchangeBaseNode * InterchangeNode,const FString & UserDefinedAttributeName,const ValueType & Value,const TOptional<FString> & PayloadKey,bool RequiresDelegate)
```

AST · строки 141–163

```
143 Вызывает check(InterchangeNode)
145 Объявляет — UE::Interchange::FAttributeKey UserDefinedValueKey = MakeUserDefinedPropertyKey(UserDefinedAttributeName, RequiresDelegate);
146 Если (InterchangeNode->HasAttribute(UserDefinedValueKey))
148   Возвращает false
151 Объявляет — UE::Interchange::FAttributeKey UserDefinedPayloadKey = MakeUserDefinedPropertyKey(UserDefinedAttributeName, RequiresDelegate, true);
152 Если (InterchangeNode->HasAttribute(UserDefinedPayloadKey))
154   Возвращает false
157 Вызывает InterchangeNode->RegisterAttribute<ValueType>(UserDefinedValueKey, Value)
158 Если (PayloadKey.IsSet())
160   Вызывает InterchangeNode->RegisterAttribute<FString>(UserDefinedPayloadKey, PayloadKey.GetValue())
162 Возвращает true
```

<a id="sym-1448015"></a>

## UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttribute

Source/Runtime/Interchange/Core/Public/Nodes/InterchangeUserDefinedAttribute.h, строка 166 · function

```
bool UInterchangeUserDefinedAttributesAPI::GetUserDefinedAttribute(const UInterchangeBaseNode * InterchangeNode,const FString & UserDefinedAttributeName,ValueType & OutValue,TOptional<FString> & OutPayloadKey)
```

AST · строки 166–199

```
168 Вызывает check(InterchangeNode)
169 Объявляет — bool RequiresDelegate;
170 Если (!HasAttribute(InterchangeNode, UserDefinedAttributeName, false, RequiresDelegate))
172   Возвращает false
175 Объявляет — UE::Interchange::FAttributeKey UserDefinedValueKey = MakeUserDefinedPropertyKey(UserDefinedAttributeName, RequiresDelegate);
176 Если (!InterchangeNode->GetAttribute<ValueType>(UserDefinedValueKey.Key, OutValue))
178   Возвращает false
182 Вызывает OutPayloadKey.Reset()
183 Объявляет — UE::Interchange::FAttributeKey UserDefinedPayloadKey = MakeUserDefinedPropertyKey(UserDefinedAttributeName, RequiresDelegate, true);
184 Если (InterchangeNode->HasAttribute(UserDefinedPayloadKey))
186   Объявляет — FString PayloadKeyValue;
187   Если (InterchangeNode->GetAttribute<FString>(UserDefinedPayloadKey.Key, PayloadKeyValue))
190     Записывает в OutPayloadKey значение PayloadKeyValue
192   Иначе
194     Возвращает false
198 Возвращает true
```

<a id="sym-1448016"></a>

## UE::Interchange::FPackageUtils::IsMapPackageAsset

Source/Runtime/Interchange/Core/Public/PackageUtils/PackageUtils.h, строка 17 · function

```
bool UE::Interchange::FPackageUtils::IsMapPackageAsset(const FString & ObjectPath)
```

AST · строки 17–21

```
19 Объявляет — FString MapFilePath;
20 Возвращает FPackageUtils::IsMapPackageAsset(ObjectPath, MapFilePath)
```

<a id="sym-1448017"></a>

## UE::Interchange::FPackageUtils::IsMapPackageAsset

Source/Runtime/Interchange/Core/Public/PackageUtils/PackageUtils.h, строка 23 · function

```
bool UE::Interchange::FPackageUtils::IsMapPackageAsset(const FString & ObjectPath,FString & MapFilePath)
```

AST · строки 23–41

```
25 Объявляет — const FString PackageName = FPackageUtils::ExtractPackageName(ObjectPath);
26 Если (PackageName.Len() > 0)
28   Объявляет — FString PackagePath;
29   Если (FPackageName::DoesPackageExist(PackageName, &PackagePath))
31     Объявляет — const FString FileExtension = FPaths::GetExtension(PackagePath, true);
32     Если (FileExtension == FPackageName::GetMapPackageExtension())
34       Записывает в MapFilePath значение PackagePath
35       Возвращает true
40 Возвращает false
```

<a id="sym-1448018"></a>

## UE::Interchange::FPackageUtils::ExtractPackageName

Source/Runtime/Interchange/Core/Public/PackageUtils/PackageUtils.h, строка 43 · function

```
FString UE::Interchange::FPackageUtils::ExtractPackageName(const FString & ObjectPath)
```

AST · строки 43–54

```
47 Объявляет — const int32 PackageDelimiterPos = ObjectPath.Find(TEXT("."), ESearchCase::CaseSensitive, ESearchDir::FromStart);
48 Если (PackageDelimiterPos != INDEX_NONE)
50   Возвращает ObjectPath.Left(PackageDelimiterPos)
53 Возвращает ObjectPath
```

<a id="sym-1448019"></a>

## UE::Interchange::FAttributeKey::FAttributeKey

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 71 · prototype

```
UE::Interchange::FAttributeKey::FAttributeKey()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1448020"></a>

## UE::Interchange::FAttributeKey::FAttributeKey

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 73 · prototype

```
UE::Interchange::FAttributeKey::FAttributeKey(const FAttributeKey & Other)
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1448021"></a>

## UE::Interchange::FAttributeKey::FAttributeKey

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 74 · prototype

```
UE::Interchange::FAttributeKey::FAttributeKey(FAttributeKey && Other)
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1448022"></a>

## UE::Interchange::FAttributeKey::operator =

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 75 · prototype

```
FAttributeKey & UE::Interchange::FAttributeKey::operator =(const FAttributeKey &)
```

Явное объявление · строки 75–75

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1448023"></a>

## UE::Interchange::FAttributeKey::operator =

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 76 · prototype

```
FAttributeKey & UE::Interchange::FAttributeKey::operator =(FAttributeKey &&)
```

Явное объявление · строки 76–76

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1448024"></a>

## UE::Interchange::FAttributeKey::FAttributeKey

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 78 · function

```
UE::Interchange::FAttributeKey::FAttributeKey(const FName & Other)
```

AST · строки 78–81

```
80 Записывает в Key значение Other.ToString()
```

<a id="sym-1448025"></a>

## UE::Interchange::FAttributeKey::FAttributeKey

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 83 · function

```
UE::Interchange::FAttributeKey::FAttributeKey(const FStringView & Other)
```

Выполняет присваивание Key из Other. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–86

```
85 Записывает в Key значение Other
```

<a id="sym-1448026"></a>

## UE::Interchange::FAttributeKey::FAttributeKey

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 88 · function

```
UE::Interchange::FAttributeKey::FAttributeKey(const FString & Other)
```

Выполняет присваивание Key из Other. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–91

```
90 Записывает в Key значение Other
```

<a id="sym-1448027"></a>

## UE::Interchange::FAttributeKey::FAttributeKey

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 93 · function

```
UE::Interchange::FAttributeKey::FAttributeKey(FString && Other)
```

AST · строки 93–96

```
95 Записывает в Key значение MoveTemp(Other)
```

<a id="sym-1448028"></a>

## UE::Interchange::FAttributeKey::FAttributeKey

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 98 · function

```
UE::Interchange::FAttributeKey::FAttributeKey(const FText & Other)
```

AST · строки 98–101

```
100 Записывает в Key значение Other.ToString()
```

<a id="sym-1448029"></a>

## UE::Interchange::FAttributeKey::FAttributeKey

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 103 · function

```
UE::Interchange::FAttributeKey::FAttributeKey(const TCHAR * Other)
```

Выполняет присваивание Key из Other. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–106

```
105 Записывает в Key значение Other
```

<a id="sym-1448030"></a>

## UE::Interchange::FAttributeKey::operator =

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 108 · function

```
FAttributeKey & UE::Interchange::FAttributeKey::operator =(const FName & Other)
```

Границы Ctags · строки 108–112

```
110 Записывает в Key значение Other.ToString()
111 Возвращает *this
```

<a id="sym-1448031"></a>

## UE::Interchange::FAttributeKey::operator =

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 114 · function

```
FAttributeKey & UE::Interchange::FAttributeKey::operator =(const FString & Other)
```

Границы Ctags · строки 114–118

```
116 Записывает в Key значение Other
117 Возвращает *this
```

<a id="sym-1448032"></a>

## UE::Interchange::FAttributeKey::operator =

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 120 · function

```
FAttributeKey & UE::Interchange::FAttributeKey::operator =(FString && Other)
```

Границы Ctags · строки 120–124

```
122 Записывает в Key значение MoveTemp(Other)
123 Возвращает *this
```

<a id="sym-1448033"></a>

## UE::Interchange::FAttributeKey::operator =

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 126 · function

```
FAttributeKey & UE::Interchange::FAttributeKey::operator =(const FText & Other)
```

Границы Ctags · строки 126–130

```
128 Записывает в Key значение Other.ToString()
129 Возвращает *this
```

<a id="sym-1448034"></a>

## UE::Interchange::FAttributeKey::operator =

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 132 · function

```
FAttributeKey & UE::Interchange::FAttributeKey::operator =(const TCHAR * Other)
```

Границы Ctags · строки 132–136

```
134 Записывает в Key значение Other
135 Возвращает *this
```

<a id="sym-1448035"></a>

## UE::Interchange::FAttributeKey::operator ==

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 138 · function

```
bool UE::Interchange::FAttributeKey::operator ==(const FAttributeKey & Other) const
```

Возвращает результат Key.Equals с аргументами Other.Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает Key.Equals(Other.Key)
```

<a id="sym-1448036"></a>

## UE::Interchange::FAttributeKey::operator !=

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 143 · function

```
bool UE::Interchange::FAttributeKey::operator !=(const FAttributeKey & Other) const
```

AST · строки 143–146

```
145 Возвращает !Key.Equals(Other.Key)
```

<a id="sym-1448037"></a>

## UE::Interchange::FAttributeKey::operator <

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 148 · function

```
bool UE::Interchange::FAttributeKey::operator <(const FAttributeKey & Other) const
```

AST · строки 148–151

```
150 Возвращает Key.Compare(Other.Key) < 0
```

<a id="sym-1448038"></a>

## UE::Interchange::FAttributeKey::operator <=

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 153 · function

```
bool UE::Interchange::FAttributeKey::operator <=(const FAttributeKey & Other) const
```

AST · строки 153–156

```
155 Возвращает Key.Compare(Other.Key) <= 0
```

<a id="sym-1448039"></a>

## UE::Interchange::FAttributeKey::operator >

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 158 · function

```
bool UE::Interchange::FAttributeKey::operator >(const FAttributeKey & Other) const
```

AST · строки 158–161

```
160 Возвращает Key.Compare(Other.Key) > 0
```

<a id="sym-1448040"></a>

## UE::Interchange::FAttributeKey::operator >=

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 163 · function

```
bool UE::Interchange::FAttributeKey::operator >=(const FAttributeKey & Other) const
```

AST · строки 163–166

```
165 Возвращает Key.Compare(Other.Key) >= 0
```

<a id="sym-1448041"></a>

## UE::Interchange::operator <<

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 168 · function

```
FArchive & UE::Interchange::operator <<(FArchive & Ar,FAttributeKey & AttributeKey)
```

Границы Ctags · строки 168–172

```
170 Операция — Ar << AttributeKey.Key
171 Возвращает Ar
```

<a id="sym-1448042"></a>

## UE::Interchange::FAttributeKey::ToString

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 174 · function

```
const FString & UE::Interchange::FAttributeKey::ToString() const
```

Границы Ctags · строки 174–177

```
176 Возвращает Key
```

<a id="sym-1448043"></a>

## UE::Interchange::FAttributeKey::ToName

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 179 · function

```
FName UE::Interchange::FAttributeKey::ToName() const
```

Возвращает результат FName с аргументами *Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает FName(*Key)
```

<a id="sym-1448044"></a>

## UE::Interchange::GetTypeHash

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 186 · function

```
uint32 UE::Interchange::GetTypeHash(const FAttributeKey & AttributeKey)
```

Возвращает результат GetTypeHash с аргументами AttributeKey.Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает GetTypeHash(AttributeKey.Key)
```

<a id="sym-1448045"></a>

## UE::Interchange::AttributeTypeToString

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 323 · prototype

```
FString UE::Interchange::AttributeTypeToString(EAttributeTypes AttributeType)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447358)

Комментарий исходника

```
Return the FString for the specified AttributeType.
```

<a id="sym-1448046"></a>

## UE::Interchange::StringToAttributeType

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 329 · prototype

```
EAttributeTypes UE::Interchange::StringToAttributeType(const FString & AttributeTypeString)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447359)

Комментарий исходника

```
Return the AttributeType for the specified FString, or return EAttributeTypes::None if the string does not match any
supported attribute type.
```

<a id="sym-1448047"></a>

## UE::Interchange::TAttributeTypeTraits::GetType

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 334 · function

```
EAttributeTypes UE::Interchange::TAttributeTypeTraits::GetType()
```

AST · строки 334–337

```
336 Возвращает EAttributeTypes::None
```

<a id="sym-1448048"></a>

## UE::Interchange::TAttributeTypeTraits::ToString

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 340 · function

```
FString UE::Interchange::TAttributeTypeTraits::ToString(const ValueType & Value)
```

Возвращает результат TEXT с аргументами "Unknown type". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–343

```
342 Возвращает TEXT("Unknown type")
```

<a id="sym-1448049"></a>

## UE::Interchange::AttributeValueToString

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 347 · prototype

```
FString UE::Interchange::AttributeValueToString(const ValueType & Value)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447360)

<a id="sym-1448050"></a>

## UE::Interchange::ENUM_CLASS_FLAGS

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 381 · function

```
UE::Interchange::ENUM_CLASS_FLAGS(EAttributeStorageResult)
```

Границы Ctags · строки 381–390

```
389 Возвращает ((Result & RefResult) != EAttributeStorageResult::None)
```

<a id="sym-1448051"></a>

## UE::Interchange::IsAttributeStorageResultSuccess

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 396 · function

```
bool UE::Interchange::IsAttributeStorageResultSuccess(const EAttributeStorageResult Result)
```

Возвращает результат HasAttributeStorageResult с аргументами Result, EAttributeStorageResult::Operation_Success. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–399

```
398 Возвращает HasAttributeStorageResult(Result, EAttributeStorageResult::Operation_Success)
```

<a id="sym-1448052"></a>

## UE::Interchange::LogAttributeStorageErrors

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 407 · prototype

```
void UE::Interchange::LogAttributeStorageErrors(const EAttributeStorageResult Result,const FString OperationName,const FAttributeKey AttributeKey)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447362)

Комментарий исходника

```
Helper function to transform an operation result into a LOG.
@param Result - The result we want to output a log for.
@param OperationName - The operation name that ended up with the specified result.
@param AttributeKey - The attribute we applied the operation to.
```

<a id="sym-1448053"></a>

## UE::Interchange::ENUM_CLASS_FLAGS

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 420 · function

```
UE::Interchange::ENUM_CLASS_FLAGS(EAttributeStorageAddOptions)
```

Границы Ctags · строки 420–428

```
427 Возвращает ((Options & RefOptions) != EAttributeStorageAddOptions::None)
```

<a id="sym-1448054"></a>

## UE::Interchange::ENUM_CLASS_FLAGS

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 439 · function

```
UE::Interchange::ENUM_CLASS_FLAGS(EAttributeProperty)
```

Границы Ctags · строки 439–447

```
446 Возвращает ((PropertyA & PropertyB) != EAttributeProperty::None)
```

<a id="sym-1448055"></a>

## UE::Interchange::FAttributeStorage::TAttributeHandle::TAttributeHandle

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 510 · prototype

```
UE::Interchange::FAttributeStorage::TAttributeHandle::TAttributeHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1448056"></a>

## UE::Interchange::FAttributeStorage::TAttributeHandle::IsValid

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 515 · prototype

```
bool UE::Interchange::FAttributeStorage::TAttributeHandle::IsValid() const
```

Комментарий исходника

```
Return true if the storage contains a valid attribute key, or false otherwise.
```

<a id="sym-1448057"></a>

## UE::Interchange::FAttributeStorage::TAttributeHandle::Get

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 517 · prototype

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::TAttributeHandle::Get(T & Value) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1449.md#sym-1448068) · [вариант 2](symbols-1449.md#sym-1448071)

<a id="sym-1448058"></a>

## UE::Interchange::FAttributeStorage::TAttributeHandle::Set

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 519 · prototype

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::TAttributeHandle::Set(const T & Value)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1449.md#sym-1448069) · [вариант 2](symbols-1449.md#sym-1448072)

<a id="sym-1448059"></a>

## UE::Interchange::FAttributeStorage::TAttributeHandle::GetKey

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 521 · prototype

```
const FAttributeKey & UE::Interchange::FAttributeStorage::TAttributeHandle::GetKey() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1448060"></a>

## UE::Interchange::FAttributeStorage::TAttributeHandle::TAttributeHandle

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 527 · prototype

```
UE::Interchange::FAttributeStorage::TAttributeHandle::TAttributeHandle(const FAttributeKey & InKey,const FAttributeStorage * InAttributeStorage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1448061"></a>

## UE::Interchange::FAttributeStorage::TAttributeHandle::TAttributeHandle

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 543 · function

```
UE::Interchange::FAttributeStorage::TAttributeHandle::TAttributeHandle(const TAttributeHandle<UnderlyingType> & Other)
```

AST · строки 543–546

```
544 Инициализирует — : TAttributeHandle(Other.Key, Other.AttributeStorage)
545 Пустое тело функции.
```

<a id="sym-1448062"></a>

## UE::Interchange::FAttributeStorage::TAttributeHandle::Get

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 550 · function

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::TAttributeHandle::Get(E & Value) const
```

AST · строки 550–553

```
552 Возвращает Base::Get((UnderlyingType&)Value)
```

<a id="sym-1448063"></a>

## UE::Interchange::FAttributeStorage::TAttributeHandle::Set

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 555 · function

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::TAttributeHandle::Set(const E & Value)
```

AST · строки 555–558

```
557 Возвращает Base::Set((const UnderlyingType&)Value)
```

<a id="sym-1448064"></a>

## UE::Interchange::FAttributeStorage::TAttributeHandle::TAttributeHandle

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 575 · function

```
UE::Interchange::FAttributeStorage::TAttributeHandle::TAttributeHandle(const TAttributeHandle<UnderlyingType> & Other)
```

AST · строки 575–578

```
576 Инициализирует — : TAttributeHandle(Other.Key, Other.AttributeStorage)
577 Пустое тело функции.
```

<a id="sym-1448065"></a>

## UE::Interchange::FAttributeStorage::TAttributeHandle::Get

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 580 · function

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::TAttributeHandle::Get(B & Value) const
```

AST · строки 580–583

```
582 Возвращает Base::Get((UnderlyingType&)Value)
```

<a id="sym-1448066"></a>

## UE::Interchange::FAttributeStorage::TAttributeHandle::Set

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 585 · function

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::TAttributeHandle::Set(const B & Value)
```

AST · строки 585–588

```
587 Возвращает Base::Set((const UnderlyingType&)Value)
```

<a id="sym-1448067"></a>

## UE::Interchange::FAttributeStorage::TAttributeHandle::TAttributeHandle

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 605 · function

```
UE::Interchange::FAttributeStorage::TAttributeHandle::TAttributeHandle(const TAttributeHandle<TArray<UnderlyingType>> & Other)
```

AST · строки 605–608

```
606 Инициализирует — : TAttributeHandle(Other.Key, Other.AttributeStorage)
607 Пустое тело функции.
```

<a id="sym-1448068"></a>

## UE::Interchange::FAttributeStorage::TAttributeHandle::Get

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 610 · function

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::TAttributeHandle::Get(T & Value) const
```

AST · строки 610–613

```
612 Возвращает Base::Get((TArray<UnderlyingType>&)Value)
```

<a id="sym-1448069"></a>

## UE::Interchange::FAttributeStorage::TAttributeHandle::Set

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 615 · function

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::TAttributeHandle::Set(const T & Value)
```

AST · строки 615–618

```
617 Возвращает Base::Set((const TArray<UnderlyingType>&)Value)
```

<a id="sym-1448070"></a>

## UE::Interchange::FAttributeStorage::TAttributeHandle::TAttributeHandle

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 635 · function

```
UE::Interchange::FAttributeStorage::TAttributeHandle::TAttributeHandle(const TAttributeHandle<TArray<UnderlyingType>> & Other)
```

AST · строки 635–638

```
636 Инициализирует — : TAttributeHandle(Other.Key, Other.AttributeStorage)
637 Пустое тело функции.
```

<a id="sym-1448071"></a>

## UE::Interchange::FAttributeStorage::TAttributeHandle::Get

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 640 · function

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::TAttributeHandle::Get(T & Value) const
```

AST · строки 640–643

```
642 Возвращает Base::Get((TArray<UnderlyingType>&)Value)
```

<a id="sym-1448072"></a>

## UE::Interchange::FAttributeStorage::TAttributeHandle::Set

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 645 · function

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::TAttributeHandle::Set(const T & Value)
```

AST · строки 645–648

```
647 Возвращает Base::Set((const TArray<UnderlyingType>&)Value)
```

<a id="sym-1448073"></a>

## UE::Interchange::FAttributeStorage::FAttributeStorage

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 654 · prototype

```
UE::Interchange::FAttributeStorage::FAttributeStorage()
```

Явное объявление · строки 654–654

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1448074"></a>

## UE::Interchange::FAttributeStorage::FAttributeStorage

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 656 · prototype

```
UE::Interchange::FAttributeStorage::FAttributeStorage(const FAttributeStorage & Other)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447363)

<a id="sym-1448075"></a>

## UE::Interchange::FAttributeStorage::operator =

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 658 · prototype

```
FAttributeStorage & UE::Interchange::FAttributeStorage::operator =(const FAttributeStorage & Other)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447364)

<a id="sym-1448076"></a>

## UE::Interchange::FAttributeStorage::RegisterAttribute

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 672 · prototype

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::RegisterAttribute(const FAttributeKey & ElementAttributeKey,const T & DefaultValue,EAttributeProperty AttributeProperty=EAttributeProperty::None)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447371)

Комментарий исходника

```
Register an attribute in the storage. Return success if the attribute was properly added, or there is an existing
attribute of the same type. Return an error otherwise.

@Param ElementAttributeKey - the storage key (the path) of the attribute.
@Param DefaultValue - the default value for the registered attribute.

@note Possible errors:
- Key exists with a different type.
- Storage is corrupted.
```

<a id="sym-1448077"></a>

## UE::Interchange::FAttributeStorage::RegisterAttribute

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 676 · function

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::RegisterAttribute(const FAttributeKey & ElementAttributeKey,const E & DefaultValue,EAttributeProperty AttributeProperty=EAttributeProperty::None)
```

AST · строки 676–680

```
678 Операция — using UnderlyingType = std::underlying_type_t<E>;
679 Возвращает RegisterAttribute<UnderlyingType>(ElementAttributeKey, (const UnderlyingType&)DefaultValue, AttributeProperty)
```

<a id="sym-1448078"></a>

## UE::Interchange::FAttributeStorage::RegisterAttribute

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 684 · function

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::RegisterAttribute(const FAttributeKey & ElementAttributeKey,const B & DefaultValue,EAttributeProperty AttributeProperty=EAttributeProperty::None)
```

AST · строки 684–688

```
686 Операция — using UnderlyingType = uint8;
687 Возвращает RegisterAttribute<UnderlyingType>(ElementAttributeKey, (const UnderlyingType&)DefaultValue, AttributeProperty)
```

<a id="sym-1448079"></a>

## UE::Interchange::FAttributeStorage::RegisterAttribute

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 692 · function

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::RegisterAttribute(const FAttributeKey & ElementAttributeKey,const T & DefaultValue,EAttributeProperty AttributeProperty=EAttributeProperty::None)
```

AST · строки 692–696

```
694 Операция — using UnderlyingType = std::underlying_type_t<typename T::ElementType>;
695 Возвращает RegisterAttribute<TArray<UnderlyingType>>(ElementAttributeKey, (const TArray<UnderlyingType>&)DefaultValue, AttributeProperty)
```

<a id="sym-1448080"></a>

## UE::Interchange::FAttributeStorage::RegisterAttribute

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 700 · function

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::RegisterAttribute(const FAttributeKey & ElementAttributeKey,const T & DefaultValue,EAttributeProperty AttributeProperty=EAttributeProperty::None)
```

AST · строки 700–704

```
702 Операция — using UnderlyingType = uint8;
703 Возвращает RegisterAttribute<TArray<uint8>>(ElementAttributeKey, (const TArray<uint8>&)DefaultValue, AttributeProperty)
```

<a id="sym-1448081"></a>

## UE::Interchange::FAttributeStorage::UnregisterAttribute

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 715 · prototype

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::UnregisterAttribute(const FAttributeKey & ElementAttributeKey)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447372)

Комментарий исходника

```
Remove an attribute from the storage.

@param ElementAttributeKey - the storage key (the path) of the attribute to remove.

@note Possible errors:
- Key does not exist.
- Internal storage structure removal error.
```

<a id="sym-1448082"></a>

## UE::Interchange::FAttributeStorage::GetAttribute

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 729 · prototype

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::GetAttribute(const FAttributeKey & ElementAttributeKey,T & OutValue) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447373)

Комментарий исходника

```
Retrieve a copy of an attribute value. Return success if the attribute is added.

@param ElementAttributeKey is the storage key (the path) of the attribute.
@param OutValue the reference value where we copy of the attribute value.

@note Possible errors
- Key do not exist
- Key exist with a different type
- Key exist with a wrong size
```

<a id="sym-1448083"></a>

## UE::Interchange::FAttributeStorage::GetAttribute

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 733 · function

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::GetAttribute(const FAttributeKey & ElementAttributeKey,E & OutValue) const
```

AST · строки 733–737

```
735 Операция — using UnderlyingType = std::underlying_type_t<E>;
736 Возвращает GetAttribute<UnderlyingType>(ElementAttributeKey, OutValue)
```

<a id="sym-1448084"></a>

## UE::Interchange::FAttributeStorage::GetAttribute

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 741 · function

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::GetAttribute(const FAttributeKey & ElementAttributeKey,B & OutValue) const
```

AST · строки 741–745

```
743 Операция — using UnderlyingType = uint8;
744 Возвращает GetAttribute<UnderlyingType>(ElementAttributeKey, OutValue)
```

<a id="sym-1448085"></a>

## UE::Interchange::FAttributeStorage::GetAttribute

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 749 · function

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::GetAttribute(const FAttributeKey & ElementAttributeKey,ArrayOfE & OutValue) const
```

AST · строки 749–753

```
751 Операция — using UnderlyingType = std::underlying_type_t<typename ArrayOfE::ElementType>;
752 Возвращает GetAttribute<TArray<UnderlyingType>>(ElementAttributeKey, (TArray<UnderlyingType>&)OutValue)
```

<a id="sym-1448086"></a>

## UE::Interchange::FAttributeStorage::GetAttribute

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 757 · function

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::GetAttribute(const FAttributeKey & ElementAttributeKey,ArrayOfB & OutValue) const
```

AST · строки 757–761

```
759 Операция — using UnderlyingType = uint8;
760 Возвращает GetAttribute<TArray<uint8>>(ElementAttributeKey, (TArray<uint8>&)OutValue)
```

<a id="sym-1448087"></a>

## UE::Interchange::FAttributeStorage::GetAttributeHandle

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 770 · prototype

```
TAttributeHandle<T> UE::Interchange::FAttributeStorage::GetAttributeHandle(const FAttributeKey & ElementAttributeKey) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447374)

Комментарий исходника

```
Return an attribute handle for the specified attribute. This handle is a compile type check and is use to get and set the attribute value type.
The function will assert if the key is missing or the type doesn't match the specified template type.

@param ElementAttributeKey - the storage key (the path) of the attribute.
```

<a id="sym-1448088"></a>

## UE::Interchange::FAttributeStorage::GetAttributeHandle

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 774 · function

```
TAttributeHandle<E> UE::Interchange::FAttributeStorage::GetAttributeHandle(const FAttributeKey & ElementAttributeKey) const
```

AST · строки 774–778

```
776 Операция — using UnderlyingType = std::underlying_type_t<E>;
777 Возвращает (TAttributeHandle<E>)GetAttributeHandle<UnderlyingType>(ElementAttributeKey)
```

<a id="sym-1448089"></a>

## UE::Interchange::FAttributeStorage::GetAttributeHandle

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 782 · function

```
TAttributeHandle<B> UE::Interchange::FAttributeStorage::GetAttributeHandle(const FAttributeKey & ElementAttributeKey) const
```

AST · строки 782–786

```
784 Операция — using UnderlyingType = uint8;
785 Возвращает (TAttributeHandle<B>)GetAttributeHandle<UnderlyingType>(ElementAttributeKey)
```

<a id="sym-1448090"></a>

## UE::Interchange::FAttributeStorage::GetAttributeHandle

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 790 · function

```
TAttributeHandle<ArrayOfE> UE::Interchange::FAttributeStorage::GetAttributeHandle(const FAttributeKey & ElementAttributeKey) const
```

AST · строки 790–794

```
792 Операция — using UnderlyingType = std::underlying_type_t<typename ArrayOfE::ElementType>;
793 Возвращает (TAttributeHandle<ArrayOfE>)GetAttributeHandle<TArray<UnderlyingType>>(ElementAttributeKey)
```

<a id="sym-1448091"></a>

## UE::Interchange::FAttributeStorage::GetAttributeHandle

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 798 · function

```
TAttributeHandle<ArrayOfB> UE::Interchange::FAttributeStorage::GetAttributeHandle(const FAttributeKey & ElementAttributeKey) const
```

AST · строки 798–802

```
800 Операция — using UnderlyingType = uint8;
801 Возвращает (TAttributeHandle<ArrayOfB>)GetAttributeHandle<TArray<UnderlyingType>>(ElementAttributeKey)
```

<a id="sym-1448092"></a>

## UE::Interchange::FAttributeStorage::GetAttributeType

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 810 · prototype

```
EAttributeTypes UE::Interchange::FAttributeStorage::GetAttributeType(const FAttributeKey & ElementAttributeKey) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447375)

Комментарий исходника

```
Return the attribute type if the key exists, or None if the key is missing.

@param ElementAttributeKey - the storage key (the path) of the attribute.
```

<a id="sym-1448093"></a>

## UE::Interchange::FAttributeStorage::ContainAttribute

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 818 · prototype

```
bool UE::Interchange::FAttributeStorage::ContainAttribute(const FAttributeKey & ElementAttributeKey) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447376)

Комментарий исходника

```
Return true if the attribute key points to an existing attribute in the storage. Return false otherwise.

@param ElementAttributeKey - the storage key (the path) of the attribute.
```

<a id="sym-1448094"></a>

## UE::Interchange::FAttributeStorage::GetAttributeKeys

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 824 · prototype

```
void UE::Interchange::FAttributeStorage::GetAttributeKeys(TArray<FAttributeKey> & AttributeKeys) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447377)

Комментарий исходника

```
Retrieve the array of keys that can be used to iterate and do reflection on the storage content.
```

<a id="sym-1448095"></a>

## UE::Interchange::FAttributeStorage::GetAttributeHash

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 832 · prototype

```
FGuid UE::Interchange::FAttributeStorage::GetAttributeHash(const FAttributeKey & ElementAttributeKey) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447378)

Комментарий исходника

```
Return an FGuid built from the FSHA1 of the specified attribute data. If the attribute does not exist, return an empty FGUID.

@param ElementAttributeKey - the storage key (the path) of the attribute.
```

<a id="sym-1448096"></a>

## UE::Interchange::FAttributeStorage::GetAttributeHash

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 841 · prototype

```
bool UE::Interchange::FAttributeStorage::GetAttributeHash(const FAttributeKey & ElementAttributeKey,FGuid & OutGuid) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447379)

Комментарий исходника

```
This function fills the OutGuid with the hash of the specified attribute. Return true if the attribute exists and the OutGuid was assigned, or false otherwise without touching the OutGuid.

@param ElementAttributeKey - the storage key (the path) of the attribute.
@param OutGuid - where we put the attribute hash.
```

<a id="sym-1448097"></a>

## UE::Interchange::FAttributeStorage::GetStorageHash

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 850 · prototype

```
FGuid UE::Interchange::FAttributeStorage::GetStorageHash() const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447380)

Комментарий исходника

```
Return an FGuid built from the FSHA1 of all the attribute data contained in the node.
The data includes the UniqueID and the DisplayLabel.

@note the attributes are sorted by key when building the FSHA1 data. The hash will be deterministic for the same data whatever
the order we add the attributes.
```

<a id="sym-1448098"></a>

## UE::Interchange::FAttributeStorage::CompareStorage

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 862 · prototype

```
void UE::Interchange::FAttributeStorage::CompareStorage(const FAttributeStorage & BaseStorage,const FAttributeStorage & VersionStorage,TArray<FAttributeKey> & RemovedAttributes,TArray<FAttributeKey> & AddedAttributes,TArray<FAttributeKey> & ModifiedAttributes)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447382)

Комментарий исходника

```
Compare two storage objects to know which properties were modified/added/removed.

@param BaseStorage - The reference storage.
@param VersionStorage - The storage with the changes.
@param RemovedAttribute - All attributes that are in base storage but not in version storage. Contains keys that are only valid for the base storage.
@param AddedAttributes - All attributes that are in version storage but not in base storage. Contains keys that are only valid for the version storage.
@param ModifiedAttributes - All attributes that are in both storage but have a different hash (different value).
```

<a id="sym-1448099"></a>

## UE::Interchange::FAttributeStorage::CopyStorageAttributes

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 873 · prototype

```
void UE::Interchange::FAttributeStorage::CopyStorageAttributes(const FAttributeStorage & SourceStorage,FAttributeStorage & DestinationStorage,const TArray<FAttributeKey> & AttributeKeys)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447385)

Комментарий исходника

```
Copy an array of attributes from the source storage to the destination storage. If the attribute already exists in the destination, the value will be updated.
If a key does not exist in the source it will not be copied/created in the destination.

@param SourceStorage - The storage source.
@param DestinationStorage - The storage destination.
@param AttributeKeys - All attributes that must be copied from the source to the destination.
```

<a id="sym-1448100"></a>

## UE::Interchange::FAttributeStorage::CopyStorageAttributes

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 884 · prototype

```
void UE::Interchange::FAttributeStorage::CopyStorageAttributes(const FAttributeStorage & SourceStorage,FAttributeStorage & DestinationStorage,const TArray<TPair<FAttributeKey,FAttributeKey>> & SrcDestAttributeKeys)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447384)

Комментарий исходника

```
Copy an array of attributes from the source storage to the destination storage. If the attribute already exists in the destination, the value will be updated.
If a key does not exist in the source it will not be copied/created in the destination.

@param SourceStorage - The storage source.
@param DestinationStorage - The storage destination.
@param SrcDestAttributeKeys - All attributes that must be copied from the source to the destination, with a new key name.
```

<a id="sym-1448101"></a>

## UE::Interchange::FAttributeStorage::GetDefragRatio

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 891 · function

```
float UE::Interchange::FAttributeStorage::GetDefragRatio() const
```

AST · строки 891–894

```
893 Возвращает DefragRatio
```

<a id="sym-1448102"></a>

## UE::Interchange::FAttributeStorage::SetDefragRatio

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 897 · prototype

```
void UE::Interchange::FAttributeStorage::SetDefragRatio(const float InDefragRatio)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447386)

Комментарий исходника

```
Set the defrag ratio. See GetDefragRatio() for the defrag documentation.
```

<a id="sym-1448103"></a>

## UE::Interchange::operator <<

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 899 · function

```
FArchive & UE::Interchange::operator <<(FArchive & Ar,FAttributeStorage & Storage)
```

Границы Ctags · строки 899–912

```
901 Операция — Ar << Storage.FragmentedMemoryCost
902 Операция — Ar << Storage.DefragRatio
903 Операция — Ar << Storage.AttributeAllocationTable
904 Операция — Ar << Storage.AttributeStorage
906 Если (Ar.IsLoading())
908   Вызывает Storage.UpdateAllocationCount()
911 Возвращает Ar
```

<a id="sym-1448104"></a>

## UE::Interchange::FAttributeStorage::Reserve

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 920 · prototype

```
void UE::Interchange::FAttributeStorage::Reserve(int64 NewAttributeCount,int64 NewStorageSize)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447387)

Комментарий исходника

```
Reserve the allocation table and the storage data.

@param NewAttributeCount: The number of attributes we want to reserve. Passing a zero value does not reserve attribute count.
@param NewStorageSize: The size of the storage all the new attributes will need. Passing a zero value do not reserve storage size.
```

<a id="sym-1448105"></a>

## UE::Interchange::FAttributeStorage::FAttributeAllocationInfo::FAttributeAllocationInfo

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 928 · function

```
UE::Interchange::FAttributeStorage::FAttributeAllocationInfo::FAttributeAllocationInfo()
```

AST · строки 928–928

```
928 Пустое тело функции.
```

<a id="sym-1448106"></a>

## UE::Interchange::FAttributeStorage::FAttributeAllocationInfo::operator ==

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 941 · function

```
bool UE::Interchange::FAttributeStorage::FAttributeAllocationInfo::operator ==(const FAttributeAllocationInfo & Other) const
```

AST · строки 941–949

```
944 Возвращает Offsets == Other.Offsets && Sizes == Other.Sizes && Type == Other.Type && Property == Other.Property && Hash == Other.Hash
```

<a id="sym-1448107"></a>

## UE::Interchange::FAttributeStorage::operator <<

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 952 · function

```
FArchive & UE::Interchange::FAttributeStorage::operator <<(FArchive & Ar,FAttributeAllocationInfo & AttributeAllocationInfo)
```

Границы Ctags · строки 952–977

```
954 Вызывает Ar.UsingCustomVersion(FInterchangeCustomVersion::GUID)
956 Если (Ar.IsLoading() && Ar.CustomVer(FInterchangeCustomVersion::GUID) < FInterchangeCustomVersion::MultipleAllocationsPerAttributeInStorageFixed)
959   Объявляет — uint64 OldOffset;
960   Операция — Ar << OldOffset
961   Записывает в AttributeAllocationInfo.Offsets значение {OldOffset}
963   Объявляет — uint64 OldSize;
964   Операция — Ar << OldSize
965   Записывает в AttributeAllocationInfo.Sizes значение {OldSize}
967 Иначе
969   Операция — Ar << AttributeAllocationInfo.Offsets
970   Операция — Ar << AttributeAllocationInfo.Sizes
973 Операция — Ar << AttributeAllocationInfo.Type
974 Операция — Ar << AttributeAllocationInfo.Property
975 Операция — Ar << AttributeAllocationInfo.Hash
976 Возвращает Ar
```

<a id="sym-1448108"></a>

## UE::Interchange::FAttributeStorage::AreAllocationInfosEqual

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 989 · prototype

```
bool UE::Interchange::FAttributeStorage::AreAllocationInfosEqual(const FAttributeKey & BaseKey,const FAttributeAllocationInfo & BaseInfo,const FAttributeStorage & VersionStorage,const FAttributeAllocationInfo & VersionInfo) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447381)

Комментарий исходника

```
Compare two allocation infos. Returns true if they are equal

@param BaseKey - The reference key.
@param BaseInfo - The reference allocation info.
@param VersionStorage - The storage with the changes.
@param VersionInfo - The allocation info to compare BaseInfo with.
```

<a id="sym-1448109"></a>

## UE::Interchange::FAttributeStorage::SetAttribute

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 1002 · prototype

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::SetAttribute(const FAttributeKey & ElementAttributeKey,const T & Value)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447388)

Комментарий исходника

```
Set an attribute value into the storage. Return success if the attribute was properly set.

@param ElementAttributeKey is the storage key (the path) of the attribute
@param Value is the value we want to add to the storage

@note Possible errors
- Key exist with a different type
- Key exist with a wrong size
```

<a id="sym-1448110"></a>

## UE::Interchange::FAttributeStorage::SetAttribute

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 1005 · prototype

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::SetAttribute(FAttributeAllocationInfo * AttributeAllocationInfo,const T & Value)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447394)

<a id="sym-1448111"></a>

## UE::Interchange::FAttributeStorage::DefragInternal

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 1008 · prototype

```
void UE::Interchange::FAttributeStorage::DefragInternal()
```

[Разбор связанной реализации](symbols-1448.md#sym-1447392)

Комментарий исходника

```
Defrag the storage by using memmove on the attribute store after a hole in the storage.
```

<a id="sym-1448112"></a>

## UE::Interchange::FAttributeStorage::GetValueSize

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 1012 · function

```
uint64 UE::Interchange::FAttributeStorage::GetValueSize(const T & Value)
```

AST · строки 1012–1015

```
1014 Возвращает 1
```

<a id="sym-1448113"></a>

## UE::Interchange::FAttributeStorage::GetFStringViewAttributeFromStorage

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 1017 · prototype

```
const FStringView UE::Interchange::FAttributeStorage::GetFStringViewAttributeFromStorage(const uint8 * StorageData,const FAttributeAllocationInfo * AttributeAllocationInfo,int32 ElementIndex=0) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447389)

<a id="sym-1448114"></a>

## UE::Interchange::FAttributeStorage::MultiSizeSetAttribute

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 1020 · prototype

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::MultiSizeSetAttribute(FAttributeAllocationInfo * AttributeAllocationInfo,int32 TargetAllocationIndex,const MultiSizeType & Value,const void * SourceDataPtr,bool & bOutNeedsDefrag)
```

[Разбор связанной реализации](symbols-1448.md#sym-1447390)

<a id="sym-1448115"></a>

## UE::Interchange::FAttributeStorage::GenericArrayGetAttribute

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 1023 · prototype

```
EAttributeStorageResult UE::Interchange::FAttributeStorage::GenericArrayGetAttribute(const FAttributeKey & ElementAttributeKey,ArrayType & OutValue) const
```

[Разбор связанной реализации](symbols-1448.md#sym-1447391)

<a id="sym-1448116"></a>

## UE::Interchange::FAttributeStorage::UpdateAllocationInfoHash

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 1028 · prototype

```
void UE::Interchange::FAttributeStorage::UpdateAllocationInfoHash(FAttributeAllocationInfo & AllocationInfo)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2716](symbols-1448.md#sym-1447394)

<a id="sym-1448117"></a>

## UE::Interchange::FAttributeStorage::UpdateAllocationCount

Source/Runtime/Interchange/Core/Public/Types/AttributeStorage.h, строка 1030 · prototype

```
void UE::Interchange::FAttributeStorage::UpdateAllocationCount()
```

[Разбор связанной реализации](symbols-1448.md#sym-1447396)

<a id="sym-1448118"></a>

## FInterchangeLODMeshData::FInterchangeLODMeshData

Source/Runtime/Interchange/Core/Public/Types/InterchangeLODMeshData.h, строка 39 · function

```
FInterchangeLODMeshData::FInterchangeLODMeshData()
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-1448119"></a>

## FInterchangeLODMeshData::FInterchangeLODMeshData

Source/Runtime/Interchange/Core/Public/Types/InterchangeLODMeshData.h, строка 43 · function

```
FInterchangeLODMeshData::FInterchangeLODMeshData(const FString & InMeshUid)
```

AST · строки 43–47

```
45 Инициализирует — : MeshUid(InMeshUid)
46 Пустое тело функции.
```

<a id="sym-1448120"></a>

## FInterchangeLODMeshData::FInterchangeLODMeshData

Source/Runtime/Interchange/Core/Public/Types/InterchangeLODMeshData.h, строка 49 · function

```
FInterchangeLODMeshData::FInterchangeLODMeshData(const FString & InMeshUid,const FTransform & InTransform)
```

AST · строки 49–55

```
52 Инициализирует — : MeshUid(InMeshUid) , Transform(InTransform)
54 Пустое тело функции.
```

<a id="sym-1448121"></a>

## FInterchangeLODMeshData::FInterchangeLODMeshData

Source/Runtime/Interchange/Core/Public/Types/InterchangeLODMeshData.h, строка 57 · function

```
FInterchangeLODMeshData::FInterchangeLODMeshData(const FString & InMeshUid,const FString & InSceneNodeName,const FTransform & InTransform,const FTransform & InGeometricTransform)
```

AST · строки 57–65

```
60 Инициализирует — : MeshUid(InMeshUid) , SceneNodeName(InSceneNodeName) , Transform(InTransform) , GeometricTransform(InGeometricTransform)
64 Пустое тело функции.
```

<a id="sym-1448122"></a>

## FInterchangeLODMeshData::ToString

Source/Runtime/Interchange/Core/Public/Types/InterchangeLODMeshData.h, строка 67 · function

```
FString FInterchangeLODMeshData::ToString() const
```

AST · строки 67–70

```
69 Возвращает FString::Printf(TEXT("NodeUid=%s SceneNodeName=%s Transform=%s GeometricTransform=%s"), *MeshUid, *SceneNodeName, *Transform.ToString(), *GeometricTransform.ToString())
```

<a id="sym-1448123"></a>

## FInterchangeLODMeshData::NumberOfAttributes

Source/Runtime/Interchange/Core/Public/Types/InterchangeLODMeshData.h, строка 73 · function

```
int32 FInterchangeLODMeshData::NumberOfAttributes()
```

AST · строки 73–73

```
73 Возвращает 4
```

<a id="sym-1448124"></a>

## UInterchangeAnalyticsHandlerBase::GetDefaultAnalyticsCategoryName

Source/Runtime/Interchange/Engine/Private/InterchangeAnalyticsHandlerBase.cpp, строка 7 · function

```
FString UInterchangeAnalyticsHandlerBase::GetDefaultAnalyticsCategoryName(EInterchangeAnalyticsDefaultCategory DefaultCategory)
```

AST с фрагментами · строки 7–36

```
9 Вложенное определение — static const FString CategoryNames[(size_t)EInterchangeAnalyticsDefaultCategory::InterchangeAnalyticsCategory_COUNT]
```

<a id="sym-1448125"></a>

## UInterchangeAnalyticsHandlerBase::CreateAnalyticsIDAttribute

Source/Runtime/Interchange/Engine/Private/InterchangeAnalyticsHandlerBase.cpp, строка 38 · function

```
FAnalyticsEventAttribute UInterchangeAnalyticsHandlerBase::CreateAnalyticsIDAttribute(FGuid AnalyticsID)
```

AST · строки 38–42

```
40 Вызывает ensure(AnalyticsID.IsValid())
41 Возвращает FAnalyticsEventAttribute(TEXT("InterchangeAnalyticsGUID"), AnalyticsID.ToString())
```

<a id="sym-1448126"></a>

## UInterchangeAnalyticsHandlerBase::GetPipelineAnalyticsEventIdentifier

Source/Runtime/Interchange/Engine/Private/InterchangeAnalyticsHandlerBase.cpp, строка 44 · function

```
FString UInterchangeAnalyticsHandlerBase::GetPipelineAnalyticsEventIdentifier()
```

AST · строки 44–48

```
46 Объявляет — const static FString PipelineAnalyticsEventIdentifier = TEXT("Interchange.Usage.Import.Pipeline");
47 Возвращает PipelineAnalyticsEventIdentifier
```

<a id="sym-1448127"></a>

## UInterchangeAnalyticsHandlerBase::GetImportResultEventIdentifier

Source/Runtime/Interchange/Engine/Private/InterchangeAnalyticsHandlerBase.cpp, строка 50 · function

```
FString UInterchangeAnalyticsHandlerBase::GetImportResultEventIdentifier()
```

AST · строки 50–54

```
52 Объявляет — const static FString ImportResultEventIdentifier = TEXT("Interchange.Usage.ImportResult");
53 Возвращает ImportResultEventIdentifier
```

<a id="sym-1448128"></a>

## UInterchangeAnalyticsHandlerBase::SetGUID

Source/Runtime/Interchange/Engine/Private/InterchangeAnalyticsHandlerBase.cpp, строка 56 · function

```
void UInterchangeAnalyticsHandlerBase::SetGUID(const FGuid & InGUID)
```

AST · строки 56–64

```
58 Если (AnalyticsID.IsValid())
60   Завершает вызов без значения
63 Записывает в AnalyticsID значение InGUID
```

<a id="sym-1448129"></a>

## UInterchangeAnalyticsHandlerBase::Append

Source/Runtime/Interchange/Engine/Private/InterchangeAnalyticsHandlerBase.cpp, строка 66 · function

```
void UInterchangeAnalyticsHandlerBase::Append(const FString & Identifier,const TArray<FAnalyticsEventAttribute> & ToAdd)
```

AST · строки 66–70

```
68 Объявляет — FScopeLock ScopeLock(&CriticalSection);
69 Вызывает Execute_Append(Identifier, ToAdd)
```

<a id="sym-1448130"></a>

## UInterchangeAnalyticsHandlerBase::Add

Source/Runtime/Interchange/Engine/Private/InterchangeAnalyticsHandlerBase.cpp, строка 72 · function

```
void UInterchangeAnalyticsHandlerBase::Add(const FString & Identifier,const FAnalyticsEventAttribute & Entry)
```

AST · строки 72–76

```
74 Объявляет — FScopeLock ScopeLock(&CriticalSection);
75 Вызывает Execute_Add(Identifier, Entry)
```

<a id="sym-1448131"></a>

## UInterchangeAnalyticsHandlerBase::Clear

Source/Runtime/Interchange/Engine/Private/InterchangeAnalyticsHandlerBase.cpp, строка 78 · function

```
void UInterchangeAnalyticsHandlerBase::Clear(const FString & Identifier)
```

AST · строки 78–82

```
80 Объявляет — FScopeLock ScopeLock(&CriticalSection);
81 Вызывает Execute_Clear(Identifier)
```

<a id="sym-1448132"></a>

## UInterchangeAnalyticsHandlerBase::Flush

Source/Runtime/Interchange/Engine/Private/InterchangeAnalyticsHandlerBase.cpp, строка 84 · function

```
void UInterchangeAnalyticsHandlerBase::Flush()
```

AST · строки 84–88

```
86 Объявляет — FScopeLock ScopeLock(&CriticalSection);
87 Вызывает Execute_Flush()
```

<a id="sym-1448133"></a>

## UInterchangeAnalyticsHandlerBase::GetAnalyticsIDAttribute

Source/Runtime/Interchange/Engine/Private/InterchangeAnalyticsHandlerBase.cpp, строка 90 · function

```
FAnalyticsEventAttribute UInterchangeAnalyticsHandlerBase::GetAnalyticsIDAttribute() const
```

AST · строки 90–94

```
92 Вызывает ensure(AnalyticsID.IsValid())
93 Возвращает CreateAnalyticsIDAttribute(AnalyticsID)
```

<a id="sym-1448134"></a>

## UInterchangeAssetImportData::GetPipelineClassPerName

Source/Runtime/Interchange/Engine/Private/InterchangeAssetImportData.cpp, строка 19 · function

```
TMap<FString,UClass * > UInterchangeAssetImportData::GetPipelineClassPerName()
```

AST · строки 19–34

```
21 Объявляет — TMap<FString, UClass*> ClassPerName;
23 Объявляет — TArray<UClass*> PipelineCandidates;
24 Вызывает UInterchangeManager::GetInterchangeManager().FindPipelineCandidate(PipelineCandidates)
26 Вызывает ClassPerName.Reserve(PipelineCandidates.NumBytes())
28 Перебор — for (UClass* PipelineClass : PipelineCandidates)
30   Вызывает ClassPerName.Add(PipelineClass->GetFullName(), PipelineClass)
33 Возвращает ClassPerName
```

<a id="sym-1448135"></a>

## UInterchangeAssetImportData::PostLoad

Source/Runtime/Interchange/Engine/Private/InterchangeAssetImportData.cpp, строка 36 · function

```
void UInterchangeAssetImportData::PostLoad()
```

AST · строки 36–65

```
38 Вызывает Super::PostLoad()
40 Если (NodeContainer_DEPRECATED)
42   Объявляет — bool HasNulls = false;
43   Вызывает NodeContainer_DEPRECATED->IterateNodes([&HasNulls](const FString&UID, UInterchangeBaseNode*Node) { HasNulls |= !Node; })
48   Если (!HasNulls)
50     Вызывает SetNodeContainer(NodeContainer_DEPRECATED.Get())
52     Записывает в NodeContainer_DEPRECATED значение nullptr
54   Иначе
56     Вызывает UE_LOGF(LogInterchangeEngine, Display, "Missing Interchange reimport data for %ls", *this->GetOuter()->GetFullName())
60 Если (Pipelines_DEPRECATED.Num() > 0)
62   Вызывает SetPipelines(Pipelines_DEPRECATED)
63   Вызывает Pipelines_DEPRECATED.Empty()
```

<a id="sym-1448136"></a>

## UInterchangeAssetImportData::PostLoad::__anon1137e56c0102

Source/Runtime/Interchange/Engine/Private/InterchangeAssetImportData.cpp, строка 44 · function

```
UInterchangeAssetImportData::PostLoad::__anon1137e56c0102(const FString&UID, UInterchangeBaseNode*Node)
```

Лямбда AST · строки 44–46

```
43 Захват лямбды — [&HasNulls]
45 Обновляет HasNulls операцией |= с !Node
```

<a id="sym-1448137"></a>

## DeSerializeTranslatorSettings

Source/Runtime/Interchange/Engine/Private/InterchangeAssetImportData.cpp, строка 67 · function

```
UObject * DeSerializeTranslatorSettings(const FString & TranslatorSettingsStr,UClass * TranslatorSettingsClass)
```

AST · строки 67–81

```
69 Объявляет — UInterchangeTranslatorSettings* GeneratedTranslatorSettings = NewObject<UInterchangeTranslatorSettings>(GetTransientPackage(), TranslatorSettingsClass);
70 Вызывает GeneratedTranslatorSettings->ClearInternalFlags(EInternalObjectFlags::Async)
72 Объявляет — TSharedPtr<FJsonObject> RootObject;
73 Объявляет — TSharedRef< TJsonReader<> > JsonReader = TJsonReaderFactory<>::Create(TranslatorSettingsStr);
74 Если (FJsonSerializer::Deserialize(JsonReader, RootObject))
76   Объявляет — const TSharedPtr<FJsonObject> JsonTranslatorSettingsProperties = RootObject->GetObjectField(TEXT("GeneratedTranslatorSettings"));
77   Вызывает FJsonObjectConverter::JsonObjectToUStruct(JsonTranslatorSettingsProperties.ToSharedRef(), TranslatorSettingsClass, GeneratedTranslatorSettings, 0, 0)
80 Возвращает GeneratedTranslatorSettings
```

<a id="sym-1448138"></a>

## SerializeTranslatorSettings

Source/Runtime/Interchange/Engine/Private/InterchangeAssetImportData.cpp, строка 83 · function

```
FString SerializeTranslatorSettings(UObject * TranslatorSettings)
```

AST · строки 83–103

```
85 Если (UClass* TranslatorSettingsClass = TranslatorSettings->GetClass())
87   Объявляет — TSharedRef<FJsonObject> RootObject = MakeShareable(new FJsonObject);
88   Объявляет — TSharedRef<FJsonObject> TranslatorSettingsPropertiesObject = MakeShareable(new FJsonObject);
89   Если (FJsonObjectConverter::UStructToJsonObject(TranslatorSettingsClass, TranslatorSettings, TranslatorSettingsPropertiesObject, 0, 0))
91     Вызывает RootObject->SetField(TEXT("GeneratedTranslatorSettings"), MakeShareable(new FJsonValueObject(TranslatorSettingsPropertiesObject)))
94   Объявляет — FString Json;
95   Объявляет — TSharedRef<TJsonWriter<> > JsonWriter = TJsonWriterFactory<>::Create(&Json, 0);
96   Если (FJsonSerializer::Serialize(RootObject, JsonWriter))
98     Возвращает Json
102 Возвращает TEXT("")
```

<a id="sym-1448139"></a>

## DeSerializePipeline

Source/Runtime/Interchange/Engine/Private/InterchangeAssetImportData.cpp, строка 106 · function

```
UObject * DeSerializePipeline(const FString & PipelineStr,UClass * PipelineClass)
```

AST · строки 106–129

```
109 Объявляет — UObject* GeneratedPipeline = NewObject<UObject>(GetTransientPackage(), PipelineClass);
111 Объявляет — TSharedPtr<FJsonObject> RootObject;
112 Объявляет — TSharedRef< TJsonReader<> > JsonReader = TJsonReaderFactory<>::Create(PipelineStr);
113 Если (FJsonSerializer::Deserialize(JsonReader, RootObject))
115   Объявляет — const TSharedPtr<FJsonObject> JsonPipelineProperties = RootObject->GetObjectField(TEXT("GeneratedPipeline"));
116   Вызывает FJsonObjectConverter::JsonObjectToUStruct(JsonPipelineProperties.ToSharedRef(), PipelineClass, GeneratedPipeline, 0, 0)
119 Если (UInterchangePipelineBase* InterchangePipelineBase = Cast<UInterchangePipelineBase>(GeneratedPipeline))
121   Вызывает InterchangePipelineBase->UpdateWeakObjectPtrs()
123 Иначе
123   Если (UInterchangePythonPipelineAsset* PythonPipelineAsset = Cast<UInterchangePythonPipelineAsset>(GeneratedPipeline))
125     Вызывает PythonPipelineAsset->GeneratePipeline()
128 Возвращает GeneratedPipeline
```

<a id="sym-1448140"></a>

## SerializePipeline

Source/Runtime/Interchange/Engine/Private/InterchangeAssetImportData.cpp, строка 131 · function

```
FString SerializePipeline(UObject * Pipeline)
```

AST · строки 131–151

```
133 Если (UClass* PipelineClass = Pipeline->GetClass())
135   Объявляет — TSharedRef<FJsonObject> RootObject = MakeShareable(new FJsonObject);
136   Объявляет — TSharedRef<FJsonObject> PipelinePropertiesObject = MakeShareable(new FJsonObject);
137   Если (FJsonObjectConverter::UStructToJsonObject(PipelineClass, Pipeline, PipelinePropertiesObject, 0, 0))
139     Вызывает RootObject->SetField(TEXT("GeneratedPipeline"), MakeShareable(new FJsonValueObject(PipelinePropertiesObject)))
142   Объявляет — FString Json;
143   Объявляет — TSharedRef<TJsonWriter<> > JsonWriter = TJsonWriterFactory<>::Create(&Json, 0);
144   Если (FJsonSerializer::Serialize(RootObject, JsonWriter))
146     Возвращает Json
150 Возвращает TEXT("")
```

<a id="sym-1448141"></a>

## UInterchangeAssetImportData::Serialize

Source/Runtime/Interchange/Engine/Private/InterchangeAssetImportData.cpp, строка 153 · function

```
void UInterchangeAssetImportData::Serialize(FArchive & Ar)
```

AST · строки 153–216

```
155 Вызывает Super::Serialize(Ar)
157 Вызывает Ar.UsingCustomVersion(FInterchangeCustomVersion::GUID)
158 Объявляет — int32 CustomVersion = Ar.CustomVer(FInterchangeCustomVersion::GUID);
159 Если (Ar.IsLoading())
161   Записывает в CachedCustomVersions значение Ar.GetCustomVersions()
164 Если (CustomVersion >= FInterchangeCustomVersion::SerializedInterchangeObjectStoring)
166   Если (Ar.IsSaving())
181     Объявляет — const static FString DebugContext = "UInterchangeAssetImportData::Serialize";
182     Объявляет — const TArray<FCustomVersionDifference> VersionDifferences = FCurrentCustomVersions::Compare( CachedCustomVersions.GetAllVersions(), *DebugContext );
187     Объявляет — const bool bNeedsReserialization = VersionDifferences.Num() > 0;
188     Если (bNeedsReserialization)
195       Вызывает ProcessContainerCache()
196       Вызывает ProcessPipelinesCache()
199       Если (TransientNodeContainer)
201         Объявляет — FLargeMemoryWriter NodeContainerAr;
202         Вызывает NodeContainerAr.UsingCustomVersion(FInterchangeCustomVersion::GUID)
203         Вызывает TransientNodeContainer->SerializeNodeContainerData(NodeContainerAr)
204         Записывает в CachedNodeContainer значение TArray64<uint8>(NodeContainerAr.GetData(), NodeContainerAr.TotalSize())
208       Объявляет — TArray<TObjectPtr<UObject>> CopiedPipelines = TransientPipelines;
209       Вызывает SetPipelines(CopiedPipelines)
213   Операция — Ar << CachedNodeContainer
214   Операция — Ar << CachedPipelines
```

<a id="sym-1448142"></a>

## UInterchangeAssetImportData::ConvertAssetImportDataToNewOwner

Source/Runtime/Interchange/Engine/Private/InterchangeAssetImportData.cpp, строка 219 · function

```
bool UInterchangeAssetImportData::ConvertAssetImportDataToNewOwner(UObject * Owner)
```

AST · строки 219–289

```
221 Если (!Owner)
223   Возвращает false
226 Вызывает ProcessPipelinesCache()
227 Если (TransientPipelines.Num() == 0)
229   Возвращает false
234 Объявляет — constexpr bool bImportSceneFalse = false;
235 Объявляет — const FInterchangeImportSettings& InterchangeImportSettings = FInterchangeProjectSettingsUtils::GetDefaultImportSettings(bImportSceneFalse);
236 Объявляет — const TMap<FName, FInterchangePipelineStack>& DefaultPipelineStacks = InterchangeImportSettings.PipelineStacks;
237 Объявляет — UE::Interchange::FScopedSourceData InterchangeSourceData(GetFirstFilename());
238 Объявляет — UE::Interchange::FScopedTranslator ScopedTranslator(InterchangeSourceData.GetSourceData());
239 Объявляет — FName DefaultStackName = FInterchangeProjectSettingsUtils::GetDefaultPipelineStackName(bImportSceneFalse, *InterchangeSourceData.GetSourceData());
240 Если (DefaultPipelineStacks.Contains(DefaultStackName))
242   Объявляет — TArray<UInterchangePipelineBase*> GeneratedPipelines;
243   Объявляет — const FInterchangePipelineStack& PipelineStack = DefaultPipelineStacks.FindChecked(DefaultStackName);
244   Объявляет — const TArray<FSoftObjectPath>* SoftPathPipelines = &PipelineStack.Pipelines;
246   Перебор — for (const FInterchangeTranslatorPipelines& TranslatorPipelines : PipelineStack.PerTranslatorPipelines)
248     Объявляет — const UClass* TranslatorClass = TranslatorPipelines.Translator.LoadSynchronous();
249     Если (ScopedTranslator.GetTranslator() && ScopedTranslator.GetTranslator()->IsA(TranslatorClass))
251       Записывает в SoftPathPipelines значение &TranslatorPipelines.Pipelines
252       Выходит из ближайшего цикла или switch — break;
256   Цикл — for (int32 PipelineIndex = 0; PipelineIndex < SoftPathPipelines->Num(); ++PipelineIndex)
258     Если (UInterchangePipelineBase* GeneratedPipeline = UE::Interchange::GeneratePipelineInstance((*SoftPathPipelines)[PipelineIndex]))
260       Объявляет — FInterchangePipelineContextParams ContextParams;
261       Записывает в ContextParams.ContextType значение EInterchangePipelineContext::AssetImport
262       Записывает в ContextParams.ReimportAsset значение Owner
263       Записывает в ContextParams.BaseNodeContainer значение GetNodeContainer()
264       Вызывает GeneratedPipeline->AdjustSettingsForContext(ContextParams)
265       Вызывает GeneratedPipelines.Add(GeneratedPipeline)
270   Перебор — for (TObjectPtr<UObject>& PipelinePtr : TransientPipelines)
272     Если (UInterchangePipelineBase* Pipeline = Cast<UInterchangePipelineBase>(PipelinePtr.Get()))
274       Объявляет — UClass* PipelineClass = Pipeline->GetClass();
275       Перебор — for (UInterchangePipelineBase* GeneratedPipeline : GeneratedPipelines)
277         Если (GeneratedPipeline->GetClass()->IsChildOf(PipelineClass))
280           Вызывает Pipeline->TransferAdjustSettings(GeneratedPipeline)
281           Вызывает Pipeline->AdjustSettingsFromCache()
282           Выходит из ближайшего цикла или switch — break;
288 Возвращает true
```

<a id="sym-1448143"></a>

## UInterchangeAssetImportData::GetNodeContainer

Source/Runtime/Interchange/Engine/Private/InterchangeAssetImportData.cpp, строка 292 · function

```
UInterchangeBaseNodeContainer * UInterchangeAssetImportData::GetNodeContainer() const
```

AST · строки 292–297

```
294 Вызывает ProcessContainerCache()
296 Возвращает Cast<UInterchangeBaseNodeContainer>(TransientNodeContainer.Get())
```

<a id="sym-1448144"></a>

## UInterchangeAssetImportData::SetNodeContainer

Source/Runtime/Interchange/Engine/Private/InterchangeAssetImportData.cpp, строка 299 · function

```
void UInterchangeAssetImportData::SetNodeContainer(UInterchangeBaseNodeContainer * InNodeContainer) const
```

AST · строки 299–322

```
301 Записывает в TransientNodeContainer значение InNodeContainer
304 Если (TransientNodeContainer)
306   Объявляет — FLargeMemoryWriter NodeContainerAr;
313   Вызывает NodeContainerAr.SetCustomVersions(FCurrentCustomVersions::GetAll())
315   Вызывает TransientNodeContainer->SerializeNodeContainerData(NodeContainerAr)
316   Записывает в CachedNodeContainer значение TArray64<uint8>(NodeContainerAr.GetData(), NodeContainerAr.TotalSize())
318 Иначе
320   Вызывает CachedNodeContainer.Reset()
```

<a id="sym-1448145"></a>

## UInterchangeAssetImportData::GetTranslatorSettings

Source/Runtime/Interchange/Engine/Private/InterchangeAssetImportData.cpp, строка 324 · function

```
const UInterchangeTranslatorSettings * UInterchangeAssetImportData::GetTranslatorSettings() const
```

AST · строки 324–328

```
326 Вызывает ProcessTranslatorCache()
327 Возвращает TransientTranslatorSettings
```

<a id="sym-1448146"></a>

## UInterchangeAssetImportData::SetTranslatorSettings

Source/Runtime/Interchange/Engine/Private/InterchangeAssetImportData.cpp, строка 330 · function

```
void UInterchangeAssetImportData::SetTranslatorSettings(UInterchangeTranslatorSettings * TranslatorSettings) const
```

AST · строки 330–344

```
332 Записывает в TransientTranslatorSettings значение TranslatorSettings
333 Вызывает TransientTranslatorSettings->SetFlags(RF_Standalone)
336 Записывает в CachedTranslatorSettings значение {}
337 Если (TranslatorSettings)
339   Объявляет — FString TranslatorSettingsJSON = SerializeTranslatorSettings(TranslatorSettings);
341   Объявляет — FString TranslatorSettingsClassFullName = TranslatorSettings->GetClass()->GetFullName();
342   Записывает в CachedTranslatorSettings значение TPair<FString, FString>(TranslatorSettingsClassFullName, TranslatorSettingsJSON)
```

<a id="sym-1448147"></a>

## UInterchangeAssetImportData::SetPipelines

Source/Runtime/Interchange/Engine/Private/InterchangeAssetImportData.cpp, строка 346 · function

```
void UInterchangeAssetImportData::SetPipelines(const TArray<UObject * > & InPipelines)
```

AST · строки 346–371

```
348 Вызывает TransientPipelines.Reset()
350 Перебор — for (UObject* Pipeline : InPipelines)
352   Если (Pipeline)
354     Вызывает TransientPipelines.Add(Pipeline)
359 Вызывает CachedPipelines.Reset(TransientPipelines.Num())
360 Перебор — for (TObjectPtr<UObject>& PipelineObjectPtr : TransientPipelines)
362   Объявляет — UObject* PipelineObject = PipelineObjectPtr.Get();
363   Если (PipelineObject)
365     Объявляет — FString PipelineJSON = SerializePipeline(PipelineObject);
367     Объявляет — FString PipelineFullName = PipelineObject->GetClass()->GetFullName();
368     Вызывает CachedPipelines.Emplace(PipelineFullName, PipelineJSON)
```

<a id="sym-1448148"></a>

## UInterchangeAssetImportData::GetPipelines

Source/Runtime/Interchange/Engine/Private/InterchangeAssetImportData.cpp, строка 373 · function

```
TArray<UObject * > UInterchangeAssetImportData::GetPipelines() const
```

AST · строки 373–386

```
375 Вызывает ProcessPipelinesCache()
377 Объявляет — TArray<UObject*> OutPipelines;
378 Перебор — for (TObjectPtr<UObject>& Pipeline : TransientPipelines)
380   Если (Pipeline.Get())
382     Вызывает OutPipelines.Add(Pipeline.Get())
385 Возвращает OutPipelines
```

<a id="sym-1448149"></a>

## UInterchangeAssetImportData::GetNumberOfPipelines

Source/Runtime/Interchange/Engine/Private/InterchangeAssetImportData.cpp, строка 388 · function

```
int32 UInterchangeAssetImportData::GetNumberOfPipelines() const
```

AST · строки 388–392

```
390 Вызывает ProcessPipelinesCache()
391 Возвращает TransientPipelines.Num()
```

<a id="sym-1448150"></a>

## UInterchangeAssetImportData::GetStoredNode

Source/Runtime/Interchange/Engine/Private/InterchangeAssetImportData.cpp, строка 395 · function

```
const UInterchangeBaseNode * UInterchangeAssetImportData::GetStoredNode(const FString & InNodeUniqueId) const
```

AST · строки 395–405

```
397 Вызывает ProcessContainerCache()
398 Объявляет — UInterchangeBaseNodeContainer* NodeContainerResolved = TransientNodeContainer.Get();
399 Если (NodeContainerResolved)
401   Возвращает NodeContainerResolved->GetNode(InNodeUniqueId)
404 Возвращает nullptr
```

<a id="sym-1448151"></a>

## UInterchangeAssetImportData::GetStoredFactoryNode

Source/Runtime/Interchange/Engine/Private/InterchangeAssetImportData.cpp, строка 407 · function

```
UInterchangeFactoryBaseNode * UInterchangeAssetImportData::GetStoredFactoryNode(const FString & InNodeUniqueId) const
```

AST · строки 407–417

```
409 Вызывает ProcessContainerCache()
410 Объявляет — UInterchangeBaseNodeContainer* NodeContainerResolved = TransientNodeContainer.Get();
411 Если (NodeContainerResolved)
413   Возвращает NodeContainerResolved->GetFactoryNode(InNodeUniqueId)
416 Возвращает nullptr
```

<a id="sym-1448152"></a>

## UInterchangeAssetImportData::ProcessContainerCache

Source/Runtime/Interchange/Engine/Private/InterchangeAssetImportData.cpp, строка 420 · function

```
void UInterchangeAssetImportData::ProcessContainerCache() const
```

AST · строки 420–436

```
423 Если (!TransientNodeContainer && CachedNodeContainer.Num() > 0)
425   Объявляет — FLargeMemoryReader NodeContainerAr(CachedNodeContainer.GetData(), CachedNodeContainer.Num());
426   Вызывает NodeContainerAr.SetCustomVersions(CachedCustomVersions)
428   Записывает в TransientNodeContainer значение NewObject<UInterchangeBaseNodeContainer>()
429   Вызывает TransientNodeContainer->SerializeNodeContainerData(NodeContainerAr)
432 Если (!TransientNodeContainer)
434   Вызывает ProcessDeprecatedData()
```

<a id="sym-1448153"></a>

## UInterchangeAssetImportData::ProcessTranslatorCache

Source/Runtime/Interchange/Engine/Private/InterchangeAssetImportData.cpp, строка 438 · function

```
void UInterchangeAssetImportData::ProcessTranslatorCache() const
```

AST · строки 438–477

```
441 Если (TransientTranslatorSettings && (TransientTranslatorSettings->IsGarbageEliminationEnabled() || TransientTranslatorSettings->HasAnyFlags(RF_BeginDestroyed | RF_FinishDestroyed)) )
443   Записывает в TransientTranslatorSettings значение nullptr
447 Если (!TransientTranslatorSettings && !CachedTranslatorSettings.Key.IsEmpty())
449   Объявляет — TMap<FString, UClass*> ClassPerName;
450   Цикл — for (FThreadSafeObjectIterator It(UClass::StaticClass()); It; ++It)
452     Объявляет — UClass* Class = Cast<UClass>(*It);
453     Если (Class->IsChildOf(UInterchangeTranslatorSettings::StaticClass()))
455       Вызывает ClassPerName.Add(Class->GetFullName(), Class)
459   Объявляет — FString ClassFullName = CachedTranslatorSettings.Key;
460   Объявляет — FCoreRedirectObjectName RedirectedObjectName = FCoreRedirects::GetRedirectedName(ECoreRedirectFlags::Type_Class, FCoreRedirectObjectName(ClassFullName));
461   Если (RedirectedObjectName.IsValid())
463     Записывает в ClassFullName значение RedirectedObjectName.ToString()
466   Если (!ensure(ClassPerName.Contains(ClassFullName)))
469     Завершает вызов без значения
472   Объявляет — UClass* ToCreateClass = ClassPerName.FindChecked(ClassFullName);
474   Записывает в TransientTranslatorSettings значение Cast<UInterchangeTranslatorSettings>(DeSerializeTranslatorSettings(CachedTranslatorSettings.Value, ToCreateClass))
475   Вызывает TransientTranslatorSettings->SetFlags(RF_Standalone)
```

<a id="sym-1448154"></a>

## UInterchangeAssetImportData::ProcessPipelinesCache

Source/Runtime/Interchange/Engine/Private/InterchangeAssetImportData.cpp, строка 479 · function

```
void UInterchangeAssetImportData::ProcessPipelinesCache() const
```

AST · строки 479–515

```
481 Если ((TransientPipelines.Num() == 0) && (CachedPipelines.Num() > 0))
483   Вызывает TransientPipelines.Reset(CachedPipelines.Num())
485   Объявляет — TMap<FString, UClass*> ClassPerName = GetPipelineClassPerName();
487   Перебор — for (const TPair<FString, FString>& CachedPipeline : CachedPipelines)
489     Объявляет — FString ClassFullName = CachedPipeline.Key;
490     Объявляет — FCoreRedirectObjectName RedirectedObjectName = FCoreRedirects::GetRedirectedName(ECoreRedirectFlags::Type_Class, FCoreRedirectObjectName(ClassFullName));
491     Если (RedirectedObjectName.IsValid())
493       Записывает в ClassFullName значение RedirectedObjectName.ToString()
497     Если (!ensure(ClassPerName.Contains(ClassFullName)))
500       Вызывает TransientPipelines.Empty()
501       Завершает вызов без значения
504     Объявляет — UClass* ToCreateClass = ClassPerName.FindChecked(ClassFullName);
506     Объявляет — UObject* Pipeline = DeSerializePipeline(CachedPipeline.Value, ToCreateClass);
508     Вызывает TransientPipelines.Add(Pipeline)
511 Иначе
511   Если (TransientPipelines.Num() == 0)
513     Вызывает ProcessDeprecatedData()
```

<a id="sym-1448155"></a>

## UInterchangeAssetImportData::ProcessDeprecatedData

Source/Runtime/Interchange/Engine/Private/InterchangeAssetImportData.cpp, строка 517 · function

```
void UInterchangeAssetImportData::ProcessDeprecatedData() const
```

AST · строки 517–535

```
519 Если (!TransientNodeContainer && NodeContainer_DEPRECATED)
521   Вызывает SetNodeContainer(NodeContainer_DEPRECATED.Get())
523 Если (TransientPipelines.Num() == 0)
525   Вызывает TransientPipelines.Empty()
527   Перебор — for (const TObjectPtr<UObject>& PipelineObject : Pipelines_DEPRECATED)
529     Если (PipelineObject)
531       Вызывает TransientPipelines.Add(PipelineObject.Get())
```

<a id="sym-1448156"></a>

## UInterchangeAssetImportData::BackupSourceData

Source/Runtime/Interchange/Engine/Private/InterchangeAssetImportData.cpp, строка 537 · function

```
void UInterchangeAssetImportData::BackupSourceData() const
```

AST · строки 537–545

```
539 Ветка препроцессора — #if WITH_EDITORONLY_DATA
540   Если (SourceDataBackup.SourceFiles.Num() == 0)
542     Записывает в SourceDataBackup значение SourceData
```

<a id="sym-1448157"></a>

## UInterchangeAssetImportData::ClearBackupSourceData

Source/Runtime/Interchange/Engine/Private/InterchangeAssetImportData.cpp, строка 547 · function

```
void UInterchangeAssetImportData::ClearBackupSourceData() const
```

AST · строки 547–552

```
549 Ветка препроцессора — #if WITH_EDITORONLY_DATA
550   Записывает в SourceDataBackup значение FAssetImportInfo()
```

<a id="sym-1448158"></a>

## UInterchangeAssetImportData::ReinstateBackupSourceData

Source/Runtime/Interchange/Engine/Private/InterchangeAssetImportData.cpp, строка 554 · function

```
void UInterchangeAssetImportData::ReinstateBackupSourceData()
```

AST · строки 554–562

```
556 Ветка препроцессора — #if WITH_EDITORONLY_DATA
557   Если (SourceDataBackup.SourceFiles.Num() > 0)
559     Записывает в SourceData значение SourceDataBackup
```

<a id="sym-1448159"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Interchange/Engine/Private/InterchangeEngineLogPrivate.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogInterchangeEngine,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1448160"></a>

## FScopeInterchangeTraceAsyncTask::FScopeInterchangeTraceAsyncTask

Source/Runtime/Interchange/Engine/Private/InterchangeEngineLogPrivate.h, строка 16 · function

```
FScopeInterchangeTraceAsyncTask::FScopeInterchangeTraceAsyncTask(FString InTaskName)
```

AST · строки 16–30

```
17 Инициализирует — : TaskName(InTaskName)
19 Записывает в StartTime значение FPlatformTime::Seconds()
20 Объявляет — double IntegerPart;
21 Объявляет — double FractionalPart = FMath::Modf(StartTime, &IntegerPart);
22 Записывает в TaskID значение FractionalPart * 1000000000
23 Объявляет — FString MessageStr = FString::FromInt(TaskID) + TEXT(" ") + TaskName + TEXT(" Execute Start on ") + (IsInGameThread() ? TraceAsyncGameThreadStr : TraceAsyncBackgroundThreadStr);
29 Вызывает UE_LOGF(LogInterchangeEngine, Warning, "%ls", *MessageStr)
```

<a id="sym-1448161"></a>

## FScopeInterchangeTraceAsyncTask::~FScopeInterchangeTraceAsyncTask

Source/Runtime/Interchange/Engine/Private/InterchangeEngineLogPrivate.h, строка 32 · function

```
FScopeInterchangeTraceAsyncTask::~FScopeInterchangeTraceAsyncTask()
```

AST · строки 32–45

```
34 Объявляет — const int32 DeltaTime = (FPlatformTime::Seconds() - StartTime)*1000;
35 Объявляет — FString MessageStr = FString::FromInt(TaskID) + TEXT(" ") + TaskName + TEXT(" Execute End on ") + (IsInGameThread() ? TraceAsyncGameThreadStr : TraceAsyncBackgroundThreadStr) + TEXT(" Time: ") + FString::FromInt(DeltaTime) + TEXT("ms");
44 Вызывает UE_LOGF(LogInterchangeEngine, Warning, "%ls", *MessageStr)
```

<a id="sym-1448162"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Interchange/Engine/Private/InterchangeEngineModule.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogInterchangeEngine)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1448163"></a>

## FInterchangeEngineModule::StartupModule

Source/Runtime/Interchange/Engine/Private/InterchangeEngineModule.cpp, строка 20 · function

```
void FInterchangeEngineModule::StartupModule()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1448164"></a>

## FInterchangeEngineModule::ShutdownModule

Source/Runtime/Interchange/Engine/Private/InterchangeEngineModule.cpp, строка 21 · function

```
void FInterchangeEngineModule::ShutdownModule()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1448165"></a>

## FInterchangeEngineModule::SupportsDynamicReloading

Source/Runtime/Interchange/Engine/Private/InterchangeEngineModule.cpp, строка 23 · function

```
bool FInterchangeEngineModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–26

```
25 Возвращает false
```

<a id="sym-1448166"></a>

## IMPLEMENT_MODULE

Source/Runtime/Interchange/Engine/Private/InterchangeEngineModule.cpp, строка 30 · prototype

```
IMPLEMENT_MODULE(FInterchangeEngineModule,InterchangeEngine)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1448167"></a>

## UE::Interchange::Private::ImportCommon::BeginSetupAssetData

Source/Runtime/Interchange/Engine/Private/InterchangeImportCommon.cpp, строка 26 · function

```
UInterchangeAssetImportData * UE::Interchange::Private::ImportCommon::BeginSetupAssetData(FFactoryCommon::FUpdateImportAssetDataParameters & Parameters)
```

AST с фрагментами · строки 26–48

```
28 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::Interchange::Private::ImportCommon::BeginSetupAssetData)
29 Если (!ensure(IsInGameThread()))
31   Возвращает nullptr
33 Если (!ensure(Parameters.SourceData && Parameters.AssetImportDataOuter))
35   Возвращает nullptr
38 Объявляет — UInterchangeAssetImportData* AssetImportData = Cast<UInterchangeAssetImportData>(Parameters.AssetImportData);
40 Если (!AssetImportData)
42   Записывает в AssetImportData значение NewObject<UInterchangeAssetImportData>(Parameters.AssetImportDataOuter, NAME_None)
45 Вызывает ensure(AssetImportData)
47 Возвращает AssetImportData
```

<a id="sym-1448168"></a>

## UE::Interchange::Private::ImportCommon::RecursivelyDuplicateFactoryNodeDependencies

Source/Runtime/Interchange/Engine/Private/InterchangeImportCommon.cpp, строка 50 · function

```
void UE::Interchange::Private::ImportCommon::RecursivelyDuplicateFactoryNodeDependencies(UInterchangeBaseNodeContainer * SourceContainer,UInterchangeBaseNodeContainer * DestinationContainer,TSet<FString> & FactoryDependencies)
```

AST · строки 50–68

```
52 Если (!DestinationContainer)
54   Завершает вызов без значения
57 Перебор — for (const FString& DependencyUid : FactoryDependencies)
59   Если (UInterchangeFactoryBaseNode* FactoryNode = Cast<UInterchangeFactoryBaseNode>(SourceContainer->GetFactoryNode(DependencyUid)))
61     Объявляет — FObjectDuplicationParameters DupParam(FactoryNode, DestinationContainer);
62     Вызывает DestinationContainer->AddNode(CastChecked<UInterchangeBaseNode>(StaticDuplicateObjectEx(DupParam)))
64     Объявляет — TSet<FString> ChildFactoryDependencies = FactoryNode->GetFactoryDependencies();
65     Вызывает RecursivelyDuplicateFactoryNodeDependencies(SourceContainer, DestinationContainer, ChildFactoryDependencies)
```

<a id="sym-1448169"></a>

## UE::Interchange::Private::ImportCommon::EndSetupAssetData

Source/Runtime/Interchange/Engine/Private/InterchangeImportCommon.cpp, строка 70 · function

```
void UE::Interchange::Private::ImportCommon::EndSetupAssetData(FFactoryCommon::FUpdateImportAssetDataParameters & Parameters,UInterchangeAssetImportData * AssetImportData)
```

AST с фрагментами · строки 70–122

```
72 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::Interchange::Private::ImportCommon::EndSetupAssetData)
73 Объявляет — UInterchangeBaseNodeContainer* FactoryNodeContainer = NewObject<UInterchangeBaseNodeContainer>(AssetImportData);
75 Если (UInterchangeFactoryBaseNode* FactoryNode = Cast<UInterchangeFactoryBaseNode>(Parameters.NodeContainer->GetFactoryNode(Parameters.NodeUniqueID)))
78   Записывает в AssetImportData->NodeUniqueID значение Parameters.NodeUniqueID
79   Объявляет — TSet<FString> FactoryDependencies;
80   Вызывает FactoryDependencies.Add(AssetImportData->NodeUniqueID)
81   Вызывает RecursivelyDuplicateFactoryNodeDependencies(Parameters.NodeContainer, FactoryNodeContainer, FactoryDependencies)
83 Вызывает AssetImportData->SetNodeContainer(FactoryNodeContainer)
85 Если (UInterchangeTranslatorSettings* InterchangeTranslatorSettings = Parameters.Translator->GetSettings())
87   Вызывает AssetImportData->SetTranslatorSettings(InterchangeTranslatorSettings)
90 Объявляет — TArray<UObject*> NewPipelines;
91 Перебор — for (const UObject* Pipeline : Parameters.Pipelines)
94   Объявляет — bool bPipelineSupportReimport = false;
95   Если (const UInterchangePythonPipelineAsset* PythonPipelineAsset = Cast<UInterchangePythonPipelineAsset>(Pipeline))
97     Если (PythonPipelineAsset->GeneratedPipeline)
99       Записывает в bPipelineSupportReimport значение PythonPipelineAsset->GeneratedPipeline->SupportReimport()
102   Иначе
102     Если (const UInterchangePipelineBase* PipelineBase = Cast<UInterchangePipelineBase>(Pipeline))
104       Записывает в bPipelineSupportReimport значение PipelineBase->SupportReimport()
107   Если (bPipelineSupportReimport)
109     Объявляет — UObject* DupPipeline = Cast<UObject>(StaticDuplicateObject(Pipeline, AssetImportData));
110     Если (DupPipeline)
116       Вызывает DupPipeline->GetPackage()->ClearPackageFlags(PKG_EditorOnly)
117       Вызывает NewPipelines.Add(DupPipeline)
121 Вызывает AssetImportData->SetPipelines(NewPipelines)
```

<a id="sym-1448170"></a>

## UE::Interchange::FFactoryCommon::FUpdateImportAssetDataParameters::FUpdateImportAssetDataParameters

Source/Runtime/Interchange/Engine/Private/InterchangeImportCommon.cpp, строка 125 · function

```
UE::Interchange::FFactoryCommon::FUpdateImportAssetDataParameters::FUpdateImportAssetDataParameters(UObject * InAssetImportDataOuter,UAssetImportData * InAssetImportData,const UInterchangeSourceData * InSourceData,FString InNodeUniqueID,UInterchangeBaseNodeContainer * InNodeContainer,const TArray<UObject * > & InPipelines,const UInterchangeTranslatorBase * InTranslator)
```

Границы Ctags · строки 125–145

```
140 Вызывает ensure(AssetImportDataOuter)
141 Вызывает ensure(SourceData)
142 Вызывает ensure(!NodeUniqueID.IsEmpty())
143 Вызывает ensure(NodeContainer)
144 Вызывает ensure(Translator)
```

<a id="sym-1448171"></a>

## UE::Interchange::FFactoryCommon::UpdateImportAssetData

Source/Runtime/Interchange/Engine/Private/InterchangeImportCommon.cpp, строка 147 · function

```
UAssetImportData * UE::Interchange::FFactoryCommon::UpdateImportAssetData(FUpdateImportAssetDataParameters & Parameters)
```

AST с фрагментами · строки 147–161

```
149 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::Interchange::FFactoryCommon::UpdateImportAssetData)
150 Возвращает UpdateImportAssetData(Parameters, [&Parameters](UInterchangeAssetImportData* AssetImportData) { #if WITH_EDITORONLY_DATA //Set the asset import data file source to allow reimport. TODO: manage MD5 Hash properly TOptional<FMD5Hash> FileContentHash = Parameters.SourceData->GetFileContentHash(); //Update the first filename, TODO for asset using multiple source file we have to update the correct index AssetImportData->Update(Parameters.SourceData->GetFilename(), FileContentHash.IsSet() ? &FileContentHash.GetValue() : nullptr); #endif //WITH_EDITORONLY_DATA })
```

<a id="sym-1448172"></a>

## UE::Interchange::FFactoryCommon::UpdateImportAssetData::__anon4d196a7b0102

Source/Runtime/Interchange/Engine/Private/InterchangeImportCommon.cpp, строка 151 · function

```
UE::Interchange::FFactoryCommon::UpdateImportAssetData::__anon4d196a7b0102(UInterchangeAssetImportData* AssetImportData)
```

Лямбда AST · строки 151–159

```
150 Захват лямбды — [&Parameters]
152 Ветка препроцессора — #if WITH_EDITORONLY_DATA
154   Объявляет — TOptional<FMD5Hash> FileContentHash = Parameters.SourceData->GetFileContentHash();
157   Вызывает AssetImportData->Update(Parameters.SourceData->GetFilename(), FileContentHash.IsSet() ? &FileContentHash.GetValue() : nullptr)
```

<a id="sym-1448173"></a>

## UE::Interchange::FFactoryCommon::UpdateImportAssetData

Source/Runtime/Interchange/Engine/Private/InterchangeImportCommon.cpp, строка 163 · function

```
UAssetImportData * UE::Interchange::FFactoryCommon::UpdateImportAssetData(FUpdateImportAssetDataParameters & Parameters,TFunctionRef<void (UInterchangeAssetImportData *)> CustomFileSourceUpdate)
```

AST с фрагментами · строки 163–198

```
165 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::Interchange::FFactoryCommon::UpdateImportAssetData2)
166 Ветка препроцессора — #if WITH_EDITORONLY_DATA
167   Если (!ensure(IsInGameThread()))
169     Возвращает nullptr
171   Если (!ensure(Parameters.SourceData && Parameters.AssetImportDataOuter))
173     Возвращает nullptr
176   Объявляет — UInterchangeAssetImportData* AssetImportData = Private::ImportCommon::BeginSetupAssetData(Parameters);
178   Если (Parameters.AssetImportData)
180     Если (!Parameters.AssetImportData->IsA<UInterchangeAssetImportData>())
183       Объявляет — TArray<FAssetImportInfo::FSourceFile> OldSourceFiles = Parameters.AssetImportData->SourceData.SourceFiles;
184       Вызывает AssetImportData->SetSourceFiles(MoveTemp(OldSourceFiles))
188   Вызывает CustomFileSourceUpdate(AssetImportData)
191   Вызывает Private::ImportCommon::EndSetupAssetData(Parameters, AssetImportData)
194   Возвращает AssetImportData
195   Ветка препроцессора — #else
196     Возвращает nullptr
```

<a id="sym-1448174"></a>

## UE::Interchange::FFactoryCommon::FSetImportAssetDataParameters::FSetImportAssetDataParameters

Source/Runtime/Interchange/Engine/Private/InterchangeImportCommon.cpp, строка 201 · function

```
UE::Interchange::FFactoryCommon::FSetImportAssetDataParameters::FSetImportAssetDataParameters(UObject * InAssetImportDataOuter,UAssetImportData * InAssetImportData,const UInterchangeSourceData * InSourceData,FString InNodeUniqueID,UInterchangeBaseNodeContainer * InNodeContainer,const TArray<UObject * > & InPipelines,const UInterchangeTranslatorBase * InTranslator)
```

Границы Ctags · строки 201–218

```
217 Пустое тело функции.
```

<a id="sym-1448175"></a>

## UE::Interchange::FFactoryCommon::SetImportAssetData

Source/Runtime/Interchange/Engine/Private/InterchangeImportCommon.cpp, строка 220 · function

```
UAssetImportData * UE::Interchange::FFactoryCommon::SetImportAssetData(FSetImportAssetDataParameters & Parameters)
```

AST с фрагментами · строки 220–254

```
222 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::Interchange::FFactoryCommon::SetImportAssetData)
223 Объявляет — UInterchangeAssetImportData* AssetImportData = Private::ImportCommon::BeginSetupAssetData(Parameters);
227 Если (Parameters.SourceFiles.IsEmpty())
229   Объявляет — TOptional<FMD5Hash> FileContentHash = Parameters.SourceData->GetFileContentHash();
232   Вызывает Parameters.SourceFiles.Emplace( AssetImportData->SanitizeImportFilename(Parameters.SourceData->GetFilename()), IFileManager::Get().GetTimeStamp(*Parameters.SourceData->GetFilename()), FileContentHash.IsSet() ? FileContentHash.GetValue() : FMD5Hash() )
238 Иначе
240   Перебор — for (FAssetImportInfo::FSourceFile& Source : Parameters.SourceFiles)
243     Записывает в Source.RelativeFilename значение AssetImportData->SanitizeImportFilename(Source.RelativeFilename)
247 Вызывает AssetImportData->SetSourceFiles(MoveTemp(Parameters.SourceFiles))
250 Вызывает Private::ImportCommon::EndSetupAssetData(Parameters, AssetImportData)
253 Возвращает AssetImportData
```

<a id="sym-1448176"></a>

## UE::Interchange::FFactoryCommon::BackupSourceData

Source/Runtime/Interchange/Engine/Private/InterchangeImportCommon.cpp, строка 256 · function

```
void UE::Interchange::FFactoryCommon::BackupSourceData(const UAssetImportData * AssetImportData)
```

AST с фрагментами · строки 256–263

```
258 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::Interchange::FFactoryCommon::BackupSourceFilenames)
259 Если (const UInterchangeAssetImportData* InterchangeAssetImportData = Cast<UInterchangeAssetImportData>(AssetImportData))
261   Вызывает InterchangeAssetImportData->BackupSourceData()
```

<a id="sym-1448177"></a>

## UE::Interchange::FFactoryCommon::ReinstateSourceData

Source/Runtime/Interchange/Engine/Private/InterchangeImportCommon.cpp, строка 265 · function

```
void UE::Interchange::FFactoryCommon::ReinstateSourceData(UAssetImportData * AssetImportData)
```

AST с фрагментами · строки 265–272

```
267 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::Interchange::FFactoryCommon::ReinstateSourceData)
268 Если (UInterchangeAssetImportData* InterchangeAssetImportData = Cast<UInterchangeAssetImportData>(AssetImportData))
270   Вызывает InterchangeAssetImportData->ReinstateBackupSourceData()
```

<a id="sym-1448178"></a>

## UE::Interchange::FFactoryCommon::ClearBackupSourceData

Source/Runtime/Interchange/Engine/Private/InterchangeImportCommon.cpp, строка 274 · function

```
void UE::Interchange::FFactoryCommon::ClearBackupSourceData(const UAssetImportData * AssetImportData)
```

AST с фрагментами · строки 274–281

```
276 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::Interchange::FFactoryCommon::ClearBackupSourceData)
277 Если (const UInterchangeAssetImportData* InterchangeAssetImportData = Cast<UInterchangeAssetImportData>(AssetImportData))
279   Вызывает InterchangeAssetImportData->ClearBackupSourceData()
```

<a id="sym-1448179"></a>

## UE::Interchange::FFactoryCommon::GetSourceFilenames

Source/Runtime/Interchange/Engine/Private/InterchangeImportCommon.cpp, строка 283 · function

```
bool UE::Interchange::FFactoryCommon::GetSourceFilenames(const UAssetImportData * AssetImportData,TArray<FString> & OutSourceFilenames)
```

AST с фрагментами · строки 283–292

```
285 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::Interchange::FFactoryCommon::GetSourceFilenames)
286 Если (Cast<UInterchangeAssetImportData>(AssetImportData) != nullptr)
288   Вызывает AssetImportData->ExtractFilenames(OutSourceFilenames)
289   Возвращает true
291 Возвращает false
```

<a id="sym-1448180"></a>

## UE::Interchange::FFactoryCommon::SetSourceFilename

Source/Runtime/Interchange/Engine/Private/InterchangeImportCommon.cpp, строка 294 · function

```
bool UE::Interchange::FFactoryCommon::SetSourceFilename(UAssetImportData * AssetImportData,const FString & SourceFilename,int32 SourceIndex,const FString & SourceLabel)
```

AST с фрагментами · строки 294–313

```
296 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::Interchange::FFactoryCommon::SetSourceFilename)
297 Если (AssetImportData)
299   Объявляет — const int32 SafeSourceIndex = SourceIndex == INDEX_NONE ? 0 : SourceIndex;
300   Если (SafeSourceIndex < AssetImportData->GetSourceFileCount())
302     Вызывает AssetImportData->UpdateFilenameOnly(SourceFilename, SafeSourceIndex)
304   Иначе
307     Вызывает AssetImportData->AddFileName(SourceFilename, SafeSourceIndex, SourceLabel)
309   Возвращает true
312 Возвращает false
```

<a id="sym-1448181"></a>

## UE::Interchange::FFactoryCommon::SetReimportSourceIndex

Source/Runtime/Interchange/Engine/Private/InterchangeImportCommon.cpp, строка 315 · function

```
bool UE::Interchange::FFactoryCommon::SetReimportSourceIndex(const UObject * Object,UAssetImportData * AssetImportData,int32 SourceIndex)
```

AST с фрагментами · строки 315–341

```
317 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::Interchange::FFactoryCommon::SetReimportSourceIndex)
318 Объявляет — UInterchangeAssetImportData* InterchangeAssetImportData = Cast<UInterchangeAssetImportData>(AssetImportData);
319 Если (!InterchangeAssetImportData)
321   Возвращает false
324 Объявляет — TArray<UObject*> Pipelines = InterchangeAssetImportData->GetPipelines();
325 Перебор — for (UObject* PipelineObject : Pipelines)
327   Если (UInterchangePythonPipelineAsset* PythonPipelineAsset = Cast<UInterchangePythonPipelineAsset>(PipelineObject))
329     Если (PythonPipelineAsset->GeneratedPipeline)
331       Вызывает PythonPipelineAsset->GeneratedPipeline->ScriptedSetReimportSourceIndex(Object->GetClass(), SourceIndex)
332       Вызывает PythonPipelineAsset->SetupFromPipeline(PythonPipelineAsset->GeneratedPipeline)
335   Иначе
335     Если (UInterchangePipelineBase* PipelineBase = Cast<UInterchangePipelineBase>(PipelineObject))
337       Вызывает PipelineBase->ScriptedSetReimportSourceIndex(Object->GetClass(), SourceIndex)
340 Возвращает true
```

<a id="sym-1448182"></a>

## UE::Interchange::FFactoryCommon::ApplyReimportStrategyToAsset

Source/Runtime/Interchange/Engine/Private/InterchangeImportCommon.cpp, строка 346 · function

```
void UE::Interchange::FFactoryCommon::ApplyReimportStrategyToAsset(UObject * Asset,const UInterchangeFactoryBaseNode * PreviousAssetNode,const UInterchangeFactoryBaseNode * CurrentAssetNode,UInterchangeFactoryBaseNode * PipelineAssetNode)
```

AST с фрагментами · строки 346–400

```
351 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::Interchange::FFactoryCommon::ApplyReimportStrategyToAsset)
352 Если (!ensure(PipelineAssetNode) || !ensure(CurrentAssetNode))
354   Завершает вызов без значения
356 Объявляет — EReimportStrategyFlags ReimportStrategyFlags = PipelineAssetNode->GetReimportStrategyFlags();
357 Выбор ветви — switch (ReimportStrategyFlags)
359   Ветка EReimportStrategyFlags::ApplyNoProperties
362     Выходит из ближайшего цикла или switch — break;
365   Ветка EReimportStrategyFlags::ApplyPipelineProperties
368     Вызывает PipelineAssetNode->ApplyAllCustomAttributeToObject(Asset)
369     Выходит из ближайшего цикла или switch — break;
372   Ветка EReimportStrategyFlags::ApplyEditorChangedProperties
374     Если (!PreviousAssetNode)
376       Вызывает UE_LOGF(LogInterchangeEngine, Error, "Cannot apply the reimport strategy for asset [%ls], because there is no previous asset node in the import data.", *Asset->GetName())
377       Завершает вызов без значения
379     Объявляет — TArray<FAttributeKey> RemovedAttributes;
380     Объявляет — TArray<FAttributeKey> AddedAttributes;
381     Объявляет — TArray<FAttributeKey> ModifiedAttributes;
382     Вызывает UInterchangeBaseNode::CompareNodeStorage(PreviousAssetNode, CurrentAssetNode, RemovedAttributes, AddedAttributes, ModifiedAttributes)
385     Объявляет — UE::Interchange::FAttributeStorage CachedAttributes;
386     Вызывает UInterchangeBaseNode::CopyStorageAttributes(PipelineAssetNode, CachedAttributes, ModifiedAttributes)
390     Вызывает UInterchangeBaseNode::CopyStorageAttributes(CurrentAssetNode, PipelineAssetNode, ModifiedAttributes)
393     Вызывает PipelineAssetNode->ApplyAllCustomAttributeToObject(Asset)
396     Вызывает UInterchangeBaseNode::CopyStorageAttributes(CachedAttributes, PipelineAssetNode, ModifiedAttributes)
397     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1448183"></a>

## UE::Interchange::FFactoryCommon::GetObjectToReimport

Source/Runtime/Interchange/Engine/Private/InterchangeImportCommon.cpp, строка 402 · function

```
UObject * UE::Interchange::FFactoryCommon::GetObjectToReimport(UInterchangeFactoryBase * Factory,UObject * ReimportObject,const UInterchangeFactoryBaseNode & FactoryNode,const FString & PackageName,const FString & AssetName,const FString & SubPathString)
```

AST · строки 402–420

```
404 Объявляет — UObject* ReimportObjectCandidate = Factory->GetObjectToReimport(ReimportObject, FactoryNode, PackageName, AssetName, SubPathString);
405 Если (ReimportObjectCandidate != ReimportObject)
407   Возвращает ReimportObjectCandidate
409 Ветка препроцессора — #if WITH_EDITORONLY_DATA
410   Если (ReimportObject && !ReimportObject->GetClass()->IsChildOf(FactoryNode.GetObjectClass()))
412     Если (UInterchangeSceneImportAsset* SceneImportAsset = Cast<UInterchangeSceneImportAsset>(ReimportObject))
414       Возвращает SceneImportAsset->GetSceneObject(PackageName, AssetName, SubPathString)
419 Возвращает ReimportObject
```

<a id="sym-1448184"></a>

## UE::Interchange::FFactoryCommon::GetFactoryNode

Source/Runtime/Interchange/Engine/Private/InterchangeImportCommon.cpp, строка 422 · function

```
const UInterchangeFactoryBaseNode * UE::Interchange::FFactoryCommon::GetFactoryNode(UObject * ObjectToReimport,const FString & PackageName,const FString & AssetName,const FString & SubPathString)
```

AST · строки 422–432

```
424 Ветка препроцессора — #if WITH_EDITORONLY_DATA
425   Если (UInterchangeSceneImportAsset* SceneImportAsset = Cast<UInterchangeSceneImportAsset>(ObjectToReimport))
427     Возвращает SceneImportAsset->GetFactoryNodeFromPath(PackageName, AssetName, SubPathString)
431 Возвращает nullptr
```

<a id="sym-1448185"></a>

## UE::Interchange::FFactoryCommon::CanProceedWithFactoryNode

Source/Runtime/Interchange/Engine/Private/InterchangeImportCommon.cpp, строка 434 · function

```
bool UE::Interchange::FFactoryCommon::CanProceedWithFactoryNode(UInterchangeFactoryBaseNode & FactoryNode,UObject * ReimportObject,UObject * ObjectToReimport,const FString & PackageName,const FString & AssetName,const FString & SubPathString)
```

AST · строки 434–468

```
437 Если (!ReimportObject)
439   Возвращает true
443 Если (!GetFactoryNode(ReimportObject, PackageName, AssetName, SubPathString))
445   Возвращает true
449 Если (!ObjectToReimport && FactoryNode.ShouldForceNodeReimport())
451   Возвращает true
458 Если (!ObjectToReimport)
460   Объявляет — const FTopLevelAssetPath AssetPath(*PackageName, *AssetName);
461   Вызывает FactoryNode.SetCustomReferenceObject(FSoftObjectPath(AssetPath, SubPathString))
463   Возвращает false
467 Возвращает true
```

<a id="sym-1448186"></a>

## UE::Interchange::FFactoryCommon::AsyncFindObject

Source/Runtime/Interchange/Engine/Private/InterchangeImportCommon.cpp, строка 470 · function

```
UObject * UE::Interchange::FFactoryCommon::AsyncFindObject(UInterchangeFactoryBaseNode * FactoryNode,const UClass * FactoryClass,UObject * Parent,const FString & AssetName)
```

AST · строки 470–507

```
472 Если (!FactoryNode)
474   Возвращает nullptr
477 Объявляет — const UClass* AssetClass = FactoryNode->GetObjectClass();
478 Если (!AssetClass || !AssetClass->IsChildOf(FactoryClass))
480   Вызывает UE_LOGF(LogInterchangeEngine, Error, "The asset class %ls is not compatible with the factory class %ls. Cannot import asset %ls ." , AssetClass ? *AssetClass->GetName() : TEXT("unknown") , FactoryClass ? *FactoryClass->GetName() : TEXT("unknown") , *AssetName)
484   Возвращает nullptr
487 Объявляет — UObject* ExistingAsset = nullptr;
488 Объявляет — FSoftObjectPath ReferenceObject;
489 Если (FactoryNode->GetCustomReferenceObject(ReferenceObject))
491   Записывает в ExistingAsset значение ReferenceObject.TryLoad()
495 Если (!ExistingAsset)
497   Вызывает UE_LOGF(LogInterchangeEngine, Error, "Cannot import the %ls asset [%ls] because it was not created on the game thread.", *AssetClass->GetName(), *AssetName)
498   Возвращает nullptr
501 Если (!ExistingAsset->GetClass()->IsChildOf(AssetClass))
503   Вызывает UE_LOGF(LogInterchangeEngine, Error, "Cannot import the %ls asset [%ls] because it will override an asset of a different class (%ls).", *AssetClass->GetName(), *AssetName, *ExistingAsset->GetClass()->GetName())
504   Возвращает nullptr
506 Возвращает ExistingAsset
```

<a id="sym-1448187"></a>

## UE::Interchange::InterchangeReset::Private::CanExecuteResetPhaseForNode

Source/Runtime/Interchange/Engine/Private/InterchangeImportReset.cpp, строка 39 · function

```
bool UE::Interchange::InterchangeReset::Private::CanExecuteResetPhaseForNode(FInterchangeResetParameters & ResetParameters,const UInterchangeFactoryBaseNode * FactoryNode,const FOnFilterFactoryNodeDelegate & FilterDelegate)
```

AST · строки 39–62

```
41 Если (!FactoryNode)
43   Возвращает false
46 Если (FilterDelegate.IsBound())
48   Если (!FilterDelegate.Execute(ResetParameters, FactoryNode))
50     Возвращает false
53 Иначе
53   Если (!ResetParameters.FilteredNodes.IsEmpty())
55     Если (!ResetParameters.FilteredNodes.Contains(FactoryNode))
57       Возвращает false
61 Возвращает true
```

<a id="sym-1448188"></a>

## UE::Interchange::InterchangeReset::Private::PreResetObjectProperties

Source/Runtime/Interchange/Engine/Private/InterchangeImportReset.cpp, строка 67 · function

```
void UE::Interchange::InterchangeReset::Private::PreResetObjectProperties(FInterchangeResetParameters & ResetParameters,UInterchangeFactoryBaseNode * FactoryNode)
```

AST · строки 67–86

```
69 Если (!CanExecuteResetPhaseForNode(ResetParameters, FactoryNode, ResetParameters.PreResetDelegates.OnNodeFilter))
71   Завершает вызов без значения
75 Вызывает ResetParameters.SetupFactoryNode(FactoryNode)
77 Если (TObjectPtr<UInterchangeFactoryBase> Factory = ResetParameters.GetFactoryForNode(FactoryNode); IsValid(Factory))
79   Объявляет — TArray<TObjectPtr<UObject>> ObjectInstances = ResetParameters.GetObjectInstancesForFactoryNode(FactoryNode);
80   Перебор — for (TObjectPtr<UObject>& ObjectInstance : ObjectInstances)
82     Вызывает Factory->PreResetObjectProperties(ResetParameters.GetBaseNodeContainer(), FactoryNode, ObjectInstance)
84   Вызывает ResetParameters.PreResetDelegates.OnNodeProcessed.ExecuteIfBound(ResetParameters, Factory, FactoryNode)
```

<a id="sym-1448189"></a>

## UE::Interchange::InterchangeReset::Private::ResetObjectProperties

Source/Runtime/Interchange/Engine/Private/InterchangeImportReset.cpp, строка 91 · function

```
void UE::Interchange::InterchangeReset::Private::ResetObjectProperties(FInterchangeResetParameters & ResetParameters,UInterchangeFactoryBaseNode * FactoryNode)
```

AST · строки 91–107

```
93 Если (!CanExecuteResetPhaseForNode(ResetParameters, FactoryNode, ResetParameters.ResetDelegates.OnNodeFilter))
95   Завершает вызов без значения
98 Если (TObjectPtr<UInterchangeFactoryBase> Factory = ResetParameters.GetFactoryForNode(FactoryNode); IsValid(Factory))
100   Объявляет — TArray<TObjectPtr<UObject>> ObjectInstances = ResetParameters.GetObjectInstancesForFactoryNode(FactoryNode);
101   Перебор — for (TObjectPtr<UObject>& ObjectInstance : ObjectInstances)
103     Вызывает Factory->ResetObjectProperties(ResetParameters.GetBaseNodeContainer(), FactoryNode, ObjectInstance)
105   Вызывает ResetParameters.ResetDelegates.OnNodeProcessed.ExecuteIfBound(ResetParameters, Factory, FactoryNode)
```

<a id="sym-1448190"></a>

## UE::Interchange::InterchangeReset::Private::PostResetObjectProperties

Source/Runtime/Interchange/Engine/Private/InterchangeImportReset.cpp, строка 112 · function

```
void UE::Interchange::InterchangeReset::Private::PostResetObjectProperties(FInterchangeResetParameters & ResetParameters,UInterchangeFactoryBaseNode * FactoryNode)
```

AST · строки 112–128

```
114 Если (!CanExecuteResetPhaseForNode(ResetParameters, FactoryNode, ResetParameters.PostResetDelegates.OnNodeFilter))
116   Завершает вызов без значения
119 Если (TObjectPtr<UInterchangeFactoryBase> Factory = ResetParameters.GetFactoryForNode(FactoryNode); IsValid(Factory))
121   Объявляет — TArray<TObjectPtr<UObject>> ObjectInstances = ResetParameters.GetObjectInstancesForFactoryNode(FactoryNode);
122   Перебор — for(TObjectPtr<UObject>& ObjectInstance : ObjectInstances)
124     Вызывает Factory->PostResetObjectProperties(ResetParameters.GetBaseNodeContainer(), FactoryNode, ObjectInstance)
126   Вызывает ResetParameters.PostResetDelegates.OnNodeProcessed.ExecuteIfBound(ResetParameters, Factory, FactoryNode)
```

<a id="sym-1448191"></a>

## FInterchangeResetParameters::FInterchangeResetParameters

Source/Runtime/Interchange/Engine/Private/InterchangeImportReset.cpp, строка 132 · function

```
FInterchangeResetParameters::FInterchangeResetParameters(const UInterchangeSceneImportAsset * InSceneImportAsset)
```

AST · строки 132–135

```
133 Инициализирует — :FInterchangeResetParameters(InSceneImportAsset, MakeUnique<FInterchangeResetContextData>())
134 Пустое тело функции.
```

<a id="sym-1448192"></a>

## FInterchangeResetParameters::FInterchangeResetParameters

Source/Runtime/Interchange/Engine/Private/InterchangeImportReset.cpp, строка 137 · function

```
FInterchangeResetParameters::FInterchangeResetParameters(const UInterchangeSceneImportAsset * InSceneImportAsset,TUniquePtr<FInterchangeResetContextData> InResetContextData)
```

AST · строки 137–142

```
138 Инициализирует — : ResetContextData(MoveTemp(InResetContextData)) , SceneImportAsset(InSceneImportAsset) , ResultsContainer(NewObject<UInterchangeResultsContainer>(GetTransientPackage()))
141 Пустое тело функции.
```

<a id="sym-1448193"></a>

## FInterchangeResetParameters::~FInterchangeResetParameters

Source/Runtime/Interchange/Engine/Private/InterchangeImportReset.cpp, строка 144 · function

```
FInterchangeResetParameters::~FInterchangeResetParameters()
```

AST · строки 144–156

```
146 Перебор — for (const auto& FactoryNodeDataPair : FactoryNodeDataCache)
148   Если (FactoryNodeDataPair.Value.Factory)
150     Объявляет — TObjectPtr<UInterchangeFactoryBase> Factory = FactoryNodeDataPair.Value.Factory;
151     Вызывает Factory->RemoveFromRoot()
152     Вызывает Factory->ClearFlags(RF_Standalone)
155 Вызывает FactoryNodeDataCache.Empty()
```

<a id="sym-1448194"></a>

## FInterchangeResetParameters::GetFactoryForNode

Source/Runtime/Interchange/Engine/Private/InterchangeImportReset.cpp, строка 158 · function

```
TObjectPtr<UInterchangeFactoryBase> FInterchangeResetParameters::GetFactoryForNode(const UInterchangeFactoryBaseNode * FactoryNode) const
```

AST · строки 158–167

```
160 Если (FactoryNodeDataCache.Contains(FactoryNode))
162   Объявляет — const FInterchangeResetParameters::FFactoryNodeData& FactoryNodeData = FactoryNodeDataCache[FactoryNode];
163   Возвращает FactoryNodeData.Factory
166 Возвращает TObjectPtr<UInterchangeFactoryBase>(nullptr)
```

<a id="sym-1448195"></a>

## FInterchangeResetParameters::GetObjectInstancesForFactoryNode

Source/Runtime/Interchange/Engine/Private/InterchangeImportReset.cpp, строка 169 · function

```
TArray<TObjectPtr<UObject>> FInterchangeResetParameters::GetObjectInstancesForFactoryNode(const UInterchangeFactoryBaseNode * FactoryNode)
```

AST · строки 169–193

```
171 Объявляет — TArray<TObjectPtr<UObject>> OutObjectInstances;
173 Если (FactoryNodeDataCache.Contains(FactoryNode))
175   Объявляет — const FInterchangeResetParameters::FFactoryNodeData& FactoryNodeData = FactoryNodeDataCache[FactoryNode];
176   Если (!FactoryNodeData.ObjectsToReset.IsEmpty())
178     Перебор — for (const TObjectPtr<UObject>& ObjectInstance : FactoryNodeData.ObjectsToReset)
180       Если (ObjectInstance.Get() != nullptr)
182         Вызывает OutObjectInstances.Add(ObjectInstance)
186   Иначе
186     Если (UObject* ReferencedObject = Cast<UObject>(FactoryNodeData.ReferencedObjectPath.TryLoad()))
188       Вызывает OutObjectInstances.Add(ReferencedObject)
192 Возвращает OutObjectInstances
```

<a id="sym-1448196"></a>

## FInterchangeResetParameters::AddObjectInstanceToReset

Source/Runtime/Interchange/Engine/Private/InterchangeImportReset.cpp, строка 195 · function

```
void FInterchangeResetParameters::AddObjectInstanceToReset(const UInterchangeFactoryBaseNode * FactoryNode,UObject * ObjectToReset)
```

AST · строки 195–203

```
197 Объявляет — FInterchangeResetParameters::FFactoryNodeData& FactoryNodeData = FactoryNodeDataCache.FindOrAdd(FactoryNode);
198 Если (!FilteredNodes.Contains(FactoryNode))
200   Вызывает FilteredNodes.Add(FactoryNode)
202 Вызывает FactoryNodeDataCache[FactoryNode].ObjectsToReset.Add(ObjectToReset)
```

<a id="sym-1448197"></a>

## FInterchangeResetParameters::SetupFactoryNode

Source/Runtime/Interchange/Engine/Private/InterchangeImportReset.cpp, строка 205 · function

```
void FInterchangeResetParameters::SetupFactoryNode(const UInterchangeFactoryBaseNode * FactoryNode)
```

AST · строки 205–227

```
207 Объявляет — FInterchangeResetParameters::FFactoryNodeData& FactoryNodeData = FactoryNodeDataCache.FindOrAdd(FactoryNode);
208 Если (!FactoryNodeData.Factory)
210   Объявляет — UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager();
211   Если (const UClass* ObjectClass = FactoryNode->GetObjectClass())
213     Если (const UClass* FactoryClass = InterchangeManager.GetRegisteredFactoryClass(ObjectClass))
215       Записывает в FactoryNodeData.Factory значение NewObject<UInterchangeFactoryBase>(GetTransientPackage(), FactoryClass, NAME_None, RF_Standalone)
216       Вызывает FactoryNodeData.Factory->AddToRoot()
217       Вызывает FactoryNodeData.Factory->SetResultsContainer(ResultsContainer)
221   Объявляет — FSoftObjectPath ReferenceObjectPath;
222   Если (FactoryNode->GetCustomReferenceObject(ReferenceObjectPath))
224     Записывает в FactoryNodeData.ReferencedObjectPath значение ReferenceObjectPath
```

<a id="sym-1448198"></a>

## FInterchangeResetParameters::GetBaseNodeContainer

Source/Runtime/Interchange/Engine/Private/InterchangeImportReset.cpp, строка 229 · function

```
const UInterchangeBaseNodeContainer * FInterchangeResetParameters::GetBaseNodeContainer() const
```

AST · строки 229–246

```
231 Ветка препроцессора — #if WITH_EDITORONLY_DATA
232   Если (!SceneImportAsset)
234     Возвращает nullptr
237   Если (!SceneImportAsset->AssetImportData)
239     Возвращает nullptr
242   Возвращает SceneImportAsset->AssetImportData->GetNodeContainer()
243   Ветка препроцессора — #else
244     Возвращает nullptr
```

<a id="sym-1448199"></a>

## FInterchangeResetParameters::GetSceneImportAsset

Source/Runtime/Interchange/Engine/Private/InterchangeImportReset.cpp, строка 247 · function

```
const UInterchangeSceneImportAsset * FInterchangeResetParameters::GetSceneImportAsset() const
```

AST · строки 247–250

```
249 Возвращает SceneImportAsset
```

<a id="sym-1448200"></a>

## FInterchangeResetParameters::GetResultsContainer

Source/Runtime/Interchange/Engine/Private/InterchangeImportReset.cpp, строка 252 · function

```
const UInterchangeResultsContainer * FInterchangeResetParameters::GetResultsContainer() const
```

AST · строки 252–255

```
254 Возвращает ResultsContainer
```

<a id="sym-1448201"></a>

## FInterchangeReset::ExecuteReset

Source/Runtime/Interchange/Engine/Private/InterchangeImportReset.cpp, строка 257 · function

```
void FInterchangeReset::ExecuteReset(FInterchangeResetParameters & ResetParameters)
```

AST с фрагментами · строки 257–283

```
259 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FInterchangeReset::ExecuteReset)
260 Если (const UInterchangeBaseNodeContainer* BaseNodeContainer = ResetParameters.GetBaseNodeContainer())
263   Вызывает BaseNodeContainer->IterateNodesOfType<UInterchangeFactoryBaseNode>([&](const FString& NodeKey, UInterchangeFactoryBaseNode* FactoryNode) { UE::Interchange::InterchangeReset::Private::PreResetObjectProperties(ResetParameters, FactoryNode); })
267   Вызывает ResetParameters.PreResetDelegates.OnCompleted.ExecuteIfBound(ResetParameters)
270   Вызывает BaseNodeContainer->IterateNodesOfType<UInterchangeFactoryBaseNode>([&](const FString& NodeKey, UInterchangeFactoryBaseNode* FactoryNode) { UE::Interchange::InterchangeReset::Private::ResetObjectProperties(ResetParameters, FactoryNode); })
274   Вызывает ResetParameters.ResetDelegates.OnCompleted.ExecuteIfBound(ResetParameters)
277   Вызывает BaseNodeContainer->IterateNodesOfType<UInterchangeFactoryBaseNode>([&](const FString& NodeKey, UInterchangeFactoryBaseNode* FactoryNode) { UE::Interchange::InterchangeReset::Private::PostResetObjectProperties(ResetParameters, FactoryNode); })
281   Вызывает ResetParameters.PostResetDelegates.OnCompleted.ExecuteIfBound(ResetParameters)
```

<a id="sym-1448202"></a>

## FInterchangeReset::ExecuteReset::__anonf9638fd50102

Source/Runtime/Interchange/Engine/Private/InterchangeImportReset.cpp, строка 264 · function

```
FInterchangeReset::ExecuteReset::__anonf9638fd50102(const FString& NodeKey, UInterchangeFactoryBaseNode* FactoryNode)
```

Лямбда AST · строки 264–266

```
263 Захват лямбды — [&]
265 Вызывает UE::Interchange::InterchangeReset::Private::PreResetObjectProperties(ResetParameters, FactoryNode)
```

<a id="sym-1448203"></a>

## FInterchangeReset::ExecuteReset::__anonf9638fd50202

Source/Runtime/Interchange/Engine/Private/InterchangeImportReset.cpp, строка 271 · function

```
FInterchangeReset::ExecuteReset::__anonf9638fd50202(const FString& NodeKey, UInterchangeFactoryBaseNode* FactoryNode)
```

Лямбда AST · строки 271–273

```
270 Захват лямбды — [&]
272 Вызывает UE::Interchange::InterchangeReset::Private::ResetObjectProperties(ResetParameters, FactoryNode)
```

<a id="sym-1448204"></a>

## FInterchangeReset::ExecuteReset::__anonf9638fd50302

Source/Runtime/Interchange/Engine/Private/InterchangeImportReset.cpp, строка 278 · function

```
FInterchangeReset::ExecuteReset::__anonf9638fd50302(const FString& NodeKey, UInterchangeFactoryBaseNode* FactoryNode)
```

Лямбда AST · строки 278–280

```
277 Захват лямбды — [&]
279 Вызывает UE::Interchange::InterchangeReset::Private::PostResetObjectProperties(ResetParameters, FactoryNode)
```

<a id="sym-1448205"></a>

## UE::Interchange::Private::GetLogInterchangePtr

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 87 · function

```
const FLogCategoryBase * UE::Interchange::Private::GetLogInterchangePtr()
```

AST · строки 87–94

```
89 Ветка препроцессора — #if NO_LOGGING
90   Возвращает nullptr
91   Ветка препроцессора — #else
92     Возвращает &LogInterchangeEngine
```

<a id="sym-1448206"></a>

## UE::Interchange::Private::FInterchangeAnalyticsHelper::FInterchangeAnalyticsHelper

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 99 · function

```
UE::Interchange::Private::FInterchangeAnalyticsHelper::FInterchangeAnalyticsHelper(UInterchangeAnalyticsHandlerBase * InHandler)
```

AST · строки 99–102

```
100 Инициализирует — :Handler(InHandler)
101 Пустое тело функции.
```

<a id="sym-1448207"></a>

## UE::Interchange::Private::FInterchangeAnalyticsHelper::Add

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 104 · function

```
void UE::Interchange::Private::FInterchangeAnalyticsHelper::Add(const FString & Identifier,const FAnalyticsEventAttribute & Entry)
```

AST · строки 104–112

```
106 Если (!Handler)
108   Завершает вызов без значения
111 Вызывает Handler->Add(Identifier, Entry)
```

<a id="sym-1448208"></a>

## UE::Interchange::Private::FInterchangeAnalyticsHelper::Flush

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 114 · function

```
void UE::Interchange::Private::FInterchangeAnalyticsHelper::Flush()
```

AST · строки 114–122

```
116 Если (!Handler)
118   Завершает вызов без значения
121 Вызывает Handler->Flush()
```

<a id="sym-1448209"></a>

## UE::Interchange::Private::FInterchangeAnalyticsHelper::Send

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 124 · function

```
void UE::Interchange::Private::FInterchangeAnalyticsHelper::Send(const TArray<UInterchangePipelineBase * > & Pipelines,const int32 AsyncHelperUniqueId)
```

AST · строки 124–132

```
126 Если (!Handler)
128   Завершает вызов без значения
131 Вызывает Handler->Send(Pipelines, AsyncHelperUniqueId)
```

<a id="sym-1448210"></a>

## UE::Interchange::FScopedInterchangeImportEnableState::FScopedInterchangeImportEnableState

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 139 · function

```
UE::Interchange::FScopedInterchangeImportEnableState::FScopedInterchangeImportEnableState(const bool bScopeValue)
```

Границы Ctags · строки 139–143

```
141 Записывает в bOriginalInterchangeImportEnableState значение CCvarInterchangeImportEnable->GetBool()
142 Вызывает CCvarInterchangeImportEnable->Set(bScopeValue)
```

<a id="sym-1448211"></a>

## UE::Interchange::FScopedInterchangeImportEnableState::~FScopedInterchangeImportEnableState

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 145 · function

```
UE::Interchange::FScopedInterchangeImportEnableState::~FScopedInterchangeImportEnableState()
```

Передаёт управление CCvarInterchangeImportEnable->Set с аргументами bOriginalInterchangeImportEnableState. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 145–148

```
147 Вызывает CCvarInterchangeImportEnable->Set(bOriginalInterchangeImportEnableState)
```

<a id="sym-1448212"></a>

## UE::Interchange::FScopedSourceData::FScopedSourceData

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 150 · function

```
UE::Interchange::FScopedSourceData::FScopedSourceData(const FString & Filename)
```

Границы Ctags · строки 150–154

```
152 Записывает в SourceDataPtr значение TStrongObjectPtr<UInterchangeSourceData>(UInterchangeManager::GetInterchangeManager().CreateSourceData(Filename))
153 Вызывает ensure(SourceDataPtr.IsValid())
```

<a id="sym-1448213"></a>

## UE::Interchange::FScopedSourceData::~FScopedSourceData

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 156 · function

```
UE::Interchange::FScopedSourceData::~FScopedSourceData()
```

Передаёт управление SourceDataPtr.Reset без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 156–159

```
158 Вызывает SourceDataPtr.Reset()
```

<a id="sym-1448214"></a>

## UE::Interchange::FScopedSourceData::GetSourceData

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 162 · function

```
UInterchangeSourceData * UE::Interchange::FScopedSourceData::GetSourceData() const
```

Возвращает результат SourceDataPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 162–165

```
164 Возвращает SourceDataPtr.Get()
```

<a id="sym-1448215"></a>

## UE::Interchange::FScopedTranslator::FScopedTranslator

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 167 · function

```
UE::Interchange::FScopedTranslator::FScopedTranslator(const UInterchangeSourceData * SourceData)
```

Границы Ctags · строки 167–171

```
170 Записывает в ScopedTranslatorPtr значение TStrongObjectPtr<UInterchangeTranslatorBase>(UInterchangeManager::GetInterchangeManager().GetTranslatorForSourceData(SourceData))
```

<a id="sym-1448216"></a>

## UE::Interchange::FScopedTranslator::~FScopedTranslator

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 173 · function

```
UE::Interchange::FScopedTranslator::~FScopedTranslator()
```

Границы Ctags · строки 173–181

```
176 Если (ScopedTranslatorPtr.IsValid())
178   Вызывает ScopedTranslatorPtr->ReleaseSource()
180 Вызывает ScopedTranslatorPtr.Reset()
```

<a id="sym-1448217"></a>

## UE::Interchange::FScopedTranslator::GetTranslator

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 183 · function

```
UInterchangeTranslatorBase * UE::Interchange::FScopedTranslator::GetTranslator()
```

Возвращает результат ScopedTranslatorPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 183–186

```
185 Возвращает ScopedTranslatorPtr.Get()
```

<a id="sym-1448218"></a>

## UE::Interchange::FScopedBaseNodeContainer::FScopedBaseNodeContainer

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 188 · function

```
UE::Interchange::FScopedBaseNodeContainer::FScopedBaseNodeContainer()
```

Границы Ctags · строки 188–191

```
190 Записывает в ScopedBaseNodeContainerPtr значение TStrongObjectPtr<UInterchangeBaseNodeContainer>(NewObject<UInterchangeBaseNodeContainer>(GetTransientPackage()))
```

<a id="sym-1448219"></a>

## UE::Interchange::FScopedBaseNodeContainer::~FScopedBaseNodeContainer

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 193 · function

```
UE::Interchange::FScopedBaseNodeContainer::~FScopedBaseNodeContainer()
```

Передаёт управление ScopedBaseNodeContainerPtr.Reset без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 193–196

```
195 Вызывает ScopedBaseNodeContainerPtr.Reset()
```

<a id="sym-1448220"></a>

## UE::Interchange::FScopedBaseNodeContainer::GetBaseNodeContainer

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 198 · function

```
UInterchangeBaseNodeContainer * UE::Interchange::FScopedBaseNodeContainer::GetBaseNodeContainer()
```

Возвращает результат ScopedBaseNodeContainerPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 198–201

```
200 Возвращает ScopedBaseNodeContainerPtr.Get()
```

<a id="sym-1448221"></a>

## UE::Interchange::FImportAsyncHelper::CreateImportResultAnalyticsInfo

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 203 · function

```
FInterchangeImportResultAnalyticsInfo UE::Interchange::FImportAsyncHelper::CreateImportResultAnalyticsInfo(FImportAsyncHelper & AsyncHelper)
```

Границы Ctags · строки 203–252

```
205 Объявляет — const UInterchangeBaseNodeContainer* PrimaryBaseNodeContainer = AsyncHelper.BaseNodeContainers[0].Get();
206 Объявляет — const UInterchangeSourceNode* PrimarySourceNode = UInterchangeSourceNode::GetUniqueInstance(PrimaryBaseNodeContainer);
207 Объявляет — const UInterchangeSourceData* PrimarySourceData = AsyncHelper.SourceDatas[0].Get();
209 Объявляет — TOptional<const UInterchangeResultsContainer*> AssetImportResultsContainer;
210 Объявляет — TOptional<const UInterchangeResultsContainer*> SceneImportResultsContainer;
212 Объявляет — TMap<int32, TArray<TObjectPtr<UObject>>> AssetObjectsPerSourceIndex;
213 Объявляет — TMap<int32, TArray<TObjectPtr<UObject>>> SceneObjectsPerSourceIndex;
215 Перебор — for (const TPair<int32, TArray<FImportedObjectInfo>>& ImportedAssetPerSourceIndex : AsyncHelper.ImportedAssetsPerSourceIndex)
217   Объявляет — TArray<TObjectPtr<UObject>>& ImportedObjects = AssetObjectsPerSourceIndex.FindOrAdd(ImportedAssetPerSourceIndex.Key);
218   Перебор — for (const FImportedObjectInfo& ImportObjectInfo : ImportedAssetPerSourceIndex.Value)
220     Вызывает ImportedObjects.Add(ImportObjectInfo.GetImportedObject())
223 Если (const UInterchangeResultsContainer* AssetImportResults = AsyncHelper.AssetImportResult->GetResults())
225   Записывает в AssetImportResultsContainer значение AssetImportResults
229 Перебор — for (const TPair<int32, TArray<FImportedObjectInfo>>& ImportedSceneObjectPerSourceIndex : AsyncHelper.ImportedSceneObjectsPerSourceIndex)
231   Объявляет — TArray<TObjectPtr<UObject>>& ImportedObjects = SceneObjectsPerSourceIndex.FindOrAdd(ImportedSceneObjectPerSourceIndex.Key);
232   Перебор — for (const FImportedObjectInfo& ImportObjectInfo : ImportedSceneObjectPerSourceIndex.Value)
234     Вызывает ImportedObjects.Add(ImportObjectInfo.GetImportedObject())
237 Если (const UInterchangeResultsContainer* SceneImportResults = AsyncHelper.SceneImportResult->GetResults())
239   Записывает в SceneImportResultsContainer значение SceneImportResults
242 Возвращает FInterchangeImportResultAnalyticsInfo{ .bCancel = AsyncHelper.bCancel, .UniqueId = AsyncHelper.UniqueId, .PrimarySourceData = PrimarySourceData, .PrimarySourceNode = PrimarySourceNode, .AssetImportResultsContainer = AssetImportResultsContainer, .SceneImportResultsContainer = SceneImportResultsContainer, .ImportedAssetsPerSourceIndex = MoveTemp(AssetObjectsPerSourceIndex), .ImportedSceneObjectsPerSourceIndex = MoveTemp(SceneObjectsPerSourceIndex), }
```

<a id="sym-1448222"></a>

## UE::Interchange::FImportAsyncHelper::FImportAsyncHelper

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 254 · function

```
UE::Interchange::FImportAsyncHelper::FImportAsyncHelper()
```

Границы Ctags · строки 254–265

```
258 Записывает в bCancel значение false
260 Если (UE::Interchange::Private::StaticHelpers::AsyncHelperCounter == 0)
262   Вызывает UInterchangeManager::GetInterchangeManager().OnImportStarted.Broadcast()
264 Операция — UE::Interchange::Private::StaticHelpers::AsyncHelperCounter++
```

<a id="sym-1448223"></a>

## UE::Interchange::FImportAsyncHelper::~FImportAsyncHelper

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 267 · function

```
UE::Interchange::FImportAsyncHelper::~FImportAsyncHelper()
```

Границы Ctags · строки 267–286

```
269 Объявляет — TMap<int32, TArray<TObjectPtr<UObject>>> ExtractedAssetsPerSourceIndex = ExtractImportedObjectsPerSourceIndex(ImportedAssetsPerSourceIndex);
270 Объявляет — TMap<int32, TArray<TObjectPtr<UObject>>> ExtractedSceneObjectsPerSourceIndex = ExtractImportedObjectsPerSourceIndex(ImportedSceneObjectsPerSourceIndex);
271 Вызывает UInterchangeManager::GetInterchangeManager().OnImportedObjectsAvailable.Broadcast(ExtractedAssetsPerSourceIndex, ExtractedSceneObjectsPerSourceIndex)
273 Вызывает CleanUp()
275 Если (AnalyticsHandler.IsValid())
277   Вызывает AnalyticsHandler.Reset()
280 Операция — UE::Interchange::Private::StaticHelpers::AsyncHelperCounter--
281 Если (UE::Interchange::Private::StaticHelpers::AsyncHelperCounter == 0)
283   Вызывает UInterchangeManager::GetInterchangeManager().OnImportFinished.Broadcast()
284   Вызывает UInterchangeManager::GetInterchangeManager().ResetReplaceExistingAlldialogAnswerSet()
```

<a id="sym-1448224"></a>

## UE::Interchange::FImportAsyncHelper::AddReferencedObjects

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 288 · function

```
void UE::Interchange::FImportAsyncHelper::AddReferencedObjects(FReferenceCollector & Collector)
```

Границы Ctags · строки 288–294

```
290 Вызывает Collector.AddReferencedObjects(SourceDatas)
291 Вызывает Collector.AddReferencedObjects(Translators)
292 Вызывает Collector.AddReferencedObjects(Pipelines)
293 Вызывает Collector.AddReferencedObjects(CreatedFactories)
```

<a id="sym-1448225"></a>

## UE::Interchange::FImportAsyncHelper::IsClassImportAllowed

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 296 · function

```
bool UE::Interchange::FImportAsyncHelper::IsClassImportAllowed(UClass * Class)
```

Границы Ctags · строки 296–325

```
298 Ветка препроцессора — #if WITH_EDITOR
300   Объявляет — FScopeLock Lock(&ClassPermissionLock);
302   Если (AllowedClasses.Contains(Class))
304     Возвращает true
306   Иначе
306     Если (DeniedClasses.Contains(Class))
308       Возвращает false
311   Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
312   Объявляет — TSharedPtr<FPathPermissionList> AssetClassPermissionList = AssetTools.GetAssetClassPathPermissionList(EAssetClassAction::ImportAsset);
313   Если (AssetClassPermissionList && AssetClassPermissionList->HasFiltering())
315     Если (!AssetClassPermissionList->PassesFilter(Class->GetPathName()))
317       Вызывает UE_LOGF(LogInterchangeEngine, Display, "Creating assets of class '%ls' is not allowed in this project.", *Class->GetName())
318       Вызывает DeniedClasses.Add(Class)
319       Возвращает false
322   Вызывает AllowedClasses.Add(Class)
324 Возвращает true
```

<a id="sym-1448226"></a>

## UE::Interchange::FImportAsyncHelper::GetCreatedPackage

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 334 · function

```
UPackage * UE::Interchange::FImportAsyncHelper::GetCreatedPackage(const FString & PackageName) const
```

Границы Ctags · строки 334–342

```
336 Объявляет — FScopeLock Lock(&CreatedPackagesLock);
337 Если (UPackage* const* PkgPtr = CreatedPackages.Find(PackageName))
339   Возвращает *PkgPtr
341 Возвращает nullptr
```

<a id="sym-1448227"></a>

## UE::Interchange::FImportAsyncHelper::AddCreatedPackage

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 344 · function

```
void UE::Interchange::FImportAsyncHelper::AddCreatedPackage(const FString & PackageName,UPackage * Package)
```

Границы Ctags · строки 344–351

```
346 Объявляет — FScopeLock Lock(&CreatedPackagesLock);
347 Если (ensure(!CreatedPackages.Contains(PackageName)))
349   Вызывает CreatedPackages.Add(PackageName, Package)
```

<a id="sym-1448228"></a>

## UE::Interchange::FImportAsyncHelper::GetCreatedFactory

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 353 · function

```
UInterchangeFactoryBase * UE::Interchange::FImportAsyncHelper::GetCreatedFactory(const FString & FactoryNodeUniqueId) const
```

Границы Ctags · строки 353–361

```
355 Объявляет — FScopeLock Lock(&CreatedFactoriesLock);
356 Если (TObjectPtr<UInterchangeFactoryBase>const* FactoryPtr = CreatedFactories.Find(FactoryNodeUniqueId))
358   Возвращает *FactoryPtr
360 Возвращает nullptr
```

<a id="sym-1448229"></a>

## UE::Interchange::FImportAsyncHelper::AddCreatedFactory

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 363 · function

```
void UE::Interchange::FImportAsyncHelper::AddCreatedFactory(const FString & FactoryNodeUniqueId,UInterchangeFactoryBase * Factory)
```

Границы Ctags · строки 363–370

```
365 Объявляет — FScopeLock Lock(&CreatedFactoriesLock);
366 Если (ensure(!CreatedFactories.Contains(FactoryNodeUniqueId)))
368   Вызывает CreatedFactories.Add(FactoryNodeUniqueId, Factory)
```

<a id="sym-1448230"></a>

## UE::Interchange::FImportAsyncHelper::AddDefaultImportedAssetGetRef

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 372 · function

```
UE::Interchange::FImportAsyncHelper::FImportedObjectInfo & UE::Interchange::FImportAsyncHelper::AddDefaultImportedAssetGetRef(int32 SourceIndex)
```

Границы Ctags · строки 372–376

```
374 Объявляет — FScopeLock Lock(&ImportedAssetsPerSourceIndexLock);
375 Возвращает ImportedAssetsPerSourceIndex.FindOrAdd(SourceIndex).AddDefaulted_GetRef()
```

<a id="sym-1448231"></a>

## UE::Interchange::FImportAsyncHelper::FindImportedAssets

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 378 · function

```
const UE::Interchange::FImportAsyncHelper::FImportedObjectInfo * UE::Interchange::FImportAsyncHelper::FindImportedAssets(int32 SourceIndex,TFunction<bool (const UE::Interchange::FImportAsyncHelper::FImportedObjectInfo & ImportedObject)> Predicate) const
```

Границы Ctags · строки 378–394

```
380 Объявляет — FScopeLock Lock(&ImportedAssetsPerSourceIndexLock);
381 Если (!ImportedAssetsPerSourceIndex.Contains(SourceIndex))
383   Возвращает nullptr
385 Объявляет — const TArray<FImportedObjectInfo>& ImportedObjectInfos = ImportedAssetsPerSourceIndex.FindChecked(SourceIndex);
386 Перебор — for (const FImportedObjectInfo& ImportObjectInfo : ImportedObjectInfos)
388   Если (Predicate(ImportObjectInfo))
390     Возвращает &ImportObjectInfo
393 Возвращает nullptr
```

<a id="sym-1448232"></a>

## UE::Interchange::FImportAsyncHelper::IterateImportedAssets

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 396 · function

```
void UE::Interchange::FImportAsyncHelper::IterateImportedAssets(int32 SourceIndex,TFunction<void (const TArray<UE::Interchange::FImportAsyncHelper::FImportedObjectInfo> & ImportedObjects)> Callback) const
```

Границы Ctags · строки 396–406

```
398 Объявляет — FScopeLock Lock(&ImportedAssetsPerSourceIndexLock);
400 Если (!ImportedAssetsPerSourceIndex.Contains(SourceIndex))
402   Завершает вызов без значения
405 Вызывает Callback(ImportedAssetsPerSourceIndex.FindChecked(SourceIndex))
```

<a id="sym-1448233"></a>

## UE::Interchange::FImportAsyncHelper::IterateImportedAssetsPerSourceIndex

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 408 · function

```
void UE::Interchange::FImportAsyncHelper::IterateImportedAssetsPerSourceIndex(TFunction<void (int32 SourceIndex,const TArray<UE::Interchange::FImportAsyncHelper::FImportedObjectInfo> & ImportedObjects)> Callback) const
```

Границы Ctags · строки 408–415

```
410 Объявляет — FScopeLock Lock(&ImportedAssetsPerSourceIndexLock);
411 Перебор — for (const TPair<int32, TArray<FImportedObjectInfo>>& SourceIndexAndImportedAssets : ImportedAssetsPerSourceIndex)
413   Вызывает Callback(SourceIndexAndImportedAssets.Key, SourceIndexAndImportedAssets.Value)
```

<a id="sym-1448234"></a>

## UE::Interchange::FImportAsyncHelper::AddDefaultImportedSceneObjectGetRef

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 417 · function

```
UE::Interchange::FImportAsyncHelper::FImportedObjectInfo & UE::Interchange::FImportAsyncHelper::AddDefaultImportedSceneObjectGetRef(int32 SourceIndex)
```

Границы Ctags · строки 417–421

```
419 Объявляет — FScopeLock Lock(&ImportedSceneObjectsPerSourceIndexLock);
420 Возвращает ImportedSceneObjectsPerSourceIndex.FindOrAdd(SourceIndex).AddDefaulted_GetRef()
```

<a id="sym-1448235"></a>

## UE::Interchange::FImportAsyncHelper::FindImportedSceneObjects

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 423 · function

```
const UE::Interchange::FImportAsyncHelper::FImportedObjectInfo * UE::Interchange::FImportAsyncHelper::FindImportedSceneObjects(int32 SourceIndex,TFunction<bool (const UE::Interchange::FImportAsyncHelper::FImportedObjectInfo & ImportedObject)> Predicate) const
```

Границы Ctags · строки 423–439

```
425 Объявляет — FScopeLock Lock(&ImportedSceneObjectsPerSourceIndexLock);
426 Если (!ImportedSceneObjectsPerSourceIndex.Contains(SourceIndex))
428   Возвращает nullptr
430 Объявляет — const TArray<FImportedObjectInfo>& ImportedObjectInfos = ImportedSceneObjectsPerSourceIndex.FindChecked(SourceIndex);
431 Перебор — for (const FImportedObjectInfo& ImportObjectInfo : ImportedObjectInfos)
433   Если (Predicate(ImportObjectInfo))
435     Возвращает &ImportObjectInfo
438 Возвращает nullptr
```

<a id="sym-1448236"></a>

## UE::Interchange::FImportAsyncHelper::IterateImportedSceneObjects

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 441 · function

```
void UE::Interchange::FImportAsyncHelper::IterateImportedSceneObjects(int32 SourceIndex,TFunction<void (const TArray<UE::Interchange::FImportAsyncHelper::FImportedObjectInfo> & ImportedObjects)> Callback) const
```

Границы Ctags · строки 441–451

```
443 Объявляет — FScopeLock Lock(&ImportedSceneObjectsPerSourceIndexLock);
445 Если (!ImportedSceneObjectsPerSourceIndex.Contains(SourceIndex))
447   Завершает вызов без значения
450 Вызывает Callback(ImportedSceneObjectsPerSourceIndex.FindChecked(SourceIndex))
```

<a id="sym-1448237"></a>

## UE::Interchange::FImportAsyncHelper::IterateImportedSceneObjectsPerSourceIndex

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 453 · function

```
void UE::Interchange::FImportAsyncHelper::IterateImportedSceneObjectsPerSourceIndex(TFunction<void (int32 SourceIndex,const TArray<UE::Interchange::FImportAsyncHelper::FImportedObjectInfo> & ImportedObjects)> Callback) const
```

Границы Ctags · строки 453–460

```
455 Объявляет — FScopeLock Lock(&ImportedSceneObjectsPerSourceIndexLock);
456 Перебор — for (const TPair<int32, TArray<FImportedObjectInfo>>& SourceIndexAndImportedSceneObjects : ImportedSceneObjectsPerSourceIndex)
458   Вызывает Callback(SourceIndexAndImportedSceneObjects.Key, SourceIndexAndImportedSceneObjects.Value)
```

<a id="sym-1448238"></a>

## UE::Interchange::FImportAsyncHelper::IsImportingObject

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 462 · function

```
bool UE::Interchange::FImportAsyncHelper::IsImportingObject(UObject * Object) const
```

Границы Ctags · строки 462–493

```
464 Если (!Object)
466   Возвращает false
469 Объявляет — bool bFoundAsset = false;
470 Объявляет — auto IsImportingAsset = [&bFoundAsset, Object](int32 SourceIndex, const TArray<FImportedObjectInfo>& ImportedObjects) { if (bFoundAsset) { return; } for (const FImportedObjectInfo& ImportedObjectInfo : ImportedObjects) { if (ImportedObjectInfo.GetImportedObject() == Object) { bFoundAsset = true; break; } } };
486 Вызывает IterateImportedAssetsPerSourceIndex(IsImportingAsset)
487 Если (!bFoundAsset)
489   Вызывает IterateImportedSceneObjectsPerSourceIndex(IsImportingAsset)
492 Возвращает bFoundAsset
```

<a id="sym-1448239"></a>

## UE::Interchange::FImportAsyncHelper::IsImportingObject::__anon71f738720102

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 471 · function

```
UE::Interchange::FImportAsyncHelper::IsImportingObject::__anon71f738720102(int32 SourceIndex, const TArray<FImportedObjectInfo>& ImportedObjects)
```

Лямбда AST · строки 471–484

```
470 Захват лямбды — [&bFoundAsset, Object]
472 Если (bFoundAsset)
474   Завершает вызов без значения
476 Перебор — for (const FImportedObjectInfo& ImportedObjectInfo : ImportedObjects)
478   Если (ImportedObjectInfo.GetImportedObject() == Object)
480     Записывает в bFoundAsset значение true
481     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1448240"></a>

## UE::Interchange::FImportAsyncHelper::ReleaseTranslatorsSource

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 495 · function

```
void UE::Interchange::FImportAsyncHelper::ReleaseTranslatorsSource()
```

Границы Ctags · строки 495–516

```
498 Объявляет — const int32 TranslatorCount = Translators.Num();
499 Цикл — for (int32 TranslatorIndex = 0; TranslatorIndex < TranslatorCount; ++TranslatorIndex)
501   Объявляет — const uint64 TaskId = TranslatorTasks.IsValidIndex(TranslatorIndex) ? TranslatorTasks[TranslatorIndex] : INTERCHANGE_INVALID_TASK_ID;
502   Объявляет — UInterchangeTranslatorBase* BaseTranslator = Translators[TranslatorIndex];
504   Если (BaseTranslator)
507     Объявляет — const EInterchangeTaskStatus TaskStatus = UE::Interchange::FInterchangeTaskSystem::Get().GetTaskStatus(TaskId);
508     Если (TaskStatus == EInterchangeTaskStatus::Executing)
510       Вызывает ensure(TaskStatus != EInterchangeTaskStatus::Executing)
511       Вызывает UE::Interchange::FInterchangeTaskSystem::Get().WaitUntilTasksComplete({ TaskId })
513     Вызывает BaseTranslator->ReleaseSource()
```

<a id="sym-1448241"></a>

## UE::Interchange::FImportAsyncHelper::GetCompletionTaskGraphEvent

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 518 · function

```
TArray<uint64> UE::Interchange::FImportAsyncHelper::GetCompletionTaskGraphEvent()
```

Границы Ctags · строки 518–554

```
520 Объявляет — TArray<uint64> TasksToComplete;
522 Вызывает TasksToComplete.Append(TranslatorTasks)
523 Вызывает TasksToComplete.Append(PipelineTasks)
525 Если (ParsingTask != INTERCHANGE_INVALID_TASK_ID)
527   Вызывает TasksToComplete.Add(ParsingTask)
531 Вызывает UE::Interchange::FInterchangeTaskSystem::Get().WaitUntilTasksComplete(TasksToComplete)
532 Вызывает TasksToComplete.Reset()
534 Вызывает TasksToComplete.Append(ImportObjectQueryPayloadsTasks)
535 Вызывает TasksToComplete.Append(BeginImportObjectTasks)
536 Вызывает TasksToComplete.Append(ImportObjectTasks)
537 Вызывает TasksToComplete.Append(FinalizeImportObjectTasks)
538 Вызывает TasksToComplete.Append(SceneTasks)
539 Вызывает TasksToComplete.Append(WaitAssetCompilationTasks)
540 Вызывает TasksToComplete.Append(PostImportTasks)
542 Если (PreCompletionTask != INTERCHANGE_INVALID_TASK_ID)
544   Вызывает TasksToComplete.Add(PreCompletionTask)
547 Если (CompletionTask != INTERCHANGE_INVALID_TASK_ID)
550   Вызывает TasksToComplete.Add(CompletionTask)
553 Возвращает TasksToComplete
```

<a id="sym-1448242"></a>

## UE::Interchange::FImportAsyncHelper::InitCancel

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 556 · function

```
void UE::Interchange::FImportAsyncHelper::InitCancel()
```

Выполняет присваивание bCancel из true. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 556–559

```
558 Записывает в bCancel значение true
```

<a id="sym-1448243"></a>

## UE::Interchange::FImportAsyncHelper::CleanUp

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 561 · function

```
void UE::Interchange::FImportAsyncHelper::CleanUp()
```

Границы Ctags · строки 561–619

```
564 Перебор — for (TStrongObjectPtr<UInterchangeBaseNodeContainer>& Container : BaseNodeContainers)
566   Вызывает Container->IterateNodes([](const FString&, UInterchangeBaseNode* Node) { Node->ClearInternalFlags(EInternalObjectFlags::Async); } )
571   Вызывает Container->ClearInternalFlags(EInternalObjectFlags::Async)
572   Вызывает Container->ClearFlags(RF_Standalone)
574 Вызывает BaseNodeContainers.Empty()
576 Перебор — for (UInterchangeSourceData* SourceData : SourceDatas)
578   Если (SourceData)
580     Вызывает SourceData->RemoveFromRoot()
581     Вызывает SourceData->ClearFlags(RF_Standalone)
584 Вызывает SourceDatas.Empty()
586 Перебор — for (UInterchangeTranslatorBase* Translator : Translators)
588   Если (Translator)
590     Вызывает Translator->ImportFinish()
591     Вызывает Translator->RemoveFromRoot()
592     Вызывает Translator->ClearFlags(RF_Standalone)
593     Вызывает Translator->ClearInternalFlags(EInternalObjectFlags::Async)
596 Вызывает Translators.Empty()
598 Перебор — for (UInterchangePipelineBase* Pipeline : Pipelines)
600   Если (Pipeline)
602     Вызывает Pipeline->RemoveFromRoot()
603     Вызывает Pipeline->ClearFlags(RF_Standalone)
604     Вызывает Pipeline->ClearInternalFlags(EInternalObjectFlags::Async)
607 Вызывает Pipelines.Empty()
609 Перебор — for (const auto& FactoryKeyAndValue : CreatedFactories)
611   Если (FactoryKeyAndValue.Value)
613     Вызывает FactoryKeyAndValue.Value->RemoveFromRoot()
614     Вызывает FactoryKeyAndValue.Value->ClearFlags(RF_Standalone)
615     Вызывает FactoryKeyAndValue.Value->ClearInternalFlags(EInternalObjectFlags::Async)
618 Вызывает CreatedFactories.Empty()
```

<a id="sym-1448244"></a>

## UE::Interchange::FImportAsyncHelper::CleanUp::__anon71f738720202

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 567 · function

```
UE::Interchange::FImportAsyncHelper::CleanUp::__anon71f738720202(const FString&, UInterchangeBaseNode* Node)
```

Лямбда AST · строки 567–569

```
566 Захват лямбды — []
568 Вызывает Node->ClearInternalFlags(EInternalObjectFlags::Async)
```

<a id="sym-1448245"></a>

## UE::Interchange::FImportAsyncHelper::ExtractImportedObjectsPerSourceIndex

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 621 · function

```
TMap<int32,TArray<TObjectPtr<UObject>>> UE::Interchange::FImportAsyncHelper::ExtractImportedObjectsPerSourceIndex(TMap<int32,TArray<FImportedObjectInfo>> & InObjectInfoPerSourceIndex)
```

Границы Ctags · строки 621–634

```
623 Объявляет — TMap<int32, TArray<TObjectPtr<UObject>>> ExtractedObjectsPerSourceIndex;
624 Перебор — for (const TPair<int32, TArray<FImportedObjectInfo>>& ImportedAssetPerSourceIndex : InObjectInfoPerSourceIndex)
626   Объявляет — TArray<TObjectPtr<UObject>>& ImportedObjects = ExtractedObjectsPerSourceIndex.FindOrAdd(ImportedAssetPerSourceIndex.Key);
627   Перебор — for (const FImportedObjectInfo& ImportObjectInfo : ImportedAssetPerSourceIndex.Value)
629     Вызывает ImportedObjects.Add(ImportObjectInfo.GetImportedObject())
633 Возвращает ExtractedObjectsPerSourceIndex
```

<a id="sym-1448246"></a>

## UE::Interchange::FImportResult::FImportResult

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 636 · function

```
UE::Interchange::FImportResult::FImportResult()
```

Границы Ctags · строки 636–640

```
639 Записывает в Results значение NewObject<UInterchangeResultsContainer>(GetTransientPackage())
```

<a id="sym-1448247"></a>

## UE::Interchange::FImportResult::GetStatus

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 642 · function

```
UE::Interchange::FImportResult::EStatus UE::Interchange::FImportResult::GetStatus() const
```

Границы Ctags · строки 642–645

```
644 Возвращает ImportStatus
```

<a id="sym-1448248"></a>

## UE::Interchange::FImportResult::IsValid

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 647 · function

```
bool UE::Interchange::FImportResult::IsValid() const
```

Границы Ctags · строки 647–650

```
649 Возвращает GetStatus() != EStatus::Invalid
```

<a id="sym-1448249"></a>

## UE::Interchange::FImportResult::SetInProgress

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 652 · function

```
void UE::Interchange::FImportResult::SetInProgress()
```

Границы Ctags · строки 652–656

```
654 Объявляет — EStatus ExpectedStatus = EStatus::Invalid;
655 Вызывает ImportStatus.compare_exchange_strong(ExpectedStatus, EStatus::InProgress)
```

<a id="sym-1448250"></a>

## UE::Interchange::FImportResult::SetDone

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 658 · function

```
void UE::Interchange::FImportResult::SetDone()
```

Границы Ctags · строки 658–706

```
660 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::Interchange::FImportResult::SetDone)
662 Вызывает SetInProgress()
664 Объявляет — EStatus ExpectedStatus = EStatus::InProgress;
665 Если (ImportStatus.compare_exchange_strong(ExpectedStatus, EStatus::Done))
667   Если (DoneCallback)
669     Вызывает DoneCallback(*this)
672   Объявляет — TArray<UObject*> Objects = GetImportedObjects();
674   Если (IsInGameThread())
676     Вызывает OnImportDoneNative.ExecuteIfBound(Objects)
677     Вызывает OnImportDone.ExecuteIfBound(Objects)
679   Иначе
681     Объявляет — TArray<TWeakObjectPtr<UObject>> WeakObjects;
682     Вызывает WeakObjects.Reserve(Objects.Num())
683     Перебор — for (UObject* Object : Objects)
685       Вызывает WeakObjects.Emplace(Object)
688     Если (ensure(IsInGameThread()))
690       Объявляет — TArray<UObject*> ValidObjects;
691       Вызывает ValidObjects.Reserve(WeakObjects.Num())
693       Перебор — for (const TWeakObjectPtr<UObject>& WeakObject : WeakObjects)
695         Если (UObject* ValidObject = WeakObject.Get())
697           Вызывает ValidObjects.Add(ValidObject)
701       Вызывает OnImportDoneNative.ExecuteIfBound(ValidObjects)
702       Вызывает OnImportDone.ExecuteIfBound(ValidObjects)
```

<a id="sym-1448251"></a>

## UE::Interchange::FImportResult::WaitUntilDone

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 708 · function

```
void UE::Interchange::FImportResult::WaitUntilDone(bool bSynchronous)
```

Границы Ctags · строки 708–724

```
710 Если (ImportStatus == EStatus::InProgress)
713   Объявляет — TArray<uint64> TasksIds;
715   Объявляет — TSharedPtr<FImportAsyncHelper, ESPMode::ThreadSafe> PinAsyncHelper = AsyncHelper.Pin();
716   Если (PinAsyncHelper.IsValid())
718     Записывает в TasksIds значение PinAsyncHelper->GetCompletionTaskGraphEvent()
722   Вызывает UE::Interchange::FInterchangeTaskSystem::Get().WaitUntilTasksComplete(TasksIds)
```

<a id="sym-1448252"></a>

## UE::Interchange::FImportResult::GetImportedObjects

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 726 · function

```
const TArray<UObject * > & UE::Interchange::FImportResult::GetImportedObjects() const
```

Границы Ctags · строки 726–730

```
728 Объявляет — FReadScopeLock ReadScopeLock(ImportedObjectsRWLock);
729 Возвращает ObjectPtrDecay(ImportedObjects)
```

<a id="sym-1448253"></a>

## UE::Interchange::FImportResult::GetFirstAssetOfClass

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 732 · function

```
UObject * UE::Interchange::FImportResult::GetFirstAssetOfClass(UClass * InClass) const
```

Границы Ctags · строки 732–747

```
734 Объявляет — UObject* Asset = nullptr;
736 Объявляет — FReadScopeLock ReadScopeLock(ImportedObjectsRWLock);
737 Перебор — for (UObject* ImportedAsset : ImportedObjects)
739   Если (ImportedAsset->IsA(InClass))
741     Записывает в Asset значение ImportedAsset
742     Выходит из ближайшего цикла или switch — break;
746 Возвращает Asset
```

<a id="sym-1448254"></a>

## UE::Interchange::FImportResult::AddImportedObject

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 749 · function

```
void UE::Interchange::FImportResult::AddImportedObject(UObject * ImportedObject)
```

Границы Ctags · строки 749–773

```
752 Объявляет — FWriteScopeLock WriteScopeLock(ImportedObjectsRWLock);
753 Вызывает ImportedObjects.Add(ImportedObject)
756 Если (IsInGameThread())
758   Вызывает OnObjectDoneNative.ExecuteIfBound(ImportedObject)
759   Вызывает OnObjectDone.ExecuteIfBound(ImportedObject)
761 Иначе
764   Вызывает Async(EAsyncExecution::TaskGraphMainThread, [WeakImportedObject = TWeakObjectPtr<UObject>(ImportedObject), ObjectDoneNative = OnObjectDoneNative, ObjectDone = OnObjectDone] () { if (UObject* ImportedObjectInGameThread = WeakImportedObject.Get()) { ObjectDoneNative.ExecuteIfBound(ImportedObjectInGameThread); ObjectDone.ExecuteIfBound(ImportedObjectInGameThread); } })
```

<a id="sym-1448255"></a>

## UE::Interchange::FImportResult::AddImportedObject::__anon71f738720302

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 765 · function

```
UE::Interchange::FImportResult::AddImportedObject::__anon71f738720302()
```

Лямбда AST · строки 765–771

```
764 Захват лямбды — [WeakImportedObject = TWeakObjectPtr<UObject>(ImportedObject), ObjectDoneNative = OnObjectDoneNative, ObjectDone = OnObjectDone]
766 Если (UObject* ImportedObjectInGameThread = WeakImportedObject.Get())
768   Вызывает ObjectDoneNative.ExecuteIfBound(ImportedObjectInGameThread)
769   Вызывает ObjectDone.ExecuteIfBound(ImportedObjectInGameThread)
```

<a id="sym-1448256"></a>

## UE::Interchange::FImportResult::OnDone

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 775 · function

```
void UE::Interchange::FImportResult::OnDone(TFunction<void (FImportResult &)> Callback)
```

Границы Ctags · строки 775–786

```
777 Записывает в DoneCallback значение Callback
779 Если (ImportStatus == EStatus::Done)
781   Если (DoneCallback)
783     Вызывает DoneCallback(*this)
```

<a id="sym-1448257"></a>

## UE::Interchange::FImportResult::AddReferencedObjects

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 788 · function

```
void UE::Interchange::FImportResult::AddReferencedObjects(FReferenceCollector & Collector)
```

Границы Ctags · строки 788–793

```
790 Объявляет — FReadScopeLock ReadScopeLock(ImportedObjectsRWLock);
791 Вызывает Collector.AddReferencedObjects(ImportedObjects)
792 Вызывает Collector.AddReferencedObject(Results)
```

<a id="sym-1448258"></a>

## UE::Interchange::FImportResult::SetAsyncHelper

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 795 · function

```
void UE::Interchange::FImportResult::SetAsyncHelper(TWeakPtr<FImportAsyncHelper> InAsyncHelper)
```

Выполняет присваивание AsyncHelper из InAsyncHelper. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 795–798

```
797 Записывает в AsyncHelper значение InAsyncHelper
```

<a id="sym-1448259"></a>

## UE::Interchange::GeneratePipelineInstance

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 800 · function

```
UInterchangePipelineBase * UE::Interchange::GeneratePipelineInstance(const FSoftObjectPath & PipelineInstance)
```

Границы Ctags · строки 800–869

```
802 Объявляет — UPackage* PipelineInstancePackage = GetTransientPackage();
803 Если (!ensure(PipelineInstancePackage))
805   Возвращает nullptr
807 Объявляет — UObject* ReferenceInstance = PipelineInstance.TryLoad();
808 Если (!ReferenceInstance)
810   Возвращает nullptr
812 Объявляет — UInterchangePipelineBase* GeneratedPipeline = nullptr;
813 Если (const UInterchangeBlueprintPipelineBase* BlueprintPipeline = Cast<UInterchangeBlueprintPipelineBase>(ReferenceInstance))
815   Если (BlueprintPipeline->GeneratedClass.Get())
817     Записывает в GeneratedPipeline значение NewObject<UInterchangePipelineBase>(PipelineInstancePackage, BlueprintPipeline->GeneratedClass)
818     Ветка препроцессора — #if WITH_EDITORONLY_DATA
819       Записывает в GeneratedPipeline->OriginalPipelinePath значение FSoftObjectPath(BlueprintPipeline)
822   Иначе
825     Вызывает UE_LOGF(LogInterchangeEngine, Error, "Cannot generate a pipeline instance because the Blueprint %ls does not have a valid generated class.", *PipelineInstance.GetWithoutSubPath().ToString())
828 Иначе
828   Если (const UInterchangePythonPipelineAsset* PythonPipeline = Cast<UInterchangePythonPipelineAsset>(ReferenceInstance))
830     Если (PythonPipeline->GeneratedPipeline)
832       Записывает в GeneratedPipeline значение DuplicateObject<UInterchangePipelineBase>(PythonPipeline->GeneratedPipeline.Get(), PipelineInstancePackage)
833       Ветка препроцессора — #if WITH_EDITORONLY_DATA
834         Записывает в GeneratedPipeline->OriginalPipelinePath значение FSoftObjectPath(PythonPipeline)
837     Иначе
840       Вызывает UE_LOGF(LogInterchangeEngine, Error, "Cannot generate a pipeline instance because the Python pipeline asset %ls does not have a valid generated pipeline instance.", *PipelineInstance.GetWithoutSubPath().ToString())
843   Иначе
843     Если (const UInterchangePipelineBase* DefaultPipeline = Cast<UInterchangePipelineBase>(ReferenceInstance))
845       Записывает в GeneratedPipeline значение DuplicateObject<UInterchangePipelineBase>(DefaultPipeline, PipelineInstancePackage)
846       Ветка препроцессора — #if WITH_EDITORONLY_DATA
847         Если (DefaultPipeline->OriginalPipelinePath.IsValid())
849           Записывает в GeneratedPipeline->OriginalPipelinePath значение DefaultPipeline->OriginalPipelinePath
851         Иначе
853           Записывает в GeneratedPipeline->OriginalPipelinePath значение FSoftObjectPath(DefaultPipeline)
857     Иначе
859       Вызывает UE_LOGF(LogInterchangeEngine, Error, "Cannot generate a pipeline instance because the pipeline asset %ls type is unknown.", *PipelineInstance.GetWithoutSubPath().ToString())
862 Если (GeneratedPipeline)
865   Вызывает GeneratedPipeline->ClearFlags(EObjectFlags::RF_Standalone|EObjectFlags::RF_Public|EObjectFlags::RF_Transactional)
868 Возвращает GeneratedPipeline
```

<a id="sym-1448260"></a>

## UInterchangePipelineStackOverride::AddPythonPipeline

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 871 · function

```
void UInterchangePipelineStackOverride::AddPythonPipeline(UInterchangePythonPipelineBase * PipelineBase)
```

Передаёт управление OverridePipelines.Add с аргументами PipelineBase. Сам вызов записан как отдельная инструкция.

AST · строки 871–874

```
873 Вызывает OverridePipelines.Add(PipelineBase)
```

<a id="sym-1448261"></a>

## UInterchangePipelineStackOverride::AddBlueprintPipeline

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 876 · function

```
void UInterchangePipelineStackOverride::AddBlueprintPipeline(UInterchangeBlueprintPipelineBase * PipelineBase)
```

Передаёт управление OverridePipelines.Add с аргументами PipelineBase. Сам вызов записан как отдельная инструкция.

AST · строки 876–879

```
878 Вызывает OverridePipelines.Add(PipelineBase)
```

<a id="sym-1448262"></a>

## UInterchangePipelineStackOverride::AddPipeline

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 881 · function

```
void UInterchangePipelineStackOverride::AddPipeline(UInterchangePipelineBase * PipelineBase)
```

Передаёт управление OverridePipelines.Add с аргументами PipelineBase. Сам вызов записан как отдельная инструкция.

AST · строки 881–884

```
883 Вызывает OverridePipelines.Add(PipelineBase)
```

<a id="sym-1448263"></a>

## UInterchangeManager::UInterchangeManager

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 886 · function

```
UInterchangeManager::UInterchangeManager(const FObjectInitializer & ObjectInitializer)
```

AST · строки 886–894

```
887 Инициализирует — : Super(ObjectInitializer)
890 Если (!bIsCreatingSingleton && !HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
892   Вызывает UE_LOGF(LogInterchangeEngine, Error, "Interchange manager is a singleton you must call GetInterchangeManager() or GetInterchangeManagerScripted() to access it.")
```

<a id="sym-1448264"></a>

## UInterchangeManager::GetInterchangeManager

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 896 · function

```
UInterchangeManager & UInterchangeManager::GetInterchangeManager()
```

Границы Ctags · строки 896–990

```
898 Объявляет — static TStrongObjectPtr<UInterchangeManager> InterchangeManager = nullptr;
901 Объявляет — static bool InterchangeManagerScopeOfLifeEnded = false;
903 Если (!InterchangeManager.IsValid())
905   Если ( InterchangeManagerScopeOfLifeEnded )
907     Ветка препроцессора — #if 1
910       Вызывает ensure(!InterchangeManagerScopeOfLifeEnded)
912       Ветка препроцессора — #else
918         Вызывает PLATFORM_BREAK()
922         Возвращает *(InterchangeManager.Get())
928   Вызывает check(IsInGameThread() && GetTransientPackage())
930   Записывает в bIsCreatingSingleton значение true
932   Записывает в InterchangeManager значение TStrongObjectPtr<UInterchangeManager>(NewObject<UInterchangeManager>(GetTransientPackage(), NAME_None, EObjectFlags::RF_NoFlags))
934   Записывает в bIsCreatingSingleton значение false
937   Вызывает InterchangeManager->SetEditorUtilities(UInterchangeEditorUtilitiesBase::StaticClass())
939   Объявляет — FDelegateHandle OnTaskSystemTickDelegateHandle = UE::Interchange::FInterchangeTaskSystem::Get().OnTaskSystemTickDelegate().AddLambda([]() { //Tick task graph game thread tasks FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread); //Tick the all compiling manager FAssetCompilingManager::Get().ProcessAsyncTasks(true); });
947   Вызывает FCoreDelegates::OnEnginePreExit.AddLambda([OnTaskSystemTickDelegateHandle]() { //InterchangeManager should be valid at this point since this lambda is where the strong reference pointer get reset. if (!ensure(InterchangeManager.IsValid())) { InterchangeManagerScopeOfLifeEnded = true; return; } UE::Interchange::FInterchangeTaskSystem::Get().OnTaskSystemTickDelegate().Remove(OnTaskSystemTickDelegateHandle); if (IsInterchangeImportEnabled()) { //If a user run a editor commandlet, we want to finish the import before the editor close. //In editor mode, the user cannot close the editor if an import task is running, so we should not endup here. const bool bCancel = !GIsEditor; //Synchronously wait all task to finish InterchangeManager->WaitUntilAllTasksDone(bCancel); } //Task should have been cancel in the Engine pre exit callback. ensure(InterchangeManager->GetImportTaskCount() == 0); InterchangeManager->OnPreDestroyInterchangeManager.Broadcast(); if (InterchangeManager->QueuedPostImportTasksTickerHandle.IsValid()) { FTSTicker::RemoveTicker(InterchangeManager->QueuedPostImportTasksTickerHandle); InterchangeManager->QueuedPostImportTasksTickerHandle.Reset(); } //Release the editor utilities resources InterchangeManager->EditorUtilities.Reset(); //Release the InterchangeManager object InterchangeManager.Reset(); InterchangeManagerScopeOfLifeEnded = true; })
987 Вызывает check(InterchangeManager.IsValid())
989 Возвращает *(InterchangeManager.Get())
```

<a id="sym-1448265"></a>

## UInterchangeManager::GetInterchangeManager::__anon71f738720402

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 940 · function

```
UInterchangeManager::GetInterchangeManager::__anon71f738720402()
```

Лямбда AST · строки 940–945

```
939 Захват лямбды — []
942 Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread)
944 Вызывает FAssetCompilingManager::Get().ProcessAsyncTasks(true)
```

<a id="sym-1448266"></a>

## UInterchangeManager::GetInterchangeManager::__anon71f738720502

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 948 · function

```
UInterchangeManager::GetInterchangeManager::__anon71f738720502()
```

Лямбда AST · строки 948–983

```
947 Захват лямбды — [OnTaskSystemTickDelegateHandle]
950 Если (!ensure(InterchangeManager.IsValid()))
952   Записывает в InterchangeManagerScopeOfLifeEnded значение true
953   Завершает вызов без значения
956 Вызывает UE::Interchange::FInterchangeTaskSystem::Get().OnTaskSystemTickDelegate().Remove(OnTaskSystemTickDelegateHandle)
958 Если (IsInterchangeImportEnabled())
962   Объявляет — const bool bCancel = !GIsEditor;
964   Вызывает InterchangeManager->WaitUntilAllTasksDone(bCancel)
968 Вызывает ensure(InterchangeManager->GetImportTaskCount() == 0)
969 Вызывает InterchangeManager->OnPreDestroyInterchangeManager.Broadcast()
971 Если (InterchangeManager->QueuedPostImportTasksTickerHandle.IsValid())
973   Вызывает FTSTicker::RemoveTicker(InterchangeManager->QueuedPostImportTasksTickerHandle)
974   Вызывает InterchangeManager->QueuedPostImportTasksTickerHandle.Reset()
978 Вызывает InterchangeManager->EditorUtilities.Reset()
981 Вызывает InterchangeManager.Reset()
982 Записывает в InterchangeManagerScopeOfLifeEnded значение true
```

<a id="sym-1448267"></a>

## UInterchangeManager::RegisterTranslator

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 992 · function

```
bool UInterchangeManager::RegisterTranslator(const UClass * TranslatorClass)
```

AST · строки 992–1001

```
994 Если (!TranslatorClass)
996   Возвращает false
999 Вызывает RegisteredTranslatorsClass.Add(TranslatorClass)
1000 Возвращает true
```

<a id="sym-1448268"></a>

## UInterchangeManager::RegisterFactory

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 1003 · function

```
bool UInterchangeManager::RegisterFactory(const UClass * FactoryClass)
```

AST · строки 1003–1022

```
1005 Если (!FactoryClass || !FactoryClass->IsChildOf<UInterchangeFactoryBase>())
1007   Возвращает false
1010 Объявляет — UClass* ClassToMake = FactoryClass->GetDefaultObject<UInterchangeFactoryBase>()->GetFactoryClass();
1011 Если (ClassToMake)
1013   Если (!RegisteredFactoryClasses.Contains(ClassToMake))
1015     Вызывает RegisteredFactoryClasses.Add(ClassToMake, FactoryClass)
1018   Возвращает true
1021 Возвращает false
```

<a id="sym-1448269"></a>

## UInterchangeManager::RegisterWriter

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 1024 · function

```
bool UInterchangeManager::RegisterWriter(const UClass * WriterClass)
```

AST · строки 1024–1044

```
1026 Ветка препроцессора — #if WITH_EDITOR
1027   Если (!WriterClass)
1029     Возвращает false
1032   Если (RegisteredWriters.Contains(WriterClass))
1034     Возвращает true
1036   Объявляет — UInterchangeWriterBase* WriterToRegister = NewObject<UInterchangeWriterBase>(GetTransientPackage(), WriterClass, NAME_None);
1037   Если (!WriterToRegister)
1039     Возвращает false
1041   Вызывает RegisteredWriters.Add(WriterClass, WriterToRegister)
1043 Возвращает true
```

<a id="sym-1448270"></a>

## UInterchangeManager::RegisterImportDataConverter

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 1046 · function

```
bool UInterchangeManager::RegisterImportDataConverter(const UClass * Converter)
```

AST · строки 1046–1066

```
1048 Ветка препроцессора — #if WITH_EDITOR
1049   Если (!Converter)
1051     Возвращает false
1054   Если (RegisteredConverters.Contains(Converter))
1056     Возвращает true
1058   Объявляет — UInterchangeAssetImportDataConverterBase* ConverterToRegister = NewObject<UInterchangeAssetImportDataConverterBase>(GetTransientPackage(), Converter, NAME_None);
1059   Если (!ConverterToRegister)
1061     Возвращает false
1063   Вызывает RegisteredConverters.Add(Converter, ConverterToRegister)
1065 Возвращает true
```

<a id="sym-1448271"></a>

## UInterchangeManager::ConvertImportData

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 1068 · function

```
bool UInterchangeManager::ConvertImportData(UObject * Object,const FString & Extension) const
```

AST · строки 1068–1083

```
1070 Если (!Object)
1072   Возвращает false
1075 Перебор — for (TPair<TObjectPtr<const UClass>, TObjectPtr<UInterchangeAssetImportDataConverterBase>> RegisteredConverter : RegisteredConverters)
1077   Если (RegisteredConverter.Value->ConvertImportData(Object, Extension))
1079     Возвращает true
1082 Возвращает false
```

<a id="sym-1448272"></a>

## UInterchangeManager::ConvertImportData

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 1085 · function

```
bool UInterchangeManager::ConvertImportData(const UObject * SourceImportData,const UClass * DestinationClass,UObject ** DestinationImportData) const
```

AST · строки 1085–1108

```
1087 Если (!SourceImportData)
1089   Возвращает false
1092 Перебор — for (TPair<TObjectPtr<const UClass>, TObjectPtr<UInterchangeAssetImportDataConverterBase>> RegisteredConverter : RegisteredConverters)
1094   Если (RegisteredConverter.Value->CanConvertClass(SourceImportData->GetClass(), DestinationClass))
1096     Если (RegisteredConverter.Value->ConvertImportData(SourceImportData, DestinationClass, DestinationImportData))
1098       Выходит из ближайшего цикла или switch — break;
1103 Если (!(*DestinationImportData))
1105   Возвращает false
1107 Возвращает true
```

<a id="sym-1448273"></a>

## UInterchangeManager::ConvertImportData

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 1110 · function

```
bool UInterchangeManager::ConvertImportData(const UObject * SourceImportData,FImportAssetParameters & ImportAssetParameters) const
```

AST · строки 1110–1178

```
1112 Объявляет — UObject* DestinationImportData = nullptr;
1113 Если (!ConvertImportData(SourceImportData, UInterchangeAssetImportData::StaticClass(), &DestinationImportData))
1115   Возвращает false
1118 Если (!ensure(DestinationImportData))
1120   Возвращает false
1123 Если (UInterchangeAssetImportData* AssetImportData = Cast<UInterchangeAssetImportData>(DestinationImportData))
1126   Объявляет — bool bUseDefaultPipelineStack = false;
1127   Объявляет — TArray<UInterchangePipelineBase*> DuplicateDefaultPipelines;
1129   Объявляет — constexpr bool bIsSceneImport = false;
1130   Объявляет — const FInterchangeImportSettings& InterchangeImportSettings = FInterchangeProjectSettingsUtils::GetDefaultImportSettings(bIsSceneImport);
1132   Если (AssetImportData->GetNumberOfPipelines() == 1 && InterchangeImportSettings.PipelineStacks.Contains(InterchangeImportSettings.DefaultPipelineStack))
1135     Если (UInterchangePipelineBase* ConvertedPipeline = Cast<UInterchangePipelineBase>(AssetImportData->GetPipelines()[0]))
1137       Объявляет — UClass* ConvertedPipelineClass = ConvertedPipeline->GetClass();
1138       Объявляет — const FInterchangePipelineStack& PipelineStack = InterchangeImportSettings.PipelineStacks.FindChecked(InterchangeImportSettings.DefaultPipelineStack);
1139       Перебор — for (const FSoftObjectPath& PipelinePath : PipelineStack.Pipelines)
1141         Если (UInterchangePipelineBase* GeneratedPipeline = UE::Interchange::GeneratePipelineInstance(PipelinePath))
1143           Объявляет — FInterchangePipelineContextParams ContextParams;
1144           Записывает в ContextParams.ContextType значение EInterchangePipelineContext::AssetImport
1145           Вызывает GeneratedPipeline->AdjustSettingsForContext(ContextParams)
1146           Если (GeneratedPipeline->IsA(ConvertedPipelineClass))
1149             Записывает в bUseDefaultPipelineStack значение true
1150             Вызывает DuplicateDefaultPipelines.Add(ConvertedPipeline)
1152           Иначе
1154             Вызывает DuplicateDefaultPipelines.Add(GeneratedPipeline)
1161   Если (bUseDefaultPipelineStack)
1163     Перебор — for (UInterchangePipelineBase* Pipeline : DuplicateDefaultPipelines)
1165       Вызывает ImportAssetParameters.OverridePipelines.Add(Pipeline)
1168   Иначе
1170     Перебор — for (UObject* Pipeline : AssetImportData->GetPipelines())
1172       Вызывает ImportAssetParameters.OverridePipelines.Add(Pipeline)
1175   Возвращает true
1177 Возвращает false
```

<a id="sym-1448274"></a>

## UInterchangeManager::GetSupportedFormats

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 1180 · function

```
TArray<FString> UInterchangeManager::GetSupportedFormats(const EInterchangeTranslatorType ForTranslatorType) const
```

AST · строки 1180–1199

```
1182 Объявляет — TArray<FString> FileExtensions;
1183 Если (!IsInterchangeImportEnabled())
1185   Возвращает FileExtensions
1188 Перебор — for (const UClass* TranslatorClass : RegisteredTranslatorsClass)
1190   Объявляет — const UInterchangeTranslatorBase* TranslatorBaseCDO = TranslatorClass->GetDefaultObject<UInterchangeTranslatorBase>();
1192   Если (EnumHasAllFlags(TranslatorBaseCDO->GetTranslatorType(), ForTranslatorType))
1194     Вызывает FileExtensions.Append(TranslatorBaseCDO->GetSupportedFormats())
1198 Возвращает FileExtensions
```

<a id="sym-1448275"></a>

## UInterchangeManager::GetSupportedAssetTypeFormats

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 1201 · function

```
TArray<FString> UInterchangeManager::GetSupportedAssetTypeFormats(const EInterchangeTranslatorAssetType ForTranslatorAssetType,const EInterchangeTranslatorType ForTranslatorType,bool bStrictMatchTranslatorType) const
```

AST · строки 1201–1231

```
1203 Объявляет — TArray<FString> FileExtensions;
1204 Если (!IsInterchangeImportEnabled())
1206   Возвращает FileExtensions
1209 Перебор — for (const UClass* TranslatorClass : RegisteredTranslatorsClass)
1211   Объявляет — const UInterchangeTranslatorBase* TranslatorBaseCDO = TranslatorClass->GetDefaultObject<UInterchangeTranslatorBase>();
1213   Если (TranslatorBaseCDO->DoesSupportAssetType(ForTranslatorAssetType))
1215     Объявляет — bool bAddTranslatorSupportedFormats = true;
1216     Если (ForTranslatorType != EInterchangeTranslatorType::Invalid)
1218       Записывает в bAddTranslatorSupportedFormats значение bStrictMatchTranslatorType ? EnumHasAllFlags(TranslatorBaseCDO->GetTranslatorType(), ForTranslatorType) : EnumHasAnyFlags(TranslatorBaseCDO->GetTranslatorType(), ForTranslatorType)
1223     Если (bAddTranslatorSupportedFormats)
1225       Вызывает FileExtensions.Append(TranslatorBaseCDO->GetSupportedFormats())
1230 Возвращает FileExtensions
```

<a id="sym-1448276"></a>

## UInterchangeManager::GetSupportedFormatsForObject

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 1233 · function

```
TArray<FString> UInterchangeManager::GetSupportedFormatsForObject(const UObject * Object,int32 SourceFileIndex) const
```

AST · строки 1233–1300

```
1235 Объявляет — TArray<FString> FileExtensions;
1236 Если (!IsInterchangeImportEnabled())
1238   Возвращает FileExtensions
1241 Объявляет — const UClass* RegisteredFactoryClass = GetRegisteredFactoryClass(Object->GetClass());
1242 Если (!RegisteredFactoryClass)
1244   Возвращает FileExtensions
1247 Объявляет — UInterchangeFactoryBase* Factory = RegisteredFactoryClass->GetDefaultObject<UInterchangeFactoryBase>();
1248 Объявляет — TArray<FString> SourceFilenames;
1251 Если (!Factory->GetSourceFilenames(Object, SourceFilenames))
1253   Возвращает FileExtensions
1257 Если (SourceFileIndex < SourceFilenames.Num())
1259   Объявляет — UE::Interchange::FScopedSourceData SourceData(SourceFilenames[SourceFileIndex]);
1261   Объявляет — UE::Interchange::FScopedTranslator ScopedTranslator(SourceData.GetSourceData());
1262   Если (UInterchangeTranslatorBase* Translator = ScopedTranslator.GetTranslator())
1264     Объявляет — const EInterchangeTranslatorType TranslatorType = Translator->GetTranslatorType();
1265     Объявляет — constexpr bool bStrictMatchTranslatorType = false;
1267     Выбор ветви — switch (Factory->GetFactoryAssetType())
1269       Ветка EInterchangeFactoryAssetType::Animations
1270         Записывает в FileExtensions значение GetSupportedAssetTypeFormats(EInterchangeTranslatorAssetType::Animations, TranslatorType, bStrictMatchTranslatorType)
1271         Выходит из ближайшего цикла или switch — break;
1272       Ветка EInterchangeFactoryAssetType::Materials
1273         Записывает в FileExtensions значение GetSupportedAssetTypeFormats(EInterchangeTranslatorAssetType::Materials, TranslatorType, bStrictMatchTranslatorType)
1274         Выходит из ближайшего цикла или switch — break;
1275       Ветка EInterchangeFactoryAssetType::Meshes
1276       Ветка EInterchangeFactoryAssetType::Physics
1277         Записывает в FileExtensions значение GetSupportedAssetTypeFormats(EInterchangeTranslatorAssetType::Meshes, TranslatorType, bStrictMatchTranslatorType)
1278         Выходит из ближайшего цикла или switch — break;
1279       Ветка EInterchangeFactoryAssetType::Textures
1280         Записывает в FileExtensions значение GetSupportedAssetTypeFormats(EInterchangeTranslatorAssetType::Textures, TranslatorType, bStrictMatchTranslatorType)
1281         Выходит из ближайшего цикла или switch — break;
1282       Ветка EInterchangeFactoryAssetType::Grooms
1283         Записывает в FileExtensions значение GetSupportedAssetTypeFormats(EInterchangeTranslatorAssetType::Grooms, TranslatorType, bStrictMatchTranslatorType)
1284         Выходит из ближайшего цикла или switch — break;
1285       Ветка EInterchangeFactoryAssetType::None
1286         Записывает в FileExtensions значение GetSupportedFormats(EInterchangeTranslatorType::Actors)
1287         Выходит из ближайшего цикла или switch — break;
1294 Перебор — for (FString& Extension : FileExtensions)
1296   Вызывает Extension.ToLowerInline()
1299 Возвращает FileExtensions
```

<a id="sym-1448277"></a>

## UInterchangeManager::CanTranslateSourceData

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 1302 · function

```
bool UInterchangeManager::CanTranslateSourceData(const UInterchangeSourceData * SourceData,bool bSceneImportOnly) const
```

AST · строки 1302–1324

```
1304 Если (!IsInterchangeImportEnabled())
1306   Возвращает false
1308 Ветка препроцессора — #if WITH_EDITOR
1309   Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools")).Get();
1310   Объявляет — const FString Extension = FPaths::GetExtension(SourceData->GetFilename());
1311   Если (!AssetTools.IsImportExtensionAllowed(Extension))
1313     Возвращает false
1317 Если (UInterchangeTranslatorBase* Translator = GetTranslatorForSourceData(SourceData))
1319   Вызывает Translator->ReleaseSource()
1320   Возвращает bSceneImportOnly ? Translator->GetTranslatorType() == EInterchangeTranslatorType::Scenes : true
1323 Возвращает false
```

<a id="sym-1448278"></a>

## UInterchangeManager::CanReimport

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 1326 · function

```
bool UInterchangeManager::CanReimport(const UObject * Object,TArray<FString> & OutFilenames) const
```

AST · строки 1326–1357

```
1328 Если (!IsInterchangeImportEnabled())
1330   Возвращает false
1333 Объявляет — const UClass* RegisteredFactoryClass = GetRegisteredFactoryClass(Object->GetClass());
1334 Если (!RegisteredFactoryClass)
1336   Возвращает false
1339 Объявляет — UInterchangeFactoryBase* Factory = RegisteredFactoryClass->GetDefaultObject<UInterchangeFactoryBase>();
1340 Если (!Factory->GetSourceFilenames(Object, OutFilenames))
1342   Возвращает false
1345 Перебор — for (const FString& Filename : OutFilenames)
1347   Объявляет — UE::Interchange::FScopedSourceData ScopedSourceData(Filename);
1349   Если (CanTranslateSourceData(ScopedSourceData.GetSourceData()))
1351     Возвращает true
1355 Вызывает OutFilenames.Empty()
1356 Возвращает false
```

<a id="sym-1448279"></a>

## UInterchangeManager::StartQueuedTasks

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 1359 · function

```
void UInterchangeManager::StartQueuedTasks(bool bCancelAllTasks)
```

AST с фрагментами · строки 1359–1545

```
1361 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInterchangeManager::StartQueuedTasks)
1363 Вызывает LLM_SCOPE_BYNAME(TEXT("Interchange"))
1365 Вызывает ensure(IsInterchangeImportEnabled())
1366 Если (!ensure(IsInGameThread()))
1369   Завершает вызов без значения
1375 Если (IsGarbageCollecting())
1377   Если (bCancelAllTasks)
1379     Записывает в bGCEndDelegateCancellAllTask значение bCancelAllTasks
1381   Завершает вызов без значения
1384 Записывает в bGCEndDelegateCancellAllTask значение false
1386 Объявляет — uint64 LastNotificationFrame = 0;
1387 Объявляет — auto UpdateNotification = [this, &LastNotificationFrame]() { if (LastNotificationFrame == GFrameCounter) { return; } LastNotificationFrame = GFrameCounter; if (Notification.IsValid()) { const int32 ImportTaskNumber = GetImportTaskCount() + QueueTaskCount; Notification->SetProgressText(FText::Format( NSLOCTEXT("Interchange", "Asynchronous_pending_import_tasks", "Importing ({0})"), ImportTaskNumber) ); } else { bool bCanShowNotification = false; { int32 ImportTaskCount = GetImportTaskCount(); for (int32 TaskIndex = 0; TaskIndex < ImportTaskCount; ++TaskIndex) { TSharedPtr<UE::Interchange::FImportAsyncHelper, ESPMode::ThreadSafe> AsyncHelper = GetImportTaskForIndex(TaskIndex); if (AsyncHelper.IsValid()) { //Allow notification if at least one task is not automated if (!AsyncHelper->TaskData.bIsAutomated) { bCanShowNotification = true; break; } } } } if (bCanShowNotification) { FText TitleText = NSLOCTEXT("Interchange", "Asynchronous_import_start", "Importing"); FAsyncTaskNotificationConfig NotificationConfig; NotificationConfig.bIsHeadless = false; NotificationConfig.TitleText = TitleText; NotificationConfig.LogCategory = UE::Interchange::Private::GetLogInterchangePtr(); NotificationConfig.bCanCancel.Set(true); NotificationConfig.bKeepOpenOnSuccess.Set(false); NotificationConfig.bKeepOpenOnFailure.Set(false); Notification = MakeShared<FAsyncTaskNotification>(NotificationConfig); Notification->SetNotificationState(FAsyncNotificationStateData(TitleText, FText::GetEmpty(), EAsyncTaskNotificationState::Pending)); } } };
1442 Объявляет — const int32 PoolWorkerThreadCount = FTaskGraphInterface::Get().GetNumWorkerThreads() / 2;
1443 Объявляет — const int32 MaxNumWorker = FMath::Max(PoolWorkerThreadCount, 1);
1445 Перебор — for (TPair<UClass*, TArray<FQueuedTaskData>>& ClassAndTasks : NonParallelTranslatorQueueTasks)
1447   Если (ClassAndTasks.Value.IsEmpty())
1449     Переходит к следующей итерации — continue;
1451   Если (bCancelAllTasks)
1454     Перебор — for (FQueuedTaskData QueuedTaskData : ClassAndTasks.Value)
1456       Вызывает QueuedTasks.Enqueue(QueuedTaskData)
1458     Вызывает ClassAndTasks.Value.Reset()
1460   Иначе
1463     Объявляет — bool& TranslatorLock = NonParallelTranslatorLocks.FindChecked(ClassAndTasks.Key);
1464     Если (!TranslatorLock)
1466       Объявляет — FQueuedTaskData QueuedTaskData = ClassAndTasks.Value[0];
1467       Вызывает QueuedTasks.Enqueue(QueuedTaskData)
1468       Записывает в TranslatorLock значение true
1469       Вызывает ClassAndTasks.Value.RemoveAt(0, EAllowShrinking::No)
1471       Переходит к следующей итерации — continue;
1476 Цикл с условием — while (!QueuedTasks.IsEmpty() && (GetImportTaskCount() < MaxNumWorker || bCancelAllTasks))
1478   Объявляет — FQueuedTaskData QueuedTaskData;
1479   Если (QueuedTasks.Dequeue(QueuedTaskData))
1481     Записывает в QueueTaskCount значение FMath::Clamp(QueueTaskCount-1, 0, MAX_int32)
1482     Вызывает check(QueuedTaskData.AsyncHelper.IsValid())
1484     Объявляет — int32 AsyncHelperIndex = AddImportTask(QueuedTaskData.AsyncHelper);
1485     Вызывает SetActiveMode(true)
1487     Вызывает UpdateNotification()
1489     Объявляет — TWeakPtr<UE::Interchange::FImportAsyncHelper, ESPMode::ThreadSafe> WeakAsyncHelper = QueuedTaskData.AsyncHelper;
1491     Если (bCancelAllTasks)
1493       Вызывает QueuedTaskData.AsyncHelper->InitCancel()
1497     Объявляет — TArray<uint64> PipelinePrerequistes;
1498     Если (QueuedTaskData.AsyncHelper->TranslatorTasks.Num() == 0)
1500       Вызывает check(QueuedTaskData.AsyncHelper->Translators.Num() == QueuedTaskData.AsyncHelper->SourceDatas.Num())
1501       Цикл — for (int32 SourceDataIndex = 0; SourceDataIndex < QueuedTaskData.AsyncHelper->SourceDatas.Num(); ++SourceDataIndex)
1504         Вызывает UE_LOGF(LogInterchangeEngine, Display, "Interchange start importing source [%ls]", *QueuedTaskData.AsyncHelper->SourceDatas[SourceDataIndex]->GetFilename())
1505         Объявляет — TSharedPtr<UE::Interchange::FTaskTranslator, ESPMode::ThreadSafe> TaskTranslator = MakeShared<UE::Interchange::FTaskTranslator, ESPMode::ThreadSafe>(SourceDataIndex, WeakAsyncHelper);
1506         Объявляет — int32 TranslatorTaskIndex = QueuedTaskData.AsyncHelper->TranslatorTasks.Add(UE::Interchange::FInterchangeTaskSystem::Get().AddTask(TaskTranslator));
1507         Вызывает PipelinePrerequistes.Add(QueuedTaskData.AsyncHelper->TranslatorTasks[TranslatorTaskIndex])
1511     Объявляет — TArray<uint64> GraphParsingPrerequistes;
1512     Цикл — for (int32 GraphPipelineIndex = 0; GraphPipelineIndex < QueuedTaskData.AsyncHelper->Pipelines.Num(); ++GraphPipelineIndex)
1514       Объявляет — UInterchangePipelineBase* GraphPipeline = QueuedTaskData.AsyncHelper->Pipelines[GraphPipelineIndex];
1515       Объявляет — TWeakObjectPtr<UInterchangePipelineBase> WeakPipelinePtr = GraphPipeline;
1517       Объявляет — TSharedPtr<UE::Interchange::FTaskPipeline, ESPMode::ThreadSafe> TaskPipeline = MakeShared<UE::Interchange::FTaskPipeline, ESPMode::ThreadSafe>(WeakPipelinePtr, WeakAsyncHelper);
1518       Объявляет — int32 GraphPipelineTaskIndex = QueuedTaskData.AsyncHelper->PipelineTasks.Add(UE::Interchange::FInterchangeTaskSystem::Get().AddTask(TaskPipeline, PipelinePrerequistes));
1521       Вызывает PipelinePrerequistes.Add(QueuedTaskData.AsyncHelper->PipelineTasks[GraphPipelineTaskIndex])
1524       Вызывает GraphParsingPrerequistes.Add(QueuedTaskData.AsyncHelper->PipelineTasks[GraphPipelineTaskIndex])
1527     Если (GraphParsingPrerequistes.Num() == 0)
1530       Вызывает GraphParsingPrerequistes.Append(PipelinePrerequistes)
1533     Объявляет — TSharedPtr<UE::Interchange::FTaskParsing, ESPMode::ThreadSafe> TaskParsing = MakeShared<UE::Interchange::FTaskParsing, ESPMode::ThreadSafe>(this, WeakAsyncHelper);
1534     Записывает в QueuedTaskData.AsyncHelper->ParsingTask значение UE::Interchange::FInterchangeTaskSystem::Get().AddTask(TaskParsing, GraphParsingPrerequistes)
1540 Если (!QueuedTasks.IsEmpty())
1543   Вызывает UpdateNotification()
```

<a id="sym-1448280"></a>

## UInterchangeManager::StartQueuedTasks::__anon71f738720602

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 1388 · function

```
UInterchangeManager::StartQueuedTasks::__anon71f738720602()
```

Лямбда AST · строки 1388–1437

```
1387 Захват лямбды — [this, &LastNotificationFrame]
1389 Если (LastNotificationFrame == GFrameCounter)
1391   Завершает вызов без значения
1393 Записывает в LastNotificationFrame значение GFrameCounter
1395 Если (Notification.IsValid())
1397   Объявляет — const int32 ImportTaskNumber = GetImportTaskCount() + QueueTaskCount;
1398   Вызывает Notification->SetProgressText(FText::Format( NSLOCTEXT("Interchange", "Asynchronous_pending_import_tasks", "Importing ({0})"), ImportTaskNumber) )
1403 Иначе
1405   Объявляет — bool bCanShowNotification = false;
1407   Объявляет — int32 ImportTaskCount = GetImportTaskCount();
1408   Цикл — for (int32 TaskIndex = 0; TaskIndex < ImportTaskCount; ++TaskIndex)
1410     Объявляет — TSharedPtr<UE::Interchange::FImportAsyncHelper, ESPMode::ThreadSafe> AsyncHelper = GetImportTaskForIndex(TaskIndex);
1411     Если (AsyncHelper.IsValid())
1414       Если (!AsyncHelper->TaskData.bIsAutomated)
1416         Записывает в bCanShowNotification значение true
1417         Выходит из ближайшего цикла или switch — break;
1422   Если (bCanShowNotification)
1424     Объявляет — FText TitleText = NSLOCTEXT("Interchange", "Asynchronous_import_start", "Importing");
1425     Объявляет — FAsyncTaskNotificationConfig NotificationConfig;
1426     Записывает в NotificationConfig.bIsHeadless значение false
1427     Записывает в NotificationConfig.TitleText значение TitleText
1428     Записывает в NotificationConfig.LogCategory значение UE::Interchange::Private::GetLogInterchangePtr()
1429     Вызывает NotificationConfig.bCanCancel.Set(true)
1430     Вызывает NotificationConfig.bKeepOpenOnSuccess.Set(false)
1431     Вызывает NotificationConfig.bKeepOpenOnFailure.Set(false)
1433     Записывает в Notification значение MakeShared<FAsyncTaskNotification>(NotificationConfig)
1434     Вызывает Notification->SetNotificationState(FAsyncNotificationStateData(TitleText, FText::GetEmpty(), EAsyncTaskNotificationState::Pending))
```

<a id="sym-1448281"></a>

## UInterchangeManager::ImportAsset

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 1547 · function

```
bool UInterchangeManager::ImportAsset(const FString & ContentPath,const UInterchangeSourceData * SourceData,const FImportAssetParameters & ImportAssetParameters,TArray<UObject * > & OutImportedObjects)
```

AST · строки 1547–1554

```
1549 Записывает в ImportAssetParameters.bRunSynchronous значение true
1550 Объявляет — UE::Interchange::FAssetImportResultRef InterchangeResult = ImportInternal(ContentPath, SourceData, ImportAssetParameters, UE::Interchange::EImportType::ImportType_Asset).Get<0>();
1551 Вызывает InterchangeResult->WaitUntilDone(ImportAssetParameters.bRunSynchronous)
1552 Записывает в OutImportedObjects значение InterchangeResult->GetImportedObjects()
1553 Возвращает InterchangeResult->IsValid()
```

<a id="sym-1448282"></a>

## UInterchangeManager::ImportAsset

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 1556 · function

```
bool UInterchangeManager::ImportAsset(const FString & ContentPath,const UInterchangeSourceData * SourceData,const FImportAssetParameters & ImportAssetParameters)
```

AST · строки 1556–1560

```
1558 Объявляет — TArray<UObject*> ImportedObjects;
1559 Возвращает ImportAsset(ContentPath, SourceData, ImportAssetParameters, ImportedObjects)
```

<a id="sym-1448283"></a>

## UInterchangeManager::ImportAssetWithResult

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 1562 · function

```
UE::Interchange::FAssetImportResultRef UInterchangeManager::ImportAssetWithResult(const FString & ContentPath,const UInterchangeSourceData * SourceData,const FImportAssetParameters & ImportAssetParameters)
```

AST · строки 1562–1568

```
1564 Записывает в ImportAssetParameters.bRunSynchronous значение true
1565 Объявляет — UE::Interchange::FAssetImportResultRef InterchangeResult = ImportInternal(ContentPath, SourceData, ImportAssetParameters, UE::Interchange::EImportType::ImportType_Asset).Get<0>();
1566 Вызывает InterchangeResult->WaitUntilDone(ImportAssetParameters.bRunSynchronous)
1567 Возвращает InterchangeResult
```

<a id="sym-1448284"></a>

## UInterchangeManager::ImportAssetAsync

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 1570 · function

```
UE::Interchange::FAssetImportResultRef UInterchangeManager::ImportAssetAsync(const FString & ContentPath,const UInterchangeSourceData * SourceData,const FImportAssetParameters & ImportAssetParameters)
```

AST · строки 1570–1574

```
1572 Записывает в ImportAssetParameters.bRunSynchronous значение false
1573 Возвращает ImportInternal(ContentPath, SourceData, ImportAssetParameters, UE::Interchange::EImportType::ImportType_Asset).Get<0>()
```

<a id="sym-1448285"></a>

## UInterchangeManager::ScriptedImportAssetAsync

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 1576 · function

```
bool UInterchangeManager::ScriptedImportAssetAsync(const FString & ContentPath,const UInterchangeSourceData * SourceData,const FImportAssetParameters & ImportAssetParameters)
```

AST · строки 1576–1580

```
1578 Объявляет — UE::Interchange::FAssetImportResultRef InterchangeResult = ImportAssetAsync(ContentPath, SourceData, ImportAssetParameters);
1579 Возвращает InterchangeResult->IsValid()
```

<a id="sym-1448286"></a>

## UInterchangeManager::ValidateReimportParameter

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 1582 · function

```
TOptional<FString> UInterchangeManager::ValidateReimportParameter(UObject * ObjectToReimport,const FImportAssetParameters & ImportAssetParameters,bool bRunSynchronous)
```

AST · строки 1582–1601

```
1585 Объявляет — TArray<FString> Filenames;
1586 Если (!ObjectToReimport || !CanReimport(ObjectToReimport, Filenames))
1588   Возвращает TOptional<FString>()
1590 Объявляет — int32 ReimportIndex = ImportAssetParameters.ReimportSourceIndex == INDEX_NONE ? 0 : ImportAssetParameters.ReimportSourceIndex;
1591 Если (!Filenames.IsValidIndex(ReimportIndex))
1593   Возвращает TOptional<FString>()
1595 Если (FImportAssetParameters* MutableImportAssetParameters = const_cast<FImportAssetParameters*>(&ImportAssetParameters))
1597   Записывает в MutableImportAssetParameters->bRunSynchronous значение bRunSynchronous
1598   Записывает в MutableImportAssetParameters->ReimportAsset значение ObjectToReimport
1600 Возвращает Filenames[ReimportIndex]
```

<a id="sym-1448287"></a>

## UInterchangeManager::ReimportAsset

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 1603 · function

```
bool UInterchangeManager::ReimportAsset(UObject * ObjectToReimport,const FImportAssetParameters & ImportAssetParameters,TArray<UObject * > & OutImportedObjects)
```

AST · строки 1603–1616

```
1605 Объявляет — constexpr bool bRunSynchronousTrue = true;
1606 Объявляет — TOptional<FString> Filename = ValidateReimportParameter(ObjectToReimport, ImportAssetParameters, bRunSynchronousTrue);
1607 Если (!Filename.IsSet())
1609   Возвращает false
1611 Объявляет — UE::Interchange::FScopedSourceData SourceData(Filename.GetValue());
1612 Объявляет — UE::Interchange::FAssetImportResultRef InterchangeResult = ImportInternal(FString(), SourceData.GetSourceData(), ImportAssetParameters, UE::Interchange::EImportType::ImportType_Asset).Get<0>();
1613 Вызывает InterchangeResult->WaitUntilDone(ImportAssetParameters.bRunSynchronous)
1614 Записывает в OutImportedObjects значение InterchangeResult->GetImportedObjects()
1615 Возвращает InterchangeResult->IsValid()
```

<a id="sym-1448288"></a>

## UInterchangeManager::ReimportAssetAsync

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 1618 · function

```
UE::Interchange::FAssetImportResultRef UInterchangeManager::ReimportAssetAsync(UObject * ObjectToReimport,const FImportAssetParameters & ImportAssetParameters)
```

AST · строки 1618–1630

```
1620 Объявляет — UE::Interchange::FAssetImportResultRef ErrorImportResult = UE::Interchange::FAssetImportResultRef { MakeShared< UE::Interchange::FImportResult, ESPMode::ThreadSafe >() };
1621 Вызывает ErrorImportResult->SetDone()
1622 Объявляет — constexpr bool bRunSynchronousFalse = false;
1623 Объявляет — TOptional<FString> Filename = ValidateReimportParameter(ObjectToReimport, ImportAssetParameters, bRunSynchronousFalse);
1624 Если (!Filename.IsSet())
1626   Возвращает ErrorImportResult
1628 Объявляет — UE::Interchange::FScopedSourceData SourceData(Filename.GetValue());
1629 Возвращает ImportInternal(FString(), SourceData.GetSourceData(), ImportAssetParameters, UE::Interchange::EImportType::ImportType_Asset).Get<0>()
```

<a id="sym-1448289"></a>

## UInterchangeManager::ScriptedReimportAssetAsync

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 1632 · function

```
bool UInterchangeManager::ScriptedReimportAssetAsync(UObject * ObjectToReimport,const FImportAssetParameters & ImportAssetParameters)
```

AST · строки 1632–1636

```
1634 Объявляет — UE::Interchange::FAssetImportResultRef InterchangeResult = ReimportAssetAsync(ObjectToReimport, ImportAssetParameters);
1635 Возвращает InterchangeResult->IsValid()
```

<a id="sym-1448290"></a>

## UInterchangeManager::ImportScene

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 1639 · function

```
bool UInterchangeManager::ImportScene(const FString & ContentPath,const UInterchangeSourceData * SourceData,const FImportAssetParameters & ImportAssetParameters)
```

AST · строки 1639–1647

```
1641 Записывает в ImportAssetParameters.bRunSynchronous значение true
1642 Объявляет — using namespace UE::Interchange;
1643 Объявляет — TTuple<FAssetImportResultRef, FSceneImportResultRef> ImportResults = ImportInternal(ContentPath, SourceData, ImportAssetParameters, UE::Interchange::EImportType::ImportType_Scene);
1644 Вызывает ImportResults.Get<0>()->WaitUntilDone(ImportAssetParameters.bRunSynchronous)
1645 Вызывает ImportResults.Get<1>()->WaitUntilDone(ImportAssetParameters.bRunSynchronous)
1646 Возвращает ImportResults.Get<0>()->IsValid() && ImportResults.Get<1>()->IsValid()
```

<a id="sym-1448291"></a>

## UInterchangeManager::ScriptedImportSceneAsync

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 1649 · function

```
bool UInterchangeManager::ScriptedImportSceneAsync(const FString & ContentPath,const UInterchangeSourceData * SourceData,const FImportAssetParameters & ImportAssetParameters)
```

AST · строки 1649–1654

```
1651 Объявляет — using namespace UE::Interchange;
1652 Объявляет — TTuple<FAssetImportResultRef, FSceneImportResultRef> ImportResults = ImportSceneAsync(ContentPath, SourceData, ImportAssetParameters);
1653 Возвращает ImportResults.Get<0>()->IsValid() && ImportResults.Get<1>()->IsValid()
```

<a id="sym-1448292"></a>

## UInterchangeManager::ImportSceneAsync

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 1657 · function

```
TTuple<UE::Interchange::FAssetImportResultRef,UE::Interchange::FSceneImportResultRef> UInterchangeManager::ImportSceneAsync(const FString & ContentPath,const UInterchangeSourceData * SourceData,const FImportAssetParameters & ImportAssetParameters)
```

AST · строки 1657–1661

```
1659 Записывает в ImportAssetParameters.bRunSynchronous значение false
1660 Возвращает ImportInternal(ContentPath, SourceData, ImportAssetParameters, UE::Interchange::EImportType::ImportType_Scene)
```

<a id="sym-1448293"></a>

## UInterchangeManager::ImportInternal

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 1664 · function

```
TTuple<UE::Interchange::FAssetImportResultRef,UE::Interchange::FSceneImportResultRef> UInterchangeManager::ImportInternal(const FString & ContentPath,const UInterchangeSourceData * SourceData,const FImportAssetParameters & ImportAssetParameters,const UE::Interchange::EImportType ImportType)
```

AST с фрагментами · строки 1664–2385

```
1666 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInterchangeManager::ImportInternal)
1668 Вызывает LLM_SCOPE_BYNAME(TEXT("Interchange"))
1670 Если (!ensure(IsInGameThread()))
1672   Вызывает UE_LOGF(LogInterchangeEngine, Error, "Cannot import file, the import process can be started only in the game thread.")
1673   Возвращает TTuple<UE::Interchange::FAssetImportResultRef, UE::Interchange::FSceneImportResultRef>{ MakeShared< UE::Interchange::FImportResult, ESPMode::ThreadSafe >(), MakeShared< UE::Interchange::FImportResult, ESPMode::ThreadSafe >() }
1677 Если (!ImportAssetParameters.ReimportAsset && !FPackageName::IsValidPath(ContentPath))
1679   Вызывает UE_LOGF(LogInterchangeEngine, Error, "Destination content path, %ls, is not valid.", *ContentPath)
1680   Возвращает TTuple<UE::Interchange::FAssetImportResultRef, UE::Interchange::FSceneImportResultRef>{ MakeShared< UE::Interchange::FImportResult, ESPMode::ThreadSafe >(), MakeShared< UE::Interchange::FImportResult, ESPMode::ThreadSafe >() }
1683 Вызывает ensure(IsInterchangeImportEnabled())
1685 Объявляет — static int32 GeneratedUniqueID = 0;
1686 Объявляет — int32 UniqueId = ++GeneratedUniqueID;
1689 Объявляет — TSharedRef<UE::Interchange::FImportAsyncHelper, ESPMode::ThreadSafe> AsyncHelper = MakeShared<UE::Interchange::FImportAsyncHelper, ESPMode::ThreadSafe>();
1690 Записывает в AsyncHelper->UniqueId значение UniqueId
1691 Записывает в AsyncHelper->bRunSynchronous значение ImportAssetParameters.bRunSynchronous
1694 Если (!GIsAutomationTesting)
1696   Записывает в AsyncHelper->AnalyticsHandler значение CreateAnalyticsHandler(SourceData ? SourceData->GetFilename() : FString())
1699 Объявляет — UE::Interchange::Private::FInterchangeAnalyticsHelper AnalyticsHelper(AsyncHelper->AnalyticsHandler.Get());
1701 Объявляет — const FString UsageImportAnalayticsId = "Interchange.Usage.Import";
1702 Объявляет — auto PreReturn = [&AnalyticsHelper]() { AnalyticsHelper.Flush(); };
1707 Объявляет — auto EarlyExit = [&PreReturn]() { PreReturn(); TTuple<UE::Interchange::FAssetImportResultRef, UE::Interchange::FSceneImportResultRef> ImportResult = TTuple<UE::Interchange::FAssetImportResultRef, UE::Interchange::FSceneImportResultRef>{ MakeShared< UE::Interchange::FImportResult, ESPMode::ThreadSafe >(), MakeShared< UE::Interchange::FImportResult, ESPMode::ThreadSafe >() }; ImportResult.Key->SetDone(); ImportResult.Value->SetDone(); return ImportResult; };
1716 Вызывает AnalyticsHelper.Add(UsageImportAnalayticsId, FAnalyticsEventAttribute(TEXT("UniqueId"), UniqueId))
1717 Вызывает AnalyticsHelper.Add(UsageImportAnalayticsId, FAnalyticsEventAttribute(TEXT("ImportType"), ImportType == UE::Interchange::EImportType::ImportType_Asset ? TEXT("Asset") : TEXT("Scene")))
1718 Вызывает AnalyticsHelper.Add(UsageImportAnalayticsId, FAnalyticsEventAttribute(TEXT("Parameters.IsAutomated"), ImportAssetParameters.bIsAutomated))
1719 Вызывает AnalyticsHelper.Add(UsageImportAnalayticsId, FAnalyticsEventAttribute(TEXT("Parameters.IsReimport"), ImportAssetParameters.ReimportAsset != nullptr))
1720 Если (ImportAssetParameters.ReimportAsset != nullptr)
1722   Вызывает AnalyticsHelper.Add(UsageImportAnalayticsId, FAnalyticsEventAttribute(TEXT("Parameters.ReimportSourceIndex"), ImportAssetParameters.ReimportSourceIndex))
1724 Объявляет — const bool bIsPipelineOverride = ImportAssetParameters.OverridePipelines.Num() > 0;
1725 Вызывает AnalyticsHelper.Add(UsageImportAnalayticsId, FAnalyticsEventAttribute(TEXT("Parameters.IsPipelineOverrided"), bIsPipelineOverride))
1726 Вызывает AnalyticsHelper.Add(UsageImportAnalayticsId, FAnalyticsEventAttribute(TEXT("Parameters.bReplaceExisting"), ImportAssetParameters.bReplaceExisting))
1727 Если (!ImportAssetParameters.DestinationName.IsEmpty())
1729   Вызывает AnalyticsHelper.Add(UsageImportAnalayticsId, FAnalyticsEventAttribute(TEXT("Parameters.DestinationName"), ImportAssetParameters.DestinationName))
1733 Если (this != &GetInterchangeManager())
1735   Вызывает UE_LOGF(LogInterchangeEngine, Error, "Cannot import file, the interchange manager use to import this file is not the singleton, use GetInterchangeManager() or GetInterchangeManagerScripted() to acces the interchange manager singleton.")
1736   Возвращает EarlyExit()
1739 Если (!SourceData)
1741   Вызывает UE_LOGF(LogInterchangeEngine, Error, "Cannot import file. The source data is invalid.")
1742   Возвращает EarlyExit()
1746 Объявляет — UInterchangeTranslatorBase* Translator = GetTranslatorForSourceData(SourceData);
1747 Если (!Translator)
1749   Вызывает UE_LOGF(LogInterchangeEngine, Error, "Cannot import file. The source data is not supported. Try enabling the [%ls] extension for Interchange.", *FPaths::GetExtension(SourceData->GetFilename()))
1750   Возвращает EarlyExit()
1752 Вызывает Translator->ReleaseSource()
1755 Вызывает AnalyticsHelper.Add(UsageImportAnalayticsId, FAnalyticsEventAttribute(TEXT("SourceExtension"), FPaths::GetExtension(SourceData->GetFilename())))
1757 Объявляет — bool bImportScene = ImportType == UE::Interchange::EImportType::ImportType_Scene;
1758 Объявляет — const FInterchangeImportSettings& InterchangeImportSettings = FInterchangeProjectSettingsUtils::GetDefaultImportSettings(bImportScene);
1760 Если (InterchangeImportSettings.PipelineStacks.Num() == 0)
1762   Вызывает UE_LOGF(LogInterchangeEngine, Error, "Cannot import file. There is no pipeline stack defined for the %ls import type.", bImportScene ? TEXT("scene") : TEXT("content"))
1763   Возвращает EarlyExit()
1766 Объявляет — const bool bIsUnattended = FApp::IsUnattended() || FApp::IsGame() || GIsAutomationTesting || ImportAssetParameters.bIsAutomated;
1769 Если (!ImportAssetParameters.ReimportAsset)
1771   Объявляет — auto GetAssetNameFromFilename = [&bImportScene, &SourceData]() { FString AssetpackageName = FPaths::GetBaseFilename(SourceData->GetFilename()); if (bImportScene) { AssetpackageName = TEXT("SceneImport_") + AssetpackageName; } return AssetpackageName; };
1780   Объявляет — FString AssetpackageName = ImportAssetParameters.DestinationName.IsEmpty() ? GetAssetNameFromFilename() : ImportAssetParameters.DestinationName;
1782   Объявляет — FString PackageBasePath = ContentPath;
1783   Вызывает SanitizeNameInline(AssetpackageName, ESanitizeNameTypeFlags::ObjectName | ESanitizeNameTypeFlags::ObjectPath | ESanitizeNameTypeFlags::LongPackage)
1784   Вызывает SanitizeNameInline(PackageBasePath, ESanitizeNameTypeFlags::ObjectPath | ESanitizeNameTypeFlags::LongPackage)
1785   Объявляет — FString FullPackagePath = FPaths::Combine(*PackageBasePath, *AssetpackageName);
1786   Объявляет — const bool bCanConvertAsset = bImportScene || !UE::Interchange::FPackageUtils::IsMapPackageAsset(FullPackagePath);
1787   Если (bCanConvertAsset)
1789     Объявляет — UPackage* Pkg = FindPackage(nullptr, *FullPackagePath);
1790     Если (!Pkg)
1793       Записывает в Pkg значение LoadPackage(nullptr, *FullPackagePath, LOAD_NoWarn | LOAD_Quiet)
1796     Если (Pkg)
1798       Объявляет — UObject* ExistingAsset = StaticFindObject(nullptr, Pkg, *AssetpackageName);
1800       Если (ExistingAsset && GetRegisteredFactoryClass(ExistingAsset->GetClass()))
1804         Объявляет — UInterchangeSceneImportAsset* SceneImportAsset = Cast<UInterchangeSceneImportAsset>(ExistingAsset);
1805         Если (!bImportScene || SceneImportAsset)
1807           Объявляет — bool bConvertToReimport = ImportAssetParameters.bReplaceExisting;
1808           Если (!bIsUnattended && !ImportAssetParameters.bReplaceExisting)
1810             Объявляет — FText OverrideDialogMessage = FText::Format(NSLOCTEXT("InterchangeManager", "OverrideAssetMessage", "This import will override asset '{0}', Do you want to convert this import to a re-import?") , FText::FromString(ExistingAsset->GetFullName()));
1812             Объявляет — EAppReturnType::Type DialogResult = FMessageDialog::Open(EAppMsgType::YesNoCancel, OverrideDialogMessage);
1813             Выбор ветви — switch (DialogResult)
1815               Ветка EAppReturnType::Yes
1817                 Записывает в bConvertToReimport значение true
1818                 Выходит из ближайшего цикла или switch — break;
1820               Ветка EAppReturnType::No
1822                 Записывает в bConvertToReimport значение false
1823                 Выходит из ближайшего цикла или switch — break;
1825               Ветка EAppReturnType::Cancel
1827                 Вызывает UE_LOGF(LogInterchangeEngine, Display, "User cancel import of file [%ls].", *(SourceData->GetFilename()))
1828                 Возвращает EarlyExit()
1833           Если (bConvertToReimport)
1836             Вызывает ExistingAsset->SetFlags(RF_Standalone | RF_Public)
1837             Если (FImportAssetParameters* MutableImportAssetParameters = const_cast<FImportAssetParameters*>(&ImportAssetParameters))
1839               Записывает в MutableImportAssetParameters->ReimportAsset значение ExistingAsset
1840               Записывает в MutableImportAssetParameters->ReimportSourceIndex значение INDEX_NONE
1841               Обновляет MutableImportAssetParameters->bReplaceExisting операцией |= с bImportScene
1843             Объявляет — UInterchangeAssetImportData* MutableOriginalAssetImportData = UInterchangeAssetImportData::GetFromObject(ImportAssetParameters.ReimportAsset);
1844             Если (!MutableOriginalAssetImportData)
1847               Вызывает ConvertImportData(ImportAssetParameters.ReimportAsset, FPaths::GetExtension(SourceData->GetFilename()))
1851             Вызывает AnalyticsHelper.Add(UsageImportAnalayticsId, FAnalyticsEventAttribute(TEXT("Parameters.ConvertToReimport"), true))
1860 Если (!InterchangeImportSettings.PipelineStacks.Contains(InterchangeImportSettings.DefaultPipelineStack))
1862   Объявляет — FInterchangeImportSettings& MutableInterchangeImportSettings = FInterchangeProjectSettingsUtils::GetMutableDefaultImportSettings(bImportScene);
1863   Объявляет — TArray<FName> Keys;
1864   Вызывает MutableInterchangeImportSettings.PipelineStacks.GetKeys(Keys)
1865   Вызывает check(Keys.Num() > 0)
1866   Записывает в MutableInterchangeImportSettings.DefaultPipelineStack значение Keys[0]
1869 Объявляет — UInterchangeAssetImportData* OriginalAssetImportData = UInterchangeAssetImportData::GetFromObject(ImportAssetParameters.ReimportAsset);
1870 Объявляет — FString ContentBasePath = ContentPath;
1871 Если (!ImportAssetParameters.ReimportAsset)
1873   Вызывает SanitizeNameInline(ContentBasePath, ESanitizeNameTypeFlags::ObjectPath | ESanitizeNameTypeFlags::LongPackage)
1875 Иначе
1877   Записывает в ContentBasePath значение FPaths::GetPath(ImportAssetParameters.ReimportAsset->GetPathName())
1880   Объявляет — FString SubPath;
1881   Если (UInterchangeAssetImportData* ImportData = UInterchangeAssetImportData::GetFromObject(ImportAssetParameters.ReimportAsset))
1883     Объявляет — UInterchangeBaseNodeContainer* AssetContainer = ImportData->GetNodeContainer();
1884     Вызывает ensure(AssetContainer)
1886     Объявляет — FSoftObjectPath AssetObjectPath(ImportAssetParameters.ReimportAsset);
1888     Вызывает AssetContainer->IterateNodesOfType<UInterchangeFactoryBaseNode>([&SubPath, &AssetObjectPath](const FString& NodeUid, UInterchangeFactoryBaseNode* FactoryNode) { if (SubPath.IsEmpty()) { FSoftObjectPath ObjectPath; if (FactoryNode->GetCustomReferenceObject(ObjectPath)) { if (ObjectPath == AssetObjectPath) { FactoryNode->GetCustomSubPath(SubPath); } } } })
1905   Если (!SubPath.IsEmpty())
1907     Вызывает ContentBasePath.LeftChopInline(SubPath.EndsWith(TEXT("/")) ? SubPath.Len() : SubPath.Len() + 1, EAllowShrinking::No)
1911 Объявляет — const bool bIsReimport = OriginalAssetImportData && OriginalAssetImportData->GetPipelines().Num() > 0;
1913 Объявляет — bool bImportAborted = false;
1916 Объявляет — UE::Interchange::FImportAsyncHelperData TaskData;
1917 Записывает в TaskData.bIsAutomated значение ImportAssetParameters.bIsAutomated
1918 Записывает в TaskData.bFollowRedirectors значение ImportAssetParameters.bFollowRedirectors
1919 Записывает в TaskData.ImportType значение ImportType
1920 Записывает в TaskData.ReimportObject значение ImportAssetParameters.ReimportAsset
1921 Записывает в TaskData.ImportLevel значение ImportAssetParameters.ImportLevel
1922 Записывает в TaskData.DestinationName значение ImportAssetParameters.DestinationName
1923 Записывает в TaskData.bReplaceExisting значение ImportAssetParameters.bReplaceExisting
1925 Вызывает InitAsyncHelper(AsyncHelper, TaskData, ImportAssetParameters)
1930 Объявляет — UInterchangeSourceData* DuplicateSourceData = Cast<UInterchangeSourceData>(StaticDuplicateObject(SourceData, GetTransientPackage()));
1932 Вызывает AsyncHelper->SourceDatas.Add(DuplicateSourceData)
1935 Объявляет — constexpr int32 SourceIndex = 0;
1936 Объявляет — UInterchangeTranslatorBase* AsyncTranslator = nullptr;
1938 Цикл — for (int32 SourceDataIndex = 0; SourceDataIndex < AsyncHelper->SourceDatas.Num(); ++SourceDataIndex)
1940   Объявляет — UInterchangeTranslatorBase* SourceTranslator = GetTranslatorForSourceData(AsyncHelper->SourceDatas[SourceDataIndex]);
1941   Если (!ensureMsgf(SourceTranslator, TEXT("Each interchange source data should have a valid translator")))
1943     Возвращает EarlyExit()
1946   Записывает в SourceTranslator->AnalyticsHandler значение AsyncHelper->AnalyticsHandler.Get()
1948   Если (bIsReimport)
1951     Если (const UInterchangeTranslatorSettings* InterchangeTranslatorSettings = OriginalAssetImportData->GetTranslatorSettings())
1953       Вызывает SourceTranslator->SetSettings(InterchangeTranslatorSettings)
1957   Если (SourceDataIndex == SourceIndex)
1959     Записывает в AsyncTranslator значение SourceTranslator
1961   Вызывает ensure(AsyncHelper->Translators.Add(SourceTranslator) == SourceDataIndex)
1965 Цикл — for (int32 SourceDataIndex = 0; SourceDataIndex < AsyncHelper->SourceDatas.Num(); ++SourceDataIndex)
1967   Вызывает AsyncHelper->BaseNodeContainers.Add(TStrongObjectPtr<UInterchangeBaseNodeContainer>(NewObject<UInterchangeBaseNodeContainer>(GetTransientPackage(), NAME_None)))
1968   Если (!ensureMsgf(AsyncHelper->BaseNodeContainers[SourceDataIndex].IsValid(), TEXT("Interchange node conatainer is invalid.")))
1970     Возвращает EarlyExit()
1974 Если (!ensureMsgf(AsyncHelper->Translators.Num() == AsyncHelper->SourceDatas.Num(), TEXT("Each interchange source data should have a translator")))
1976   Возвращает EarlyExit()
1980 Если (!ensure(AsyncHelper->Translators.IsValidIndex(SourceIndex)))
1982   Возвращает EarlyExit()
1986 Записывает в AsyncTranslator значение AsyncHelper->Translators[SourceIndex]
1988 Объявляет — UInterchangePipelineConfigurationBase* RegisteredPipelineConfiguration = nullptr;
1991 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1992   Объявляет — TSoftClassPtr <UInterchangePipelineConfigurationBase> ImportDialogClass = InterchangeImportSettings.ImportDialogClass;
1994   Если (ImportDialogClass.IsValid())
1996     Объявляет — UClass* PipelineConfigurationClass = ImportDialogClass.LoadSynchronous();
1997     Если (PipelineConfigurationClass)
1999       Записывает в RegisteredPipelineConfiguration значение NewObject<UInterchangePipelineConfigurationBase>(GetTransientPackage(), PipelineConfigurationClass, NAME_None, RF_NoFlags)
2004 Объявляет — UInterchangeBaseNodeContainer* BaseNodeContainer = AsyncHelper->BaseNodeContainers[SourceIndex].Get();
2006 Объявляет — auto AdjustPipelineSettingForContext = [bIsReimport, bImportScene, &TaskData, BaseNodeContainer, &ContentBasePath](UInterchangePipelineBase* Pipeline) { EInterchangePipelineContext Context; if (bIsReimport) { Context = bImportScene ? EInterchangePipelineContext::SceneReimport : EInterchangePipelineContext::AssetReimport; } else { Context = bImportScene ? EInterchangePipelineContext::SceneImport : EInterchangePipelineContext::AssetImport; } Pipeline->ContentImportPath = ContentBasePath; FInterchangePipelineContextParams ContextParams; ContextParams.ContextType = Context; ContextParams.ReimportAsset = TaskData.ReimportObject; ContextParams.BaseNodeContainer = BaseNodeContainer; Pipeline->AdjustSettingsForContext(ContextParams); Pipeline->DestinationName = TaskData.DestinationName; };
2026 Объявляет — const bool bSkipImportDialog = AsyncTranslator ? ImportAllWithSamePipelines.Contains(AsyncTranslator->GetClass()) : false;
2027 Если (bSkipImportDialog)
2029   Объявляет — TArray<UInterchangePipelineBase*> LastImportPipelines = ImportAllWithSamePipelines.FindChecked(AsyncTranslator->GetClass());
2030   Перебор — for (const UInterchangePipelineBase* LastImportPipeline : LastImportPipelines)
2032     Если (UInterchangePipelineBase* Pipeline = DuplicateObject<UInterchangePipelineBase>(LastImportPipeline, GetTransientPackage()))
2034       Вызывает AsyncHelper->Pipelines.Add(Pipeline)
2035       Вызывает AsyncHelper->OriginalPipelines.Add(Pipeline)
2039   Вызывает AnalyticsHelper.Send(LastImportPipelines, UniqueId)
2042 Иначе
2044   Ветка препроцессора — #if WITH_EDITORONLY_DATA
2045     Объявляет — bool bShowPipelineStacksConfigurationDialog = !bIsUnattended && (FInterchangeProjectSettingsUtils::ShouldShowPipelineStacksConfigurationDialog(bImportScene, bIsReimport, *SourceData) || ImportAssetParameters.bForceShowDialog) && !bImportCanceled && !IsRunningCommandlet();
2049     Ветка препроцессора — #else
2050       Объявляет — bool bShowPipelineStacksConfigurationDialog = false;
2054   Вызывает AnalyticsHelper.Add(UsageImportAnalayticsId, FAnalyticsEventAttribute(TEXT("ShowImportDialog"), bShowPipelineStacksConfigurationDialog))
2058   Если (RegisteredPipelineConfiguration && bShowPipelineStacksConfigurationDialog)
2060     Объявляет — bool bCanTranslate = true;
2062     Объявляет — bool* NonParallelTranslatorLock = nullptr;
2063     Объявляет — bool bTranslatorIsThreadSafe = AsyncTranslator->IsThreadSafe();
2064     Если (!bTranslatorIsThreadSafe)
2066       Записывает в NonParallelTranslatorLock значение NonParallelTranslatorLocks.Find(AsyncTranslator->GetClass())
2068       Если (!NonParallelTranslatorLock)
2071         Записывает в NonParallelTranslatorLock значение &NonParallelTranslatorLocks.FindOrAdd(AsyncTranslator->GetClass())
2072         Записывает в *NonParallelTranslatorLock значение false
2075       Записывает в bCanTranslate значение ensureMsgf(NonParallelTranslatorLock && !(*NonParallelTranslatorLock), TEXT("Interchange, non thread safe translator cannot have multiple instance at the same time."))
2078     Если (bCanTranslate)
2080       Объявляет — FScopedSlowTask Progress(2.f, NSLOCTEXT("InterchangeManager", "TranslatingSourceFile...", "Translating source file..."));
2081       Вызывает Progress.MakeDialog()
2082       Вызывает Progress.EnterProgressFrame(1.f)
2084       Цикл — for (int32 SourceDataIndex = 0; SourceDataIndex < AsyncHelper->SourceDatas.Num(); ++SourceDataIndex)
2086         Объявляет — constexpr uint64 PipelinePrerequistes = INTERCHANGE_INVALID_TASK_ID;
2088         Вызывает UE_LOGF(LogInterchangeEngine, Display, "Interchange start importing source [%ls]", *AsyncHelper->SourceDatas[SourceDataIndex]->GetFilename())
2089         Объявляет — UE::Interchange::FTaskTranslator TaskTranslator(SourceDataIndex, AsyncHelper);
2090         Вызывает TaskTranslator.Execute()
2091         Вызывает AsyncHelper->TranslatorTasks.Add(PipelinePrerequistes)
2093       Вызывает Progress.EnterProgressFrame(1.f)
2095     Иначе
2098       Вызывает UE_LOGF(LogInterchangeEngine, Error, "Interchange cannot translate simultanously multiple file with a non thread safe translator. Source file [%ls]", *AsyncHelper->SourceDatas[SourceIndex]->ToDisplayString())
2099       Записывает в bShowPipelineStacksConfigurationDialog значение false
2103   Объявляет — const TMap<FName, FInterchangePipelineStack>& DefaultPipelineStacks = InterchangeImportSettings.PipelineStacks;
2105   Объявляет — const FName ReimportPipelineName = "ReimportPipeline";
2106   Объявляет — const FName OverridePipelineName = "OverridePipeline";
2107   Объявляет — TArray<FInterchangeStackInfo> PipelineStacks;
2108   Объявляет — TArray<UInterchangePipelineBase*> OutPipelines;
2110   Если (ImportAssetParameters.OverridePipelines.IsEmpty())
2113     Если (bIsReimport)
2115       Объявляет — FInterchangeStackInfo& StackInfo = PipelineStacks.AddDefaulted_GetRef();
2116       Записывает в StackInfo.StackName значение ReimportPipelineName
2118       Объявляет — TArray<UObject*> Pipelines = OriginalAssetImportData->GetPipelines();
2119       Перебор — for (UObject* CurrentPipeline : Pipelines)
2121         Объявляет — UInterchangePipelineBase* SourcePipeline = Cast<UInterchangePipelineBase>(CurrentPipeline);
2122         Если (!SourcePipeline)
2124           Если (UInterchangePythonPipelineAsset* PythonPipelineAsset = Cast<UInterchangePythonPipelineAsset>(CurrentPipeline))
2126             Записывает в SourcePipeline значение PythonPipelineAsset->GeneratedPipeline
2129         Если (SourcePipeline && SourcePipeline->SupportReimport())
2132           Объявляет — UInterchangePipelineBase* GeneratedPipeline = Cast<UInterchangePipelineBase>(StaticDuplicateObject(SourcePipeline, GetTransientPackage()));
2134           Вызывает GeneratedPipeline->ClearFlags(EObjectFlags::RF_Standalone | EObjectFlags::RF_Public)
2135           Объявляет — constexpr bool bFromReImportOrOverride = true;
2136           Вызывает GeneratedPipeline->SetFromReimportOrOverride(bFromReImportOrOverride)
2137           Вызывает AdjustPipelineSettingForContext(GeneratedPipeline)
2138           Вызывает StackInfo.Pipelines.Add(GeneratedPipeline)
2140         Иначе
2140           Если (!SourcePipeline)
2143             Вызывает UE_LOGF(LogInterchangeEngine, Warning, "Interchange Reimport: Missing import pipeline from the reimporting asset. The reimport might fail.")
2148     Объявляет — UE::Interchange::FScopedTranslator ScopedTranslator(SourceData);
2149     Перебор — for (const TPair<FName, FInterchangePipelineStack>& PipelineStackInfo : DefaultPipelineStacks)
2151       Объявляет — FName StackName = PipelineStackInfo.Key;
2152       Объявляет — FInterchangeStackInfo& StackInfo = PipelineStacks.AddDefaulted_GetRef();
2153       Записывает в StackInfo.StackName значение StackName
2155       Объявляет — const FInterchangePipelineStack& PipelineStack = PipelineStackInfo.Value;
2156       Объявляет — const TArray<FSoftObjectPath>* Pipelines = &PipelineStack.Pipelines;
2159       Перебор — for (const FInterchangeTranslatorPipelines& TranslatorPipelines : PipelineStack.PerTranslatorPipelines)
2161         Объявляет — const UClass* TranslatorClass = TranslatorPipelines.Translator.LoadSynchronous();
2162         Если (ScopedTranslator.GetTranslator() && ScopedTranslator.GetTranslator()->IsA(TranslatorClass))
2164           Записывает в Pipelines значение &TranslatorPipelines.Pipelines
2165           Выходит из ближайшего цикла или switch — break;
2169       Цикл — for (int32 PipelineIndex = 0; PipelineIndex < Pipelines->Num(); ++PipelineIndex)
2171         Если (UInterchangePipelineBase* GeneratedPipeline = UE::Interchange::GeneratePipelineInstance((*Pipelines)[PipelineIndex]))
2173           Вызывает AdjustPipelineSettingForContext(GeneratedPipeline)
2174           Вызывает StackInfo.Pipelines.Add(GeneratedPipeline)
2179   Иначе
2182     Объявляет — FInterchangeStackInfo& StackInfo = PipelineStacks.AddDefaulted_GetRef();
2183     Записывает в StackInfo.StackName значение OverridePipelineName
2184     Цикл — for (int32 GraphPipelineIndex = 0; GraphPipelineIndex < ImportAssetParameters.OverridePipelines.Num(); ++GraphPipelineIndex)
2186       Объявляет — UInterchangePipelineBase* GeneratedPipeline = UE::Interchange::GeneratePipelineInstance(ImportAssetParameters.OverridePipelines[GraphPipelineIndex]);
2187       Если (!GeneratedPipeline)
2189         Вызывает UE_LOGF(LogInterchangeEngine, Error, "Interchange Import: Overridden pipeline array contains a NULL pipeline. Fix your script or code to avoid this issue.")
2190         Переходит к следующей итерации — continue;
2192       Иначе
2194         Вызывает GeneratedPipeline->ClearFlags(EObjectFlags::RF_Standalone | EObjectFlags::RF_Public)
2195         Объявляет — constexpr bool bFromReImportOrOverride = true;
2196         Вызывает GeneratedPipeline->SetFromReimportOrOverride(bFromReImportOrOverride)
2197         Вызывает AdjustPipelineSettingForContext(GeneratedPipeline)
2198         Вызывает StackInfo.Pipelines.Add(GeneratedPipeline)
2203   Объявляет — auto SetImportAllWithSamePipelines = [this, &AsyncTranslator](TArray<UInterchangePipelineBase*>& ToDuplicatePipelines) { TArray<UInterchangePipelineBase*>& PipelineList = ImportAllWithSamePipelines.FindOrAdd(AsyncTranslator->GetClass()); for (const UInterchangePipelineBase* Pipeline : ToDuplicatePipelines) { if (UInterchangePipelineBase* DupPipeline = DuplicateObject<UInterchangePipelineBase>(Pipeline, GetTransientPackage())) { DupPipeline->SetInternalFlags(EInternalObjectFlags::Async); PipelineList.Add(DupPipeline); } } };
2216   Если (bIsReimport)
2218     Если (RegisteredPipelineConfiguration && bShowPipelineStacksConfigurationDialog && !bIsUnattended)
2221       Объявляет — EInterchangePipelineConfigurationDialogResult DialogResult = RegisteredPipelineConfiguration->ScriptedShowReimportPipelineConfigurationDialog(PipelineStacks, OutPipelines, DuplicateSourceData, AsyncTranslator, BaseNodeContainer, ImportAssetParameters.ReimportAsset, bImportScene);
2222       Если (DialogResult == EInterchangePipelineConfigurationDialogResult::Cancel)
2224         Записывает в bImportCanceled значение true
2226       Если (DialogResult == EInterchangePipelineConfigurationDialogResult::ImportAll)
2228         Вызывает SetImportAllWithSamePipelines(OutPipelines)
2231     Иначе
2233       Объявляет — FName ClosurePipelineStackName = ImportAssetParameters.OverridePipelines.IsEmpty() ? ReimportPipelineName : OverridePipelineName;
2235       Объявляет — FInterchangeStackInfo* StackInfoPtr = PipelineStacks.FindByPredicate([ClosurePipelineStackName](const FInterchangeStackInfo& StackInfo) { return StackInfo.StackName == ClosurePipelineStackName; });
2240       Вызывает check(StackInfoPtr)
2241       Записывает в OutPipelines значение StackInfoPtr->Pipelines
2244   Иначе
2246     Если (RegisteredPipelineConfiguration && bShowPipelineStacksConfigurationDialog)
2249       Объявляет — EInterchangePipelineConfigurationDialogResult DialogResult = bImportScene ? RegisteredPipelineConfiguration->ScriptedShowScenePipelineConfigurationDialog(PipelineStacks, OutPipelines, DuplicateSourceData, AsyncTranslator, BaseNodeContainer) : RegisteredPipelineConfiguration->ScriptedShowPipelineConfigurationDialog(PipelineStacks, OutPipelines, DuplicateSourceData, AsyncTranslator, BaseNodeContainer);
2253       Если (DialogResult == EInterchangePipelineConfigurationDialogResult::Cancel)
2255         Записывает в bImportCanceled значение true
2257       Если (DialogResult == EInterchangePipelineConfigurationDialogResult::ImportAll)
2259         Вызывает SetImportAllWithSamePipelines(OutPipelines)
2262     Иначе
2264       Объявляет — FName DefaultStackName = FInterchangeProjectSettingsUtils::GetDefaultPipelineStackName(bImportScene, *DuplicateSourceData);
2265       Объявляет — FInterchangeStackInfo* StackInfoPtr = PipelineStacks.FindByPredicate([DefaultStackName](const FInterchangeStackInfo& StackInfo) { return StackInfo.StackName == DefaultStackName; });
2269       Если (StackInfoPtr)
2272         Записывает в OutPipelines значение StackInfoPtr->Pipelines
2274       Иначе
2274         Если (PipelineStacks.Num() > 0)
2277           Перебор — for (FInterchangeStackInfo& StackInfo : PipelineStacks)
2279             Если (!StackInfo.Pipelines.IsEmpty())
2281               Записывает в OutPipelines значение StackInfo.Pipelines
2282               Вызывает UE_LOGF(LogInterchangeEngine, Display, "Interchange import: Using stack [%ls] to import.", *StackInfo.StackName.ToString())
2283               Выходит из ближайшего цикла или switch — break;
2287         Иначе
2289           Вызывает UE_LOGF(LogInterchangeEngine, Error, "Interchange Import: Cannot find any valid stack, canceling import.")
2290           Записывает в bImportCanceled значение true
2295   Если (!bImportCanceled)
2298     Записывает в AsyncHelper->Pipelines значение MoveTemp(OutPipelines)
2301     Перебор — for (UInterchangePipelineBase* Pipeline : AsyncHelper->Pipelines)
2303       Если (UInterchangePythonPipelineBase* PythonPipeline = Cast<UInterchangePythonPipelineBase>(Pipeline))
2305         Объявляет — UInterchangePythonPipelineAsset* PythonPipelineAsset = NewObject<UInterchangePythonPipelineAsset>(GetTransientPackage());
2306         Записывает в PythonPipelineAsset->PythonClass значение PythonPipeline->GetClass()
2307         Вызывает PythonPipelineAsset->SetupFromPipeline(PythonPipeline)
2308         Вызывает AsyncHelper->OriginalPipelines.Add(PythonPipelineAsset)
2310       Иначе
2312         Вызывает AsyncHelper->OriginalPipelines.Add(Pipeline)
2317     Вызывает AnalyticsHelper.Send(AsyncHelper->Pipelines, UniqueId)
2322 Если (bImportCanceled || bImportAborted)
2325   Вызывает AnalyticsHelper.Add(UsageImportAnalayticsId, FAnalyticsEventAttribute(TEXT("Canceled"), bImportCanceled))
2326   Вызывает AsyncHelper->InitCancel()
2329   Если (UObject* ReimportCandidate = AsyncHelper->TaskData.ReimportObject)
2331     Если (const UClass* FactoryClass = GetRegisteredFactoryClass(ReimportCandidate->GetClass()))
2333       Объявляет — UInterchangeFactoryBase* FactoryBase = FactoryClass->GetDefaultObject<UInterchangeFactoryBase>();
2334       Вызывает FactoryBase->ReinstateSourceData(ReimportCandidate)
2338 Иначе
2341   Если (UObject* ReimportCandidate = AsyncHelper->TaskData.ReimportObject)
2343     Если (const UClass* FactoryClass = GetRegisteredFactoryClass(ReimportCandidate->GetClass()))
2345       Объявляет — UInterchangeFactoryBase* FactoryBase = FactoryClass->GetDefaultObject<UInterchangeFactoryBase>();
2346       Вызывает FactoryBase->ClearBackupSourceData(ReimportCandidate)
2351 Записывает в AsyncHelper->ContentBasePath значение ContentBasePath
2353 Объявляет — FQueuedTaskData QueuedTaskData;
2354 Записывает в QueuedTaskData.AsyncHelper значение AsyncHelper
2355 Записывает в QueuedTaskData.TranslatorClass значение AsyncTranslator->GetClass()
2358 Объявляет — bool bTranslatorIsThreadSafe = (bImportCanceled || bImportAborted) || AsyncTranslator->IsThreadSafe();
2359 Если (bTranslatorIsThreadSafe)
2361   Вызывает QueuedTasks.Enqueue(QueuedTaskData)
2363 Иначе
2366   Если (!NonParallelTranslatorLocks.Contains(AsyncTranslator->GetClass()))
2369     Объявляет — bool& TranslatorLock = NonParallelTranslatorLocks.FindOrAdd(AsyncTranslator->GetClass());
2370     Записывает в TranslatorLock значение false
2373   Объявляет — TArray<FQueuedTaskData>& NonParallelQueuedTasks = NonParallelTranslatorQueueTasks.FindOrAdd(AsyncTranslator->GetClass());
2374   Вызывает NonParallelQueuedTasks.Add(QueuedTaskData)
2377 Записывает в QueueTaskCount значение FMath::Clamp(QueueTaskCount + 1, 0, MAX_int32)
2379 Записывает в AsyncHelper->TaskExecuteStarted значение FPlatformTime::Seconds()
2381 Вызывает StartQueuedTasks()
2383 Вызывает PreReturn()
2384 Возвращает TTuple<UE::Interchange::FAssetImportResultRef, UE::Interchange::FSceneImportResultRef>{ AsyncHelper->AssetImportResult, AsyncHelper->SceneImportResult }
```

<a id="sym-1448294"></a>

## UInterchangeManager::ImportInternal::__anon71f738720702

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 1703 · function

```
UInterchangeManager::ImportInternal::__anon71f738720702()
```

Лямбда AST · строки 1703–1705

```
1702 Захват лямбды — [&AnalyticsHelper]
1704 Вызывает AnalyticsHelper.Flush()
```

<a id="sym-1448295"></a>

## UInterchangeManager::ImportInternal::__anon71f738720802

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 1708 · function

```
UInterchangeManager::ImportInternal::__anon71f738720802()
```

Лямбда AST · строки 1708–1714

```
1707 Захват лямбды — [&PreReturn]
1709 Вызывает PreReturn()
1710 Объявляет — TTuple<UE::Interchange::FAssetImportResultRef, UE::Interchange::FSceneImportResultRef> ImportResult = TTuple<UE::Interchange::FAssetImportResultRef, UE::Interchange::FSceneImportResultRef>{ MakeShared< UE::Interchange::FImportResult, ESPMode::ThreadSafe >(), MakeShared< UE::Interchange::FImportResult, ESPMode::ThreadSafe >() };
1711 Вызывает ImportResult.Key->SetDone()
1712 Вызывает ImportResult.Value->SetDone()
1713 Возвращает ImportResult
```

<a id="sym-1448296"></a>

## UInterchangeManager::ImportInternal::__anon71f738720902

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 1772 · function

```
UInterchangeManager::ImportInternal::__anon71f738720902()
```

Лямбда AST · строки 1772–1779

```
1771 Захват лямбды — [&bImportScene, &SourceData]
1773 Объявляет — FString AssetpackageName = FPaths::GetBaseFilename(SourceData->GetFilename());
1774 Если (bImportScene)
1776   Записывает в AssetpackageName значение TEXT("SceneImport_") + AssetpackageName
1778 Возвращает AssetpackageName
```

<a id="sym-1448297"></a>

## UInterchangeManager::ImportInternal::__anon71f738720a02

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 1889 · function

```
UInterchangeManager::ImportInternal::__anon71f738720a02(const FString& NodeUid, UInterchangeFactoryBaseNode* FactoryNode)
```

Лямбда AST · строки 1889–1901

```
1888 Захват лямбды — [&SubPath, &AssetObjectPath]
1890 Если (SubPath.IsEmpty())
1892   Объявляет — FSoftObjectPath ObjectPath;
1893   Если (FactoryNode->GetCustomReferenceObject(ObjectPath))
1895     Если (ObjectPath == AssetObjectPath)
1897       Вызывает FactoryNode->GetCustomSubPath(SubPath)
```

<a id="sym-1448298"></a>

## UInterchangeManager::ImportInternal::__anon71f738720b02

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2007 · function

```
UInterchangeManager::ImportInternal::__anon71f738720b02(UInterchangePipelineBase* Pipeline)
```

Лямбда AST · строки 2007–2024

```
2006 Захват лямбды — [bIsReimport, bImportScene, &TaskData, BaseNodeContainer, &ContentBasePath]
2008 Объявляет — EInterchangePipelineContext Context;
2009 Если (bIsReimport)
2011   Записывает в Context значение bImportScene ? EInterchangePipelineContext::SceneReimport : EInterchangePipelineContext::AssetReimport
2013 Иначе
2015   Записывает в Context значение bImportScene ? EInterchangePipelineContext::SceneImport : EInterchangePipelineContext::AssetImport
2017 Записывает в Pipeline->ContentImportPath значение ContentBasePath
2018 Объявляет — FInterchangePipelineContextParams ContextParams;
2019 Записывает в ContextParams.ContextType значение Context
2020 Записывает в ContextParams.ReimportAsset значение TaskData.ReimportObject
2021 Записывает в ContextParams.BaseNodeContainer значение BaseNodeContainer
2022 Вызывает Pipeline->AdjustSettingsForContext(ContextParams)
2023 Записывает в Pipeline->DestinationName значение TaskData.DestinationName
```

<a id="sym-1448299"></a>

## UInterchangeManager::ImportInternal::__anon71f738720c02

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2204 · function

```
UInterchangeManager::ImportInternal::__anon71f738720c02(TArray<UInterchangePipelineBase*>& ToDuplicatePipelines)
```

Лямбда AST · строки 2204–2214

```
2203 Захват лямбды — [this, &AsyncTranslator]
2205 Объявляет — TArray<UInterchangePipelineBase*>& PipelineList = ImportAllWithSamePipelines.FindOrAdd(AsyncTranslator->GetClass());
2206 Перебор — for (const UInterchangePipelineBase* Pipeline : ToDuplicatePipelines)
2208   Если (UInterchangePipelineBase* DupPipeline = DuplicateObject<UInterchangePipelineBase>(Pipeline, GetTransientPackage()))
2210     Вызывает DupPipeline->SetInternalFlags(EInternalObjectFlags::Async)
2211     Вызывает PipelineList.Add(DupPipeline)
```

<a id="sym-1448300"></a>

## UInterchangeManager::ImportInternal::__anon71f738720d02

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2236 · function

```
UInterchangeManager::ImportInternal::__anon71f738720d02(const FInterchangeStackInfo& StackInfo)
```

Лямбда AST · строки 2236–2238

```
2235 Захват лямбды — [ClosurePipelineStackName]
2237 Возвращает StackInfo.StackName == ClosurePipelineStackName
```

<a id="sym-1448301"></a>

## UInterchangeManager::ImportInternal::__anon71f738720e02

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2266 · function

```
UInterchangeManager::ImportInternal::__anon71f738720e02(const FInterchangeStackInfo& StackInfo)
```

Лямбда AST · строки 2266–2268

```
2265 Захват лямбды — [DefaultStackName]
2267 Возвращает StackInfo.StackName == DefaultStackName
```

<a id="sym-1448302"></a>

## UInterchangeManager::SetAnalyticsHandlerClass

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2387 · function

```
void UInterchangeManager::SetAnalyticsHandlerClass(const TSoftClassPtr<UInterchangeAnalyticsHandlerBase> & InAnalyticsHandlerClass)
```

Выполняет присваивание AnalyticsHandlerClass из InAnalyticsHandlerClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2387–2390

```
2389 Записывает в AnalyticsHandlerClass значение InAnalyticsHandlerClass
```

<a id="sym-1448303"></a>

## UInterchangeManager::CreateAnalyticsHandler

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2392 · function

```
TStrongObjectPtr<UInterchangeAnalyticsHandlerBase> UInterchangeManager::CreateAnalyticsHandler(const FString & ImportFilePath)
```

AST · строки 2392–2408

```
2394 Объявляет — TStrongObjectPtr<UInterchangeAnalyticsHandlerBase> AnalyticsHandler = nullptr;
2395 Если (!AnalyticsHandlerClass.IsNull())
2397   Если (UClass* LoadedAnalyticsHandlerClass = AnalyticsHandlerClass.LoadSynchronous())
2399     Если (UInterchangeAnalyticsHandlerBase* AnalyticsHandlerBase = NewObject<UInterchangeAnalyticsHandlerBase>(GetTransientPackage(), LoadedAnalyticsHandlerClass, NAME_None, RF_NoFlags))
2401       Записывает в AnalyticsHandler значение TStrongObjectPtr<UInterchangeAnalyticsHandlerBase>(AnalyticsHandlerBase)
2402       Вызывает AnalyticsHandler->SetGUID(FGuid::NewDeterministicGuid(ImportFilePath, static_cast<uint64>(FDateTime::UtcNow().GetTicks())))
2407 Возвращает AnalyticsHandler
```

<a id="sym-1448304"></a>

## UInterchangeManager::SetEditorUtilities

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2410 · function

```
void UInterchangeManager::SetEditorUtilities(UClass * EditorUtilitiesClass)
```

AST · строки 2410–2419

```
2413 Если (UInterchangeEditorUtilitiesBase* NewEditorUtilities = NewObject<UInterchangeEditorUtilitiesBase>(GetTransientPackage(), EditorUtilitiesClass, NAME_None))
2416   Вызывает EditorUtilities.Reset()
2417   Записывает в EditorUtilities значение TStrongObjectPtr<UInterchangeEditorUtilitiesBase>(NewEditorUtilities)
```

<a id="sym-1448305"></a>

## UInterchangeManager::GetEditorUtilities

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2421 · function

```
UInterchangeEditorUtilitiesBase * UInterchangeManager::GetEditorUtilities() const
```

Возвращает результат EditorUtilities.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2421–2424

```
2423 Возвращает EditorUtilities.Get()
```

<a id="sym-1448306"></a>

## UInterchangeManager::CanUseTranslator

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2426 · function

```
bool UInterchangeManager::CanUseTranslator(UInterchangeTranslatorBase * Translator) const
```

AST · строки 2426–2438

```
2428 Объявляет — bool bCanTranslate = true;
2429 Если (!Translator->IsThreadSafe())
2431   Объявляет — const bool* NonParallelTranslatorLock = NonParallelTranslatorLocks.Find(Translator->GetClass());
2432   Если (NonParallelTranslatorLock && *NonParallelTranslatorLock)
2434     Записывает в bCanTranslate значение false
2437 Возвращает bCanTranslate
```

<a id="sym-1448307"></a>

## UInterchangeManager::IsObjectBeingImported

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2440 · function

```
bool UInterchangeManager::IsObjectBeingImported(UObject * Object) const
```

AST с фрагментами · строки 2440–2458

```
2442 Если (!ensure(IsInGameThread()))
2444   Возвращает false
2446 Объявляет — FScopeLock Lock(&ImportTasksLock);
2447 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
2455 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return false;
```

<a id="sym-1448308"></a>

## UInterchangeManager::EnqueuePostImportTask

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2460 · function

```
bool UInterchangeManager::EnqueuePostImportTask(TSharedPtr<FInterchangePostImportTask> PostImportTask)
```

AST · строки 2460–2501

```
2463 Если (!ensure(IsInGameThread()))
2465   Возвращает false
2468 Вызывает QueuedPostImportTasks.Enqueue(PostImportTask)
2470 Если (!QueuedPostImportTasksTickerHandle.IsValid())
2472   Записывает в QueuedPostImportTasksTickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this](float DeltaTime) { check(IsInGameThread()); while (!QueuedPostImportTasks.IsEmpty()) { //Wait next frame if we are importing assets or scenes if (!QueuedTasks.IsEmpty() || GetImportTaskCount() > 0) { break; } TSharedPtr<FInterchangePostImportTask> PostImportTask; if (QueuedPostImportTasks.Dequeue(PostImportTask)) { if (PostImportTask) { PostImportTask->Execute(); } } } if (QueuedPostImportTasks.IsEmpty()) { QueuedPostImportTasksTickerHandle.Reset(); return false; } return true; }))
2500 Возвращает true
```

<a id="sym-1448309"></a>

## UInterchangeManager::EnqueuePostImportTask::__anon71f738720f02

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2473 · function

```
UInterchangeManager::EnqueuePostImportTask::__anon71f738720f02(float DeltaTime)
```

Лямбда AST · строки 2473–2498

```
2472 Захват лямбды — [this]
2474 Вызывает check(IsInGameThread())
2475 Цикл с условием — while (!QueuedPostImportTasks.IsEmpty())
2478   Если (!QueuedTasks.IsEmpty() || GetImportTaskCount() > 0)
2480     Выходит из ближайшего цикла или switch — break;
2482   Объявляет — TSharedPtr<FInterchangePostImportTask> PostImportTask;
2483   Если (QueuedPostImportTasks.Dequeue(PostImportTask))
2485     Если (PostImportTask)
2487       Вызывает PostImportTask->Execute()
2492 Если (QueuedPostImportTasks.IsEmpty())
2494   Вызывает QueuedPostImportTasksTickerHandle.Reset()
2495   Возвращает false
2497 Возвращает true
```

<a id="sym-1448310"></a>

## UInterchangeManager::IsInterchangeImportEnabled

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2503 · function

```
bool UInterchangeManager::IsInterchangeImportEnabled()
```

Возвращает результат CCvarInterchangeImportEnable->GetBool без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2503–2506

```
2505 Возвращает CCvarInterchangeImportEnable->GetBool()
```

<a id="sym-1448311"></a>

## UInterchangeManager::SetInterchangeImportEnabled

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2508 · function

```
void UInterchangeManager::SetInterchangeImportEnabled(bool bEnabled)
```

Передаёт управление CCvarInterchangeImportEnable->Set с аргументами bEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 2508–2511

```
2510 Вызывает CCvarInterchangeImportEnable->Set(bEnabled)
```

<a id="sym-1448312"></a>

## UInterchangeManager::IsImporting

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2513 · function

```
bool UInterchangeManager::IsImporting()
```

Результат определяет оператор > для левого операнда UE::Interchange::Private::StaticHelpers::AsyncHelperCounter и правого операнда 0.

AST · строки 2513–2516

```
2515 Возвращает UE::Interchange::Private::StaticHelpers::AsyncHelperCounter > 0
```

<a id="sym-1448313"></a>

## UInterchangeManager::SanitizeNameInline

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2518 · function

```
void UInterchangeManager::SanitizeNameInline(FString & NameToSanitize,const ESanitizeNameTypeFlags NameType)
```

AST · строки 2518–2560

```
2521 Объявляет — auto SanitizeCharacters = [&NameToSanitize](const TCHAR* InvalidCharacters) { while (*InvalidCharacters) { NameToSanitize.ReplaceCharInline(*InvalidCharacters, TCHAR('_'), ESearchCase::CaseSensitive); ++InvalidCharacters; } };
2532 Объявляет — bool bBroadcastSanitizeName = false;
2533 Если ((NameType & ESanitizeNameTypeFlags::Name) != ESanitizeNameTypeFlags::None)
2535   Вызывает SanitizeCharacters(INVALID_NAME_CHARACTERS)
2536   Записывает в bBroadcastSanitizeName значение true
2539 Если ((NameType & ESanitizeNameTypeFlags::ObjectName) != ESanitizeNameTypeFlags::None)
2541   Вызывает SanitizeCharacters(INVALID_OBJECTNAME_CHARACTERS)
2542   Записывает в bBroadcastSanitizeName значение true
2545 Если ((NameType & ESanitizeNameTypeFlags::ObjectPath) != ESanitizeNameTypeFlags::None)
2547   Вызывает SanitizeCharacters(INVALID_OBJECTPATH_CHARACTERS)
2550 Если ((NameType & ESanitizeNameTypeFlags::LongPackage) != ESanitizeNameTypeFlags::None)
2552   Вызывает SanitizeCharacters(INVALID_LONGPACKAGE_CHARACTERS)
2555 Если (bBroadcastSanitizeName)
2558   Вызывает OnSanitizeName.Broadcast(NameToSanitize, NameType)
```

<a id="sym-1448314"></a>

## UInterchangeManager::SanitizeNameInline::__anon71f738721002

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2522 · function

```
UInterchangeManager::SanitizeNameInline::__anon71f738721002(const TCHAR* InvalidCharacters)
```

Лямбда AST · строки 2522–2528

```
2521 Захват лямбды — [&NameToSanitize]
2523 Цикл с условием — while (*InvalidCharacters)
2525   Вызывает NameToSanitize.ReplaceCharInline(*InvalidCharacters, TCHAR('_'), ESearchCase::CaseSensitive)
2526   Операция — ++InvalidCharacters
```

<a id="sym-1448315"></a>

## UInterchangeManager::ExportAsset

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2563 · function

```
bool UInterchangeManager::ExportAsset(const UObject * Asset,bool bIsAutomated)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2563–2566

```
2565 Возвращает false
```

<a id="sym-1448316"></a>

## UInterchangeManager::ExportScene

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2568 · function

```
bool UInterchangeManager::ExportScene(const UObject * World,bool bIsAutomated)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2568–2571

```
2570 Возвращает false
```

<a id="sym-1448317"></a>

## UInterchangeManager::CreateSourceData

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2573 · function

```
UInterchangeSourceData * UInterchangeManager::CreateSourceData(const FString & InFileName)
```

AST · строки 2573–2581

```
2575 Объявляет — UInterchangeSourceData* SourceDataAsset = NewObject<UInterchangeSourceData>(GetTransientPackage(), NAME_None);
2576 Если (!InFileName.IsEmpty() && SourceDataAsset)
2578   Вызывает SourceDataAsset->SetFilename(InFileName)
2580 Возвращает SourceDataAsset
```

<a id="sym-1448318"></a>

## UInterchangeManager::GetRegisteredFactoryClass

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2583 · function

```
const UClass * UInterchangeManager::GetRegisteredFactoryClass(const UClass * ClassToMake) const
```

AST · строки 2583–2601

```
2585 Объявляет — const UClass* BestClassToMake = nullptr;
2586 Объявляет — const UClass* Result = nullptr;
2588 Перебор — for (const auto& Kvp : RegisteredFactoryClasses)
2590   Если (ClassToMake->IsChildOf(Kvp.Key))
2593     Если (BestClassToMake == nullptr || Kvp.Key->IsChildOf(BestClassToMake))
2595       Записывает в BestClassToMake значение Kvp.Key.Get()
2596       Записывает в Result значение Kvp.Value.Get()
2600 Возвращает Result
```

<a id="sym-1448319"></a>

## UInterchangeManager::InitAsyncHelper

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2603 · function

```
void UInterchangeManager::InitAsyncHelper(TSharedRef<UE::Interchange::FImportAsyncHelper,ESPMode::ThreadSafe> & AsyncHelper,const UE::Interchange::FImportAsyncHelperData & Data,const FImportAssetParameters & ImportAssetParameters)
```

AST · строки 2603–2625

```
2606 Записывает в AsyncHelper->TaskData значение Data
2608 Записывает в AsyncHelper->AssetImportResult->OnObjectDone значение ImportAssetParameters.OnAssetDone
2609 Записывает в AsyncHelper->AssetImportResult->OnObjectDoneNative значение ImportAssetParameters.OnAssetDoneNative
2610 Записывает в AsyncHelper->AssetImportResult->OnImportDone значение ImportAssetParameters.OnAssetsImportDone
2611 Записывает в AsyncHelper->AssetImportResult->OnImportDoneNative значение ImportAssetParameters.OnAssetsImportDoneNative
2612 Вызывает AsyncHelper->AssetImportResult->SetAsyncHelper(AsyncHelper)
2614 Записывает в AsyncHelper->SceneImportResult->OnObjectDone значение ImportAssetParameters.OnSceneObjectDone
2615 Записывает в AsyncHelper->SceneImportResult->OnObjectDoneNative значение ImportAssetParameters.OnSceneObjectDoneNative
2616 Записывает в AsyncHelper->SceneImportResult->OnImportDone значение ImportAssetParameters.OnSceneImportDone
2617 Записывает в AsyncHelper->SceneImportResult->OnImportDoneNative значение ImportAssetParameters.OnSceneImportDoneNative
2618 Вызывает AsyncHelper->SceneImportResult->SetAsyncHelper(AsyncHelper)
2620 Вызывает AsyncHelper->AssetImportResult->SetInProgress()
2622 Записывает в AsyncHelper->bRuntimeOrPIE значение GetEditorUtilities() ? GetEditorUtilities()->IsRuntimeOrPIE() : false
2624 Записывает в AsyncHelper->TaskExecuteStarted значение FPlatformTime::Seconds()
```

<a id="sym-1448320"></a>

## UInterchangeManager::ReleaseAsyncHelper

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2627 · function

```
void UInterchangeManager::ReleaseAsyncHelper(TWeakPtr<UE::Interchange::FImportAsyncHelper,ESPMode::ThreadSafe> AsyncHelper)
```

AST · строки 2627–2763

```
2629 Объявляет — using namespace UE::Interchange;
2631 Вызывает check(AsyncHelper.IsValid())
2635 Объявляет — const bool bLogWarningsAndErrors = !GIsAutomationTesting;
2637 Объявляет — double ImportTimeDelta;
2638 Объявляет — int32 ResultCount = 0;
2639 Объявляет — bool bSucceeded = false;
2641 Объявляет — TSharedPtr<FImportAsyncHelper> AsyncHelperPtr = AsyncHelper.Pin();
2643 Записывает в ImportTimeDelta значение FPlatformTime::Seconds() - AsyncHelperPtr->TaskExecuteStarted
2646 Если (AsyncHelperPtr->Translators.IsValidIndex(0))
2648   Если (bool* bTranslatorLock = NonParallelTranslatorLocks.Find(AsyncHelperPtr->Translators[0]->GetClass()))
2650     Записывает в *bTranslatorLock значение false
2654 Объявляет — auto ForEachResult = [&bSucceeded, &ResultCount, bLogWarningsAndErrors](TArray<UInterchangeResult*>&& Results) { if (!bSucceeded || bLogWarningsAndErrors) { ResultCount += Results.Num(); for (UInterchangeResult* Result : Results) { if (!Result) { continue; } if (Result->GetResultType() == EInterchangeResultType::Success) { bSucceeded = true; } else if (bLogWarningsAndErrors) { switch (Result->GetResultType()) { case EInterchangeResultType::Warning: UE_LOGF(LogInterchangeEngine, Warning, "%ls", *Result->GetMessageLogText().ToString()); break; case EInterchangeResultType::Error: UE_LOGF(LogInterchangeEngine, Error, "%ls", *Result->GetMessageLogText().ToString()); break; } } } } };
2686 Вызывает ForEachResult(AsyncHelperPtr->AssetImportResult->GetResults()->GetResults())
2687 Вызывает ForEachResult(AsyncHelperPtr->SceneImportResult->GetResults()->GetResults())
2690 Вызывает RemoveImportTask(AsyncHelper.Pin())
2693 Объявляет — TSharedPtr<UE::Interchange::FImportAsyncHelper, ESPMode::ThreadSafe> AsyncHelperSharedPtr = AsyncHelper.Pin();
2694 Если (AsyncHelperSharedPtr.IsValid() && !AsyncHelperSharedPtr->bCancel)
2696   Вызывает UE_LOGF(LogInterchangeEngine, Warning, "Interchange AsyncHelper resource not released properly.")
2700 Объявляет — const int32 ImportTaskNumber = GetImportTaskCount() + QueueTaskCount;
2702 Если (ImportTaskNumber == 0)
2704   Вызывает SetActiveMode(false)
2706   Если (Notification.IsValid())
2708     Объявляет — FText TitleText;
2709     Объявляет — FText ProgressText = FText::GetEmpty();
2710     Если (bImportCanceled)
2712       Записывает в TitleText значение NSLOCTEXT("Interchange", "Asynchronous_import_canceled", "Import Canceled")
2713       Записывает в bSucceeded значение true
2714       Вызывает Notification->SetProgressText(NSLOCTEXT("Interchange", "Asynchronous_operation_cancelled", "Operation was cancelled by user."))
2716     Иначе
2718       Если (ResultCount == 0)
2720         Вызывает UE_LOGF(LogInterchangeEngine, Warning, "Import Done but no data imported")
2721         Записывает в ProgressText значение NSLOCTEXT("Interchange", "Asynchronous_import_progress", "No Data Imported")
2722         Записывает в TitleText значение NSLOCTEXT("Interchange", "Asynchronous_import_empty_results", "Import Done")
2723         Записывает в bSucceeded значение true
2725       Иначе
2725         Если (bSucceeded)
2727           Объявляет — FString ImportDoneText = TEXT("Import Done in ") + FString::SanitizeFloat(ImportTimeDelta) + TEXT(" seconds.");
2728           Вызывает UE_LOGF(LogInterchangeEngine, Display, "%ls", *ImportDoneText)
2730           Записывает в TitleText значение NSLOCTEXT("Interchange", "Asynchronous_import_end", "Import Done")
2732         Иначе
2734           Записывает в TitleText значение NSLOCTEXT("Interchange", "Asynchronous_import_failed", "Import Failed")
2737       Вызывает Notification->SetProgressText(NSLOCTEXT("Interchange", "Asynchronous_operation_completed", "Operation Completed."))
2740     Вызывает Notification->SetComplete(TitleText, ProgressText, bSucceeded)
2741     Записывает в Notification значение nullptr
2745   Перебор — for (TPair<UClass*, TArray<UInterchangePipelineBase*>>& ImportAllWithSamePipelinesPair : ImportAllWithSamePipelines)
2747     Перебор — for (UInterchangePipelineBase* Pipeline : ImportAllWithSamePipelinesPair.Value)
2749       Вызывает Pipeline->ClearInternalFlags(EInternalObjectFlags::Async)
2752   Вызывает ImportAllWithSamePipelines.Empty()
2754   Записывает в bImportCanceled значение false
2756 Иначе
2756   Если (Notification.IsValid())
2758     Вызывает Notification->SetProgressText(FText::Format(NSLOCTEXT("Interchange", "Asynchronous_pending_import_tasks", "Importing ({0})"), ImportTaskNumber))
2762 Вызывает StartQueuedTasks()
```

<a id="sym-1448321"></a>

## UInterchangeManager::ReleaseAsyncHelper::__anon71f738721102

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2655 · function

```
UInterchangeManager::ReleaseAsyncHelper::__anon71f738721102(TArray<UInterchangeResult*>&& Results)
```

Лямбда AST · строки 2655–2684

```
2654 Захват лямбды — [&bSucceeded, &ResultCount, bLogWarningsAndErrors]
2656 Если (!bSucceeded || bLogWarningsAndErrors)
2658   Обновляет ResultCount операцией += с Results.Num()
2659   Перебор — for (UInterchangeResult* Result : Results)
2661     Если (!Result)
2663       Переходит к следующей итерации — continue;
2666     Если (Result->GetResultType() == EInterchangeResultType::Success)
2668       Записывает в bSucceeded значение true
2670     Иначе
2670       Если (bLogWarningsAndErrors)
2672         Выбор ветви — switch (Result->GetResultType())
2674           Ветка EInterchangeResultType::Warning
2675             Вызывает UE_LOGF(LogInterchangeEngine, Warning, "%ls", *Result->GetMessageLogText().ToString())
2676             Выходит из ближайшего цикла или switch — break;
2677           Ветка EInterchangeResultType::Error
2678             Вызывает UE_LOGF(LogInterchangeEngine, Error, "%ls", *Result->GetMessageLogText().ToString())
2679             Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1448322"></a>

## UInterchangeManager::GetAsyncHelper

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2765 · function

```
TSharedPtr<UE::Interchange::FImportAsyncHelper,ESPMode::ThreadSafe> UInterchangeManager::GetAsyncHelper(int32 UniqueId)
```

AST с фрагментами · строки 2765–2778

```
2767 Объявляет — FScopeLock Lock(&ImportTasksLock);
2768 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
2776 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return nullptr;
```

<a id="sym-1448323"></a>

## UInterchangeManager::GetTranslatorForSourceData

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2780 · function

```
UInterchangeTranslatorBase * UInterchangeManager::GetTranslatorForSourceData(const UInterchangeSourceData * SourceData) const
```

AST · строки 2780–2793

```
2783 Перебор — for (const UClass* TranslatorClass : RegisteredTranslatorsClass)
2785   Если (TranslatorClass->GetDefaultObject<UInterchangeTranslatorBase>()->CanImportSourceData(SourceData))
2787     Объявляет — UInterchangeTranslatorBase* SourceDataTranslator = NewObject<UInterchangeTranslatorBase>(GetTransientPackage(), TranslatorClass, NAME_None);
2788     Записывает в SourceDataTranslator->SourceData значение SourceData
2789     Возвращает SourceDataTranslator
2792 Возвращает nullptr
```

<a id="sym-1448324"></a>

## UInterchangeManager::IsInterchangeActive

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2795 · function

```
bool UInterchangeManager::IsInterchangeActive()
```

AST · строки 2795–2798

```
2797 Возвращает bIsActive
```

<a id="sym-1448325"></a>

## UInterchangeManager::WarnIfInterchangeIsActive

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2800 · function

```
bool UInterchangeManager::WarnIfInterchangeIsActive()
```

AST · строки 2800–2815

```
2802 Если (!bIsActive)
2804   Возвращает false
2807 Объявляет — FNotificationInfo Info(NSLOCTEXT("InterchangeManager", "WarnCannotProceed", "An import process is currently underway. Please cancel it to proceed."));
2808 Записывает в Info.ExpireDuration значение 5.0f
2809 Объявляет — TSharedPtr<SNotificationItem> WarnNotification = FSlateNotificationManager::Get().AddNotification(Info);
2810 Если (WarnNotification.IsValid())
2812   Вызывает WarnNotification->SetCompletionState(SNotificationItem::CS_Fail)
2814 Возвращает true
```

<a id="sym-1448326"></a>

## UInterchangeManager::GetAssetImportData

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2817 · function

```
UInterchangeAssetImportData * UInterchangeManager::GetAssetImportData(UObject * Asset) const
```

Возвращает результат UInterchangeAssetImportData::GetFromObject с аргументами Asset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2817–2820

```
2819 Возвращает UInterchangeAssetImportData::GetFromObject(Asset)
```

<a id="sym-1448327"></a>

## UInterchangeManager::CanTranslateSourceDataWithPayloadInterface

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2822 · function

```
bool UInterchangeManager::CanTranslateSourceDataWithPayloadInterface(const UInterchangeSourceData * SourceData,const UClass * PayloadInterfaceClass) const
```

AST · строки 2822–2829

```
2824 Если (GetTranslatorSupportingPayloadInterfaceForSourceData(SourceData, PayloadInterfaceClass))
2826   Возвращает true
2828 Возвращает false
```

<a id="sym-1448328"></a>

## UInterchangeManager::GetTranslatorSupportingPayloadInterfaceForSourceData

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2831 · function

```
UInterchangeTranslatorBase * UInterchangeManager::GetTranslatorSupportingPayloadInterfaceForSourceData(const UInterchangeSourceData * SourceData,const UClass * PayloadInterfaceClass) const
```

AST · строки 2831–2845

```
2834 Перебор — for (const UClass* TranslatorClass : RegisteredTranslatorsClass)
2836   Если (TranslatorClass->ImplementsInterface(PayloadInterfaceClass) && TranslatorClass->GetDefaultObject<UInterchangeTranslatorBase>()->CanImportSourceData(SourceData))
2839     Объявляет — UInterchangeTranslatorBase* SourceDataTranslator = NewObject<UInterchangeTranslatorBase>(GetTransientPackage(), TranslatorClass, NAME_None);
2840     Записывает в SourceDataTranslator->SourceData значение SourceData
2841     Возвращает SourceDataTranslator
2844 Возвращает nullptr
```

<a id="sym-1448329"></a>

## UInterchangeManager::IsAttended

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2847 · function

```
bool UInterchangeManager::IsAttended()
```

AST · строки 2847–2858

```
2849 Если (FApp::IsGame())
2851   Возвращает false
2853 Если (FApp::IsUnattended())
2855   Возвращает false
2857 Возвращает true
```

<a id="sym-1448330"></a>

## UInterchangeManager::FindPipelineCandidate

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2862 · function

```
void UInterchangeManager::FindPipelineCandidate(TArray<UClass * > & PipelineCandidates)
```

AST · строки 2862–2938

```
2865 Цикл — for (TObjectIterator< UClass > ClassIt; ClassIt; ++ClassIt)
2867   Объявляет — UClass* Class = *ClassIt;
2869   Если (Class->HasAnyClassFlags(CLASS_Deprecated | CLASS_NewerVersionExists))
2871     Переходит к следующей итерации — continue;
2875   Если (Class == UInterchangePipelineBase::StaticClass() || !Class->IsChildOf(UInterchangePipelineBase::StaticClass()))
2877     Переходит к следующей итерации — continue;
2881   Вызывает PipelineCandidates.AddUnique(Class)
2886 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked< FAssetRegistryModule >(FName("AssetRegistry"));
2887 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
2889 Объявляет — TArray< FString > ContentPaths;
2890 Вызывает ContentPaths.Add(TEXT("/Game"))
2892 Вызывает AssetRegistry.ScanPathsSynchronous(ContentPaths)
2896 Объявляет — TSet< FTopLevelAssetPath > DerivedNames;
2898 Объявляет — FTopLevelAssetPath BaseClassName = UInterchangePipelineBase::StaticClass()->GetClassPathName();
2899 Объявляет — TSet< FTopLevelAssetPath > Excluded;
2901 Вызывает AssetRegistry.GetDerivedClassNames({ BaseClassName }, Excluded, DerivedNames)
2905 Объявляет — FARFilter Filter;
2906 Вызывает Filter.ClassPaths.Add(UBlueprint::StaticClass()->GetClassPathName())
2907 Вызывает Filter.ClassPaths.Add(UInterchangePythonPipelineAsset::StaticClass()->GetClassPathName())
2908 Записывает в Filter.bRecursiveClasses значение true
2909 Записывает в Filter.bRecursivePaths значение true
2911 Объявляет — TArray< FAssetData > AssetList;
2912 Вызывает AssetRegistry.GetAssets(Filter, AssetList)
2915 Перебор — for (const FAssetData& Asset : AssetList)
2917   Если (UAssetRegistryHelpers::IsAssetDataBlueprintOfClassSet(Asset, DerivedNames))
2919     Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(Asset.GetAsset());
2921     Если (ensure(Blueprint) && ensure(Blueprint->ParentClass->IsChildOf<UInterchangePipelineBase>()))
2923       Вызывает PipelineCandidates.AddUnique(Blueprint->GeneratedClass)
2926   Иначе
2926     Если (UClass* AssetClass = Asset.GetClass())
2928       Если (AssetClass->IsChildOf<UInterchangePythonPipelineAsset>())
2930         Объявляет — UInterchangePythonPipelineAsset* PythonPipeline = Cast<UInterchangePythonPipelineAsset>(Asset.GetAsset());
2931         Если (PythonPipeline && PythonPipeline->PythonClass.Get()->IsChildOf<UInterchangePipelineBase>())
2933           Вызывает PipelineCandidates.AddUnique(PythonPipeline->GetClass())
```

<a id="sym-1448331"></a>

## UInterchangeManager::CancelAllTasks

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2940 · function

```
void UInterchangeManager::CancelAllTasks()
```

AST · строки 2940–2978

```
2942 Вызывает check(IsInGameThread())
2946 Объявляет — constexpr bool bCancelAllTasks = true;
2947 Вызывает StartQueuedTasks(bCancelAllTasks)
2951 Объявляет — FScopeLock Lock(&ImportTasksLock);
2952 Объявляет — int32 ImportTaskCount = GetImportTaskCount();
2953 Цикл — for (int32 TaskIndex = 0; TaskIndex < ImportTaskCount; ++TaskIndex)
2955   Объявляет — TSharedPtr<UE::Interchange::FImportAsyncHelper, ESPMode::ThreadSafe> AsyncHelper = GetImportTaskForIndex(TaskIndex);
2956   Если (AsyncHelper.IsValid())
2958     Вызывает AsyncHelper->InitCancel()
2962 Перебор — for (TPair<UClass*, TArray<FQueuedTaskData>>& ClassAndTasks : NonParallelTranslatorQueueTasks)
2965   Если (ClassAndTasks.Value.IsEmpty())
2967     Переходит к следующей итерации — continue;
2970   Объявляет — FQueuedTaskData QueuedTaskData = ClassAndTasks.Value[0];
2971   Если (QueuedTaskData.AsyncHelper.IsValid())
2973     Вызывает QueuedTaskData.AsyncHelper->InitCancel()
2976 Записывает в bImportCanceled значение true
```

<a id="sym-1448332"></a>

## UInterchangeManager::WaitUntilAllTasksDone

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 2980 · function

```
void UInterchangeManager::WaitUntilAllTasksDone(bool bCancel)
```

AST · строки 2980–3003

```
2982 Вызывает check(IsInGameThread())
2983 Если (bCancel)
2986   Вызывает CancelAllTasks()
2989 Цикл с условием — while (GetImportTaskCount())
2991   Объявляет — TSharedPtr<UE::Interchange::FImportAsyncHelper, ESPMode::ThreadSafe> AsyncHelper = GetImportTaskForIndex(0);
2992   Если (AsyncHelper.IsValid())
2994     Объявляет — TWeakPtr<UE::Interchange::FImportAsyncHelper, ESPMode::ThreadSafe> WeakAsyncHelper = AsyncHelper;
2995     Объявляет — TArray<uint64> TasksToComplete = AsyncHelper->GetCompletionTaskGraphEvent();
2997     Записывает в AsyncHelper значение nullptr
2998     Вызывает UE::Interchange::FInterchangeTaskSystem::Get().WaitUntilTasksComplete(TasksToComplete)
3000     Вызывает ensure(!WeakAsyncHelper.IsValid())
```

<a id="sym-1448333"></a>

## UInterchangeManager::SetActiveMode

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 3005 · function

```
void UInterchangeManager::SetActiveMode(bool IsActive)
```

AST · строки 3005–3030

```
3007 Если (bIsActive == IsActive)
3009   Завершает вызов без значения
3012 Записывает в bIsActive значение IsActive
3013 Если (bIsActive)
3015   Вызывает ensure(!NotificationTickHandle.IsValid())
3016   Записывает в NotificationTickHandle значение FTSTicker::GetCoreTicker().AddTicker(TEXT("InterchangeManagerTickHandle"), 0.1f, [this](float) { if (Notification.IsValid() && Notification->GetPromptAction() == EAsyncTaskNotificationPromptAction::Cancel) { CancelAllTasks(); } return true; })
3025 Иначе
3027   Вызывает FTSTicker::RemoveTicker(NotificationTickHandle)
3028   Вызывает NotificationTickHandle.Reset()
```

<a id="sym-1448334"></a>

## UInterchangeManager::SetActiveMode::__anon71f738721202

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 3017 · function

```
UInterchangeManager::SetActiveMode::__anon71f738721202(float)
```

Лямбда AST · строки 3017–3023

```
3016 Захват лямбды — [this]
3018 Если (Notification.IsValid() && Notification->GetPromptAction() == EAsyncTaskNotificationPromptAction::Cancel)
3020   Вызывает CancelAllTasks()
3022 Возвращает true
```

<a id="sym-1448335"></a>

## UInterchangeManager::SetReplaceExistingAlldialogAnswer

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 3032 · function

```
void UInterchangeManager::SetReplaceExistingAlldialogAnswer(bool bReplaceExistingAllDialogAnswer)
```

AST · строки 3032–3035

```
3034 Записывает в UE::Interchange::Private::StaticHelpers::bReplaceExistingAllDialogAnswer значение bReplaceExistingAllDialogAnswer ? 1 : 0
```

<a id="sym-1448336"></a>

## UInterchangeManager::ResetReplaceExistingAlldialogAnswerSet

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 3037 · function

```
void UInterchangeManager::ResetReplaceExistingAlldialogAnswerSet()
```

Выполняет присваивание UE::Interchange::Private::StaticHelpers::bReplaceExistingAllDialogAnswer из -1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3037–3040

```
3039 Записывает в UE::Interchange::Private::StaticHelpers::bReplaceExistingAllDialogAnswer значение -1
```

<a id="sym-1448337"></a>

## UInterchangeManager::GetReplaceExistingAlldialogAnswer

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 3042 · function

```
TOptional<bool> UInterchangeManager::GetReplaceExistingAlldialogAnswer()
```

AST · строки 3042–3050

```
3044 Объявляет — TOptional<bool> Result;
3045 Если (UE::Interchange::Private::StaticHelpers::bReplaceExistingAllDialogAnswer != -1)
3047   Записывает в Result значение (UE::Interchange::Private::StaticHelpers::bReplaceExistingAllDialogAnswer == 1)
3049 Возвращает Result
```

<a id="sym-1448338"></a>

## UInterchangeManager::GetImportTaskCount

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 3052 · function

```
int32 UInterchangeManager::GetImportTaskCount() const
```

AST с фрагментами · строки 3052–3058

```
3054 Объявляет — FScopeLock Lock(&ImportTasksLock);
3055 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ImportTasks.Num();
3057 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1448339"></a>

## UInterchangeManager::GetImportTaskForIndex

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 3060 · function

```
TSharedPtr<UE::Interchange::FImportAsyncHelper,ESPMode::ThreadSafe> UInterchangeManager::GetImportTaskForIndex(int32 Index) const
```

AST с фрагментами · строки 3060–3070

```
3062 Объявляет — FScopeLock Lock(&ImportTasksLock);
3063 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (ImportTasks.IsValidIndex(Index))
3066 Возвращает ImportTasks[Index]
3068 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return nullptr;
```

<a id="sym-1448340"></a>

## UInterchangeManager::GetImportTaskForAsyncHelperUniqueId

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 3072 · function

```
TSharedPtr<UE::Interchange::FImportAsyncHelper,ESPMode::ThreadSafe> UInterchangeManager::GetImportTaskForAsyncHelperUniqueId(int32 AsyncHelperUniqueId) const
```

AST с фрагментами · строки 3072–3085

```
3074 Объявляет — FScopeLock Lock(&ImportTasksLock);
3075 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
3083 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return nullptr;
```

<a id="sym-1448341"></a>

## UInterchangeManager::AddImportTask

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 3087 · function

```
int32 UInterchangeManager::AddImportTask(TSharedPtr<UE::Interchange::FImportAsyncHelper,ESPMode::ThreadSafe> ImportTask)
```

AST с фрагментами · строки 3087–3097

```
3089 Если (!ImportTask.IsValid())
3091   Возвращает INDEX_NONE
3093 Объявляет — FScopeLock Lock(&ImportTasksLock);
3094 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ImportTasks.Add(ImportTask);
3096 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1448342"></a>

## UInterchangeManager::RemoveImportTask

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 3099 · function

```
void UInterchangeManager::RemoveImportTask(TSharedPtr<UE::Interchange::FImportAsyncHelper,ESPMode::ThreadSafe> ImportTask)
```

AST с фрагментами · строки 3099–3108

```
3101 Объявляет — FScopeLock Lock(&ImportTasksLock);
3102 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (ImportTask.IsValid())
3105 Вызывает ImportTasks.RemoveSingle(ImportTask)
3107 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1448343"></a>

## UInterchangeManager::RemoveImportTask

Source/Runtime/Interchange/Engine/Private/InterchangeManager.cpp, строка 3110 · function

```
void UInterchangeManager::RemoveImportTask(int32 AsyncHelperUniqueId)
```

AST с фрагментами · строки 3110–3128

```
3112 Объявляет — FScopeLock Lock(&ImportTasksLock);
3113 Объявляет — TSharedPtr<UE::Interchange::FImportAsyncHelper, ESPMode::ThreadSafe> ToRemoveAsyncHelper;
3114 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
3123 Если (ToRemoveAsyncHelper.IsValid())
3125   Вызывает ImportTasks.Remove(ToRemoveAsyncHelper)
3127 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1448344"></a>

## UE::Interchange::Private::DeletePathAssets

Source/Runtime/Interchange/Engine/Private/InterchangeMeshUtilities.cpp, строка 40 · function

```
void UE::Interchange::Private::DeletePathAssets(const FString & ImportAssetPath)
```

AST · строки 40–61

```
42 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
44 Объявляет — TArray<FAssetData> AssetsToDelete;
45 Вызывает AssetRegistryModule.Get().GetAssetsByPath(FName(*ImportAssetPath), AssetsToDelete, true)
46 Перебор — for (FAssetData AssetData : AssetsToDelete)
48   Объявляет — UObject* ObjToDelete = AssetData.GetAsset();
49   Если (ObjToDelete)
52     Объявляет — UPackage* Package = ObjToDelete->GetOutermost();
53     Вызывает Package->SetDirtyFlag(false)
55     Вызывает ObjToDelete->ClearFlags(RF_Standalone)
56     Вызывает ObjToDelete->ClearInternalFlags(EInternalObjectFlags::Async)
58     Вызывает ObjToDelete->SetFlags(RF_Transient)
```

<a id="sym-1448345"></a>

## FInterchangeSkeletalMeshAlternateSkinWeightPostImportTask::FInterchangeSkeletalMeshAlternateSkinWeightPostImportTask

Source/Runtime/Interchange/Engine/Private/InterchangeMeshUtilities.cpp, строка 64 · function

```
FInterchangeSkeletalMeshAlternateSkinWeightPostImportTask::FInterchangeSkeletalMeshAlternateSkinWeightPostImportTask(USkeletalMesh * InSkeletalMesh)
```

AST · строки 64–68

```
65 Инициализирует — :SkeletalMesh(InSkeletalMesh)
66 Пустое тело функции.
```

<a id="sym-1448346"></a>

## FInterchangeSkeletalMeshAlternateSkinWeightPostImportTask::Execute

Source/Runtime/Interchange/Engine/Private/InterchangeMeshUtilities.cpp, строка 70 · function

```
void FInterchangeSkeletalMeshAlternateSkinWeightPostImportTask::Execute()
```

AST · строки 70–122

```
72 Ветка препроцессора — #if WITH_EDITOR
74   Если (!ensure(IsInGameThread()))
76     Завершает вызов без значения
80   Если (!SkeletalMesh || !ReimportAlternateSkinWeightDelegate.IsBound() || ReImportAlternateSkinWeightsLods.IsEmpty())
84     Завершает вызов без значения
88   Объявляет — const int32 LodCount = SkeletalMesh->GetLODNum();
89   Объявляет — float ProgressCount = LodCount + 0.1f;
91   Объявляет — FScopedSlowTask Progress(ProgressCount, NSLOCTEXT("UInterchangeSkeletalMeshPostImportTask", "SkeletalMeshPostImportTaskGameThread", "Executing Skeletal Mesh Post Import Tasks..."));
92   Вызывает Progress.MakeDialog()
95   Объявляет — FScopedSkeletalMeshPostEditChange ScopePostEditChange(SkeletalMesh);
98   Объявляет — FEvent* LockEvent = SkeletalMesh->LockPropertiesUntil();
99   Объявляет — FSkinnedAssetAsyncBuildScope AsyncBuildScope(SkeletalMesh);
102   Вызывает Progress.EnterProgressFrame(0.1f)
105   Цикл — for (int32 LodIndex = 0; LodIndex < LodCount; ++LodIndex)
107     Если (ReImportAlternateSkinWeightsLods.Contains(LodIndex))
111       Вызывает ReimportAlternateSkinWeightDelegate.Execute(SkeletalMesh, LodIndex)
113     Вызывает Progress.EnterProgressFrame(1.0f)
117   Вызывает LockEvent->Trigger()
```

<a id="sym-1448347"></a>

## FInterchangeSkeletalMeshAlternateSkinWeightPostImportTask::AddLodToReimportAlternate

Source/Runtime/Interchange/Engine/Private/InterchangeMeshUtilities.cpp, строка 126 · function

```
bool FInterchangeSkeletalMeshAlternateSkinWeightPostImportTask::AddLodToReimportAlternate(int32 LodToAdd)
```

AST · строки 126–134

```
128 Если (!SkeletalMesh || !SkeletalMesh->IsValidLODIndex(LodToAdd))
130   Возвращает false
132 Вызывает ReImportAlternateSkinWeightsLods.AddUnique(LodToAdd)
133 Возвращает true
```

<a id="sym-1448348"></a>

## UInterchangeMeshUtilities::ShowMeshFilePicker

Source/Runtime/Interchange/Engine/Private/InterchangeMeshUtilities.cpp, строка 136 · function

```
bool UInterchangeMeshUtilities::ShowMeshFilePicker(FString & OutFilename,const FText & Title)
```

AST · строки 136–170

```
140 Объявляет — const UInterchangeProjectSettings* InterchangeProjectSettings = GetDefault<UInterchangeProjectSettings>();
141 Объявляет — UInterchangeFilePickerBase* FilePicker = nullptr;
144 Ветка препроцессора — #if WITH_EDITORONLY_DATA
145   Объявляет — TSoftClassPtr <UInterchangeFilePickerBase> FilePickerClass = InterchangeProjectSettings->FilePickerClass;
146   Если (FilePickerClass.IsValid())
148     Объявляет — UClass* FilePickerClassLoaded = FilePickerClass.LoadSynchronous();
149     Если (FilePickerClassLoaded)
151       Записывает в FilePicker значение NewObject<UInterchangeFilePickerBase>(GetTransientPackage(), FilePickerClassLoaded, NAME_None, RF_NoFlags)
155 Если (FilePicker)
157   Объявляет — FInterchangeFilePickerParameters Parameters;
158   Записывает в Parameters.bAllowMultipleFiles значение false
159   Записывает в Parameters.Title значение Title
160   Записывает в Parameters.bShowAllFactoriesExtension значение false
161   Объявляет — TArray<FString> Filenames;
162   Объявляет — bool bFilePickerResult = FilePicker->ScriptedFilePickerForTranslatorAssetType(EInterchangeTranslatorAssetType::Meshes, Parameters, Filenames);
163   Если (bFilePickerResult && Filenames.Num() > 0)
165     Записывает в OutFilename значение Filenames[0]
166     Возвращает FPaths::FileExists(OutFilename)
169 Возвращает false
```

<a id="sym-1448349"></a>

## UInterchangeMeshUtilities::ImportCustomLod

Source/Runtime/Interchange/Engine/Private/InterchangeMeshUtilities.cpp, строка 172 · function

```
TFuture<bool> UInterchangeMeshUtilities::ImportCustomLod(UObject * MeshObject,const int32 LodIndex,const UInterchangeSourceData * SourceData,bool bAsync)
```

AST · строки 172–177

```
174 Объявляет — TSharedPtr<TPromise<bool>> Promise = MakeShared<TPromise<bool>>();
176 Возвращает InternalImportCustomLod(Promise, MeshObject, LodIndex, SourceData, bAsync)
```

<a id="sym-1448350"></a>

## UInterchangeMeshUtilities::InternalImportCustomLod

Source/Runtime/Interchange/Engine/Private/InterchangeMeshUtilities.cpp, строка 179 · function

```
TFuture<bool> UInterchangeMeshUtilities::InternalImportCustomLod(TSharedPtr<TPromise<bool>> Promise,UObject * MeshObject,const int32 LodIndex,const UInterchangeSourceData * SourceData,bool bAsync)
```

AST · строки 179–348

```
181 Ветка препроцессора — #if WITH_EDITOR
182   Объявляет — UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager();
184   Объявляет — UInterchangeAssetImportData* InterchangeAssetImportData = nullptr;
185   Объявляет — USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(MeshObject);
186   Объявляет — UStaticMesh* StaticMesh = Cast<UStaticMesh>(MeshObject);
187   Объявляет — EInterchangePipelineContext ImportType = EInterchangePipelineContext::AssetCustomLODImport;
188   Объявляет — bool bInvalidLodIndex = false;
189   Объявляет — UObject* SourceImportData = nullptr;
190   Объявляет — UClass* ObjectType = nullptr;
191   Если (SkeletalMesh)
193     Записывает в SourceImportData значение SkeletalMesh->GetAssetImportData()
194     Записывает в InterchangeAssetImportData значение Cast<UInterchangeAssetImportData>(SourceImportData)
195     Если (SkeletalMesh->GetLODNum() > LodIndex)
197       Записывает в ImportType значение EInterchangePipelineContext::AssetCustomLODReimport
199     Если (LodIndex > SkeletalMesh->GetLODNum())
201       Записывает в bInvalidLodIndex значение true
203     Записывает в ObjectType значение USkeletalMesh::StaticClass()
205   Иначе
205     Если (StaticMesh)
207       Записывает в SourceImportData значение StaticMesh->GetAssetImportData()
208       Записывает в InterchangeAssetImportData значение Cast<UInterchangeAssetImportData>(SourceImportData)
209       Если (StaticMesh->GetNumSourceModels() > LodIndex)
211         Записывает в ImportType значение EInterchangePipelineContext::AssetCustomLODReimport
213       Если (LodIndex > StaticMesh->GetNumSourceModels())
215         Записывает в bInvalidLodIndex значение true
217       Записывает в ObjectType значение UStaticMesh::StaticClass()
219     Иначе
222       Вызывает Promise->SetValue(false)
223       Возвращает Promise->GetFuture()
226   Если (bInvalidLodIndex)
228     Вызывает UE_LOGF(LogInterchangeEngine, Warning, "FInterchangeMeshUtilities::InternalImportCustomLod: Invalid mesh LOD index %d, no prior LOD index exists.", LodIndex)
229     Вызывает Promise->SetValue(false)
230     Возвращает Promise->GetFuture()
233   Объявляет — const bool bInterchangeCanImportSourceData = InterchangeManager.CanTranslateSourceData(SourceData);
235   Если (!bInterchangeCanImportSourceData)
237     Вызывает UE_LOGF(LogInterchangeEngine, Warning, "FInterchangeMeshUtilities::InternalImportCustomLod: Cannot import mesh LOD index %d, no interchange translator support this source file. [%ls]", LodIndex, *(SourceData->GetFilename()))
238     Вызывает Promise->SetValue(false)
239     Возвращает Promise->GetFuture()
243   Если (!InterchangeAssetImportData)
246     Вызывает InterchangeManager.ConvertImportData(SourceImportData, UInterchangeAssetImportData::StaticClass(), reinterpret_cast<UObject**>(&InterchangeAssetImportData))
249   Объявляет — FImportAssetParameters ImportAssetParameters;
250   Записывает в ImportAssetParameters.bIsAutomated значение true
251   Объявляет — FInterchangePipelineContextParams ContextParams;
252   Записывает в ContextParams.ContextType значение ImportType
253   Записывает в ContextParams.ImportObjectType значение ObjectType
254   Если (InterchangeAssetImportData)
256     Объявляет — TArray<UObject*> Pipelines = InterchangeAssetImportData->GetPipelines();
257     Перебор — for (UObject* SelectedPipeline : Pipelines)
259       Объявляет — UInterchangePipelineBase* GeneratedPipeline = nullptr;
260       Если (UInterchangePythonPipelineAsset* PythonPipelineAsset = Cast<UInterchangePythonPipelineAsset>(SelectedPipeline))
262         Записывает в GeneratedPipeline значение Cast<UInterchangePipelineBase>(StaticDuplicateObject(PythonPipelineAsset->GeneratedPipeline, GetTransientPackage()))
264       Иначе
266         Записывает в GeneratedPipeline значение Cast<UInterchangePipelineBase>(StaticDuplicateObject(SelectedPipeline, GetTransientPackage()))
268       Если (ensure(GeneratedPipeline))
270         Вызывает GeneratedPipeline->AdjustSettingsForContext(ContextParams)
271         Вызывает ImportAssetParameters.OverridePipelines.Add(GeneratedPipeline)
275   Иначе
278     Записывает в InterchangeAssetImportData значение NewObject<UInterchangeAssetImportData>()
279     Объявляет — const UInterchangeProjectSettings* InterchangeProjectSettings = GetDefault<UInterchangeProjectSettings>();
281     Если (const UClass* GenericPipelineClass = InterchangeProjectSettings->GenericPipelineClass.LoadSynchronous())
283       Если (UInterchangePipelineBase* GenericPipeline = NewObject<UInterchangePipelineBase>(GetTransientPackage(), GenericPipelineClass))
285         Вызывает GenericPipeline->ClearFlags(EObjectFlags::RF_Standalone | EObjectFlags::RF_Public)
286         Вызывает GenericPipeline->AdjustSettingsForContext(ContextParams)
287         Вызывает ImportAssetParameters.OverridePipelines.Add(GenericPipeline)
292   Объявляет — FString ImportAssetPath = TEXT("/Engine/TempEditor/Interchange/") + FGuid::NewGuid().ToString(EGuidFormats::Base36Encoded);
294   Объявляет — UE::Interchange::FAssetImportResultRef AssetImportResult = bAsync ? InterchangeManager.ImportAssetAsync(ImportAssetPath, SourceData, ImportAssetParameters) : InterchangeManager.ImportAssetWithResult(ImportAssetPath, SourceData, ImportAssetParameters);
298   Объявляет — FString SourceDataFilename = SourceData->GetFilename();
299   Если (SkeletalMesh)
301     Вызывает AssetImportResult->OnDone([Promise, SkeletalMesh, LodIndex, SourceDataFilename, ImportAssetPath](UE::Interchange::FImportResult& ImportResult) { USkeletalMesh* SourceSkeletalMesh = Cast< USkeletalMesh >(ImportResult.GetFirstAssetOfClass(USkeletalMesh::StaticClass())); if(SourceSkeletalMesh) { //Make sure we can modify the skeletalmesh properties FSkinnedAssetAsyncBuildScope AsyncBuildScope(SkeletalMesh); Promise->SetValue(FLODUtilities::SetCustomLOD(SkeletalMesh, SourceSkeletalMesh, LodIndex, SourceDataFilename)); } else { Promise->SetValue(false); } UE::Interchange::Private::DeletePathAssets(ImportAssetPath); })
318   Иначе
318     Если (StaticMesh)
320       Вызывает AssetImportResult->OnDone([Promise, StaticMesh, LodIndex, SourceDataFilename, ImportAssetPath](UE::Interchange::FImportResult& ImportResult) { UStaticMesh* SourceStaticMesh = Cast< UStaticMesh >(ImportResult.GetFirstAssetOfClass(UStaticMesh::StaticClass())); if(SourceStaticMesh) { // If an imported static mesh does not have LODs, UEFN is setting LOD group to 'Default'. // Therefore creating at least 2 more LODs. But, UStaticMesh::SetCustomLOD is using the targeted LOD index from the source // static mesh if this one exists. If a LOD group is added, the source model at this index does not exist. Hence the failure. // To circumvent any potential LOD addition after import, make sure the imported mesh has only LOD0 which is the one requested for (int32 LODIndex = SourceStaticMesh->GetNumLODs() - 1; LODIndex > 0; --LODIndex) { SourceStaticMesh->RemoveSourceModel(LODIndex); } Promise->SetValue(StaticMesh->SetCustomLOD(SourceStaticMesh, LodIndex, SourceDataFilename)); } else { Promise->SetValue(false); } UE::Interchange::Private::DeletePathAssets(ImportAssetPath); })
343   Возвращает Promise->GetFuture()
344   Ветка препроцессора — #else
345     Вызывает Promise->SetValue(false)
346     Возвращает Promise->GetFuture()
```

<a id="sym-1448351"></a>

## UInterchangeMeshUtilities::InternalImportCustomLod::__anonacbb71200102

Source/Runtime/Interchange/Engine/Private/InterchangeMeshUtilities.cpp, строка 302 · function

```
UInterchangeMeshUtilities::InternalImportCustomLod::__anonacbb71200102(UE::Interchange::FImportResult& ImportResult)
```

Лямбда AST · строки 302–316

```
301 Захват лямбды — [Promise, SkeletalMesh, LodIndex, SourceDataFilename, ImportAssetPath]
303 Объявляет — USkeletalMesh* SourceSkeletalMesh = Cast< USkeletalMesh >(ImportResult.GetFirstAssetOfClass(USkeletalMesh::StaticClass()));
305 Если (SourceSkeletalMesh)
308   Объявляет — FSkinnedAssetAsyncBuildScope AsyncBuildScope(SkeletalMesh);
309   Вызывает Promise->SetValue(FLODUtilities::SetCustomLOD(SkeletalMesh, SourceSkeletalMesh, LodIndex, SourceDataFilename))
311 Иначе
313   Вызывает Promise->SetValue(false)
315 Вызывает UE::Interchange::Private::DeletePathAssets(ImportAssetPath)
```

<a id="sym-1448352"></a>

## UInterchangeMeshUtilities::InternalImportCustomLod::__anonacbb71200202

Source/Runtime/Interchange/Engine/Private/InterchangeMeshUtilities.cpp, строка 321 · function

```
UInterchangeMeshUtilities::InternalImportCustomLod::__anonacbb71200202(UE::Interchange::FImportResult& ImportResult)
```

Лямбда AST · строки 321–340

```
320 Захват лямбды — [Promise, StaticMesh, LodIndex, SourceDataFilename, ImportAssetPath]
322 Объявляет — UStaticMesh* SourceStaticMesh = Cast< UStaticMesh >(ImportResult.GetFirstAssetOfClass(UStaticMesh::StaticClass()));
323 Если (SourceStaticMesh)
329   Цикл — for (int32 LODIndex = SourceStaticMesh->GetNumLODs() - 1; LODIndex > 0; --LODIndex)
331     Вызывает SourceStaticMesh->RemoveSourceModel(LODIndex)
333   Вызывает Promise->SetValue(StaticMesh->SetCustomLOD(SourceStaticMesh, LodIndex, SourceDataFilename))
335 Иначе
337   Вызывает Promise->SetValue(false)
339 Вызывает UE::Interchange::Private::DeletePathAssets(ImportAssetPath)
```

<a id="sym-1448353"></a>

## UInterchangeMeshUtilities::ImportMorphTarget

Source/Runtime/Interchange/Engine/Private/InterchangeMeshUtilities.cpp, строка 350 · function

```
TFuture<bool> UInterchangeMeshUtilities::ImportMorphTarget(USkeletalMesh * SkeletalMesh,const int32 LodIndex,const UInterchangeSourceData * SourceData,bool bAsync,const FString & MorphTargetName)
```

AST · строки 350–570

```
352 Объявляет — TSharedPtr<TPromise<bool>> Promise = MakeShared<TPromise<bool>>();
354 Ветка препроцессора — #if WITH_EDITOR
355   Объявляет — auto ExitNoImport = [&Promise]() { Promise->SetValue(false); FNotificationInfo NotificationInfo(FText::GetEmpty()); NotificationInfo.ExpireDuration = 5.0f; NotificationInfo.bUseSuccessFailIcons = true; NotificationInfo.Text = NSLOCTEXT("InterchangeMeshUtilities", "ImportMorphTargetFail", "Fail importing morph target!"); if (TSharedPtr<SNotificationItem> NotificationPtr = FSlateNotificationManager::Get().AddNotification(NotificationInfo)) { NotificationPtr->SetCompletionState(SNotificationItem::CS_Fail); } return Promise->GetFuture(); };
369   Если (!SkeletalMesh)
371     Вызывает UE_LOGF(LogInterchangeEngine, Warning, "FInterchangeMeshUtilities::ImportMorphTarget: Cannot import morph targets, invalid skeletal mesh.")
372     Возвращает ExitNoImport()
375   Объявляет — UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager();
377   Объявляет — UInterchangeAssetImportData* InterchangeAssetImportData = nullptr;
378   Объявляет — EInterchangePipelineContext ImportType = MorphTargetName.IsEmpty() ? EInterchangePipelineContext::AssetCustomMorphTargetImport : EInterchangePipelineContext::AssetCustomMorphTargetReImport;
379   Объявляет — UObject* SourceImportData = nullptr;
380   Записывает в SourceImportData значение SkeletalMesh->GetAssetImportData()
381   Записывает в InterchangeAssetImportData значение Cast<UInterchangeAssetImportData>(SourceImportData)
382   Если (LodIndex > SkeletalMesh->GetLODNum())
384     Вызывает UE_LOGF(LogInterchangeEngine, Warning, "FInterchangeMeshUtilities::ImportMorphTarget: Cannot import morph targets, invalid skeletal mesh LOD index %d.", LodIndex)
385     Возвращает ExitNoImport()
388   Объявляет — const bool bInterchangeCanImportSourceData = InterchangeManager.CanTranslateSourceData(SourceData);
390   Если (!bInterchangeCanImportSourceData)
392     Вызывает UE_LOGF(LogInterchangeEngine, Warning, "FInterchangeMeshUtilities::ImportMorphTarget: Cannot import skeletal mesh morph targets, no interchange translator support this source file. [%ls]", *(SourceData->GetFilename()))
393     Возвращает ExitNoImport()
397   Если (!InterchangeAssetImportData)
400     Вызывает InterchangeManager.ConvertImportData(SourceImportData, UInterchangeAssetImportData::StaticClass(), reinterpret_cast<UObject**>(&InterchangeAssetImportData))
403   Объявляет — FImportAssetParameters ImportAssetParameters;
404   Записывает в ImportAssetParameters.bIsAutomated значение true
405   Объявляет — FInterchangePipelineContextParams ContextParams;
406   Записывает в ContextParams.ContextType значение ImportType
407   Записывает в ContextParams.ImportObjectType значение USkeletalMesh::StaticClass()
408   Если (InterchangeAssetImportData)
410     Объявляет — TArray<UObject*> Pipelines = InterchangeAssetImportData->GetPipelines();
411     Перебор — for (UObject* SelectedPipeline : Pipelines)
413       Объявляет — UInterchangePipelineBase* GeneratedPipeline = nullptr;
414       Если (UInterchangePythonPipelineAsset* PythonPipelineAsset = Cast<UInterchangePythonPipelineAsset>(SelectedPipeline))
416         Записывает в GeneratedPipeline значение Cast<UInterchangePipelineBase>(StaticDuplicateObject(PythonPipelineAsset->GeneratedPipeline, GetTransientPackage()))
418       Иначе
420         Записывает в GeneratedPipeline значение Cast<UInterchangePipelineBase>(StaticDuplicateObject(SelectedPipeline, GetTransientPackage()))
422       Если (ensure(GeneratedPipeline))
424         Вызывает GeneratedPipeline->AdjustSettingsForContext(ContextParams)
425         Вызывает ImportAssetParameters.OverridePipelines.Add(GeneratedPipeline)
429   Иначе
432     Записывает в InterchangeAssetImportData значение NewObject<UInterchangeAssetImportData>()
433     Объявляет — const UInterchangeProjectSettings* InterchangeProjectSettings = GetDefault<UInterchangeProjectSettings>();
435     Если (const UClass* GenericPipelineClass = InterchangeProjectSettings->GenericPipelineClass.LoadSynchronous())
437       Если (UInterchangePipelineBase* GenericPipeline = NewObject<UInterchangePipelineBase>(GetTransientPackage(), GenericPipelineClass))
439         Вызывает GenericPipeline->ClearFlags(EObjectFlags::RF_Standalone | EObjectFlags::RF_Public)
440         Вызывает GenericPipeline->AdjustSettingsForContext(ContextParams)
441         Вызывает ImportAssetParameters.OverridePipelines.Add(GenericPipeline)
446   Объявляет — FString ImportAssetPath = TEXT("/Engine/TempEditor/Interchange/") + FGuid::NewGuid().ToString(EGuidFormats::Base36Encoded);
448   Объявляет — UE::Interchange::FAssetImportResultRef AssetImportResult = bAsync ? InterchangeManager.ImportAssetAsync(ImportAssetPath, SourceData, ImportAssetParameters) : InterchangeManager.ImportAssetWithResult(ImportAssetPath, SourceData, ImportAssetParameters);
452   Объявляет — FString SourceDataFilename = SourceData->GetFilename();
453   Вызывает AssetImportResult->OnDone([Promise, SkeletalMesh, LodIndex, SourceDataFilename, ImportAssetPath, bAsync, MorphTargetName](UE::Interchange::FImportResult& ImportResult) { UStaticMesh* SourceStaticMesh = Cast< UStaticMesh >(ImportResult.GetFirstAssetOfClass(UStaticMesh::StaticClass())); auto LambdaCleanup = [&Promise, &ImportAssetPath](bool bResult) { UE::Interchange::Private::DeletePathAssets(ImportAssetPath); Promise->SetValue(bResult); FNotificationInfo NotificationInfo(FText::GetEmpty()); NotificationInfo.ExpireDuration = 5.0f; NotificationInfo.bUseSuccessFailIcons = true; NotificationInfo.Text = bResult ? NSLOCTEXT("InterchangeMeshUtilities", "ImportMorphTargetSuccessful", "Morph target imported successfully!") : NSLOCTEXT("InterchangeMeshUtilities", "ImportMorphTargetFail", "Fail importing morph target!"); TSharedPtr<SNotificationItem> NotificationPtr = FSlateNotificationManager::Get().AddNotification(NotificationInfo); if (NotificationPtr) { NotificationPtr->SetCompletionState(bResult ? SNotificationItem::CS_Success : SNotificationItem::CS_Fail); } }; if (SourceStaticMesh) { const int32 SourceLodCount = SourceStaticMesh->GetNumSourceModels(); if (SourceLodCount == 0) { UE_LOGF(LogInterchangeEngine, Warning, "FInterchangeMeshUtilities::ImportMorphTarget: Cannot import skeletal mesh morph targets, There was no geometry in the provided source file. [%ls]", *(SourceDataFilename)); LambdaCleanup(false); return; } const int32 SourceLodIndex = SourceStaticMesh->IsMeshDescriptionValid(LodIndex) ? LodIndex : 0; FMeshDescription* SourceMeshDescription = SourceStaticMesh->GetMeshDescription(SourceLodIndex); if (!SourceMeshDescription) { UE_LOGF(LogInterchangeEngine, Warning, "FInterchangeMeshUtilities::ImportMorphTarget: Cannot import skeletal mesh morph targets, There was no geometry for LOD index %d in the provided source file. [%ls]", LodIndex, *(SourceDataFilename)); LambdaCleanup(false); return; } FMeshDescription* TargetMeshDescription = SkeletalMesh->GetMeshDescription(LodIndex); if (!TargetMeshDescription) { UE_LOGF(LogInterchangeEngine, Warning, "FInterchangeMeshUtilities::ImportMorphTarget: Cannot import morph targets, missing skeletal mesh geometry for LOD index %d.", LodIndex); LambdaCleanup(false); return; } if (SourceMeshDescription->Vertices().Num() != TargetMeshDescription->Vertices().Num()) { UE_LOGF(LogInterchangeEngine, Warning, "FInterchangeMeshUtilities::ImportMorphTarget: Cannot import morph targets, the imported morph target geometry don't match target skeletal mesh geometry topology. (LOD index %d)", LodIndex); LambdaCleanup(false); return; } #if WITH_EDITORONLY_DATA FSkeletalMeshLODInfo* LodInfo = SkeletalMesh->GetLODInfo(LodIndex); if (!ensure(LodInfo)) { UE_LOGF(LogInterchangeEngine, Warning, "FInterchangeMeshUtilities::ImportMorphTarget: Cannot import morph targets, the skeletal mesh LOD info do not exist. (LOD index %d)", LodIndex); LambdaCleanup(false); return; } #endif //WITH_EDITORONLY_DATA //Use the provided MorphTargetName if not empty. Existing name will force a re-import const FString ImportedMorphTargetString = MorphTargetName.IsEmpty() ? SourceStaticMesh->GetName() : MorphTargetName; const FName ImportedMorphTargetName = FName(*ImportedMorphTargetString); FSkeletalMeshAttributes TargetAttributes(*TargetMeshDescription); if (!TargetAttributes.GetMorphTargetNames().Contains(ImportedMorphTargetName)) { TargetAttributes.RegisterMorphTargetAttribute(ImportedMorphTargetName, false); } TVertexAttributesRef<FVector3f> TargetMorphTargetPosDeltaAttribute = TargetAttributes.GetVertexMorphPositionDelta(ImportedMorphTargetName); TVertexAttributesConstRef<FVector3f> TargetVertexPositions = TargetAttributes.GetVertexPositions(); FStaticMeshConstAttributes SourceAttributes(*SourceMeshDescription); TVertexAttributesConstRef<FVector3f> SourceVertexPositions = SourceAttributes.GetVertexPositions(); //Populate the deltas in the target mesh description for (FVertexID VertexID : SourceMeshDescription->Vertices().GetElementIDs()) { TargetMorphTargetPosDeltaAttribute[VertexID] = SourceVertexPositions[VertexID] - TargetVertexPositions[VertexID]; } //Commit the modified LodImportData { FScopedSkeletalMeshPostEditChange ScopePostEditChange(SkeletalMesh); SkeletalMesh->PreEditChange(nullptr); #if WITH_EDITORONLY_DATA //Add the mapping to the lod info so we can re-import the morph target LodInfo->ImportedMorphTargetSourceFilename.FindOrAdd(ImportedMorphTargetString).SetSourceFilename(SourceDataFilename); #endif //WITH_EDITORONLY_DATA SkeletalMesh->CommitMeshDescription(LodIndex); } //Wait until the skeletal mesh compilation is done if (!bAsync) { FAssetCompilingManager::Get().FinishCompilationForObjects({ SkeletalMesh }); } //Set the promise to success LambdaCleanup(true); } else { LambdaCleanup(false); } })
565   Возвращает Promise->GetFuture()
566   Ветка препроцессора — #else
567     Вызывает Promise->SetValue(false)
568     Возвращает Promise->GetFuture()
```

<a id="sym-1448354"></a>

## UInterchangeMeshUtilities::ImportMorphTarget::__anonacbb71200302

Source/Runtime/Interchange/Engine/Private/InterchangeMeshUtilities.cpp, строка 356 · function

```
UInterchangeMeshUtilities::ImportMorphTarget::__anonacbb71200302()
```

Лямбда AST · строки 356–367

```
355 Захват лямбды — [&Promise]
357 Вызывает Promise->SetValue(false)
358 Объявляет — FNotificationInfo NotificationInfo(FText::GetEmpty());
359 Записывает в NotificationInfo.ExpireDuration значение 5.0f
360 Записывает в NotificationInfo.bUseSuccessFailIcons значение true
361 Записывает в NotificationInfo.Text значение NSLOCTEXT("InterchangeMeshUtilities", "ImportMorphTargetFail", "Fail importing morph target!")
362 Если (TSharedPtr<SNotificationItem> NotificationPtr = FSlateNotificationManager::Get().AddNotification(NotificationInfo))
364   Вызывает NotificationPtr->SetCompletionState(SNotificationItem::CS_Fail)
366 Возвращает Promise->GetFuture()
```

<a id="sym-1448355"></a>

## UInterchangeMeshUtilities::ImportMorphTarget::__anonacbb71200402

Source/Runtime/Interchange/Engine/Private/InterchangeMeshUtilities.cpp, строка 454 · function

```
UInterchangeMeshUtilities::ImportMorphTarget::__anonacbb71200402(UE::Interchange::FImportResult& ImportResult)
```

Лямбда AST · строки 454–563

```
453 Захват лямбды — [Promise, SkeletalMesh, LodIndex, SourceDataFilename, ImportAssetPath, bAsync, MorphTargetName]
455 Объявляет — UStaticMesh* SourceStaticMesh = Cast< UStaticMesh >(ImportResult.GetFirstAssetOfClass(UStaticMesh::StaticClass()));
457 Объявляет — auto LambdaCleanup = [&Promise, &ImportAssetPath](bool bResult) { UE::Interchange::Private::DeletePathAssets(ImportAssetPath); Promise->SetValue(bResult); FNotificationInfo NotificationInfo(FText::GetEmpty()); NotificationInfo.ExpireDuration = 5.0f; NotificationInfo.bUseSuccessFailIcons = true; NotificationInfo.Text = bResult ? NSLOCTEXT("InterchangeMeshUtilities", "ImportMorphTargetSuccessful", "Morph target imported successfully!") : NSLOCTEXT("InterchangeMeshUtilities", "ImportMorphTargetFail", "Fail importing morph target!"); TSharedPtr<SNotificationItem> NotificationPtr = FSlateNotificationManager::Get().AddNotification(NotificationInfo); if (NotificationPtr) { NotificationPtr->SetCompletionState(bResult ? SNotificationItem::CS_Success : SNotificationItem::CS_Fail); } };
474 Если (SourceStaticMesh)
476   Объявляет — const int32 SourceLodCount = SourceStaticMesh->GetNumSourceModels();
477   Если (SourceLodCount == 0)
479     Вызывает UE_LOGF(LogInterchangeEngine, Warning, "FInterchangeMeshUtilities::ImportMorphTarget: Cannot import skeletal mesh morph targets, There was no geometry in the provided source file. [%ls]", *(SourceDataFilename))
480     Вызывает LambdaCleanup(false)
481     Завершает вызов без значения
483   Объявляет — const int32 SourceLodIndex = SourceStaticMesh->IsMeshDescriptionValid(LodIndex) ? LodIndex : 0;
484   Объявляет — FMeshDescription* SourceMeshDescription = SourceStaticMesh->GetMeshDescription(SourceLodIndex);
485   Если (!SourceMeshDescription)
487     Вызывает UE_LOGF(LogInterchangeEngine, Warning, "FInterchangeMeshUtilities::ImportMorphTarget: Cannot import skeletal mesh morph targets, There was no geometry for LOD index %d in the provided source file. [%ls]", LodIndex, *(SourceDataFilename))
488     Вызывает LambdaCleanup(false)
489     Завершает вызов без значения
491   Объявляет — FMeshDescription* TargetMeshDescription = SkeletalMesh->GetMeshDescription(LodIndex);
492   Если (!TargetMeshDescription)
494     Вызывает UE_LOGF(LogInterchangeEngine, Warning, "FInterchangeMeshUtilities::ImportMorphTarget: Cannot import morph targets, missing skeletal mesh geometry for LOD index %d.", LodIndex)
495     Вызывает LambdaCleanup(false)
496     Завершает вызов без значения
498   Если (SourceMeshDescription->Vertices().Num() != TargetMeshDescription->Vertices().Num())
500     Вызывает UE_LOGF(LogInterchangeEngine, Warning, "FInterchangeMeshUtilities::ImportMorphTarget: Cannot import morph targets, the imported morph target geometry don't match target skeletal mesh geometry topology. (LOD index %d)", LodIndex)
501     Вызывает LambdaCleanup(false)
502     Завершает вызов без значения
505   Ветка препроцессора — #if WITH_EDITORONLY_DATA
506     Объявляет — FSkeletalMeshLODInfo* LodInfo = SkeletalMesh->GetLODInfo(LodIndex);
507     Если (!ensure(LodInfo))
509       Вызывает UE_LOGF(LogInterchangeEngine, Warning, "FInterchangeMeshUtilities::ImportMorphTarget: Cannot import morph targets, the skeletal mesh LOD info do not exist. (LOD index %d)", LodIndex)
510       Вызывает LambdaCleanup(false)
511       Завершает вызов без значения
516   Объявляет — const FString ImportedMorphTargetString = MorphTargetName.IsEmpty() ? SourceStaticMesh->GetName() : MorphTargetName;
517   Объявляет — const FName ImportedMorphTargetName = FName(*ImportedMorphTargetString);
519   Объявляет — FSkeletalMeshAttributes TargetAttributes(*TargetMeshDescription);
520   Если (!TargetAttributes.GetMorphTargetNames().Contains(ImportedMorphTargetName))
522     Вызывает TargetAttributes.RegisterMorphTargetAttribute(ImportedMorphTargetName, false)
524   Объявляет — TVertexAttributesRef<FVector3f> TargetMorphTargetPosDeltaAttribute = TargetAttributes.GetVertexMorphPositionDelta(ImportedMorphTargetName);
525   Объявляет — TVertexAttributesConstRef<FVector3f> TargetVertexPositions = TargetAttributes.GetVertexPositions();
527   Объявляет — FStaticMeshConstAttributes SourceAttributes(*SourceMeshDescription);
528   Объявляет — TVertexAttributesConstRef<FVector3f> SourceVertexPositions = SourceAttributes.GetVertexPositions();
531   Перебор — for (FVertexID VertexID : SourceMeshDescription->Vertices().GetElementIDs())
533     Записывает в TargetMorphTargetPosDeltaAttribute[VertexID] значение SourceVertexPositions[VertexID] - TargetVertexPositions[VertexID]
538   Объявляет — FScopedSkeletalMeshPostEditChange ScopePostEditChange(SkeletalMesh);
539   Вызывает SkeletalMesh->PreEditChange(nullptr)
541   Ветка препроцессора — #if WITH_EDITORONLY_DATA
543     Вызывает LodInfo->ImportedMorphTargetSourceFilename.FindOrAdd(ImportedMorphTargetString).SetSourceFilename(SourceDataFilename)
546   Вызывает SkeletalMesh->CommitMeshDescription(LodIndex)
550   Если (!bAsync)
552     Вызывает FAssetCompilingManager::Get().FinishCompilationForObjects({ SkeletalMesh })
556   Вызывает LambdaCleanup(true)
558 Иначе
561   Вызывает LambdaCleanup(false)
```

<a id="sym-1448356"></a>

## UInterchangeMeshUtilities::ImportMorphTarget::__anonacbb71200402::__anonacbb71200502

Source/Runtime/Interchange/Engine/Private/InterchangeMeshUtilities.cpp, строка 458 · function

```
UInterchangeMeshUtilities::ImportMorphTarget::__anonacbb71200402::__anonacbb71200502(bool bResult)
```

Лямбда AST · строки 458–472

```
457 Захват лямбды — [&Promise, &ImportAssetPath]
459 Вызывает UE::Interchange::Private::DeletePathAssets(ImportAssetPath)
460 Вызывает Promise->SetValue(bResult)
461 Объявляет — FNotificationInfo NotificationInfo(FText::GetEmpty());
462 Записывает в NotificationInfo.ExpireDuration значение 5.0f
463 Записывает в NotificationInfo.bUseSuccessFailIcons значение true
464 Записывает в NotificationInfo.Text значение bResult ? NSLOCTEXT("InterchangeMeshUtilities", "ImportMorphTargetSuccessful", "Morph target imported successfully!") : NSLOCTEXT("InterchangeMeshUtilities", "ImportMorphTargetFail", "Fail importing morph target!")
467 Объявляет — TSharedPtr<SNotificationItem> NotificationPtr = FSlateNotificationManager::Get().AddNotification(NotificationInfo);
468 Если (NotificationPtr)
470   Вызывает NotificationPtr->SetCompletionState(bResult ? SNotificationItem::CS_Success : SNotificationItem::CS_Fail)
```

<a id="sym-1448357"></a>

## UE::Interchange::Private::GetPipelineArrayFromSoftObjectArray

Source/Runtime/Interchange/Engine/Private/InterchangeProjectSettings.cpp, строка 11 · function

```
TArray<UInterchangePipelineBase * > UE::Interchange::Private::GetPipelineArrayFromSoftObjectArray(const TArray<FSoftObjectPath> & PipelineSoftObjectPaths)
```

AST · строки 11–23

```
13 Объявляет — TArray<UInterchangePipelineBase*> Pipelines;
14 Вызывает Pipelines.Reserve(PipelineSoftObjectPaths.Num())
15 Перебор — for (const FSoftObjectPath& PipelinePath : PipelineSoftObjectPaths)
17   Если (UInterchangePipelineBase* PipelineBase = GeneratePipelineInstance(PipelinePath))
19     Вызывает Pipelines.Add(PipelineBase)
22 Возвращает Pipelines
```

<a id="sym-1448358"></a>

## UInterchangeProjectSettings::PostEditChangeProperty

Source/Runtime/Interchange/Engine/Private/InterchangeProjectSettings.cpp, строка 27 · function

```
void UInterchangeProjectSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 27–41

```
29 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
31 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.MemberProperty;
32 Объявляет — const FString PropertyName = PropertyThatChanged ? PropertyThatChanged->GetName() : TEXT("");
34 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UInterchangeProjectSettings, InterchangeGroups))
36   Если (UInterchangeEditorSettings* InterchangeEditorSettings = GetMutableDefault<UInterchangeEditorSettings>())
38     Вызывает InterchangeEditorSettings->UpdateUsedGroupName()
```

<a id="sym-1448359"></a>

## FInterchangeProjectSettingsUtils::GetImportSettings

Source/Runtime/Interchange/Engine/Private/InterchangeProjectSettings.cpp, строка 44 · function

```
const FInterchangeImportSettings & FInterchangeProjectSettingsUtils::GetImportSettings(const UInterchangeProjectSettings & InterchangeProjectSettings,const bool bIsSceneImport)
```

Границы Ctags · строки 44–54

```
46 Если (bIsSceneImport)
48   Возвращает InterchangeProjectSettings.SceneImportSettings
50 Иначе
52   Возвращает InterchangeProjectSettings.ContentImportSettings
```

<a id="sym-1448360"></a>

## FInterchangeProjectSettingsUtils::GetMutableImportSettings

Source/Runtime/Interchange/Engine/Private/InterchangeProjectSettings.cpp, строка 56 · function

```
FInterchangeImportSettings & FInterchangeProjectSettingsUtils::GetMutableImportSettings(UInterchangeProjectSettings & InterchangeProjectSettings,const bool bIsSceneImport)
```

Границы Ctags · строки 56–66

```
58 Если (bIsSceneImport)
60   Возвращает InterchangeProjectSettings.SceneImportSettings
62 Иначе
64   Возвращает InterchangeProjectSettings.ContentImportSettings
```

<a id="sym-1448361"></a>

## FInterchangeProjectSettingsUtils::GetDefaultImportSettings

Source/Runtime/Interchange/Engine/Private/InterchangeProjectSettings.cpp, строка 68 · function

```
const FInterchangeImportSettings & FInterchangeProjectSettingsUtils::GetDefaultImportSettings(const bool bIsSceneImport)
```

Границы Ctags · строки 68–71

```
70 Возвращает GetImportSettings(*GetDefault<UInterchangeProjectSettings>(), bIsSceneImport)
```

<a id="sym-1448362"></a>

## FInterchangeProjectSettingsUtils::GetMutableDefaultImportSettings

Source/Runtime/Interchange/Engine/Private/InterchangeProjectSettings.cpp, строка 73 · function

```
FInterchangeImportSettings & FInterchangeProjectSettingsUtils::GetMutableDefaultImportSettings(const bool bIsSceneImport)
```

Границы Ctags · строки 73–76

```
75 Возвращает GetMutableImportSettings(*GetMutableDefault<UInterchangeProjectSettings>(), bIsSceneImport)
```

<a id="sym-1448363"></a>

## FInterchangeProjectSettingsUtils::GetDefaultPipelineStackName

Source/Runtime/Interchange/Engine/Private/InterchangeProjectSettings.cpp, строка 78 · function

```
FName FInterchangeProjectSettingsUtils::GetDefaultPipelineStackName(const bool bIsSceneImport,const UInterchangeSourceData & SourceData)
```

AST · строки 78–110

```
80 Объявляет — const FInterchangeImportSettings& ImportSettings = GetDefaultImportSettings(bIsSceneImport);
82 Объявляет — FInterchangeGroup::EUsedGroupStatus UsedGroupStatus;
83 Объявляет — const FInterchangeGroup& UsedInterchangeGroup = FInterchangeProjectSettingsUtils::GetUsedGroup(UsedGroupStatus);
84 Объявляет — bool bInterchangeGroupUsed = (UsedGroupStatus == FInterchangeGroup::EUsedGroupStatus::SetAndValid);
86 Объявляет — FName DefaultPipelineStack = bInterchangeGroupUsed ? UsedInterchangeGroup.DefaultPipelineStack : ImportSettings.DefaultPipelineStack;
88 Если (!bIsSceneImport)
90   Объявляет — UE::Interchange::FScopedTranslator ScopedTranslator(&SourceData);
92   Если (UInterchangeTranslatorBase* Translator = ScopedTranslator.GetTranslator())
94     Объявляет — EInterchangeTranslatorAssetType SupportedAssetTypes = Translator->GetSupportedAssetTypes();
96     Объявляет — const TMap<EInterchangeTranslatorAssetType, FName>& DefaultPipelineStackOverride = bInterchangeGroupUsed ? UsedInterchangeGroup.DefaultPipelineStackOverride : GetDefault<UInterchangeProjectSettings>()->ContentImportSettings.DefaultPipelineStackOverride;
98     Цикл — for (TMap<EInterchangeTranslatorAssetType, FName>::TConstIterator StackOverridesIt = DefaultPipelineStackOverride.CreateConstIterator(); StackOverridesIt; ++StackOverridesIt)
100       Если ((SupportedAssetTypes ^ StackOverridesIt->Key) < StackOverridesIt->Key)
102         Записывает в DefaultPipelineStack значение StackOverridesIt->Value
103         Выходит из ближайшего цикла или switch — break;
109 Возвращает DefaultPipelineStack
```

<a id="sym-1448364"></a>

## FInterchangeProjectSettingsUtils::SetDefaultPipelineStackName

Source/Runtime/Interchange/Engine/Private/InterchangeProjectSettings.cpp, строка 112 · function

```
void FInterchangeProjectSettingsUtils::SetDefaultPipelineStackName(const bool bIsSceneImport,const UInterchangeSourceData & SourceData,const FName StackName)
```

AST · строки 112–149

```
114 Объявляет — FInterchangeImportSettings& ImportSettings = GetMutableDefaultImportSettings(bIsSceneImport);
116 Если (!ImportSettings.PipelineStacks.Contains(StackName))
119   Завершает вызов без значения
122 Объявляет — FName DefaultPipelineStack = ImportSettings.DefaultPipelineStack;
124 Если (!bIsSceneImport)
126   Объявляет — UE::Interchange::FScopedTranslator ScopedTranslator(&SourceData);
128   Если (UInterchangeTranslatorBase* Translator = ScopedTranslator.GetTranslator())
130     Объявляет — EInterchangeTranslatorAssetType SupportedAssetTypes = Translator->GetSupportedAssetTypes();
132     Объявляет — FInterchangeContentImportSettings& ContentImportSettings = GetMutableDefault<UInterchangeProjectSettings>()->ContentImportSettings;
133     Цикл — for (TMap<EInterchangeTranslatorAssetType, FName>::TIterator StackOverridesIt = ContentImportSettings.DefaultPipelineStackOverride.CreateIterator(); StackOverridesIt; ++StackOverridesIt)
135       Если ((SupportedAssetTypes ^ StackOverridesIt->Key) < StackOverridesIt->Key)
138         Записывает в StackOverridesIt->Value значение StackName
139         Вызывает GetMutableDefault<UInterchangeProjectSettings>()->SaveConfig()
140         Завершает вызов без значения
147 Записывает в ImportSettings.DefaultPipelineStack значение StackName
148 Вызывает GetMutableDefault<UInterchangeProjectSettings>()->SaveConfig()
```

<a id="sym-1448365"></a>

## FInterchangeProjectSettingsUtils::ShouldShowPipelineStacksConfigurationDialog

Source/Runtime/Interchange/Engine/Private/InterchangeProjectSettings.cpp, строка 151 · function

```
bool FInterchangeProjectSettingsUtils::ShouldShowPipelineStacksConfigurationDialog(const bool bIsSceneImport,const bool bReImport,const UInterchangeSourceData & SourceData)
```

AST · строки 151–259

```
153 Объявляет — FInterchangeGroup::EUsedGroupStatus UsedGroupStatus;
154 Объявляет — const FInterchangeGroup& UsedInterchangeGroup = FInterchangeProjectSettingsUtils::GetUsedGroup(UsedGroupStatus);
155 Объявляет — bool bInterchangeGroupUsed = (UsedGroupStatus == FInterchangeGroup::EUsedGroupStatus::SetAndValid);
157 Объявляет — bool bShowDialog = false;
158 Если (bInterchangeGroupUsed)
160   Записывает в bShowDialog значение bReImport ? UsedInterchangeGroup.bShowReimportDialog : UsedInterchangeGroup.bShowImportDialog
163 Иначе
165   Записывает в bShowDialog значение bReImport ? GetDefaultImportSettings(bIsSceneImport).bShowReimportDialog : GetDefaultImportSettings(bIsSceneImport).bShowImportDialog
169 Если (bIsSceneImport)
172   Объявляет — const TArray<FInterchangePerTranslatorDialogOverride>* PerTranslatorOverrides = nullptr;
173   Если (bInterchangeGroupUsed)
177     Если (const FInterchangeDialogOverride* FoundNoneOverrides = UsedInterchangeGroup.ShowImportDialogOverride.Find( EInterchangeTranslatorAssetType::None ))
181       Записывает в PerTranslatorOverrides значение &FoundNoneOverrides->PerTranslatorImportDialogOverride
184   Иначе
186     Записывает в PerTranslatorOverrides значение &GetDefault<UInterchangeProjectSettings>()->SceneImportSettings.PerTranslatorDialogOverride
189   Если (PerTranslatorOverrides)
192     Объявляет — UE::Interchange::FScopedTranslator ScopedTranslator{&SourceData};
193     Если (UInterchangeTranslatorBase* Translator = ScopedTranslator.GetTranslator())
195       Объявляет — EInterchangeTranslatorAssetType SupportedAssetTypes = Translator->GetSupportedAssetTypes();
196       Объявляет — const UClass* TranslatorClass = Translator->GetClass();
198       Объявляет — const FInterchangePerTranslatorDialogOverride* PerTranslatorOverride = PerTranslatorOverrides->FindByPredicate( [&TranslatorClass](const FInterchangePerTranslatorDialogOverride& InterchangePerTranslatorDialogOverride) { return (InterchangePerTranslatorDialogOverride.Translator.Get() == TranslatorClass); } );
205       Если (PerTranslatorOverride)
207         Записывает в bShowDialog значение (bReImport ? PerTranslatorOverride->bShowReimportDialog : PerTranslatorOverride->bShowImportDialog)
212 Иначе
214   Объявляет — UE::Interchange::FScopedTranslator ScopedTranslator(&SourceData);
216   Если (UInterchangeTranslatorBase* Translator = ScopedTranslator.GetTranslator())
218     Объявляет — EInterchangeTranslatorAssetType SupportedAssetTypes = Translator->GetSupportedAssetTypes();
219     Объявляет — const UClass* TranslatorClass = Translator->GetClass();
222     Объявляет — bool bFoundOverride = false;
223     Объявляет — bool bShowFromOverrideStack = false;
224     Объявляет — const TMap<EInterchangeTranslatorAssetType, FInterchangeDialogOverride>& ShowImportDialogOverride = bInterchangeGroupUsed ? UsedInterchangeGroup.ShowImportDialogOverride : GetDefault<UInterchangeProjectSettings>()->ContentImportSettings.ShowImportDialogOverride;
228     Перебор — for (const TPair<EInterchangeTranslatorAssetType, FInterchangeDialogOverride>& ShowImportDialog : ShowImportDialogOverride)
230       Если ((ShowImportDialog.Key == EInterchangeTranslatorAssetType::None && SupportedAssetTypes == EInterchangeTranslatorAssetType::None) || (static_cast<uint8>(ShowImportDialog.Key & SupportedAssetTypes) > 0))
234         Объявляет — const FInterchangeDialogOverride& InterchangeDialogOverride = ShowImportDialog.Value;
235         Объявляет — const FInterchangePerTranslatorDialogOverride* FindPerTranslatorOverride = InterchangeDialogOverride.PerTranslatorImportDialogOverride.FindByPredicate([&TranslatorClass](const FInterchangePerTranslatorDialogOverride& InterchangePerTranslatorDialogOverride) { return (InterchangePerTranslatorDialogOverride.Translator.Get() == TranslatorClass); });
239         Если (FindPerTranslatorOverride)
241           Обновляет bShowFromOverrideStack операцией |= с (bReImport ? FindPerTranslatorOverride->bShowReimportDialog : FindPerTranslatorOverride->bShowImportDialog)
243         Иначе
246           Обновляет bShowFromOverrideStack операцией |= с (bReImport ? InterchangeDialogOverride.bShowReimportDialog : InterchangeDialogOverride.bShowImportDialog)
248         Записывает в bFoundOverride значение true
251     Если (bFoundOverride)
253       Записывает в bShowDialog значение bShowFromOverrideStack
258 Возвращает bShowDialog
```

<a id="sym-1448366"></a>

## FInterchangeProjectSettingsUtils::ShouldShowPipelineStacksConfigurationDialog::__anon488fa1ff0102

Source/Runtime/Interchange/Engine/Private/InterchangeProjectSettings.cpp, строка 200 · function

```
FInterchangeProjectSettingsUtils::ShouldShowPipelineStacksConfigurationDialog::__anon488fa1ff0102(const FInterchangePerTranslatorDialogOverride& InterchangePerTranslatorDialogOverride)
```

Лямбда AST · строки 200–202

```
199 Захват лямбды — [&TranslatorClass]
201 Возвращает (InterchangePerTranslatorDialogOverride.Translator.Get() == TranslatorClass)
```

<a id="sym-1448367"></a>

## FInterchangeProjectSettingsUtils::ShouldShowPipelineStacksConfigurationDialog::__anon488fa1ff0202

Source/Runtime/Interchange/Engine/Private/InterchangeProjectSettings.cpp, строка 236 · function

```
FInterchangeProjectSettingsUtils::ShouldShowPipelineStacksConfigurationDialog::__anon488fa1ff0202(const FInterchangePerTranslatorDialogOverride& InterchangePerTranslatorDialogOverride)
```

Лямбда AST · строки 236–238

```
235 Захват лямбды — [&TranslatorClass]
237 Возвращает (InterchangePerTranslatorDialogOverride.Translator.Get() == TranslatorClass)
```

<a id="sym-1448368"></a>

## FInterchangeProjectSettingsUtils::GetUsedGroup

Source/Runtime/Interchange/Engine/Private/InterchangeProjectSettings.cpp, строка 261 · function

```
const FInterchangeGroup & FInterchangeProjectSettingsUtils::GetUsedGroup(FInterchangeGroup::EUsedGroupStatus & UsedGroupStatus)
```

Границы Ctags · строки 261–287

```
263 Объявляет — static const FInterchangeGroup InterchangeGroupNone;
265 Записывает в UsedGroupStatus значение FInterchangeGroup::EUsedGroupStatus::NotSet
267 Если (const UInterchangeEditorSettings* InterchangeEditorSettings = GetDefault<UInterchangeEditorSettings>())
269   Объявляет — const FGuid& InterchangeUsedGroupUID = InterchangeEditorSettings->GetUsedGroupUID();
270   Если (InterchangeUsedGroupUID.IsValid())
272     Объявляет — const UInterchangeProjectSettings* ImportSettings = GetDefault<UInterchangeProjectSettings>();
273     Перебор — for (const FInterchangeGroup& Group : ImportSettings->InterchangeGroups)
275       Если (Group.UniqueID == InterchangeUsedGroupUID)
277         Записывает в UsedGroupStatus значение FInterchangeGroup::EUsedGroupStatus::SetAndValid
278         Возвращает Group
282     Записывает в UsedGroupStatus значение FInterchangeGroup::EUsedGroupStatus::SetAndInvalid
286 Возвращает InterchangeGroupNone
```

<a id="sym-1448369"></a>

## FInterchangeProjectSettingsUtils::GetGroupNames

Source/Runtime/Interchange/Engine/Private/InterchangeProjectSettings.cpp, строка 289 · function

```
TArray<FName> FInterchangeProjectSettingsUtils::GetGroupNames()
```

AST · строки 289–301

```
291 Объявляет — TArray<FName> GroupNames;
292 Вызывает GroupNames.Add(FName())
294 Объявляет — const TArray<FInterchangeGroup>& Groups = GetDefault<UInterchangeProjectSettings>()->InterchangeGroups;
295 Перебор — for (const FInterchangeGroup& Group : Groups)
297   Вызывает GroupNames.Add(Group.DisplayName)
300 Возвращает GroupNames
```

<a id="sym-1448370"></a>

## UInterchangeProjectSettingsScript::GetPipelineArrayFromPipelineStack

Source/Runtime/Interchange/Engine/Private/InterchangeProjectSettings.cpp, строка 303 · function

```
TArray<UInterchangePipelineBase * > UInterchangeProjectSettingsScript::GetPipelineArrayFromPipelineStack(const FInterchangePipelineStack & InterchangePipelineStack)
```

Возвращает результат UE::Interchange::Private::GetPipelineArrayFromSoftObjectArray с аргументами InterchangePipelineStack.Pipelines. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–306

```
305 Возвращает UE::Interchange::Private::GetPipelineArrayFromSoftObjectArray(InterchangePipelineStack.Pipelines)
```

<a id="sym-1448371"></a>

## UInterchangeProjectSettingsScript::GetPipelineArrayFromTranslatorPipelines

Source/Runtime/Interchange/Engine/Private/InterchangeProjectSettings.cpp, строка 308 · function

```
TArray<UInterchangePipelineBase * > UInterchangeProjectSettingsScript::GetPipelineArrayFromTranslatorPipelines(const FInterchangeTranslatorPipelines & InterchangeTranslatorPipeline)
```

Возвращает результат UE::Interchange::Private::GetPipelineArrayFromSoftObjectArray с аргументами InterchangeTranslatorPipeline.Pipelines. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–311

```
310 Возвращает UE::Interchange::Private::GetPipelineArrayFromSoftObjectArray(InterchangeTranslatorPipeline.Pipelines)
```

<a id="sym-1448372"></a>

## UInterchangeProjectSettingsScript::GetPipelineStackFromSourceData

Source/Runtime/Interchange/Engine/Private/InterchangeProjectSettings.cpp, строка 313 · function

```
TArray<UInterchangePipelineBase * > UInterchangeProjectSettingsScript::GetPipelineStackFromSourceData(const bool bIsSceneImport,const UInterchangeSourceData * SourceData)
```

AST · строки 313–348

```
315 Объявляет — TArray<UInterchangePipelineBase*> ResultPipelines;
316 Объявляет — FName DefaultStackName = FInterchangeProjectSettingsUtils::GetDefaultPipelineStackName(bIsSceneImport, *SourceData);
317 Объявляет — const FInterchangeImportSettings& ImportSettings = FInterchangeProjectSettingsUtils::GetDefaultImportSettings(bIsSceneImport);
318 Если (!ImportSettings.PipelineStacks.Contains(DefaultStackName))
320   Возвращает ResultPipelines
323 Объявляет — const FInterchangePipelineStack* InterchangePipelineStack = ImportSettings.PipelineStacks.Find(DefaultStackName);
324 Если (!InterchangePipelineStack)
326   Возвращает ResultPipelines
329 Объявляет — UE::Interchange::FScopedTranslator ScopedTranslator(SourceData);
330 Объявляет — const TArray<FSoftObjectPath>* Pipelines = &InterchangePipelineStack->Pipelines;
332 Перебор — for (const FInterchangeTranslatorPipelines& TranslatorPipelines : InterchangePipelineStack->PerTranslatorPipelines)
334   Объявляет — const UClass* TranslatorClass = TranslatorPipelines.Translator.LoadSynchronous();
335   Если (ScopedTranslator.GetTranslator() && ScopedTranslator.GetTranslator()->IsA(TranslatorClass))
337     Записывает в Pipelines значение &TranslatorPipelines.Pipelines
338     Выходит из ближайшего цикла или switch — break;
342 Если (Pipelines)
345   Записывает в ResultPipelines значение UE::Interchange::Private::GetPipelineArrayFromSoftObjectArray(*Pipelines)
347 Возвращает ResultPipelines
```

<a id="sym-1448373"></a>

## UInterchangeEditorSettings::SetUsedGroupName

Source/Runtime/Interchange/Engine/Private/InterchangeProjectSettings.cpp, строка 350 · function

```
void UInterchangeEditorSettings::SetUsedGroupName(const FName & InUsedGroupName)
```

AST · строки 350–355

```
352 Записывает в UsedGroupName значение InUsedGroupName
354 Вызывает UpdateUsedGroupUIDFromGroupName()
```

<a id="sym-1448374"></a>

## UInterchangeEditorSettings::GetSelectableItems

Source/Runtime/Interchange/Engine/Private/InterchangeProjectSettings.cpp, строка 357 · function

```
TArray<FName> UInterchangeEditorSettings::GetSelectableItems() const
```

Возвращает результат FInterchangeProjectSettingsUtils::GetGroupNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–360

```
359 Возвращает FInterchangeProjectSettingsUtils::GetGroupNames()
```

<a id="sym-1448375"></a>

## UInterchangeEditorSettings::UpdateUsedGroupName

Source/Runtime/Interchange/Engine/Private/InterchangeProjectSettings.cpp, строка 362 · function

```
void UInterchangeEditorSettings::UpdateUsedGroupName()
```

AST · строки 362–381

```
364 Объявляет — FInterchangeGroup::EUsedGroupStatus UsedGroupStatus;
365 Объявляет — const FInterchangeGroup& UsedInterchangeGroup = FInterchangeProjectSettingsUtils::GetUsedGroup(UsedGroupStatus);
367 Выбор ветви — switch (UsedGroupStatus)
369   Ветка FInterchangeGroup::NotSet
370     Записывает в UsedGroupName значение FName()
371     Выходит из ближайшего цикла или switch — break;
372   Ветка FInterchangeGroup::SetAndValid
373     Записывает в UsedGroupName значение UsedInterchangeGroup.DisplayName
374     Выходит из ближайшего цикла или switch — break;
375   Ветка FInterchangeGroup::SetAndInvalid
376     Записывает в UsedGroupName значение FName("Invalid Group Used, Defaulting to No Group usage.")
377     Выходит из ближайшего цикла или switch — break;
378   Ветка default
379     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1448376"></a>

## UInterchangeEditorSettings::UpdateUsedGroupUIDFromGroupName

Source/Runtime/Interchange/Engine/Private/InterchangeProjectSettings.cpp, строка 383 · function

```
void UInterchangeEditorSettings::UpdateUsedGroupUIDFromGroupName()
```

AST · строки 383–397

```
385 Записывает в UsedGroupUID значение FGuid()
387 Объявляет — const UInterchangeProjectSettings* ImportSettings = GetDefault<UInterchangeProjectSettings>();
388 Перебор — for (const FInterchangeGroup& Group : ImportSettings->InterchangeGroups)
390   Если (Group.DisplayName == UsedGroupName)
392     Записывает в UsedGroupUID значение Group.UniqueID
396 Вызывает UpdateUsedGroupName()
```

<a id="sym-1448377"></a>

## UInterchangeEditorSettings::PostEditChangeProperty

Source/Runtime/Interchange/Engine/Private/InterchangeProjectSettings.cpp, строка 400 · function

```
void UInterchangeEditorSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 400–411

```
402 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
404 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.MemberProperty;
405 Объявляет — const FString PropertyName = PropertyThatChanged ? PropertyThatChanged->GetName() : TEXT("");
407 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UInterchangeEditorSettings, UsedGroupName))
409   Вызывает UpdateUsedGroupUIDFromGroupName()
```

<a id="sym-1448378"></a>

## UInterchangeEditorSettings::PostInitProperties

Source/Runtime/Interchange/Engine/Private/InterchangeProjectSettings.cpp, строка 413 · function

```
void UInterchangeEditorSettings::PostInitProperties()
```

AST · строки 413–418

```
415 Вызывает Super::PostInitProperties()
417 Вызывает UpdateUsedGroupName()
```

<a id="sym-1448379"></a>

## UInterchangePythonPipelineBase::PostEditChangeProperty

Source/Runtime/Interchange/Engine/Private/InterchangePythonPipelineBase.cpp, строка 15 · function

```
void UInterchangePythonPipelineBase::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 15–33

```
18 Объявляет — UObject* CurrentOuter = GetOuter();
19 Цикл с условием — while(CurrentOuter)
21   Если (UInterchangePythonPipelineAsset* PythonPipelineAsset = Cast<UInterchangePythonPipelineAsset>(CurrentOuter))
23     Вызывает PythonPipelineAsset->SetupFromPipeline(this, false)
24     Выходит из ближайшего цикла или switch — break;
26   Если (CurrentOuter->IsA<UPackage>())
28     Выходит из ближайшего цикла или switch — break;
30   Записывает в CurrentOuter значение CurrentOuter->GetOuter()
```

<a id="sym-1448380"></a>

## UInterchangePythonPipelineAsset::PostLoad

Source/Runtime/Interchange/Engine/Private/InterchangePythonPipelineBase.cpp, строка 36 · function

```
void UInterchangePythonPipelineAsset::PostLoad()
```

AST · строки 36–41

```
38 Вызывает GetPackage()->SetPackageFlags(PKG_EditorOnly)
39 Вызывает Super::PostLoad()
40 Вызывает GeneratePipeline()
```

<a id="sym-1448381"></a>

## UInterchangePythonPipelineAsset::PostEditChangeProperty

Source/Runtime/Interchange/Engine/Private/InterchangePythonPipelineBase.cpp, строка 44 · function

```
void UInterchangePythonPipelineAsset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 44–52

```
46 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UInterchangePythonPipelineAsset, PythonClass))
49   Вызывает JsonDefaultProperties.Empty()
50   Вызывает GeneratePipeline()
```

<a id="sym-1448382"></a>

## UInterchangePythonPipelineAsset::GeneratePipeline

Source/Runtime/Interchange/Engine/Private/InterchangePythonPipelineBase.cpp, строка 55 · function

```
void UInterchangePythonPipelineAsset::GeneratePipeline()
```

AST · строки 55–70

```
57 Записывает в GeneratedPipeline значение nullptr
58 Если (UClass* LoadedClass = PythonClass.LoadSynchronous())
60   Записывает в GeneratedPipeline значение NewObject<UInterchangePythonPipelineBase>(this, LoadedClass)
62   Объявляет — TSharedPtr<FJsonObject> RootObject;
63   Объявляет — TSharedRef< TJsonReader<> > JsonReader = TJsonReaderFactory<>::Create(JsonDefaultProperties);
64   Если (FJsonSerializer::Deserialize(JsonReader, RootObject))
66     Объявляет — const TSharedPtr<FJsonObject> JsonPipelineProperties = RootObject->GetObjectField(TEXT("GeneratedPipeline"));
67     Вызывает FJsonObjectConverter::JsonObjectToUStruct(JsonPipelineProperties.ToSharedRef(), LoadedClass, GeneratedPipeline, 0, 0)
```

<a id="sym-1448383"></a>

## UInterchangePythonPipelineAsset::SetupFromPipeline

Source/Runtime/Interchange/Engine/Private/InterchangePythonPipelineBase.cpp, строка 72 · function

```
void UInterchangePythonPipelineAsset::SetupFromPipeline(const UInterchangePythonPipelineBase * PythonPipeline,const bool bRegeneratePipeline)
```

AST · строки 72–102

```
74 Если (!PythonPipeline)
76   Завершает вызов без значения
79 Записывает в PythonClass значение PythonPipeline->GetClass()
80 Вызывает JsonDefaultProperties.Empty()
81 Если (UClass* LoadedClass = PythonClass.LoadSynchronous())
83   Объявляет — TSharedRef<FJsonObject> RootObject = MakeShareable(new FJsonObject);
84   Объявляет — TSharedRef<FJsonObject> PipelinePropertiesObject = MakeShareable(new FJsonObject);
85   Если (FJsonObjectConverter::UStructToJsonObject(LoadedClass, PythonPipeline, PipelinePropertiesObject, 0, 0))
87     Вызывает RootObject->SetField(TEXT("GeneratedPipeline"), MakeShareable(new FJsonValueObject(PipelinePropertiesObject)))
90   Объявляет — FString Json;
91   Объявляет — TSharedRef<TJsonWriter<> > JsonWriter = TJsonWriterFactory<>::Create(&Json, 0);
92   Если (FJsonSerializer::Serialize(RootObject, JsonWriter))
94     Записывает в JsonDefaultProperties значение Json
98 Если (bRegeneratePipeline)
100   Вызывает GeneratePipeline()
```

<a id="sym-1448384"></a>

## UInterchangeSceneImportAsset::~UInterchangeSceneImportAsset

Source/Runtime/Interchange/Engine/Private/InterchangeSceneImportAsset.cpp, строка 21 · function

```
UInterchangeSceneImportAsset::~UInterchangeSceneImportAsset()
```

AST · строки 21–30

```
23 Ветка препроцессора — #if WITH_EDITOR
24   Если (bWorldRenameCallbacksRegistered)
26     Вызывает FWorldDelegates::OnPreWorldRename.RemoveAll(this)
27     Вызывает FWorldDelegates::OnPostWorldRename.RemoveAll(this)
```

<a id="sym-1448385"></a>

## UInterchangeSceneImportAsset::GetAssetRegistryTags

Source/Runtime/Interchange/Engine/Private/InterchangeSceneImportAsset.cpp, строка 32 · function

```
void UInterchangeSceneImportAsset::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

AST · строки 32–37

```
34 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
35 Вызывает Super::GetAssetRegistryTags(OutTags)
36 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1448386"></a>

## UInterchangeSceneImportAsset::GetAssetRegistryTags

Source/Runtime/Interchange/Engine/Private/InterchangeSceneImportAsset.cpp, строка 39 · function

```
void UInterchangeSceneImportAsset::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 39–49

```
41 Ветка препроцессора — #if WITH_EDITORONLY_DATA
42   Если (AssetImportData)
44     Вызывает Context.AddTag(FAssetRegistryTag(SourceFileTagName(), AssetImportData->GetSourceData().ToJson(), FAssetRegistryTag::TT_Hidden))
48 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-1448387"></a>

## UInterchangeSceneImportAsset::PostLoad

Source/Runtime/Interchange/Engine/Private/InterchangeSceneImportAsset.cpp, строка 51 · function

```
void UInterchangeSceneImportAsset::PostLoad()
```

AST · строки 51–62

```
53 Вызывает Super::PostLoad()
55 Ветка препроцессора — #if WITH_EDITORONLY_DATA
56   Вызывает UpdateSceneObjects()
59 Ветка препроцессора — #if WITH_EDITOR
60   Вызывает RegisterWorldRenameCallbacks()
```

<a id="sym-1448388"></a>

## UInterchangeSceneImportAsset::RegisterWorldRenameCallbacks

Source/Runtime/Interchange/Engine/Private/InterchangeSceneImportAsset.cpp, строка 65 · function

```
void UInterchangeSceneImportAsset::RegisterWorldRenameCallbacks()
```

AST · строки 65–73

```
67 Если (!bWorldRenameCallbacksRegistered)
69   Записывает в bWorldRenameCallbacksRegistered значение true
70   Вызывает FWorldDelegates::OnPreWorldRename.AddUObject(this, &UInterchangeSceneImportAsset::OnPreWorldRename)
71   Вызывает FWorldDelegates::OnPostWorldRename.AddUObject(this, &UInterchangeSceneImportAsset::OnPostWorldRename)
```

<a id="sym-1448389"></a>

## UInterchangeSceneImportAsset::OnPreWorldRename

Source/Runtime/Interchange/Engine/Private/InterchangeSceneImportAsset.cpp, строка 75 · function

```
void UInterchangeSceneImportAsset::OnPreWorldRename(UWorld * World,const TCHAR * InName,UObject * NewOuter,ERenameFlags Flags,bool & bShouldFailRename)
```

AST · строки 75–85

```
79 Если (PreviousWorldPath.IsEmpty())
81   Записывает в PreviousWorldPath значение World->GetOutermost()->GetPathName()
82   Записывает в PreviousWorldName значение World->GetName()
83   Записывает в PreviousLevelName значение World->GetCurrentLevel()->GetName()
```

<a id="sym-1448390"></a>

## UInterchangeSceneImportAsset::OnPostWorldRename

Source/Runtime/Interchange/Engine/Private/InterchangeSceneImportAsset.cpp, строка 87 · function

```
void UInterchangeSceneImportAsset::OnPostWorldRename(UWorld * World)
```

AST · строки 87–128

```
89 Вызывает PreEditChange(nullptr)
91 Объявляет — TArray< FSoftObjectPath> EntriesToUpdate;
92 Вызывает EntriesToUpdate.Reserve(SceneObjects.Num())
94 Перебор — for (TPair<FSoftObjectPath, FString>& SceneObject : SceneObjects)
96   Если (SceneObject.Key.GetAssetPathString().StartsWith(PreviousWorldPath))
98     Вызывает EntriesToUpdate.Add(SceneObject.Key)
102 Объявляет — FString NewWorldPath = World->GetOutermost()->GetPathName();
103 Объявляет — FString NewWorldName = World->GetName();
104 Объявляет — FString NewPrefix = World->GetCurrentLevel()->GetName() + TEXT(".");
106 Перебор — for (FSoftObjectPath& EntryToRemove : EntriesToUpdate)
108   Объявляет — FString UniqueID;
109   Вызывает SceneObjects.RemoveAndCopyValue(EntryToRemove, UniqueID)
111   Объявляет — UInterchangeFactoryBaseNode* FactoryNode = AssetImportData->GetStoredFactoryNode(UniqueID);
112   Если (ensure(FactoryNode))
114     Объявляет — const FString DisplayName = FactoryNode->GetDisplayLabel();
115     Объявляет — const FSoftObjectPath ObjectPath{ FTopLevelAssetPath(FName(NewWorldPath), FName(NewWorldName)), NewPrefix + DisplayName };
117     Вызывает FactoryNode->SetCustomReferenceObject(ObjectPath)
118     Вызывает SceneObjects.Add(ObjectPath, UniqueID)
123 Вызывает PreviousWorldPath.Empty()
124 Вызывает PreviousWorldName.Empty()
125 Вызывает PreviousLevelName.Empty()
127 Вызывает PostEditChange()
```

<a id="sym-1448391"></a>

## UInterchangeSceneImportAsset::AddAssetUserData

Source/Runtime/Interchange/Engine/Private/InterchangeSceneImportAsset.cpp, строка 131 · function

```
void UInterchangeSceneImportAsset::AddAssetUserData(UAssetUserData * InUserData)
```

AST · строки 131–144

```
133 Ветка препроцессора — #if WITH_EDITORONLY_DATA
134   Если ( InUserData != nullptr )
136     Объявляет — UAssetUserData* ExistingData = GetAssetUserDataOfClass( InUserData->GetClass() );
137     Если ( ExistingData != nullptr )
139       Вызывает AssetUserData.Remove( ExistingData )
141     Вызывает AssetUserData.Add( InUserData )
```

<a id="sym-1448392"></a>

## UInterchangeSceneImportAsset::GetAssetUserDataOfClass

Source/Runtime/Interchange/Engine/Private/InterchangeSceneImportAsset.cpp, строка 146 · function

```
UAssetUserData * UInterchangeSceneImportAsset::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 146–160

```
148 Ветка препроцессора — #if WITH_EDITORONLY_DATA
149   Цикл — for ( int32 DataIdx = 0; DataIdx < AssetUserData.Num(); DataIdx++ )
151     Объявляет — UAssetUserData* Datum = AssetUserData[DataIdx];
152     Если ( Datum != nullptr && Datum->IsA( InUserDataClass ) )
154       Возвращает Datum
158 Возвращает nullptr
```

<a id="sym-1448393"></a>

## UInterchangeSceneImportAsset::RemoveUserDataOfClass

Source/Runtime/Interchange/Engine/Private/InterchangeSceneImportAsset.cpp, строка 162 · function

```
void UInterchangeSceneImportAsset::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 162–175

```
164 Ветка препроцессора — #if WITH_EDITORONLY_DATA
165   Цикл — for ( int32 DataIdx = 0; DataIdx < AssetUserData.Num(); DataIdx++ )
167     Объявляет — UAssetUserData* Datum = AssetUserData[DataIdx];
168     Если ( Datum != nullptr && Datum->IsA(InUserDataClass ) )
170       Вызывает AssetUserData.RemoveAt( DataIdx )
171       Завершает вызов без значения
```

<a id="sym-1448394"></a>

## UInterchangeSceneImportAsset::GetAssetUserDataArray

Source/Runtime/Interchange/Engine/Private/InterchangeSceneImportAsset.cpp, строка 177 · function

```
const TArray<UAssetUserData * > * UInterchangeSceneImportAsset::GetAssetUserDataArray() const
```

AST · строки 177–184

```
179 Ветка препроцессора — #if WITH_EDITORONLY_DATA
180   Возвращает &ToRawPtrTArrayUnsafe(AssetUserData)
181   Ветка препроцессора — #else
182     Возвращает nullptr
```

<a id="sym-1448395"></a>

## UInterchangeSceneImportAsset::UpdateSceneObjects

Source/Runtime/Interchange/Engine/Private/InterchangeSceneImportAsset.cpp, строка 186 · function

```
void UInterchangeSceneImportAsset::UpdateSceneObjects()
```

AST · строки 186–207

```
188 Ветка препроцессора — #if WITH_EDITORONLY_DATA
189   Вызывает ensure(AssetImportData)
191   Вызывает SceneObjects.Reset()
193   Вызывает AssetImportData->GetNodeContainer()->IterateNodesOfType<UInterchangeFactoryBaseNode>( [this](const FString& NodeUid, UInterchangeFactoryBaseNode* FactoryNode) { if (FactoryNode) { FSoftObjectPath ObjectPath; if (FactoryNode->GetCustomReferenceObject(ObjectPath)) { this->SceneObjects.Add(ObjectPath, NodeUid); } } } )
```

<a id="sym-1448396"></a>

## UInterchangeSceneImportAsset::UpdateSceneObjects::__anonf300c4a00102

Source/Runtime/Interchange/Engine/Private/InterchangeSceneImportAsset.cpp, строка 195 · function

```
UInterchangeSceneImportAsset::UpdateSceneObjects::__anonf300c4a00102(const FString& NodeUid, UInterchangeFactoryBaseNode* FactoryNode)
```

Лямбда AST · строки 195–204

```
194 Захват лямбды — [this]
196 Если (FactoryNode)
198   Объявляет — FSoftObjectPath ObjectPath;
199   Если (FactoryNode->GetCustomReferenceObject(ObjectPath))
201     Вызывает this->SceneObjects.Add(ObjectPath, NodeUid)
```

<a id="sym-1448397"></a>

## UInterchangeSceneImportAsset::GetSceneObject

Source/Runtime/Interchange/Engine/Private/InterchangeSceneImportAsset.cpp, строка 209 · function

```
UObject * UInterchangeSceneImportAsset::GetSceneObject(const FString & PackageName,const FString & AssetName,const FString & SubPathString) const
```

AST · строки 209–249

```
211 Ветка препроцессора — #if WITH_EDITORONLY_DATA
212   Объявляет — const FSoftObjectPath ObjectPath( FTopLevelAssetPath(FName(PackageName), FName(AssetName)), SubPathString);
213   Объявляет — const FName ObjectSubPathBaseName = FActorSpawnUtils::GetBaseName(*SubPathString);
215   Объявляет — UObject* SceneObject = nullptr;
216   Перебор — for (const TPair<FSoftObjectPath, FString>& SceneObjectPair : SceneObjects)
218     Объявляет — const FSoftObjectPath& SceneObjectPath = SceneObjectPair.Key;
220     Если (SceneObjectPath.GetLongPackageFName() == ObjectPath.GetLongPackageFName() && SceneObjectPath.GetAssetFName() == ObjectPath.GetAssetFName())
224       Объявляет — const FString SceneObjectSubPathString = SceneObjectPath.GetSubPathString();
225       Если (SceneObjectSubPathString.Contains(SubPathString) && FActorSpawnUtils::GetBaseName(*SceneObjectSubPathString) == ObjectSubPathBaseName)
228         Записывает в SceneObject значение SceneObjectPath.TryLoad()
229         Выходит из ближайшего цикла или switch — break;
234   Если (SceneObject)
236     Если (IsValid(SceneObject))
238       Возвращает SceneObject
243     Вызывает SceneObject->UObject::Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
248 Возвращает nullptr
```

<a id="sym-1448398"></a>

## UInterchangeSceneImportAsset::GetFactoryNodeFromPath

Source/Runtime/Interchange/Engine/Private/InterchangeSceneImportAsset.cpp, строка 251 · function

```
const UInterchangeFactoryBaseNode * UInterchangeSceneImportAsset::GetFactoryNodeFromPath(const FString & PackageName,const FString & AssetName,const FString & SubPathString) const
```

AST · строки 251–259

```
253 Ветка препроцессора — #if WITH_EDITORONLY_DATA
254   Объявляет — const FSoftObjectPath ObjectPath(FTopLevelAssetPath(FName(PackageName), FName(AssetName)), SubPathString);
255   Возвращает GetFactoryNodeFromPath(ObjectPath)
256   Ветка препроцессора — #else
257     Возвращает nullptr
```

<a id="sym-1448399"></a>

## UInterchangeSceneImportAsset::GetFactoryNodeFromPath

Source/Runtime/Interchange/Engine/Private/InterchangeSceneImportAsset.cpp, строка 261 · function

```
const UInterchangeFactoryBaseNode * UInterchangeSceneImportAsset::GetFactoryNodeFromPath(const FSoftObjectPath & SoftObjectPath) const
```

AST · строки 261–291

```
263 Ветка препроцессора — #if WITH_EDITORONLY_DATA
264   Если (!ensure(AssetImportData))
266     Возвращает nullptr
269   Объявляет — const FName ObjectSubPathBaseName = FActorSpawnUtils::GetBaseName(*SoftObjectPath.GetSubPathString());
270   Объявляет — const FString SoftObjectPathSubPathString = SoftObjectPath.GetSubPathString();
272   Объявляет — UObject* SceneObject = nullptr;
273   Перебор — for (const TPair<FSoftObjectPath, FString>& SceneObjectPair : SceneObjects)
275     Объявляет — const FSoftObjectPath& SceneObjectPath = SceneObjectPair.Key;
276     Если (SceneObjectPath.GetLongPackageFName() == SoftObjectPath.GetLongPackageFName() && SceneObjectPath.GetAssetFName() == SoftObjectPath.GetAssetFName())
280       Объявляет — const FString SceneObjectSubPathString = SceneObjectPath.GetSubPathString();
281       Если (SceneObjectSubPathString.Contains(SoftObjectPathSubPathString) && FActorSpawnUtils::GetBaseName(*SceneObjectSubPathString) == ObjectSubPathBaseName)
284         Возвращает AssetImportData->GetStoredFactoryNode(SceneObjectPair.Value)
290 Возвращает nullptr
```

<a id="sym-1448400"></a>

## UInterchangeSceneImportAsset::GetFactoryNodeFromUniqueID

Source/Runtime/Interchange/Engine/Private/InterchangeSceneImportAsset.cpp, строка 293 · function

```
const UInterchangeFactoryBaseNode * UInterchangeSceneImportAsset::GetFactoryNodeFromUniqueID(const FString & InNodeUniqueId) const
```

AST · строки 293–305

```
295 Ветка препроцессора — #if WITH_EDITORONLY_DATA
296   Если (!ensure(AssetImportData))
298     Возвращает nullptr
301   Возвращает AssetImportData->GetStoredFactoryNode(InNodeUniqueId)
302   Ветка препроцессора — #else
303     Возвращает nullptr
```

<a id="sym-1448401"></a>

## UInterchangeSceneImportAsset::GetFactoryNodesOfClass

Source/Runtime/Interchange/Engine/Private/InterchangeSceneImportAsset.cpp, строка 307 · function

```
TArray<const UInterchangeFactoryBaseNode * > UInterchangeSceneImportAsset::GetFactoryNodesOfClass(const UClass * Class) const
```

AST · строки 307–332

```
309 Ветка препроцессора — #if WITH_EDITORONLY_DATA
310   Если (!ensure(AssetImportData && Class && Class->IsChildOf(UInterchangeFactoryBaseNode::StaticClass())))
312     Возвращает {}
315   Если (UInterchangeBaseNodeContainer* Container = AssetImportData->GetNodeContainer())
317     Объявляет — TArray<const UInterchangeFactoryBaseNode*> FactoryNodes;
319     Вызывает Container->IterateNodes([&FactoryNodes, Class](const FString& NodeUid, UInterchangeBaseNode* Node) { if (Node && Node->IsA(Class)) { FactoryNodes.Add(Cast<UInterchangeFactoryBaseNode>(Node)); } })
327     Возвращает FactoryNodes
331 Возвращает {}
```

<a id="sym-1448402"></a>

## UInterchangeSceneImportAsset::GetFactoryNodesOfClass::__anonf300c4a00202

Source/Runtime/Interchange/Engine/Private/InterchangeSceneImportAsset.cpp, строка 320 · function

```
UInterchangeSceneImportAsset::GetFactoryNodesOfClass::__anonf300c4a00202(const FString& NodeUid, UInterchangeBaseNode* Node)
```

Лямбда AST · строки 320–325

```
319 Захват лямбды — [&FactoryNodes, Class]
321 Если (Node && Node->IsA(Class))
323   Вызывает FactoryNodes.Add(Cast<UInterchangeFactoryBaseNode>(Node))
```

<a id="sym-1448403"></a>

## UInterchangeSceneImportAsset::GetSceneSoftObjectPaths

Source/Runtime/Interchange/Engine/Private/InterchangeSceneImportAsset.cpp, строка 334 · function

```
void UInterchangeSceneImportAsset::GetSceneSoftObjectPaths(TArray<FSoftObjectPath> & SoftObjectPaths) const
```

AST · строки 334–344

```
336 Ветка препроцессора — #if WITH_EDITORONLY_DATA
337   Вызывает SoftObjectPaths.Reserve(SceneObjects.Num())
339   Перебор — for (const TPair< FSoftObjectPath, FString >& Entry : SceneObjects)
341     Вызывает SoftObjectPaths.Add(Entry.Key)
```

<a id="sym-1448404"></a>

## UInterchangeSceneImportAsset::ContainsObject

Source/Runtime/Interchange/Engine/Private/InterchangeSceneImportAsset.cpp, строка 346 · function

```
bool UInterchangeSceneImportAsset::ContainsObject(const FSoftObjectPath & SoftObjectPath) const
```

AST · строки 346–353

```
348 Ветка препроцессора — #if WITH_EDITORONLY_DATA
349   Возвращает SceneObjects.Contains(SoftObjectPath)
350   Ветка препроцессора — #else
351     Возвращает false
```

<a id="sym-1448405"></a>

## UE::Interchange::Private::ObjectDeletionUtils::PurgeObject

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskCompletion.cpp, строка 26 · function

```
void UE::Interchange::Private::ObjectDeletionUtils::PurgeObject(UObject * Object)
```

AST · строки 26–36

```
28 Если (Object)
30   Вызывает Object->ClearFlags(RF_Standalone | RF_Public | RF_Transactional)
31   Вызывает Object->ClearInternalFlags(EInternalObjectFlags::Async)
32   Вызывает Object->SetFlags(RF_Transient)
33   Вызывает Object->MarkAsGarbage()
34   Вызывает Object->UObject::Rename(nullptr, GetTransientPackage(), REN_NonTransactional | REN_DontCreateRedirectors)
```

<a id="sym-1448406"></a>

## UE::Interchange::FTaskPreCompletion_GameThread::Execute

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskCompletion.cpp, строка 39 · function

```
void UE::Interchange::FTaskPreCompletion_GameThread::Execute()
```

Границы Ctags с фрагментами · строки 39–192

```
41 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::Interchange::FTaskPreCompletion_GameThread::DoTask)
42 Ветка препроцессора — #if INTERCHANGE_TRACE_ASYNCHRONOUS_TASK_ENABLED
43   Вызывает INTERCHANGE_TRACE_ASYNCHRONOUS_TASK(PreCompletion)
46 Вызывает LLM_SCOPE_BYNAME(TEXT("Interchange"))
48 Вызывает check(IsInGameThread())
50 Объявляет — TSharedPtr<FImportAsyncHelper, ESPMode::ThreadSafe> AsyncHelper = WeakAsyncHelper.Pin();
51 Вызывает check(AsyncHelper.IsValid())
53 Объявляет — UInterchangeResultsContainer* Results = AsyncHelper->AssetImportResult->GetResults();
55 Объявляет — bool bIsAsset = true;
57 Объявляет — auto IterationCallback = [&AsyncHelper, &Results, &bIsAsset](int32 SourceIndex, const TArray<FImportAsyncHelper::FImportedObjectInfo>& ImportedObjects) { LLM_SCOPE_BYNAME(TEXT("Interchange")); //Verify if the task was cancel if (AsyncHelper->bCancel) { for (const FImportAsyncHelper::FImportedObjectInfo& ObjectInfo : ImportedObjects) { //Cancel factories so they can do proper cleanup if (ObjectInfo.Factory) { ObjectInfo.Factory->Cancel(); } } //Skip if cancel return; } const bool bCallPostImportGameThreadCallback = ensure(AsyncHelper->SourceDatas.IsValidIndex(SourceIndex)); UInterchangeFactoryBase::FSetupObjectParams Arguments; Arguments.SourceData = AsyncHelper->SourceDatas[SourceIndex]; Arguments.NodeContainer = AsyncHelper->BaseNodeContainers[SourceIndex].Get(); Arguments.Pipelines = AsyncHelper->Pipelines; Arguments.OriginalPipelines = AsyncHelper->OriginalPipelines; Arguments.Translator = AsyncHelper->Translators[SourceIndex]; //First iteration to call SetupObject_GameThread and pipeline ExecutePostFactoryPipeline for (const FImportAsyncHelper::FImportedObjectInfo& ObjectInfo : ImportedObjects) { UObject* ImportedObject = ObjectInfo.GetImportedObject(); //In case Some factory code cannot run outside of the main thread we offer this callback to finish the work before calling post edit change (building the asset) if (bCallPostImportGameThreadCallback && ObjectInfo.Factory) { Arguments.ImportedObject = ImportedObject; Arguments.FactoryNode = ObjectInfo.FactoryNode; Arguments.NodeUniqueID = ObjectInfo.FactoryNode ? ObjectInfo.FactoryNode->GetUniqueID() : FString(); Arguments.bIsReimport = ObjectInfo.bIsReimport; ObjectInfo.Factory->SetupObject_GameThread(Arguments); } if (ImportedObject == nullptr || !IsValid(ImportedObject)) { continue; } UInterchangeResultSuccess* Message = Results->Add<UInterchangeResultSuccess>(); Message->SourceAssetName = AsyncHelper->SourceDatas[SourceIndex]->GetFilename(); Message->DestinationAssetName = ImportedObject->GetPathName(); Message->AssetType = ImportedObject->GetClass(); //Clear any async flag from the created asset and all its subobjects const EInternalObjectFlags AsyncFlags = EInternalObjectFlags::Async; ImportedObject->ClearInternalFlags(AsyncFlags); TArray<UObject*> ImportedSubobjects; GetObjectsWithOuter(ImportedObject, ImportedSubobjects, EGetObjectsFlags::IncludeNestedObjects); for (UObject* ImportedSubobject : ImportedSubobjects) { ImportedSubobject->ClearInternalFlags(AsyncFlags); } //Make sure the package is dirty ImportedObject->MarkPackageDirty(); if (!bIsAsset) { if (AActor* Actor = Cast<AActor>(ImportedObject)) { #if WITH_EDITOR Message->AssetFriendlyName = Actor->GetActorLabel(); #endif Actor->RegisterAllComponents(); } else if (UActorComponent* Component = Cast<UActorComponent>(ImportedObject)) { Component->RegisterComponent(); } } for (UInterchangePipelineBase* PipelineBase : AsyncHelper->Pipelines) { PipelineBase->ScriptedExecutePostFactoryPipeline(AsyncHelper->BaseNodeContainers[SourceIndex].Get() , ObjectInfo.FactoryNode ? ObjectInfo.FactoryNode->GetUniqueID() : FString() , ImportedObject , ObjectInfo.bIsReimport); } } #if WITH_EDITOR //Second iteration to call BuildObject for (const FImportAsyncHelper::FImportedObjectInfo& ObjectInfo : ImportedObjects) { UObject* ImportedObject = ObjectInfo.GetImportedObject(); if (ImportedObject == nullptr || !IsValid(ImportedObject)) { continue; } //The base class of the factory will call posteditchange, but other factory can instead simply build //the asset asynchronously and the post edit change will be call later Arguments.ImportedObject = ImportedObject; Arguments.FactoryNode = ObjectInfo.FactoryNode; Arguments.NodeUniqueID = ObjectInfo.FactoryNode ? ObjectInfo.FactoryNode->GetUniqueID() : FString(); Arguments.bIsReimport = ObjectInfo.bIsReimport; ObjectInfo.Factory->BuildObject_GameThread(Arguments, ObjectInfo.bPostEditChangeCalled); } #endif //WITH_EDITOR //Third iteration to register the assets for (const FImportAsyncHelper::FImportedObjectInfo& ObjectInfo : ImportedObjects) { UObject* ImportedObject = ObjectInfo.GetImportedObject(); if (ImportedObject == nullptr || !IsValid(ImportedObject)) { continue; } //Register the assets if (bIsAsset) { AsyncHelper->AssetImportResult->AddImportedObject(ImportedObject); } else { AsyncHelper->SceneImportResult->AddImportedObject(ImportedObject); } } };
186 Записывает в bIsAsset значение true
187 Вызывает AsyncHelper->IterateImportedAssetsPerSourceIndex(IterationCallback)
190 Записывает в bIsAsset значение false
191 Вызывает AsyncHelper->IterateImportedSceneObjectsPerSourceIndex(IterationCallback)
```

<a id="sym-1448407"></a>

## UE::Interchange::FTaskPreCompletion_GameThread::Execute::__anon5c9a00d90102

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskCompletion.cpp, строка 58 · function

```
UE::Interchange::FTaskPreCompletion_GameThread::Execute::__anon5c9a00d90102(int32 SourceIndex, const TArray<FImportAsyncHelper::FImportedObjectInfo>& ImportedObjects)
```

Лямбда AST · строки 58–183

```
57 Захват лямбды — [&AsyncHelper, &Results, &bIsAsset]
59 Вызывает LLM_SCOPE_BYNAME(TEXT("Interchange"))
61 Если (AsyncHelper->bCancel)
63   Перебор — for (const FImportAsyncHelper::FImportedObjectInfo& ObjectInfo : ImportedObjects)
66     Если (ObjectInfo.Factory)
68       Вызывает ObjectInfo.Factory->Cancel()
72   Завершает вызов без значения
75 Объявляет — const bool bCallPostImportGameThreadCallback = ensure(AsyncHelper->SourceDatas.IsValidIndex(SourceIndex));
77 Объявляет — UInterchangeFactoryBase::FSetupObjectParams Arguments;
78 Записывает в Arguments.SourceData значение AsyncHelper->SourceDatas[SourceIndex]
79 Записывает в Arguments.NodeContainer значение AsyncHelper->BaseNodeContainers[SourceIndex].Get()
80 Записывает в Arguments.Pipelines значение AsyncHelper->Pipelines
81 Записывает в Arguments.OriginalPipelines значение AsyncHelper->OriginalPipelines
82 Записывает в Arguments.Translator значение AsyncHelper->Translators[SourceIndex]
85 Перебор — for (const FImportAsyncHelper::FImportedObjectInfo& ObjectInfo : ImportedObjects)
87   Объявляет — UObject* ImportedObject = ObjectInfo.GetImportedObject();
89   Если (bCallPostImportGameThreadCallback && ObjectInfo.Factory)
91     Записывает в Arguments.ImportedObject значение ImportedObject
92     Записывает в Arguments.FactoryNode значение ObjectInfo.FactoryNode
93     Записывает в Arguments.NodeUniqueID значение ObjectInfo.FactoryNode ? ObjectInfo.FactoryNode->GetUniqueID() : FString()
94     Записывает в Arguments.bIsReimport значение ObjectInfo.bIsReimport
95     Вызывает ObjectInfo.Factory->SetupObject_GameThread(Arguments)
98   Если (ImportedObject == nullptr || !IsValid(ImportedObject))
100     Переходит к следующей итерации — continue;
103   Объявляет — UInterchangeResultSuccess* Message = Results->Add<UInterchangeResultSuccess>();
104   Записывает в Message->SourceAssetName значение AsyncHelper->SourceDatas[SourceIndex]->GetFilename()
105   Записывает в Message->DestinationAssetName значение ImportedObject->GetPathName()
106   Записывает в Message->AssetType значение ImportedObject->GetClass()
109   Объявляет — const EInternalObjectFlags AsyncFlags = EInternalObjectFlags::Async;
110   Вызывает ImportedObject->ClearInternalFlags(AsyncFlags)
112   Объявляет — TArray<UObject*> ImportedSubobjects;
113   Вызывает GetObjectsWithOuter(ImportedObject, ImportedSubobjects, EGetObjectsFlags::IncludeNestedObjects)
114   Перебор — for (UObject* ImportedSubobject : ImportedSubobjects)
116     Вызывает ImportedSubobject->ClearInternalFlags(AsyncFlags)
120   Вызывает ImportedObject->MarkPackageDirty()
122   Если (!bIsAsset)
124     Если (AActor* Actor = Cast<AActor>(ImportedObject))
126       Ветка препроцессора — #if WITH_EDITOR
127         Записывает в Message->AssetFriendlyName значение Actor->GetActorLabel()
129       Вызывает Actor->RegisterAllComponents()
131     Иначе
131       Если (UActorComponent* Component = Cast<UActorComponent>(ImportedObject))
133         Вызывает Component->RegisterComponent()
137   Перебор — for (UInterchangePipelineBase* PipelineBase : AsyncHelper->Pipelines)
139     Вызывает PipelineBase->ScriptedExecutePostFactoryPipeline(AsyncHelper->BaseNodeContainers[SourceIndex].Get() , ObjectInfo.FactoryNode ? ObjectInfo.FactoryNode->GetUniqueID() : FString() , ImportedObject , ObjectInfo.bIsReimport)
146 Ветка препроцессора — #if WITH_EDITOR
148   Перебор — for (const FImportAsyncHelper::FImportedObjectInfo& ObjectInfo : ImportedObjects)
150     Объявляет — UObject* ImportedObject = ObjectInfo.GetImportedObject();
151     Если (ImportedObject == nullptr || !IsValid(ImportedObject))
153       Переходит к следующей итерации — continue;
157     Записывает в Arguments.ImportedObject значение ImportedObject
158     Записывает в Arguments.FactoryNode значение ObjectInfo.FactoryNode
159     Записывает в Arguments.NodeUniqueID значение ObjectInfo.FactoryNode ? ObjectInfo.FactoryNode->GetUniqueID() : FString()
160     Записывает в Arguments.bIsReimport значение ObjectInfo.bIsReimport
161     Вызывает ObjectInfo.Factory->BuildObject_GameThread(Arguments, ObjectInfo.bPostEditChangeCalled)
166 Перебор — for (const FImportAsyncHelper::FImportedObjectInfo& ObjectInfo : ImportedObjects)
168   Объявляет — UObject* ImportedObject = ObjectInfo.GetImportedObject();
169   Если (ImportedObject == nullptr || !IsValid(ImportedObject))
171     Переходит к следующей итерации — continue;
174   Если (bIsAsset)
176     Вызывает AsyncHelper->AssetImportResult->AddImportedObject(ImportedObject)
178   Иначе
180     Вызывает AsyncHelper->SceneImportResult->AddImportedObject(ImportedObject)
```

<a id="sym-1448408"></a>

## UE::Interchange::FTaskCompletion_GameThread::Execute

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskCompletion.cpp, строка 195 · function

```
void UE::Interchange::FTaskCompletion_GameThread::Execute()
```

Границы Ctags с фрагментами · строки 195–347

```
197 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::Interchange::FTaskCompletion_GameThread::DoTask)
198 Ветка препроцессора — #if INTERCHANGE_TRACE_ASYNCHRONOUS_TASK_ENABLED
199   Вызывает INTERCHANGE_TRACE_ASYNCHRONOUS_TASK(Completion)
202 Вызывает LLM_SCOPE_BYNAME(TEXT("Interchange"))
203 Вызывает check(IsInGameThread())
205 Объявляет — TSharedPtr<FImportAsyncHelper, ESPMode::ThreadSafe> AsyncHelper = WeakAsyncHelper.Pin();
206 Вызывает check(AsyncHelper.IsValid())
208 Если (AsyncHelper->AnalyticsHandler.IsValid())
210   Объявляет — FInterchangeImportResultAnalyticsInfo ImportResultAnalyticsInfo = FImportAsyncHelper::CreateImportResultAnalyticsInfo(*AsyncHelper.Get());
211   Вызывает AsyncHelper->AnalyticsHandler->Send(ImportResultAnalyticsInfo)
215 Вызывает AsyncHelper->ReleaseTranslatorsSource()
217 Объявляет — bool bImportedSomething = false;
219 Если (!AsyncHelper->bCancel)
222   Вызывает AsyncHelper->IterateImportedAssetsPerSourceIndex([AsyncHelper, &bImportedSomething](int32 SourceIndex, const TArray<FImportAsyncHelper::FImportedObjectInfo>& AssetInfos) { for (const FImportAsyncHelper::FImportedObjectInfo& AssetInfo : AssetInfos) { if (UObject* Asset = AssetInfo.GetImportedObject()) { if (Asset->HasAnyFlags(RF_MirroredGarbage)) { UE::Interchange::Private::ObjectDeletionUtils::PurgeObject(Asset); continue; } if (!AsyncHelper->TaskData.ReimportObject) { //Notify the asset registry, only when we have created the asset FAssetRegistryModule::AssetCreated(Asset); bImportedSomething = true; } else if (AsyncHelper->TaskData.ReimportObject && AsyncHelper->TaskData.ReimportObject == Asset) { UInterchangeManager::GetInterchangeManager().OnAssetPostReimport.Broadcast(Asset); bImportedSomething = true; } //We broadcast this event for both import and reimport. UInterchangeManager::GetInterchangeManager().OnAssetPostImport.Broadcast(Asset); } } //Do a second pass for the post broadcast pipeline call for (const FImportAsyncHelper::FImportedObjectInfo& AssetInfo : AssetInfos) { if (UObject* Asset = AssetInfo.GetImportedObject()) { for (UInterchangePipelineBase* PipelineBase : AsyncHelper->Pipelines) { PipelineBase->ScriptedExecutePostBroadcastPipeline(AsyncHelper->BaseNodeContainers[SourceIndex].Get() , AssetInfo.FactoryNode ? AssetInfo.FactoryNode->GetUniqueID() : FString() , Asset , AssetInfo.bIsReimport); } } } UE_LOGF(LogInterchangeEngine, Display, "Interchange import completed [%ls]", *AsyncHelper->SourceDatas[SourceIndex]->ToDisplayString()); })
269   Вызывает AsyncHelper->IterateImportedSceneObjectsPerSourceIndex([AsyncHelper, &bImportedSomething](int32 SourceIndex, const TArray<FImportAsyncHelper::FImportedObjectInfo>& AssetInfos) { for (const FImportAsyncHelper::FImportedObjectInfo& SceneObjectInfo : AssetInfos) { if (AActor* Actor = Cast<AActor>(SceneObjectInfo.GetImportedObject())) { bImportedSomething = true; for (UInterchangePipelineBase* PipelineBase : AsyncHelper->Pipelines) { PipelineBase->ScriptedExecutePostBroadcastPipeline(AsyncHelper->BaseNodeContainers[SourceIndex].Get() , SceneObjectInfo.FactoryNode ? SceneObjectInfo.FactoryNode->GetUniqueID() : FString() , Actor , SceneObjectInfo.bIsReimport); } } } UE_LOGF(LogInterchangeEngine, Display, "Interchange import completed [%ls]", *AsyncHelper->SourceDatas[SourceIndex]->ToDisplayString()); })
289 Иначе
292   Вызывает AsyncHelper->IterateImportedAssetsPerSourceIndex([AsyncHelper](int32 SourceIndex, const TArray<FImportAsyncHelper::FImportedObjectInfo>& AssetInfos) { UE_LOGF(LogInterchangeEngine, Display, "Interchange import cancelled [%ls]", *AsyncHelper->SourceDatas[SourceIndex]->ToDisplayString()); for (const FImportAsyncHelper::FImportedObjectInfo& AssetInfo : AssetInfos) { using namespace UE::Interchange::Private::ObjectDeletionUtils; //Make any created asset go away UObject* ObjectToPurge = AssetInfo.GetImportedObject(); PurgeObject(ObjectToPurge); } })
306   Вызывает AsyncHelper->IterateImportedSceneObjectsPerSourceIndex([AsyncHelper](int32 SourceIndex, const TArray<FImportAsyncHelper::FImportedObjectInfo>& AssetInfos) { for (const FImportAsyncHelper::FImportedObjectInfo& SceneObjectInfo : AssetInfos) { if (AActor* Actor = Cast<AActor>(SceneObjectInfo.GetImportedObject())) { if (UWorld* ActorWorld = Actor->GetWorld()) { const bool bModifyLevel = false; //This isn't undoable ActorWorld->RemoveActor(Actor, bModifyLevel); } } } UE_LOGF(LogInterchangeEngine, Display, "Interchange import cancelled [%ls]", *AsyncHelper->SourceDatas[SourceIndex]->ToDisplayString()); })
324 Если (!bImportedSomething && !AsyncHelper->bCancel)
326   Перебор — for (TObjectPtr<UInterchangeTranslatorBase> Translator : AsyncHelper->Translators)
329     Если (!Translator)
331       Переходит к следующей итерации — continue;
334     Объявляет — UInterchangeResultError_Generic* ErrorResult = NewObject<UInterchangeResultError_Generic>(GetTransientPackage(), UInterchangeResultError_Generic::StaticClass());
335     Записывает в ErrorResult->Text значение NSLOCTEXT("InterchangeTaskCompletion", "NothingImported", "There was nothing to import from the provided source data using the chosen pipeline options.")
336     Записывает в ErrorResult->SourceAssetName значение Translator->GetSourceData()->GetFilename()
337     Вызывает Translator->AddMessage(ErrorResult)
341 Вызывает AsyncHelper->AssetImportResult->SetDone()
342 Вызывает AsyncHelper->SceneImportResult->SetDone()
345 Записывает в AsyncHelper значение nullptr
346 Вызывает InterchangeManager->ReleaseAsyncHelper(WeakAsyncHelper)
```

<a id="sym-1448409"></a>

## UE::Interchange::FTaskCompletion_GameThread::Execute::__anon5c9a00d90202

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskCompletion.cpp, строка 223 · function

```
UE::Interchange::FTaskCompletion_GameThread::Execute::__anon5c9a00d90202(int32 SourceIndex, const TArray<FImportAsyncHelper::FImportedObjectInfo>& AssetInfos)
```

Лямбда AST · строки 223–266

```
222 Захват лямбды — [AsyncHelper, &bImportedSomething]
224 Перебор — for (const FImportAsyncHelper::FImportedObjectInfo& AssetInfo : AssetInfos)
226   Если (UObject* Asset = AssetInfo.GetImportedObject())
228     Если (Asset->HasAnyFlags(RF_MirroredGarbage))
230       Вызывает UE::Interchange::Private::ObjectDeletionUtils::PurgeObject(Asset)
231       Переходит к следующей итерации — continue;
234     Если (!AsyncHelper->TaskData.ReimportObject)
237       Вызывает FAssetRegistryModule::AssetCreated(Asset)
238       Записывает в bImportedSomething значение true
240     Иначе
240       Если (AsyncHelper->TaskData.ReimportObject && AsyncHelper->TaskData.ReimportObject == Asset)
242         Вызывает UInterchangeManager::GetInterchangeManager().OnAssetPostReimport.Broadcast(Asset)
243         Записывает в bImportedSomething значение true
246     Вызывает UInterchangeManager::GetInterchangeManager().OnAssetPostImport.Broadcast(Asset)
251 Перебор — for (const FImportAsyncHelper::FImportedObjectInfo& AssetInfo : AssetInfos)
253   Если (UObject* Asset = AssetInfo.GetImportedObject())
255     Перебор — for (UInterchangePipelineBase* PipelineBase : AsyncHelper->Pipelines)
257       Вызывает PipelineBase->ScriptedExecutePostBroadcastPipeline(AsyncHelper->BaseNodeContainers[SourceIndex].Get() , AssetInfo.FactoryNode ? AssetInfo.FactoryNode->GetUniqueID() : FString() , Asset , AssetInfo.bIsReimport)
265 Вызывает UE_LOGF(LogInterchangeEngine, Display, "Interchange import completed [%ls]", *AsyncHelper->SourceDatas[SourceIndex]->ToDisplayString())
```

<a id="sym-1448410"></a>

## UE::Interchange::FTaskCompletion_GameThread::Execute::__anon5c9a00d90302

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskCompletion.cpp, строка 270 · function

```
UE::Interchange::FTaskCompletion_GameThread::Execute::__anon5c9a00d90302(int32 SourceIndex, const TArray<FImportAsyncHelper::FImportedObjectInfo>& AssetInfos)
```

Лямбда AST · строки 270–287

```
269 Захват лямбды — [AsyncHelper, &bImportedSomething]
271 Перебор — for (const FImportAsyncHelper::FImportedObjectInfo& SceneObjectInfo : AssetInfos)
273   Если (AActor* Actor = Cast<AActor>(SceneObjectInfo.GetImportedObject()))
275     Записывает в bImportedSomething значение true
276     Перебор — for (UInterchangePipelineBase* PipelineBase : AsyncHelper->Pipelines)
278       Вызывает PipelineBase->ScriptedExecutePostBroadcastPipeline(AsyncHelper->BaseNodeContainers[SourceIndex].Get() , SceneObjectInfo.FactoryNode ? SceneObjectInfo.FactoryNode->GetUniqueID() : FString() , Actor , SceneObjectInfo.bIsReimport)
286 Вызывает UE_LOGF(LogInterchangeEngine, Display, "Interchange import completed [%ls]", *AsyncHelper->SourceDatas[SourceIndex]->ToDisplayString())
```

<a id="sym-1448411"></a>

## UE::Interchange::FTaskCompletion_GameThread::Execute::__anon5c9a00d90402

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskCompletion.cpp, строка 293 · function

```
UE::Interchange::FTaskCompletion_GameThread::Execute::__anon5c9a00d90402(int32 SourceIndex, const TArray<FImportAsyncHelper::FImportedObjectInfo>& AssetInfos)
```

Лямбда AST · строки 293–303

```
292 Захват лямбды — [AsyncHelper]
294 Вызывает UE_LOGF(LogInterchangeEngine, Display, "Interchange import cancelled [%ls]", *AsyncHelper->SourceDatas[SourceIndex]->ToDisplayString())
295 Перебор — for (const FImportAsyncHelper::FImportedObjectInfo& AssetInfo : AssetInfos)
297   Объявляет — using namespace UE::Interchange::Private::ObjectDeletionUtils;
300   Объявляет — UObject* ObjectToPurge = AssetInfo.GetImportedObject();
301   Вызывает PurgeObject(ObjectToPurge)
```

<a id="sym-1448412"></a>

## UE::Interchange::FTaskCompletion_GameThread::Execute::__anon5c9a00d90502

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskCompletion.cpp, строка 307 · function

```
UE::Interchange::FTaskCompletion_GameThread::Execute::__anon5c9a00d90502(int32 SourceIndex, const TArray<FImportAsyncHelper::FImportedObjectInfo>& AssetInfos)
```

Лямбда AST · строки 307–321

```
306 Захват лямбды — [AsyncHelper]
308 Перебор — for (const FImportAsyncHelper::FImportedObjectInfo& SceneObjectInfo : AssetInfos)
310   Если (AActor* Actor = Cast<AActor>(SceneObjectInfo.GetImportedObject()))
312     Если (UWorld* ActorWorld = Actor->GetWorld())
314       Объявляет — const bool bModifyLevel = false;
315       Вызывает ActorWorld->RemoveActor(Actor, bModifyLevel)
320 Вызывает UE_LOGF(LogInterchangeEngine, Display, "Interchange import cancelled [%ls]", *AsyncHelper->SourceDatas[SourceIndex]->ToDisplayString())
```

<a id="sym-1448413"></a>

## UE::Interchange::FTaskPreCompletion_GameThread::FTaskPreCompletion_GameThread

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskCompletion.h, строка 21 · function

```
UE::Interchange::FTaskPreCompletion_GameThread::FTaskPreCompletion_GameThread(UInterchangeManager * InInterchangeManager,TWeakPtr<FImportAsyncHelper,ESPMode::ThreadSafe> InAsyncHelper)
```

AST · строки 21–25

```
22 Инициализирует — : InterchangeManager(InInterchangeManager) , WeakAsyncHelper(InAsyncHelper)
24 Пустое тело функции.
```

<a id="sym-1448414"></a>

## UE::Interchange::FTaskPreCompletion_GameThread::GetTaskThread

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskCompletion.h, строка 27 · function

```
EInterchangeTaskThread UE::Interchange::FTaskPreCompletion_GameThread::GetTaskThread() const
```

AST · строки 27–30

```
29 Возвращает EInterchangeTaskThread::GameThread
```

<a id="sym-1448415"></a>

## UE::Interchange::FTaskPreCompletion_GameThread::Execute

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskCompletion.h, строка 32 · prototype

```
void UE::Interchange::FTaskPreCompletion_GameThread::Execute()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448406)

<a id="sym-1448416"></a>

## UE::Interchange::FTaskCompletion_GameThread::FTaskCompletion_GameThread

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskCompletion.h, строка 41 · function

```
UE::Interchange::FTaskCompletion_GameThread::FTaskCompletion_GameThread(UInterchangeManager * InInterchangeManager,TWeakPtr<FImportAsyncHelper,ESPMode::ThreadSafe> InAsyncHelper)
```

AST · строки 41–45

```
42 Инициализирует — : InterchangeManager(InInterchangeManager) , WeakAsyncHelper(InAsyncHelper)
44 Пустое тело функции.
```

<a id="sym-1448417"></a>

## UE::Interchange::FTaskCompletion_GameThread::GetTaskThread

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskCompletion.h, строка 47 · function

```
EInterchangeTaskThread UE::Interchange::FTaskCompletion_GameThread::GetTaskThread() const
```

AST · строки 47–50

```
49 Возвращает EInterchangeTaskThread::GameThread
```

<a id="sym-1448418"></a>

## UE::Interchange::FTaskCompletion_GameThread::Execute

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskCompletion.h, строка 52 · prototype

```
void UE::Interchange::FTaskCompletion_GameThread::Execute()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448408)

<a id="sym-1448419"></a>

## UE::Interchange::FTaskCreateSceneObjects_GameThread::FTaskCreateSceneObjects_GameThread

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskCreateSceneObjects.cpp, строка 26 · function

```
UE::Interchange::FTaskCreateSceneObjects_GameThread::FTaskCreateSceneObjects_GameThread(const FString & InPackageBasePath,const int32 InSourceIndex,TWeakPtr<FImportAsyncHelper> InAsyncHelper,TArrayView<UInterchangeFactoryBaseNode * > InFactoryNodes,const UClass * InFactoryClass)
```

Передаёт управление check с аргументами FactoryClass. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 26–34

```
33 Вызывает check(FactoryClass)
```

<a id="sym-1448420"></a>

## UE::Interchange::FTaskCreateSceneObjects_GameThread::Execute

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskCreateSceneObjects.cpp, строка 36 · function

```
void UE::Interchange::FTaskCreateSceneObjects_GameThread::Execute()
```

Границы Ctags с фрагментами · строки 36–152

```
38 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::Interchange::FTaskCreateSceneObjects_GameThread::DoTask)
39 Ветка препроцессора — #if INTERCHANGE_TRACE_ASYNCHRONOUS_TASK_ENABLED
40   Вызывает INTERCHANGE_TRACE_ASYNCHRONOUS_TASK(SpawnActor)
42 Объявляет — using namespace UE::Interchange;
44 Вызывает check(IsInGameThread())
45 Объявляет — TSharedPtr<FImportAsyncHelper> AsyncHelper = WeakAsyncHelper.Pin();
46 Вызывает check(WeakAsyncHelper.IsValid())
49 Если (AsyncHelper->bCancel)
51   Завершает вызов без значения
54 Объявляет — UObject* ReimportObject = AsyncHelper->TaskData.ReimportObject;
55 Объявляет — ULevel* ImportLevel = AsyncHelper->TaskData.ImportLevel ? AsyncHelper->TaskData.ImportLevel : GWorld->GetCurrentLevel();
56 Объявляет — UWorld* ImportWorld = ImportLevel->GetWorld();
58 Перебор — for (UInterchangeFactoryBaseNode* FactoryNode : FactoryNodes)
61   Если (!FactoryNode || !FactoryNode->IsEnabled())
63     Переходит к следующей итерации — continue;
66   Объявляет — UInterchangeFactoryBase* Factory = NewObject<UInterchangeFactoryBase>(GetTransientPackage(), FactoryClass);
67   Вызывает Factory->SetResultsContainer(AsyncHelper->AssetImportResult->GetResults())
68   Вызывает AsyncHelper->AddCreatedFactory(FactoryNode->GetUniqueID(), Factory)
70   Объявляет — FString SceneNodeName = FactoryNode->GetAssetName();
71   Вызывает UInterchangeManager::GetInterchangeManager().SanitizeNameInline(SceneNodeName, ESanitizeNameTypeFlags::ObjectName | ESanitizeNameTypeFlags::ObjectPath | ESanitizeNameTypeFlags::LongPackage)
73   Объявляет — ULevel* FactoryImportLevel = ImportLevel;
74   Объявляет — UWorld* FactoryImportWorld = ImportWorld;
77   Объявляет — FString FactoryNodeLevelUid;
78   Если (FactoryNode->GetCustomLevelUid(FactoryNodeLevelUid))
80     Если (UInterchangeFactoryBaseNode* LevelFactoryNode = AsyncHelper->BaseNodeContainers[SourceIndex]->GetFactoryNode(FactoryNodeLevelUid))
82       Объявляет — FSoftObjectPath LevelAssetPath;
83       Если (LevelFactoryNode->GetCustomReferenceObject(LevelAssetPath))
85         Если (UWorld* FactoryNodeWorld = Cast<UWorld>(LevelAssetPath.TryLoad()))
87           Ветка препроцессора — #if WITH_EDITOR
95             Если (FactoryNodeWorld->IsCleanedUp())
97               Объявляет — UInterchangeResultWarning_Generic* Message = Factory->AddMessage<UInterchangeResultWarning_Generic>();
98               Записывает в Message->SourceAssetName значение AsyncHelper->SourceDatas[SourceIndex]->GetFilename()
99               Записывает в Message->DestinationAssetName значение SceneNodeName
100               Записывает в Message->AssetType значение LevelFactoryNode->GetObjectClass()
101               Записывает в Message->Text значение NSLOCTEXT("FTaskCreateSceneObjects_GameThread", "DirtyWorld", "World has not been properly cleaned up. Reseting state.")
103               Вызывает FactoryNodeWorld->ResetCleanedUpState()
107           Если (FactoryNodeWorld->PersistentLevel)
109             Записывает в FactoryImportWorld значение FactoryNodeWorld
110             Записывает в FactoryImportLevel значение FactoryNodeWorld->PersistentLevel
116   Объявляет — const FString FactoryNodeWorldPath = FactoryImportWorld->GetOutermost()->GetPathName();
117   Объявляет — const FString FactoryNodeWorldName = FactoryImportWorld->GetName();
118   Объявляет — const FString FactoryNodeSceneNodeName = FactoryImportLevel->GetName() + TEXT(".") + SceneNodeName;
120   Объявляет — UInterchangeFactoryBase::FImportSceneObjectsParams CreateSceneObjectsParams;
121   Записывает в CreateSceneObjectsParams.ObjectName значение SceneNodeName
122   Записывает в CreateSceneObjectsParams.FactoryNode значение FactoryNode
123   Записывает в CreateSceneObjectsParams.Level значение FactoryImportLevel
124   Записывает в CreateSceneObjectsParams.ReimportObject значение FFactoryCommon::GetObjectToReimport(Factory, ReimportObject, *FactoryNode, FactoryNodeWorldPath, FactoryNodeWorldName, FactoryNodeSceneNodeName)
125   Записывает в CreateSceneObjectsParams.ReimportFactoryNode значение FFactoryCommon::GetFactoryNode(ReimportObject, FactoryNodeWorldPath, FactoryNodeWorldName, FactoryNodeSceneNodeName)
126   Записывает в CreateSceneObjectsParams.bIsReimport значение ReimportObject != nullptr
127   Записывает в CreateSceneObjectsParams.AsyncHelperUid значение AsyncHelper->UniqueId
130   Если (!FFactoryCommon::CanProceedWithFactoryNode(*FactoryNode, ReimportObject, CreateSceneObjectsParams.ReimportObject, FactoryNodeWorldPath, FactoryNodeWorldName, FactoryNodeSceneNodeName))
132     Вызывает FactoryNode->SetSkipNodeImport()
133     Переходит к следующей итерации — continue;
136   Если (AsyncHelper->BaseNodeContainers.IsValidIndex(SourceIndex))
138     Записывает в CreateSceneObjectsParams.NodeContainer значение AsyncHelper->BaseNodeContainers[SourceIndex].Get()
139     Записывает в CreateSceneObjectsParams.SourceData значение AsyncHelper->SourceDatas[SourceIndex]
142   Объявляет — UObject* SceneObject = Factory->ImportSceneObject_GameThread(CreateSceneObjectsParams);
143   Если (SceneObject)
145     Объявляет — UE::Interchange::FImportAsyncHelper::FImportedObjectInfo& ObjectInfo = AsyncHelper->AddDefaultImportedSceneObjectGetRef(SourceIndex);
146     Вызывает ObjectInfo.SetImportedObject(SceneObject)
147     Записывает в ObjectInfo.Factory значение Factory
148     Записывает в ObjectInfo.FactoryNode значение FactoryNode
149     Вызывает FactoryNode->SetCustomReferenceObject(FSoftObjectPath(SceneObject))
```

<a id="sym-1448421"></a>

## UE::Interchange::FTaskCreateSceneObjects_GameThread::FTaskCreateSceneObjects_GameThread

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskCreateSceneObjects.h, строка 30 · prototype

```
UE::Interchange::FTaskCreateSceneObjects_GameThread::FTaskCreateSceneObjects_GameThread(const FString & InPackageBasePath,const int32 InSourceIndex,TWeakPtr<FImportAsyncHelper> InAsyncHelper,TArrayView<UInterchangeFactoryBaseNode * > InNodes,const UClass * InFactoryClass)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448419)

<a id="sym-1448422"></a>

## UE::Interchange::FTaskCreateSceneObjects_GameThread::GetTaskThread

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskCreateSceneObjects.h, строка 32 · function

```
EInterchangeTaskThread UE::Interchange::FTaskCreateSceneObjects_GameThread::GetTaskThread() const
```

AST · строки 32–35

```
34 Возвращает EInterchangeTaskThread::GameThread
```

<a id="sym-1448423"></a>

## UE::Interchange::FTaskCreateSceneObjects_GameThread::Execute

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskCreateSceneObjects.h, строка 37 · prototype

```
void UE::Interchange::FTaskCreateSceneObjects_GameThread::Execute()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448420)

<a id="sym-1448424"></a>

## UE::Interchange::Private::InternalGetPackageName

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskImportObject.cpp, строка 32 · function

```
void UE::Interchange::Private::InternalGetPackageName(const UE::Interchange::FImportAsyncHelper & AsyncHelper,const int32 SourceIndex,const FString & PackageBasePath,const UInterchangeFactoryBaseNode * FactoryNode,FString & OutPackageName,FString & OutAssetName)
```

AST с фрагментами · строки 32–53

```
34 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(UE::Interchange::Private::InternalGetPackageName) const
35 Объявляет — UInterchangeSourceData* SourceData = AsyncHelper.SourceDatas[SourceIndex];
36 Вызывает check(SourceData)
37 Объявляет — FString NodeDisplayName = FactoryNode->GetAssetName();
40 Записывает в OutAssetName значение NodeDisplayName
41 Вызывает UInterchangeManager::GetInterchangeManager().SanitizeNameInline(OutAssetName, ESanitizeNameTypeFlags::ObjectName | ESanitizeNameTypeFlags::ObjectPath | ESanitizeNameTypeFlags::LongPackage)
42 Объявляет — FString SubPath;
43 Вызывает FactoryNode->GetCustomSubPath(SubPath)
45 Объявляет — FString PackagePath = FPaths::Combine(*PackageBasePath, *SubPath);
46 Объявляет — int32 MaxPath = GetAssetNameMaxCharCount(*PackagePath);
49 Записывает в OutAssetName значение GetAssetNameWBudget(OutAssetName, MaxPath)
51 Записывает в OutPackageName значение FPaths::Combine(*PackagePath, *OutAssetName)
52 Вызывает UInterchangeManager::GetInterchangeManager().SanitizeNameInline(OutPackageName, ESanitizeNameTypeFlags::ObjectPath | ESanitizeNameTypeFlags::LongPackage)
```

<a id="sym-1448425"></a>

## UE::Interchange::Private::ShouldReimportFactoryNode

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskImportObject.cpp, строка 55 · function

```
bool UE::Interchange::Private::ShouldReimportFactoryNode(UInterchangeFactoryBaseNode * FactoryNode,const UInterchangeBaseNodeContainer * NodeContainer,UObject * ReimportObject)
```

AST с фрагментами · строки 55–120

```
57 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::Interchange::Private::ShouldReimportFactoryNode)
59 Если (!NodeContainer)
61   Возвращает false
64 Объявляет — TArray<UInterchangeFactoryBaseNode*> PotentialFactoryNodes;
65 Объявляет — UClass* FactoryClass = FactoryNode->GetObjectClass();
66 Вызывает NodeContainer->IterateNodesOfType<UInterchangeFactoryBaseNode>([FactoryClass, &PotentialFactoryNodes](const FString& NodeUniqueID, UInterchangeFactoryBaseNode* CurrentFactoryNode) { if (UClass* CurrentFactoryClass = CurrentFactoryNode->GetObjectClass()) { if (CurrentFactoryClass->IsChildOf(FactoryClass)) { PotentialFactoryNodes.Add(CurrentFactoryNode); } } })
77 Если (PotentialFactoryNodes.Num() == 1)
80   Вызывает ensure(PotentialFactoryNodes[0] == FactoryNode)
82   Возвращает ReimportObject->GetClass()->IsChildOf(FactoryClass)
86 Если (UInterchangeAssetImportData* OriginalAssetImportData = UInterchangeAssetImportData::GetFromObject(ReimportObject))
88   Если (UInterchangeBaseNodeContainer* OriginalNodeContainer = OriginalAssetImportData->GetNodeContainer())
91     Если (UInterchangeFactoryBaseNode* OriginalFactoryNode = OriginalNodeContainer->GetFactoryNode(OriginalAssetImportData->NodeUniqueID))
94       Если (OriginalFactoryNode->GetObjectClass()->IsChildOf(FactoryClass))
97         Если (OriginalFactoryNode->GetUniqueID().Equals(FactoryNode->GetUniqueID()))
99           Возвращает true
102         Если (OriginalFactoryNode->GetDisplayLabel().Equals(FactoryNode->GetDisplayLabel()))
104           Объявляет — FString PackageSubPath;
105           Вызывает FactoryNode->GetCustomSubPath(PackageSubPath)
106           Объявляет — FString OriginalPackageSubPath;
107           Вызывает OriginalFactoryNode->GetCustomSubPath(PackageSubPath)
109           Если (PackageSubPath.Equals(OriginalPackageSubPath))
111             Возвращает true
119 Возвращает false
```

<a id="sym-1448426"></a>

## UE::Interchange::Private::ShouldReimportFactoryNode::__anonabff69d10102

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskImportObject.cpp, строка 67 · function

```
UE::Interchange::Private::ShouldReimportFactoryNode::__anonabff69d10102(const FString& NodeUniqueID, UInterchangeFactoryBaseNode* CurrentFactoryNode)
```

Лямбда AST · строки 67–75

```
66 Захват лямбды — [FactoryClass, &PotentialFactoryNodes]
68 Если (UClass* CurrentFactoryClass = CurrentFactoryNode->GetObjectClass())
70   Если (CurrentFactoryClass->IsChildOf(FactoryClass))
72     Вызывает PotentialFactoryNodes.Add(CurrentFactoryNode)
```

<a id="sym-1448427"></a>

## UE::Interchange::Private::CanImportClass

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskImportObject.cpp, строка 125 · function

```
bool UE::Interchange::Private::CanImportClass(UE::Interchange::FImportAsyncHelper & AsyncHelper,UInterchangeFactoryBaseNode & FactoryNode,int32 SourceIndex,bool bLogError=false)
```

AST · строки 125–142

```
127 Если (AsyncHelper.bRuntimeOrPIE && !FactoryNode.IsRuntimeImportAllowed())
129   Если (bLogError)
131     Вызывает UE_LOGF(LogInterchangeEngine, Error, "Cannot import %ls asset at runtime. This is an editor-only feature.", *FactoryNode.GetTypeName())
133   Возвращает false
136 Если (UClass* Class = FactoryNode.GetObjectClass())
138   Возвращает AsyncHelper.IsClassImportAllowed(Class)
141 Возвращает false
```

<a id="sym-1448428"></a>

## UE::Interchange::Private::InternalImportObjectStartup

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskImportObject.cpp, строка 144 · function

```
UInterchangeFactoryBase::FImportAssetResult UE::Interchange::Private::InternalImportObjectStartup(TSharedPtr<FImportAsyncHelper,ESPMode::ThreadSafe> AsyncHelper,UInterchangeFactoryBaseNode * FactoryNode,int32 SourceIndex,const FString & PackageBasePath,TFunction<UInterchangeFactoryBase::FImportAssetResult (UInterchangeFactoryBase::FImportAssetObjectParams &)> FactoryOperationLambda)
```

AST · строки 144–258

```
150 Вызывает check(AsyncHelper.IsValid())
151 Объявляет — UInterchangeFactoryBase::FImportAssetResult ErrorImportAssetResult;
154 Если (AsyncHelper->bCancel || !FactoryNode || !Private::CanImportClass(*AsyncHelper, *FactoryNode, SourceIndex))
156   Возвращает ErrorImportAssetResult
159 Если (FactoryNode->ShouldSkipNodeImport())
161   Возвращает ErrorImportAssetResult
164 Объявляет — UInterchangeFactoryBase* Factory = AsyncHelper->GetCreatedFactory(FactoryNode->GetUniqueID());
165 Если (!ensure(Factory))
167   Вызывает UE_LOGF(LogInterchangeEngine, Error, "The factory to import the factory node was not created. FactoryNode: class '%ls' name '%ls'.", *FactoryNode->GetObjectClass()->GetName(), *FactoryNode->GetDisplayLabel())
168   Возвращает ErrorImportAssetResult
171 Объявляет — UPackage* Pkg = nullptr;
172 Объявляет — FString PackageName;
173 Объявляет — FString AssetName;
174 Вызывает Private::InternalGetPackageName(*AsyncHelper, SourceIndex, PackageBasePath, FactoryNode, PackageName, AssetName)
175 Объявляет — bool bSkipAsset = false;
176 Объявляет — UObject* ObjectToReimport = UE::Interchange::FFactoryCommon::GetObjectToReimport(Factory, AsyncHelper->TaskData.ReimportObject, *FactoryNode, PackageName, AssetName);
177 Если (ObjectToReimport)
179   Объявляет — UInterchangeBaseNodeContainer* NodeContainer = nullptr;
180   Если (AsyncHelper->BaseNodeContainers.IsValidIndex(SourceIndex))
182     Записывает в NodeContainer значение AsyncHelper->BaseNodeContainers[SourceIndex].Get()
185   Если (Private::ShouldReimportFactoryNode(FactoryNode, NodeContainer, ObjectToReimport))
187     Записывает в Pkg значение ObjectToReimport->GetPackage()
188     Записывает в PackageName значение Pkg->GetPathName()
189     Записывает в AssetName значение ObjectToReimport->GetName()
191   Иначе
193     Записывает в bSkipAsset значение true
196 Иначе
199   Если (const UInterchangeFactoryBaseNode* ReimportFactoryNode = FFactoryCommon::GetFactoryNode(AsyncHelper->TaskData.ReimportObject, PackageName, AssetName))
202     Записывает в bSkipAsset значение !FactoryNode->ShouldForceNodeReimport()
205   Если (!bSkipAsset)
207     Записывает в Pkg значение AsyncHelper->GetCreatedPackage(PackageName)
209     Если (!Pkg)
211       Объявляет — UInterchangeResultError_Generic* Message = Factory->AddMessage<UInterchangeResultError_Generic>();
212       Записывает в Message->SourceAssetName значение AsyncHelper->SourceDatas[SourceIndex]->GetFilename()
213       Записывает в Message->DestinationAssetName значение AssetName
214       Записывает в Message->AssetType значение FactoryNode->GetObjectClass()
215       Записывает в Message->Text значение NSLOCTEXT("InternalImportObjectStartup", "BadPackage", "It was not possible to create the asset because its package was not created correctly.")
216       Возвращает ErrorImportAssetResult
219     Если (!AsyncHelper->SourceDatas.IsValidIndex(SourceIndex) || !AsyncHelper->Translators.IsValidIndex(SourceIndex))
221       Объявляет — UInterchangeResultError_Generic* Message = Factory->AddMessage<UInterchangeResultError_Generic>();
222       Записывает в Message->DestinationAssetName значение AssetName
223       Записывает в Message->AssetType значение FactoryNode->GetObjectClass()
224       Записывает в Message->Text значение NSLOCTEXT("InternalImportObjectStartup", "SourceDataOrTranslatorInvalid", "It was not possible to create the asset because its translator was not created correctly.")
225       Возвращает ErrorImportAssetResult
230 Если (!bSkipAsset)
232   Если (AsyncHelper->TaskData.bFollowRedirectors)
235     Если (Pkg->GetName() != PackageName && FPackageName::GetLongPackageAssetName(PackageName) == AssetName)
237       Записывает в AssetName значение FPackageName::GetLongPackageAssetName(Pkg->GetName())
241   Объявляет — UInterchangeTranslatorBase* Translator = AsyncHelper->Translators[SourceIndex];
243   Объявляет — UInterchangeFactoryBase::FImportAssetObjectParams CreateAssetParams;
244   Записывает в CreateAssetParams.AssetName значение AssetName
245   Записывает в CreateAssetParams.AssetNode значение FactoryNode
246   Записывает в CreateAssetParams.Parent значение Pkg
247   Записывает в CreateAssetParams.SourceData значение AsyncHelper->SourceDatas[SourceIndex]
248   Записывает в CreateAssetParams.Translator значение Translator
249   Если (AsyncHelper->BaseNodeContainers.IsValidIndex(SourceIndex))
251     Записывает в CreateAssetParams.NodeContainer значение AsyncHelper->BaseNodeContainers[SourceIndex].Get()
253   Записывает в CreateAssetParams.ReimportObject значение ObjectToReimport
255   Возвращает FactoryOperationLambda(CreateAssetParams)
257 Возвращает ErrorImportAssetResult
```

<a id="sym-1448429"></a>

## UE::Interchange::FTaskImportObject_GameThread::Execute

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskImportObject.cpp, строка 261 · function

```
void UE::Interchange::FTaskImportObject_GameThread::Execute()
```

Границы Ctags с фрагментами · строки 261–635

```
263 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::Interchange::FTaskImportObject_GameThread::DoTask)
264 Ветка препроцессора — #if INTERCHANGE_TRACE_ASYNCHRONOUS_TASK_ENABLED
265   Вызывает INTERCHANGE_TRACE_ASYNCHRONOUS_TASK(TaskImportObject_GameThread)
268 Вызывает LLM_SCOPE_BYNAME(TEXT("Interchange"))
270 Объявляет — using namespace UE::Interchange;
272 Объявляет — TSharedPtr<FImportAsyncHelper, ESPMode::ThreadSafe> AsyncHelper = WeakAsyncHelper.Pin();
273 Вызывает check(AsyncHelper.IsValid())
276 Объявляет — bool bCanContinueImport = false;
277 Операция — ON_SCOPE_EXIT { if (FactoryNode && !bCanContinueImport) { FactoryNode->SetSkipNodeImport(); } }
286 Если (AsyncHelper->bCancel || !FactoryNode)
288   Завершает вызов без значения
292 Вызывает check(IsInGameThread())
295 Объявляет — UInterchangeFactoryBase* Factory = AsyncHelper->GetCreatedFactory(FactoryNode->GetUniqueID());
296 Если (!ensure(Factory))
298   Завершает вызов без значения
301 Объявляет — UPackage* Pkg = nullptr;
302 Объявляет — FString PackageName;
303 Объявляет — FString AssetName;
304 Объявляет — UObject* ReimportObject = AsyncHelper->TaskData.ReimportObject;
305 Вызывает Private::InternalGetPackageName(*AsyncHelper, SourceIndex, PackageBasePath, FactoryNode, PackageName, AssetName)
306 Объявляет — UObject* ObjectToReimport = FFactoryCommon::GetObjectToReimport(Factory, ReimportObject, *FactoryNode, PackageName, AssetName);
309 Если (!FFactoryCommon::CanProceedWithFactoryNode(*FactoryNode, ReimportObject, ObjectToReimport, PackageName, AssetName))
311   Вызывает FactoryNode->SetSkipNodeImport()
312   Завершает вызов без значения
315 Если (!ensure(!IsGarbageCollecting()))
318   Объявляет — UInterchangeResultError_Generic* Message = Factory->AddMessage<UInterchangeResultError_Generic>();
319   Записывает в Message->SourceAssetName значение AsyncHelper->SourceDatas[SourceIndex]->GetFilename()
320   Записывает в Message->DestinationAssetName значение ObjectToReimport ? ObjectToReimport->GetName() : FactoryNode->GetAssetName()
321   Записывает в Message->AssetType значение FactoryNode->GetObjectClass()
322   Записывает в Message->Text значение FText::Format(NSLOCTEXT("FTaskImportObject_GameThread", "GarbageCollectIsRunning_Error", "Cannot import asset '{0}'. The garbage collector is running during the import process.") , FText::FromString(AssetName))
324   Завершает вызов без значения
327 Если (!AsyncHelper->BaseNodeContainers.IsValidIndex(SourceIndex))
330   Объявляет — UInterchangeResultError_Generic* Message = Factory->AddMessage<UInterchangeResultError_Generic>();
331   Записывает в Message->SourceAssetName значение AsyncHelper->SourceDatas[SourceIndex]->GetFilename()
332   Записывает в Message->DestinationAssetName значение ObjectToReimport ? ObjectToReimport->GetName() : FactoryNode->GetAssetName()
333   Записывает в Message->AssetType значение FactoryNode->GetObjectClass()
334   Записывает в Message->Text значение FText::Format(NSLOCTEXT("FTaskImportObject_GameThread", "InvalidBaseNodeContainer", "Cannot import asset '{0}'. The node container is invalid for this source index.") , FText::FromString(AssetName))
336   Завершает вызов без значения
338 Объявляет — UInterchangeBaseNodeContainer* NodeContainer = AsyncHelper->BaseNodeContainers[SourceIndex].Get();
339 Объявляет — bool bShouldReimportFactoryNode = ObjectToReimport && Private::ShouldReimportFactoryNode(FactoryNode, NodeContainer, ObjectToReimport);
342 Если (!Private::CanImportClass(*AsyncHelper, *FactoryNode, SourceIndex, !ObjectToReimport || bShouldReimportFactoryNode))
344   Завершает вызов без значения
347 Объявляет — bool bSkipObjectNoReplace = false;
348 Объявляет — UObject* ExistingAsset = nullptr;
350 Объявляет — auto FollowRedirectorCode = [AsyncHelper, &Pkg, &PackageName, &AssetName]() { if (AsyncHelper->TaskData.bFollowRedirectors) { if (UObjectRedirector* Redirector = FindObject<UObjectRedirector>(Pkg, *AssetName)) { if (Redirector->DestinationObject) { Pkg = Redirector->DestinationObject->GetPackage(); if (FPackageName::GetLongPackageAssetName(PackageName) == AssetName) { AssetName = FPackageName::GetLongPackageAssetName(Pkg->GetName()); } } } } };
369 Объявляет — const bool bRefObjectIsMap = FactoryNode->GetObjectClass()->IsChildOf<UWorld>();
372 Если (!FactoryNode->IsEnabled())
374   Вызывает Private::InternalGetPackageName(*AsyncHelper, SourceIndex, PackageBasePath, FactoryNode, PackageName, AssetName)
375   Если (bRefObjectIsMap || !FPackageUtils::IsMapPackageAsset(PackageName))
378     Записывает в Pkg значение FindPackage(nullptr, *PackageName)
379     Если (!Pkg)
382       Записывает в Pkg значение LoadPackage(nullptr, *PackageName, LOAD_NoWarn | LOAD_Quiet)
384     Если (Pkg)
386       Вызывает FollowRedirectorCode()
387       Записывает в ExistingAsset значение StaticFindObject(nullptr, Pkg, *AssetName)
388       Если (ExistingAsset)
391         Объявляет — FSoftObjectPath Reference;
392         Если (!FactoryNode->GetCustomReferenceObject(Reference))
394           Вызывает FactoryNode->SetCustomReferenceObject(ExistingAsset)
400   Завершает вызов без значения
403 Объявляет — UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager();
406 Если (ObjectToReimport)
408   Если (bShouldReimportFactoryNode)
410     Вызывает FactoryNode->SetDisplayLabel(ObjectToReimport->GetName())
411     Вызывает FactoryNode->SetAssetName(ObjectToReimport->GetName())
412     Записывает в Pkg значение ObjectToReimport->GetPackage()
413     Записывает в PackageName значение Pkg->GetPathName()
414     Записывает в AssetName значение ObjectToReimport->GetName()
416   Иначе
419     Завершает вызов без значения
421   Записывает в ExistingAsset значение ObjectToReimport
423 Иначе
426   Если (FFactoryCommon::GetFactoryNode(AsyncHelper->TaskData.ReimportObject, PackageName, AssetName))
428     Если (!FactoryNode->ShouldForceNodeReimport())
431       Записывает в bSkipObjectNoReplace значение true
435   Вызывает Private::InternalGetPackageName(*AsyncHelper, SourceIndex, PackageBasePath, FactoryNode, PackageName, AssetName)
438   Если (!bRefObjectIsMap && FPackageUtils::IsMapPackageAsset(PackageName))
441     Объявляет — UInterchangeResultError_Generic* Message = Factory->AddMessage<UInterchangeResultError_Generic>();
442     Записывает в Message->SourceAssetName значение AsyncHelper->SourceDatas[SourceIndex]->GetFilename()
443     Записывает в Message->DestinationAssetName значение AssetName
444     Записывает в Message->AssetType значение FactoryNode->GetObjectClass()
445     Записывает в Message->Text значение NSLOCTEXT("FTaskImportObject_GameThread", "MapExistsWithSameName", "You cannot create an asset with this name because there is already a map file with the same name in this folder.")
446     Завершает вызов без значения
450   Объявляет — bool bPackageWasCreated = false;
451   Записывает в Pkg значение FindPackage(nullptr, *PackageName)
452   Если (!Pkg)
455     Записывает в Pkg значение LoadPackage(nullptr, *PackageName, LOAD_NoWarn | LOAD_Quiet)
456     Если (!Pkg)
459       Записывает в Pkg значение CreatePackage(*PackageName)
460       Вызывает Pkg->SetPackageFlags(PKG_NewlyCreated)
461       Записывает в bPackageWasCreated значение true
465   Если (Pkg == nullptr)
468     Объявляет — UInterchangeResultError_Generic* Message = Factory->AddMessage<UInterchangeResultError_Generic>();
469     Записывает в Message->SourceAssetName значение AsyncHelper->SourceDatas[SourceIndex]->GetFilename()
470     Записывает в Message->DestinationAssetName значение AssetName
471     Записывает в Message->AssetType значение FactoryNode->GetObjectClass()
472     Записывает в Message->Text значение FText::Format(NSLOCTEXT("FTaskImportObject_GameThread", "CouldntCreatePackage", "It was not possible to create a package named '{0}'. The asset will not be imported.") , FText::FromString(PackageName))
474     Завершает вызов без значения
477   Если (!bPackageWasCreated)
479     Вызывает FollowRedirectorCode()
481   Записывает в ExistingAsset значение StaticFindObject(nullptr, Pkg, *AssetName)
482   Если (!bSkipObjectNoReplace && ExistingAsset && !AsyncHelper->TaskData.bReplaceExisting)
484     Объявляет — const FString AssetFullName = ExistingAsset->GetFullName();
486     Если (InterchangeManager.GetReplaceExistingAlldialogAnswer().IsSet())
488       Записывает в bSkipObjectNoReplace значение !InterchangeManager.GetReplaceExistingAlldialogAnswer().GetValue()
490     Иначе
492       Записывает в bSkipObjectNoReplace значение true
493       Объявляет — FText OverrideDialogMessage = FText::Format(NSLOCTEXT("InterchangeTaskimportObject", "OverrideAssetMessage", "Are you sure you want to override asset '{0}'?") , FText::FromString(AssetFullName));
495       Если (!GIsAutomationTesting && !FApp::IsUnattended() && !FApp::IsGame())
497         Объявляет — EAppReturnType::Type DialogResult = FMessageDialog::Open(EAppMsgType::YesNoYesAllNoAll, OverrideDialogMessage);
498         Выбор ветви — switch (DialogResult)
500           Ветка EAppReturnType::YesAll
501             Вызывает InterchangeManager.SetReplaceExistingAlldialogAnswer(true)
502           Ветка EAppReturnType::Yes
503             Записывает в bSkipObjectNoReplace значение false
504             Выходит из ближайшего цикла или switch — break;
505           Ветка EAppReturnType::NoAll
506             Вызывает InterchangeManager.SetReplaceExistingAlldialogAnswer(false)
507           Ветка EAppReturnType::No
508             Записывает в bSkipObjectNoReplace значение true
513     Если (bSkipObjectNoReplace)
516       Объявляет — UInterchangeResultWarning_Generic* Message = Factory->AddMessage<UInterchangeResultWarning_Generic>();
517       Записывает в Message->SourceAssetName значение AsyncHelper->SourceDatas[SourceIndex]->GetFilename()
518       Записывает в Message->DestinationAssetName значение AssetFullName
519       Записывает в Message->AssetType значение FactoryNode->GetObjectClass()
520       Записывает в Message->Text значение FText::Format(NSLOCTEXT("FTaskImportObject_GameThread", "CouldntReplaceExistingAsset", "The option bReplaceExisting is false, we are not overriding the asset named '{0}'.") , FText::FromString(AssetFullName))
526 Если (ExistingAsset)
528   Если (!ExistingAsset->GetClass() || !ExistingAsset->GetClass()->IsChildOf(FactoryNode->GetObjectClass()))
531     Объявляет — UInterchangeResultError_Generic* Message = Factory->AddMessage<UInterchangeResultError_Generic>();
532     Записывает в Message->SourceAssetName значение AsyncHelper->SourceDatas[SourceIndex]->GetFilename()
533     Записывает в Message->DestinationAssetName значение AssetName
534     Записывает в Message->AssetType значение FactoryNode->GetObjectClass()
536     Объявляет — const FText TargetClassNameText = FText::FromString(FactoryNode->GetObjectClass()->GetName());
537     Объявляет — const FText ExistingClassNameText = FText::FromString(ExistingAsset->GetClass()->GetName());
538     Объявляет — const FText AssetNameText = FText::FromString(AssetName);
539     Объявляет — const FText FolderNameText = FText::FromString(FPaths::GetPath(Pkg->GetPathName()));
540     Записывает в Message->Text значение FText::Format(NSLOCTEXT("FTaskImportObject_GameThread", "AssetVersusFactoryClassWrong_Error", "You cannot create an asset of class '{0}' named '{1}' in '{2}' because there is already an asset of class '{3}' with the same name in that folder.") , TargetClassNameText , AssetNameText , FolderNameText , ExistingClassNameText)
545     Завершает вызов без значения
548   Если (!IsValid(ExistingAsset))
550     Вызывает ExistingAsset->ClearGarbage()
551     Если (!IsValid(ExistingAsset))
554       Объявляет — UInterchangeResultError_Generic* Message = Factory->AddMessage<UInterchangeResultError_Generic>();
555       Записывает в Message->SourceAssetName значение AsyncHelper->SourceDatas[SourceIndex]->GetFilename()
556       Записывает в Message->DestinationAssetName значение AssetName
557       Записывает в Message->AssetType значение FactoryNode->GetObjectClass()
558       Записывает в Message->Text значение FText::Format(NSLOCTEXT("FTaskImportObject_GameThread", "InvalidExistingAsset", "An invalid asset exists at the same asset location [{0}]. This asset will be skipped.") , FText::FromString(AssetName))
560       Завершает вызов без значения
565   Вызывает FactoryNode->SetCustomReferenceObject(FSoftObjectPath(ExistingAsset))
566   Если (bSkipObjectNoReplace)
569     Вызывает FactoryNode->SetSkipNodeImport()
570     Завершает вызов без значения
573   Если (InterchangeManager.IsObjectBeingImported(ExistingAsset))
576     Объявляет — UInterchangeResultError_Generic* Message = Factory->AddMessage<UInterchangeResultError_Generic>();
577     Записывает в Message->SourceAssetName значение AsyncHelper->SourceDatas[SourceIndex]->GetFilename()
578     Записывает в Message->DestinationAssetName значение AssetName
579     Записывает в Message->AssetType значение FactoryNode->GetObjectClass()
580     Записывает в Message->Text значение FText::Format(NSLOCTEXT("FTaskImportObject_GameThread", "AssetCollisionBetweenImportTask", "Multiple import tasks are importing the same asset at the same location [{0}]. This asset will be skipped. See the log for more information.") , FText::FromString(AssetName))
582     Завершает вызов без значения
585   Если (IInterface_AsyncCompilation* AssetCompilationInterface = Cast<IInterface_AsyncCompilation>(ExistingAsset))
588     Вызывает FAssetCompilingManager::Get().FinishCompilationForObjects({ ExistingAsset })
593 Объявляет — UInterchangeFactoryBase::FImportAssetObjectParams CreateAssetParams;
594 Записывает в CreateAssetParams.AssetName значение AssetName
595 Записывает в CreateAssetParams.AssetNode значение FactoryNode
596 Записывает в CreateAssetParams.Parent значение Pkg
597 Записывает в CreateAssetParams.SourceData значение AsyncHelper->SourceDatas[SourceIndex]
598 Записывает в CreateAssetParams.Translator значение AsyncHelper->Translators[SourceIndex]
599 Записывает в CreateAssetParams.NodeContainer значение NodeContainer
600 Записывает в CreateAssetParams.ReimportObject значение ObjectToReimport
602 Объявляет — UInterchangeFactoryBase::FImportAssetResult ImportAssetResult = Factory->BeginImportAsset_GameThread(CreateAssetParams);
603 Если (ImportAssetResult.ImportedObject)
606   Если (!ImportAssetResult.bIsFactorySkipAsset)
608     Если (!ImportAssetResult.ImportedObject->HasAnyInternalFlags(EInternalObjectFlags::Async))
611       Вызывает ensure(IsInGameThread())
612       Вызывает ImportAssetResult.ImportedObject->SetInternalFlags(EInternalObjectFlags::Async)
614     Объявляет — FImportAsyncHelper::FImportedObjectInfo& AssetInfo = AsyncHelper->AddDefaultImportedAssetGetRef(SourceIndex);
616     Вызывает AssetInfo.SetImportedObject(ImportAssetResult.ImportedObject)
617     Записывает в AssetInfo.Factory значение Factory
618     Записывает в AssetInfo.FactoryNode значение FactoryNode
619     Записывает в AssetInfo.bIsReimport значение bool(ObjectToReimport != nullptr)
622   Вызывает Pkg->FullyLoad()
623   Если (!ObjectToReimport)
625     Вызывает AsyncHelper->AddCreatedPackage(PackageName, Pkg)
629   Вызывает ensure(ImportAssetResult.ImportedObject->GetClass()->IsChildOf(FactoryNode->GetObjectClass()))
631   Вызывает FactoryNode->SetCustomReferenceObject(FSoftObjectPath(ImportAssetResult.ImportedObject))
633   Записывает в bCanContinueImport значение true
```

<a id="sym-1448430"></a>

## UE::Interchange::FTaskImportObject_GameThread::Execute::__anonabff69d10202

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskImportObject.cpp, строка 351 · function

```
UE::Interchange::FTaskImportObject_GameThread::Execute::__anonabff69d10202()
```

Лямбда AST · строки 351–366

```
350 Захват лямбды — [AsyncHelper, &Pkg, &PackageName, &AssetName]
352 Если (AsyncHelper->TaskData.bFollowRedirectors)
354   Если (UObjectRedirector* Redirector = FindObject<UObjectRedirector>(Pkg, *AssetName))
356     Если (Redirector->DestinationObject)
358       Записывает в Pkg значение Redirector->DestinationObject->GetPackage()
359       Если (FPackageName::GetLongPackageAssetName(PackageName) == AssetName)
361         Записывает в AssetName значение FPackageName::GetLongPackageAssetName(Pkg->GetName())
```

<a id="sym-1448431"></a>

## UE::Interchange::FTaskImportObject_Async::Execute

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskImportObject.cpp, строка 637 · function

```
void UE::Interchange::FTaskImportObject_Async::Execute()
```

Границы Ctags с фрагментами · строки 637–677

```
639 Ветка препроцессора — #if INTERCHANGE_TRACE_ASYNCHRONOUS_TASK_ENABLED
640   Вызывает INTERCHANGE_TRACE_ASYNCHRONOUS_TASK(TaskImportObject_Async)
643 Вызывает LLM_SCOPE_BYNAME(TEXT("Interchange"))
645 Объявляет — using namespace UE::Interchange;
647 Объявляет — TOptional<FGCScopeGuard> GCScopeGuard;
648 Если (!IsInGameThread())
650   Вызывает GCScopeGuard.Emplace()
653 Объявляет — TSharedPtr<FImportAsyncHelper, ESPMode::ThreadSafe> AsyncHelper = WeakAsyncHelper.Pin();
654 Вызывает check(AsyncHelper.IsValid())
657 Если (AsyncHelper->bCancel || !FactoryNode || !Private::CanImportClass(*AsyncHelper, *FactoryNode, SourceIndex))
659   Завершает вызов без значения
662 Объявляет — UInterchangeFactoryBase* Factory = AsyncHelper->GetCreatedFactory(FactoryNode->GetUniqueID());
663 Если (!Factory)
665   Завершает вызов без значения
668 Вызывает Private::InternalImportObjectStartup(AsyncHelper , FactoryNode , SourceIndex , PackageBasePath , [&Factory](UInterchangeFactoryBase::FImportAssetObjectParams& ImportAssetObjectParams) { LLM_SCOPE_BYNAME(TEXT("Interchange")); return Factory->ImportAsset_Async(ImportAssetObjectParams); })
```

<a id="sym-1448432"></a>

## UE::Interchange::FTaskImportObject_Async::Execute::__anonabff69d10302

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskImportObject.cpp, строка 673 · function

```
UE::Interchange::FTaskImportObject_Async::Execute::__anonabff69d10302(UInterchangeFactoryBase::FImportAssetObjectParams& ImportAssetObjectParams)
```

Лямбда AST · строки 673–676

```
672 Захват лямбды — [&Factory]
674 Вызывает LLM_SCOPE_BYNAME(TEXT("Interchange"))
675 Возвращает Factory->ImportAsset_Async(ImportAssetObjectParams)
```

<a id="sym-1448433"></a>

## UE::Interchange::FTaskImportObjectFinalize_GameThread::Execute

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskImportObject.cpp, строка 679 · function

```
void UE::Interchange::FTaskImportObjectFinalize_GameThread::Execute()
```

Границы Ctags с фрагментами · строки 679–758

```
681 Ветка препроцессора — #if INTERCHANGE_TRACE_ASYNCHRONOUS_TASK_ENABLED
682   Вызывает INTERCHANGE_TRACE_ASYNCHRONOUS_TASK(TaskImportObjectFinalize_GameThread)
685 Вызывает LLM_SCOPE_BYNAME(TEXT("Interchange"))
687 Объявляет — using namespace UE::Interchange;
689 Объявляет — TSharedPtr<FImportAsyncHelper, ESPMode::ThreadSafe> AsyncHelper = WeakAsyncHelper.Pin();
690 Вызывает check(AsyncHelper.IsValid())
693 Если (AsyncHelper->bCancel || !FactoryNode || !Private::CanImportClass(*AsyncHelper, *FactoryNode, SourceIndex))
695   Завершает вызов без значения
698 Объявляет — UInterchangeFactoryBase* Factory = AsyncHelper->GetCreatedFactory(FactoryNode->GetUniqueID());
699 Если (!Factory)
701   Завершает вызов без значения
704 Вызывает check(IsInGameThread())
706 Объявляет — UInterchangeFactoryBase::FImportAssetResult ImportAssetResult = Private::InternalImportObjectStartup(AsyncHelper , FactoryNode , SourceIndex , PackageBasePath , [&Factory](UInterchangeFactoryBase::FImportAssetObjectParams& ImportAssetObjectParams) { LLM_SCOPE_BYNAME(TEXT("Interchange")); return Factory->EndImportAsset_GameThread(ImportAssetObjectParams); });
716 Если (ImportAssetResult.ImportedObject)
719   Если (!ImportAssetResult.bIsFactorySkipAsset)
721     Объявляет — const FImportAsyncHelper::FImportedObjectInfo* AssetInfoPtr = AsyncHelper->FindImportedAssets(SourceIndex, [&ImportAssetResult](const FImportAsyncHelper::FImportedObjectInfo& CurInfo) { return CurInfo.GetImportedObject() == ImportAssetResult.ImportedObject; });
726     Если (!AssetInfoPtr)
728       Объявляет — FImportAsyncHelper::FImportedObjectInfo& AssetInfo = AsyncHelper->AddDefaultImportedAssetGetRef(SourceIndex);
729       Вызывает AssetInfo.SetImportedObject(ImportAssetResult.ImportedObject)
730       Записывает в AssetInfo.Factory значение Factory
731       Записывает в AssetInfo.FactoryNode значение FactoryNode
734       Объявляет — const FString PackagePathName = ImportAssetResult.ImportedObject->GetPathName();
735       Объявляет — const FString AssetName = ImportAssetResult.ImportedObject->GetName();
736       Объявляет — const UObject* ObjectToReimport = FFactoryCommon::GetObjectToReimport(Factory, AsyncHelper->TaskData.ReimportObject, *FactoryNode, PackagePathName, AssetName);
737       Записывает в AssetInfo.bIsReimport значение bool(ObjectToReimport != nullptr)
741     Объявляет — UInterchangeResultsContainer* Results = AsyncHelper->AssetImportResult->GetResults();
742     Перебор — for (UInterchangeResult* Result : Results->GetResults())
744       Если (!Result->InterchangeKey.IsEmpty() && (Result->DestinationAssetName.IsEmpty() || Result->AssetType == nullptr))
746         Объявляет — TArray<FString> TargetAssets;
747         Вызывает FactoryNode->GetTargetNodeUids(TargetAssets)
748         Если (TargetAssets.Contains(Result->InterchangeKey))
750           Записывает в Result->DestinationAssetName значение ImportAssetResult.ImportedObject->GetPathName()
751           Записывает в Result->AssetType значение ImportAssetResult.ImportedObject->GetClass()
756   Вызывает FactoryNode->SetCustomReferenceObject(FSoftObjectPath(ImportAssetResult.ImportedObject))
```

<a id="sym-1448434"></a>

## UE::Interchange::FTaskImportObjectFinalize_GameThread::Execute::__anonabff69d10402

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskImportObject.cpp, строка 711 · function

```
UE::Interchange::FTaskImportObjectFinalize_GameThread::Execute::__anonabff69d10402(UInterchangeFactoryBase::FImportAssetObjectParams& ImportAssetObjectParams)
```

Лямбда AST · строки 711–714

```
710 Захват лямбды — [&Factory]
712 Вызывает LLM_SCOPE_BYNAME(TEXT("Interchange"))
713 Возвращает Factory->EndImportAsset_GameThread(ImportAssetObjectParams)
```

<a id="sym-1448435"></a>

## UE::Interchange::FTaskImportObjectFinalize_GameThread::Execute::__anonabff69d10502

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskImportObject.cpp, строка 722 · function

```
UE::Interchange::FTaskImportObjectFinalize_GameThread::Execute::__anonabff69d10502(const FImportAsyncHelper::FImportedObjectInfo& CurInfo)
```

Лямбда AST · строки 722–724

```
721 Захват лямбды — [&ImportAssetResult]
723 Возвращает CurInfo.GetImportedObject() == ImportAssetResult.ImportedObject
```

<a id="sym-1448436"></a>

## UE::Interchange::FTaskImportObject_GameThread::FTaskImportObject_GameThread

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskImportObject.h, строка 28 · function

```
UE::Interchange::FTaskImportObject_GameThread::FTaskImportObject_GameThread(const FString & InPackageBasePath,const int32 InSourceIndex,TWeakPtr<FImportAsyncHelper,ESPMode::ThreadSafe> InAsyncHelper,UInterchangeFactoryBaseNode * InFactoryNode,const UClass * InFactoryClass)
```

AST · строки 28–37

```
29 Инициализирует — : PackageBasePath(InPackageBasePath) , SourceIndex(InSourceIndex) , WeakAsyncHelper(InAsyncHelper) , FactoryNode(InFactoryNode) , FactoryClass(InFactoryClass)
35 Вызывает check(FactoryNode)
36 Вызывает check(FactoryClass)
```

<a id="sym-1448437"></a>

## UE::Interchange::FTaskImportObject_GameThread::GetTaskThread

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskImportObject.h, строка 39 · function

```
EInterchangeTaskThread UE::Interchange::FTaskImportObject_GameThread::GetTaskThread() const
```

AST · строки 39–42

```
41 Возвращает EInterchangeTaskThread::GameThread
```

<a id="sym-1448438"></a>

## UE::Interchange::FTaskImportObject_GameThread::Execute

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskImportObject.h, строка 44 · prototype

```
void UE::Interchange::FTaskImportObject_GameThread::Execute()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448429)

<a id="sym-1448439"></a>

## UE::Interchange::FTaskImportObject_Async::FTaskImportObject_Async

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskImportObject.h, строка 56 · function

```
UE::Interchange::FTaskImportObject_Async::FTaskImportObject_Async(const FString & InPackageBasePath,const int32 InSourceIndex,TWeakPtr<FImportAsyncHelper,ESPMode::ThreadSafe> InAsyncHelper,UInterchangeFactoryBaseNode * InFactoryNode)
```

AST · строки 56–63

```
57 Инициализирует — : PackageBasePath(InPackageBasePath) , SourceIndex(InSourceIndex) , WeakAsyncHelper(InAsyncHelper) , FactoryNode(InFactoryNode)
62 Вызывает check(FactoryNode)
```

<a id="sym-1448440"></a>

## UE::Interchange::FTaskImportObject_Async::GetTaskThread

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskImportObject.h, строка 65 · function

```
EInterchangeTaskThread UE::Interchange::FTaskImportObject_Async::GetTaskThread() const
```

AST · строки 65–74

```
67 Объявляет — TSharedPtr<FImportAsyncHelper, ESPMode::ThreadSafe> AsyncHelper = WeakAsyncHelper.Pin();
68 Если (AsyncHelper.IsValid() && AsyncHelper->bRunSynchronous)
70   Возвращает EInterchangeTaskThread::GameThread
73 Возвращает EInterchangeTaskThread::AsyncThread
```

<a id="sym-1448441"></a>

## UE::Interchange::FTaskImportObject_Async::Execute

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskImportObject.h, строка 76 · prototype

```
void UE::Interchange::FTaskImportObject_Async::Execute()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448431)

<a id="sym-1448442"></a>

## UE::Interchange::FTaskImportObjectFinalize_GameThread::FTaskImportObjectFinalize_GameThread

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskImportObject.h, строка 92 · function

```
UE::Interchange::FTaskImportObjectFinalize_GameThread::FTaskImportObjectFinalize_GameThread(const FString & InPackageBasePath,const int32 InSourceIndex,TWeakPtr<FImportAsyncHelper,ESPMode::ThreadSafe> InAsyncHelper,UInterchangeFactoryBaseNode * InFactoryNode)
```

AST · строки 92–99

```
93 Инициализирует — : PackageBasePath(InPackageBasePath) , SourceIndex(InSourceIndex) , WeakAsyncHelper(InAsyncHelper) , FactoryNode(InFactoryNode)
98 Вызывает check(FactoryNode)
```

<a id="sym-1448443"></a>

## UE::Interchange::FTaskImportObjectFinalize_GameThread::GetTaskThread

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskImportObject.h, строка 101 · function

```
EInterchangeTaskThread UE::Interchange::FTaskImportObjectFinalize_GameThread::GetTaskThread() const
```

AST · строки 101–104

```
103 Возвращает EInterchangeTaskThread::GameThread
```

<a id="sym-1448444"></a>

## UE::Interchange::FTaskImportObjectFinalize_GameThread::Execute

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskImportObject.h, строка 106 · prototype

```
void UE::Interchange::FTaskImportObjectFinalize_GameThread::Execute()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448433)

<a id="sym-1448445"></a>

## UE::InterchangeTaskParsing::Private::CreateTasksFromData

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskParsing.cpp, строка 52 · function

```
uint64 UE::InterchangeTaskParsing::Private::CreateTasksFromData(FTaskData & InTaskData,const TSharedPtr<Interchange::FImportAsyncHelper,ESPMode::ThreadSafe> & InAsyncHelper,TMap<FString,FTaskParsingRenameInfo> & OutRenameAssets,TSet<FString> & OutCreatedTasksAssetNames)
```

AST · строки 52–224

```
59 Вызывает LLM_SCOPE_BYNAME(TEXT("Interchange"))
60 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CreateTasksFromData::CreateTasksFromData)
62 Объявляет — using namespace UE::Interchange;
65 Если (!ensure(InTaskData.Nodes.Num() == 1))
67   Перебор — for (TObjectPtr<UInterchangeTranslatorBase> Translator : InAsyncHelper->Translators)
69     Если (!Translator || InAsyncHelper->bCancel)
71       Переходит к следующей итерации — continue;
74     Объявляет — UInterchangeResultWarning_Generic* WarningResult = NewObject<UInterchangeResultWarning_Generic>( GetTransientPackage(), UInterchangeResultWarning_Generic::StaticClass() );
78     Записывает в WarningResult->Text значение NSLOCTEXT("InterchangeTaskParsing", "TranslatorNoAssetImported_MultipleNodes", "Found multiple nodes in an asset task.")
79     Вызывает Translator->AddMessage(WarningResult)
82   Объявляет — constexpr uint64 EmptyGraphEvent = 0;
83   Возвращает EmptyGraphEvent
86 Объявляет — const int32 SourceIndex = InTaskData.SourceIndex;
87 Объявляет — const UClass* const FactoryClass = InTaskData.FactoryClass;
88 Объявляет — UInterchangeFactoryBaseNode* FactoryNode = InTaskData.Nodes[0];
90 Если (InTaskData.bIsSceneNode)
92   Объявляет — TSharedPtr<UE::Interchange::FTaskCreateSceneObjects_GameThread, ESPMode::ThreadSafe> TaskCreateSceneObjects = MakeShared<UE::Interchange::FTaskCreateSceneObjects_GameThread, ESPMode::ThreadSafe>(InAsyncHelper->ContentBasePath , SourceIndex , InAsyncHelper , InTaskData.Nodes , FactoryClass);
98   Возвращает InAsyncHelper->SceneTasks.Add_GetRef(UE::Interchange::FInterchangeTaskSystem::Get().AddTask(TaskCreateSceneObjects, InTaskData.Prerequisites))
100 Иначе
102   Объявляет — FString PackageSubPath;
103   Вызывает FactoryNode->GetCustomSubPath(PackageSubPath)
105   Объявляет — FString AssetFullPath = FPaths::Combine(InAsyncHelper->ContentBasePath, PackageSubPath, FactoryNode->GetAssetName());
108   Объявляет — bool bCheckForNameClash = FactoryNode->IsEnabled();
109   Если (bCheckForNameClash)
111     Объявляет — uint32 NameIndex = 0;
112     Объявляет — FString NewName = AssetFullPath;
113     Цикл с условием — while (OutCreatedTasksAssetNames.Contains(NewName))
115       Записывает в NewName значение AssetFullPath + FString::FromInt(++NameIndex)
119     Если (NameIndex != 0)
121       Объявляет — FTaskParsingRenameInfo& RenameInfo = OutRenameAssets.FindOrAdd(AssetFullPath);
122       Записывает в RenameInfo.FactoryNode значение FactoryNode
123       Записывает в RenameInfo.OriginalName значение AssetFullPath
124       Записывает в RenameInfo.NewName значение NewName
125       Записывает в RenameInfo.SourceIndex значение SourceIndex
127       Объявляет — const FString NameIndexString = FString::FromInt(NameIndex);
128       Вызывает FactoryNode->SetDisplayLabel(FactoryNode->GetDisplayLabel() + NameIndexString)
129       Если (FactoryNode->HasAttribute(UE::Interchange::FBaseNodeStaticData::AssetNameKey()))
132         Вызывает FactoryNode->SetAssetName(FactoryNode->GetDisplayLabel())
135       Записывает в AssetFullPath значение NewName
139   Если (FactoryNode->IsEnabled() && ensureMsgf(!OutCreatedTasksAssetNames.Contains(AssetFullPath), TEXT("Found multiple task data with the same asset name (%s). Only one will be executed."), *AssetFullPath))
142     Вызывает LLM_SCOPE_BYNAME(TEXT("Interchange"))
145     Объявляет — UInterchangeFactoryBase* Factory = NewObject<UInterchangeFactoryBase>(GetTransientPackage(), FactoryClass);
146     Вызывает Factory->SetResultsContainer(InAsyncHelper->AssetImportResult->GetResults())
147     Вызывает InAsyncHelper->AddCreatedFactory(FactoryNode->GetUniqueID(), Factory)
150     Объявляет — TArray<uint64> ImportObjectQueryPayloadsTasksPrerequistes;
152     Объявляет — TArray<TSharedPtr<FInterchangeTaskBase>> PayloadTasks;
153     Объявляет — UInterchangeFactoryBase::FImportAssetObjectParams ImportAssetObjectParams;
154     Записывает в ImportAssetObjectParams.AssetName значение FactoryNode->GetDisplayLabel()
155     Записывает в ImportAssetObjectParams.AssetNode значение FactoryNode
156     Записывает в ImportAssetObjectParams.NodeContainer значение InAsyncHelper->BaseNodeContainers[SourceIndex].Get()
157     Записывает в ImportAssetObjectParams.SourceData значение InAsyncHelper->SourceDatas[SourceIndex]
158     Записывает в ImportAssetObjectParams.Translator значение InAsyncHelper->Translators[SourceIndex]
159     Объявляет — bool bAsyncPayloads = !InAsyncHelper->bRunSynchronous;
160     Если (!ImportAssetObjectParams.Translator || !ImportAssetObjectParams.Translator->IsThreadSafe())
163       Записывает в bAsyncPayloads значение false
166     Если (!InAsyncHelper->bRuntimeOrPIE || FactoryNode->IsRuntimeImportAllowed())
169       Вызывает Factory->CreatePayloadTasks(ImportAssetObjectParams, bAsyncPayloads, PayloadTasks)
172     Если (!PayloadTasks.IsEmpty())
174       Перебор — for (TSharedPtr<FInterchangeTaskBase> PayloadTask : PayloadTasks)
176         Объявляет — int32 ImportObjectQueryPayloadsTaskIndex = InAsyncHelper->ImportObjectQueryPayloadsTasks.Add(FInterchangeTaskSystem::Get().AddTask(PayloadTask, InTaskData.Prerequisites));
177         Вызывает ImportObjectQueryPayloadsTasksPrerequistes.Add(InAsyncHelper->ImportObjectQueryPayloadsTasks[ImportObjectQueryPayloadsTaskIndex])
180     Иначе
182       Записывает в ImportObjectQueryPayloadsTasksPrerequistes значение InTaskData.Prerequisites
186     Объявляет — TArray<uint64> ImportObjectTasksPrerequistes;
187     Объявляет — TSharedPtr<FTaskImportObject_GameThread, ESPMode::ThreadSafe> TaskImportObject_GameThread = MakeShared<FTaskImportObject_GameThread, ESPMode::ThreadSafe>(InAsyncHelper->ContentBasePath , SourceIndex , InAsyncHelper , FactoryNode , FactoryClass);
192     Объявляет — int32 BeginImportObjectTaskIndex = InAsyncHelper->BeginImportObjectTasks.Add(FInterchangeTaskSystem::Get().AddTask(TaskImportObject_GameThread, ImportObjectQueryPayloadsTasksPrerequistes));
193     Вызывает ImportObjectTasksPrerequistes.Add(InAsyncHelper->BeginImportObjectTasks[BeginImportObjectTaskIndex])
195     Объявляет — TSharedPtr<FTaskImportObject_Async, ESPMode::ThreadSafe> TaskImportObject_Async = MakeShared<FTaskImportObject_Async, ESPMode::ThreadSafe>(InAsyncHelper->ContentBasePath , SourceIndex , InAsyncHelper , FactoryNode);
199     Объявляет — int32 ImportObjectTaskIndex = InAsyncHelper->ImportObjectTasks.Add(FInterchangeTaskSystem::Get().AddTask(TaskImportObject_Async, ImportObjectTasksPrerequistes));
201     Объявляет — TArray<uint64> FinalizeImportObjectTasksPrerequistes;
202     Вызывает FinalizeImportObjectTasksPrerequistes.Add(InAsyncHelper->ImportObjectTasks[ImportObjectTaskIndex])
204     Объявляет — TSharedPtr<FTaskImportObjectFinalize_GameThread, ESPMode::ThreadSafe> TaskImportObjectFinalize_GameThread = MakeShared<FTaskImportObjectFinalize_GameThread, ESPMode::ThreadSafe>(InAsyncHelper->ContentBasePath , SourceIndex , InAsyncHelper , FactoryNode);
208     Объявляет — int32 FinalizeCreateTaskIndex = InAsyncHelper->FinalizeImportObjectTasks.Add(FInterchangeTaskSystem::Get().AddTask(TaskImportObjectFinalize_GameThread, FinalizeImportObjectTasksPrerequistes));
211     Если (FactoryNode->IsEnabled())
213       Вызывает OutCreatedTasksAssetNames.Add(AssetFullPath)
216     Возвращает InAsyncHelper->FinalizeImportObjectTasks[FinalizeCreateTaskIndex]
218   Иначе
220     Объявляет — constexpr uint64 EmptyGraphEvent = 0;
221     Возвращает EmptyGraphEvent
```

<a id="sym-1448446"></a>

## UE::Interchange::FTaskParsing::Execute

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskParsing.cpp, строка 227 · function

```
void UE::Interchange::FTaskParsing::Execute()
```

Границы Ctags с фрагментами · строки 227–406

```
229 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::Interchange::FTaskParsing::DoTask)
230 Ветка препроцессора — #if INTERCHANGE_TRACE_ASYNCHRONOUS_TASK_ENABLED
231   Вызывает INTERCHANGE_TRACE_ASYNCHRONOUS_TASK(ParsingGraph)
233 Вызывает LLM_SCOPE_BYNAME(TEXT("Interchange"))
235 Объявляет — using namespace UE::InterchangeTaskParsing::Private;
237 Объявляет — TOptional<FGCScopeGuard> GCScopeGuard;
238 Если (!IsInGameThread())
240   Вызывает GCScopeGuard.Emplace()
243 Объявляет — TSharedPtr<FImportAsyncHelper, ESPMode::ThreadSafe> AsyncHelper = WeakAsyncHelper.Pin();
244 Вызывает check(AsyncHelper.IsValid())
247 Объявляет — TArray<FTaskData> TaskDatas;
248 Объявляет — TMap<FString, int32> TaskUniqueIdToIndex;
251 Если (!AsyncHelper->bCancel)
253   Цикл — for (int32 SourceIndex = 0; SourceIndex < AsyncHelper->SourceDatas.Num(); ++SourceIndex)
255     Если (!AsyncHelper->BaseNodeContainers.IsValidIndex(SourceIndex))
257       Переходит к следующей итерации — continue;
260     Объявляет — UInterchangeBaseNodeContainer* BaseNodeContainer = AsyncHelper->BaseNodeContainers[SourceIndex].Get();
261     Если (!BaseNodeContainer)
263       Переходит к следующей итерации — continue;
267     Вызывает BaseNodeContainer->ComputeChildrenCache()
269     Объявляет — const bool bCanImportSceneNode = AsyncHelper->TaskData.ImportType == EImportType::ImportType_Scene;
270     Вызывает BaseNodeContainer->IterateNodesOfType<UInterchangeFactoryBaseNode>([&](const FString& NodeUID, UInterchangeFactoryBaseNode* FactoryNode) { UClass* ObjectClass = FactoryNode->GetObjectClass(); if (ObjectClass != nullptr) { if (const UClass* RegisteredFactoryClass = InterchangeManager->GetRegisteredFactoryClass(ObjectClass)) { if (UInterchangeFactoryBase* FactoryCDO = Cast<UInterchangeFactoryBase>(RegisteredFactoryClass->GetDefaultObject())) { const bool bIsSceneNode = (FactoryCDO->GetFactoryAssetType() == EInterchangeFactoryAssetType::None); if (bIsSceneNode && !bCanImportSceneNode) { //nothing we can import from this element return; } FTaskData NodeTaskData; NodeTaskData.UniqueID = FactoryNode->GetUniqueID(); NodeTaskData.SourceIndex = SourceIndex; NodeTaskData.bIsSceneNode = bIsSceneNode; NodeTaskData.Nodes.Add(FactoryNode); NodeTaskData.Dependencies = FactoryNode->GetFactoryDependencies(); NodeTaskData.FactoryClass = RegisteredFactoryClass; int32 TaskDataIndex = TaskDatas.Add(NodeTaskData); TaskUniqueIdToIndex.Add(NodeTaskData.UniqueID, TaskDataIndex); } } } })
302 Объявляет — TMap<FString, FTaskParsingRenameInfo> RenameAssets;
303 Объявляет — TSet<FString> CreatedTasksAssetNames;
305 Объявляет — auto GetTaskDependencies = [&TaskDatas, &TaskUniqueIdToIndex](int32 Index) { TArray<int32> TaskDependencies; TaskDependencies.Reserve(TaskDatas[Index].Dependencies.Num()); for(const FString& DependencyTaskID : TaskDatas[Index].Dependencies) { if (int32* DependencyTaskIndex = TaskUniqueIdToIndex.Find(DependencyTaskID)) { TaskDependencies.Add(*DependencyTaskIndex); } } return TaskDependencies; };
319 Объявляет — TArray<int32> TasksIndexArray;
320 Вызывает TasksIndexArray.SetNumUninitialized(TaskDatas.Num())
321 Цикл — for (int32 i = 0; i < TaskDatas.Num(); i++)
323   Записывает в TasksIndexArray[i] значение i
327 Вызывает Algo::TopologicalSort(TasksIndexArray, GetTaskDependencies)
329 Объявляет — TArray<uint64> CompletionPrerequistes;
330 Перебор — for (int32 TaskIndex : TasksIndexArray)
332   Объявляет — FTaskData& TaskData = TaskDatas[TaskIndex];
333   Перебор — for(const FString& DependencyTaskID : TaskData.Dependencies)
335     Если (int32* DependencyTaskIndex = TaskUniqueIdToIndex.Find(DependencyTaskID))
337       Вызывает ensure(TaskDatas[*DependencyTaskIndex].GraphEventRef != INTERCHANGE_INVALID_TASK_ID)
338       Вызывает TaskData.Prerequisites.Add(TaskDatas[*DependencyTaskIndex].GraphEventRef)
341   Записывает в TaskData.GraphEventRef значение CreateTasksFromData(TaskData, AsyncHelper, RenameAssets, CreatedTasksAssetNames)
342   Вызывает CompletionPrerequistes.Add(TaskData.GraphEventRef)
345 Если (!RenameAssets.IsEmpty())
347   Объявляет — TMap<TWeakObjectPtr<UInterchangeTranslatorBase>, FString> TranslatorMessageMap;
348   Перебор — for (const TPair<FString, FTaskParsingRenameInfo>& RenameAssetKvp : RenameAssets)
350     Объявляет — const FTaskParsingRenameInfo& RenameInfo = RenameAssetKvp.Value;
351     Объявляет — FString& Message = TranslatorMessageMap.FindOrAdd(AsyncHelper->Translators[RenameInfo.SourceIndex]);
352     Обновляет Message операцией += с FText::Format(NSLOCTEXT("InterchangeTaskParsingDoTask", "RenamedAssetMessagePerAsset", "\n OriginalName:[{0}] NewName:[{1}]") , FText::FromString(RenameInfo.OriginalName) , FText::FromString(RenameInfo.NewName)).ToString()
356   Перебор — for (const TPair<TWeakObjectPtr<UInterchangeTranslatorBase>, FString>& MessagePerTranslator : TranslatorMessageMap)
359     Объявляет — FText ResultText = FText::Format(NSLOCTEXT("InterchangeTaskParsingDoTask", "RenamedAssetsMessageHeader", "Renamed Assets: {0}") , FText::FromString(MessagePerTranslator.Value));
362     Если (GIsAutomationTesting)
364       Объявляет — UInterchangeResultDisplay_Generic* DisplayResult = NewObject<UInterchangeResultDisplay_Generic>(GetTransientPackage(), UInterchangeResultDisplay_Generic::StaticClass());
365       Записывает в DisplayResult->Text значение ResultText
366       Вызывает MessagePerTranslator.Key->AddMessage(DisplayResult)
368     Иначе
370       Объявляет — UInterchangeResultWarning_Generic* WarningResult = NewObject<UInterchangeResultWarning_Generic>(GetTransientPackage(), UInterchangeResultWarning_Generic::StaticClass());
371       Записывает в WarningResult->Text значение ResultText
372       Вызывает MessagePerTranslator.Key->AddMessage(WarningResult)
378 Объявляет — TArray<uint64> PreCompletionPrerequistes;
379 Объявляет — TSharedPtr<FTaskPreCompletion_GameThread, ESPMode::ThreadSafe> TaskPreCompletion = MakeShared<FTaskPreCompletion_GameThread, ESPMode::ThreadSafe>(InterchangeManager, WeakAsyncHelper);
380 Записывает в AsyncHelper->PreCompletionTask значение FInterchangeTaskSystem::Get().AddTask(TaskPreCompletion, CompletionPrerequistes)
381 Вызывает PreCompletionPrerequistes.Add(AsyncHelper->PreCompletionTask)
383 Объявляет — TArray<uint64> AssetCompilationPrerequistes;
385 Цикл — for (int32 SourceIndex = 0; SourceIndex < AsyncHelper->SourceDatas.Num(); ++SourceIndex)
387   Объявляет — TSharedPtr<FTaskWaitAssetCompilation_GameThread, ESPMode::ThreadSafe> TaskWaitAssetCompilation = MakeShared<FTaskWaitAssetCompilation_GameThread, ESPMode::ThreadSafe>(SourceIndex, WeakAsyncHelper);
388   Объявляет — int32 WaitAssetCompilationTaskIndex = AsyncHelper->WaitAssetCompilationTasks.Add(FInterchangeTaskSystem::Get().AddTask(TaskWaitAssetCompilation, PreCompletionPrerequistes));
389   Вызывает AssetCompilationPrerequistes.Add(AsyncHelper->WaitAssetCompilationTasks[WaitAssetCompilationTaskIndex])
393 Цикл — for (int32 SourceIndex = 0; SourceIndex < AsyncHelper->SourceDatas.Num(); ++SourceIndex)
396   Объявляет — TSharedPtr<FTaskPostImport_GameThread, ESPMode::ThreadSafe> TaskPostImport = MakeShared<FTaskPostImport_GameThread, ESPMode::ThreadSafe>(SourceIndex, WeakAsyncHelper);
397   Объявляет — int32 PostImportTaskIndex = AsyncHelper->PostImportTasks.Add(FInterchangeTaskSystem::Get().AddTask(TaskPostImport, AssetCompilationPrerequistes));
401   Вызывает AssetCompilationPrerequistes.Add(AsyncHelper->PostImportTasks[PostImportTaskIndex])
404 Объявляет — TSharedPtr<FTaskCompletion_GameThread, ESPMode::ThreadSafe> TaskCompletion = MakeShared<FTaskCompletion_GameThread, ESPMode::ThreadSafe>(InterchangeManager, WeakAsyncHelper);
405 Записывает в AsyncHelper->CompletionTask значение FInterchangeTaskSystem::Get().AddTask(TaskCompletion, AssetCompilationPrerequistes)
```

<a id="sym-1448447"></a>

## UE::Interchange::FTaskParsing::Execute::__anon1c7a70b30102

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskParsing.cpp, строка 271 · function

```
UE::Interchange::FTaskParsing::Execute::__anon1c7a70b30102(const FString& NodeUID, UInterchangeFactoryBaseNode* FactoryNode)
```

Лямбда AST · строки 271–298

```
270 Захват лямбды — [&]
272 Объявляет — UClass* ObjectClass = FactoryNode->GetObjectClass();
273 Если (ObjectClass != nullptr)
275   Если (const UClass* RegisteredFactoryClass = InterchangeManager->GetRegisteredFactoryClass(ObjectClass))
277     Если (UInterchangeFactoryBase* FactoryCDO = Cast<UInterchangeFactoryBase>(RegisteredFactoryClass->GetDefaultObject()))
279       Объявляет — const bool bIsSceneNode = (FactoryCDO->GetFactoryAssetType() == EInterchangeFactoryAssetType::None);
280       Если (bIsSceneNode && !bCanImportSceneNode)
283         Завершает вызов без значения
286       Объявляет — FTaskData NodeTaskData;
287       Записывает в NodeTaskData.UniqueID значение FactoryNode->GetUniqueID()
288       Записывает в NodeTaskData.SourceIndex значение SourceIndex
289       Записывает в NodeTaskData.bIsSceneNode значение bIsSceneNode
290       Вызывает NodeTaskData.Nodes.Add(FactoryNode)
291       Записывает в NodeTaskData.Dependencies значение FactoryNode->GetFactoryDependencies()
292       Записывает в NodeTaskData.FactoryClass значение RegisteredFactoryClass
293       Объявляет — int32 TaskDataIndex = TaskDatas.Add(NodeTaskData);
294       Вызывает TaskUniqueIdToIndex.Add(NodeTaskData.UniqueID, TaskDataIndex)
```

<a id="sym-1448448"></a>

## UE::Interchange::FTaskParsing::Execute::__anon1c7a70b30202

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskParsing.cpp, строка 306 · function

```
UE::Interchange::FTaskParsing::Execute::__anon1c7a70b30202(int32 Index)
```

Лямбда AST · строки 306–317

```
305 Захват лямбды — [&TaskDatas, &TaskUniqueIdToIndex]
307 Объявляет — TArray<int32> TaskDependencies;
308 Вызывает TaskDependencies.Reserve(TaskDatas[Index].Dependencies.Num())
309 Перебор — for(const FString& DependencyTaskID : TaskDatas[Index].Dependencies)
311   Если (int32* DependencyTaskIndex = TaskUniqueIdToIndex.Find(DependencyTaskID))
313     Вызывает TaskDependencies.Add(*DependencyTaskIndex)
316 Возвращает TaskDependencies
```

<a id="sym-1448449"></a>

## UE::Interchange::FTaskParsing::FTaskParsing

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskParsing.h, строка 22 · function

```
UE::Interchange::FTaskParsing::FTaskParsing(UInterchangeManager * InInterchangeManager,TWeakPtr<FImportAsyncHelper,ESPMode::ThreadSafe> InAsyncHelper)
```

AST · строки 22–27

```
23 Инициализирует — : InterchangeManager(InInterchangeManager) , WeakAsyncHelper(InAsyncHelper)
26 Вызывает check(InterchangeManager)
```

<a id="sym-1448450"></a>

## UE::Interchange::FTaskParsing::GetTaskThread

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskParsing.h, строка 29 · function

```
EInterchangeTaskThread UE::Interchange::FTaskParsing::GetTaskThread() const
```

AST · строки 29–33

```
32 Возвращает EInterchangeTaskThread::GameThread
```

<a id="sym-1448451"></a>

## UE::Interchange::FTaskParsing::Execute

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskParsing.h, строка 35 · prototype

```
void UE::Interchange::FTaskParsing::Execute()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448446)

<a id="sym-1448452"></a>

## UE::Interchange::FTaskPipeline::Execute

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskPipeline.cpp, строка 22 · function

```
void UE::Interchange::FTaskPipeline::Execute()
```

Границы Ctags с фрагментами · строки 22–58

```
24 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::Interchange::FTaskPipeline::DoTask)
25 Ветка препроцессора — #if INTERCHANGE_TRACE_ASYNCHRONOUS_TASK_ENABLED
26   Вызывает INTERCHANGE_TRACE_ASYNCHRONOUS_TASK(PipelinePreImport)
29 Вызывает LLM_SCOPE_BYNAME(TEXT("Interchange"))
31 Объявляет — TOptional<FGCScopeGuard> GCScopeGuard;
32 Если (!IsInGameThread())
34   Вызывает GCScopeGuard.Emplace()
37 Объявляет — TSharedPtr<FImportAsyncHelper, ESPMode::ThreadSafe> AsyncHelper = WeakAsyncHelper.Pin();
38 Вызывает check(AsyncHelper.IsValid())
40 Если (UInterchangePipelineBase* Pipeline = PipelineBase.Get())
42   Вызывает Pipeline->SetResultsContainer(AsyncHelper->AssetImportResult->GetResults())
44   Цикл — for (int32 GraphIndex = 0; GraphIndex < AsyncHelper->BaseNodeContainers.Num(); ++GraphIndex)
47     Если (AsyncHelper->bCancel)
49       Завершает вызов без значения
52     Если (ensure(AsyncHelper->BaseNodeContainers[GraphIndex].IsValid()))
54       Вызывает Pipeline->ScriptedExecutePipeline(AsyncHelper->BaseNodeContainers[GraphIndex].Get(), AsyncHelper->SourceDatas, AsyncHelper->ContentBasePath)
```

<a id="sym-1448453"></a>

## UE::Interchange::FTaskWaitAssetCompilation_GameThread::Execute

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskPipeline.cpp, строка 60 · function

```
void UE::Interchange::FTaskWaitAssetCompilation_GameThread::Execute()
```

Границы Ctags с фрагментами · строки 60–123

```
62 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::Interchange::FTaskWaitAssetCompilation_GameThread::DoTask)
63 Ветка препроцессора — #if INTERCHANGE_TRACE_ASYNCHRONOUS_TASK_ENABLED
64   Вызывает INTERCHANGE_TRACE_ASYNCHRONOUS_TASK(WaitAssetCompilation)
66 Вызывает LLM_SCOPE_BYNAME(TEXT("Interchange"))
68 Ветка препроцессора — #if WITH_EDITOR
69   Вызывает check(IsInGameThread())
70   Объявляет — TSharedPtr<FImportAsyncHelper, ESPMode::ThreadSafe> AsyncHelper = WeakAsyncHelper.Pin();
71   Если (!ensure(AsyncHelper.IsValid()) || AsyncHelper->bCancel)
73     Завершает вызов без значения
76   Если (!ensure(AsyncHelper->SourceDatas.IsValidIndex(SourceIndex)))
78     Завершает вызов без значения
81   Объявляет — TArray<UObject*> ImportedObjects;
83   Объявляет — auto FillImportedObjectsFromSource = [&ImportedObjects](const TArray<UE::Interchange::FImportAsyncHelper::FImportedObjectInfo>& ImportedInfos) { ImportedObjects.Reserve(ImportedObjects.Num() + ImportedInfos.Num()); for (const UE::Interchange::FImportAsyncHelper::FImportedObjectInfo& ImportedInfo : ImportedInfos) { ImportedObjects.Add(ImportedInfo.GetImportedObject()); } };
92   Вызывает AsyncHelper->IterateImportedAssets(SourceIndex, FillImportedObjectsFromSource)
93   Вызывает AsyncHelper->IterateImportedSceneObjects(SourceIndex, FillImportedObjectsFromSource)
95   Объявляет — bool bCompilationFinish = true;
96   Цикл — for (int32 ObjectIndex = 0; ObjectIndex < ImportedObjects.Num(); ++ObjectIndex)
98     Объявляет — UObject* ImportObject = ImportedObjects[ObjectIndex];
99     Если (UMaterialInterface* MaterialInterface = Cast<UMaterialInterface>(ImportObject))
101       Если (MaterialInterface->IsCompiling())
103         Записывает в bCompilationFinish значение false
104         Выходит из ближайшего цикла или switch — break;
107     Если (IInterface_AsyncCompilation* AssetCompilationInterface = Cast<IInterface_AsyncCompilation>(ImportObject))
109       Если (AssetCompilationInterface->IsCompiling())
111         Записывает в bCompilationFinish значение false
112         Выходит из ближайшего цикла или switch — break;
117   Если (!bCompilationFinish)
120     Вызывает SetTaskStatus(EInterchangeTaskStatus::Waiting)
```

<a id="sym-1448454"></a>

## UE::Interchange::FTaskWaitAssetCompilation_GameThread::Execute::__anonc7c748d50102

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskPipeline.cpp, строка 84 · function

```
UE::Interchange::FTaskWaitAssetCompilation_GameThread::Execute::__anonc7c748d50102(const TArray<UE::Interchange::FImportAsyncHelper::FImportedObjectInfo>& ImportedInfos)
```

Лямбда AST · строки 84–90

```
83 Захват лямбды — [&ImportedObjects]
85 Вызывает ImportedObjects.Reserve(ImportedObjects.Num() + ImportedInfos.Num())
86 Перебор — for (const UE::Interchange::FImportAsyncHelper::FImportedObjectInfo& ImportedInfo : ImportedInfos)
88   Вызывает ImportedObjects.Add(ImportedInfo.GetImportedObject())
```

<a id="sym-1448455"></a>

## UE::Interchange::FTaskPostImport_GameThread::Execute

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskPipeline.cpp, строка 125 · function

```
void UE::Interchange::FTaskPostImport_GameThread::Execute()
```

Границы Ctags с фрагментами · строки 125–236

```
127 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::Interchange::FTaskPostImport_GameThread::DoTask)
128 Ветка препроцессора — #if INTERCHANGE_TRACE_ASYNCHRONOUS_TASK_ENABLED
129   Вызывает INTERCHANGE_TRACE_ASYNCHRONOUS_TASK(PipelinePostImport)
132 Вызывает LLM_SCOPE_BYNAME(TEXT("Interchange"))
133 Вызывает check(IsInGameThread())
135 Объявляет — TSharedPtr<FImportAsyncHelper, ESPMode::ThreadSafe> AsyncHelper = WeakAsyncHelper.Pin();
136 Если (!ensure(AsyncHelper.IsValid()) || AsyncHelper->bCancel)
138   Завершает вызов без значения
141 Если (!ensure(AsyncHelper->BaseNodeContainers.IsValidIndex(SourceIndex)))
143   Завершает вызов без значения
147 Объявляет — UInterchangeBaseNodeContainer* NodeContainer = AsyncHelper->BaseNodeContainers[SourceIndex].Get();
148 Если (!ensure(NodeContainer))
150   Завершает вызов без значения
153 Ветка препроцессора — #if WITH_EDITOR
154   Объявляет — auto CallPostEditChangeForAsset = [](const TArray<UE::Interchange::FImportAsyncHelper::FImportedObjectInfo>& ImportedInfos) { for (const UE::Interchange::FImportAsyncHelper::FImportedObjectInfo& ObjectInfo : ImportedInfos) { UObject* ImportedObject = ObjectInfo.GetImportedObject(); if (ImportedObject && !ObjectInfo.bPostEditChangeCalled) { ObjectInfo.bPostEditChangeCalled = true; ImportedObject->PostEditChange(); } } };
167   Вызывает AsyncHelper->IterateImportedAssets(SourceIndex, CallPostEditChangeForAsset)
168   Вызывает AsyncHelper->IterateImportedSceneObjects(SourceIndex, CallPostEditChangeForAsset)
172 Объявляет — TArray<FString> NodeUniqueIDs;
173 Объявляет — TArray<UObject*> ImportedObjects;
174 Объявляет — TArray<bool> IsAssetsReimported;
176 Объявляет — auto FillImportedObjectsFromSource = [&AsyncHelper, &NodeUniqueIDs, &ImportedObjects, &IsAssetsReimported, this](const TArray<UE::Interchange::FImportAsyncHelper::FImportedObjectInfo>& ImportedInfos) { NodeUniqueIDs.Reserve(NodeUniqueIDs.Num() + ImportedInfos.Num()); ImportedObjects.Reserve(ImportedObjects.Num() + ImportedInfos.Num()); IsAssetsReimported.Reserve(IsAssetsReimported.Num() + ImportedInfos.Num()); const bool bCallPostImportGameThreadCallback = ensure(AsyncHelper->SourceDatas.IsValidIndex(SourceIndex)); //Call the pipeline for each asset created by this import UInterchangeFactoryBase::FSetupObjectParams Arguments; Arguments.SourceData = bCallPostImportGameThreadCallback ? AsyncHelper->SourceDatas[SourceIndex] : nullptr; Arguments.NodeContainer = AsyncHelper->BaseNodeContainers[SourceIndex].Get(); Arguments.Pipelines = AsyncHelper->Pipelines; Arguments.OriginalPipelines = AsyncHelper->OriginalPipelines; Arguments.Translator = AsyncHelper->Translators[SourceIndex]; for (const UE::Interchange::FImportAsyncHelper::FImportedObjectInfo& ObjectInfo : ImportedInfos) { UObject* ImportedObject = ObjectInfo.GetImportedObject(); //In case Some factory code cannot run outside of the main thread we offer this callback to finish the work after asset build is finish. if (bCallPostImportGameThreadCallback && ObjectInfo.Factory) { Arguments.ImportedObject = ImportedObject; Arguments.FactoryNode = ObjectInfo.FactoryNode; Arguments.NodeUniqueID = ObjectInfo.FactoryNode ? ObjectInfo.FactoryNode->GetUniqueID() : FString(); Arguments.bIsReimport = ObjectInfo.bIsReimport; ObjectInfo.Factory->FinalizeObject_GameThread(Arguments); } if (!IsValid(ImportedObject)) { continue; } NodeUniqueIDs.Add(ObjectInfo.FactoryNode->GetUniqueID()); ImportedObjects.Add(ObjectInfo.GetImportedObject()); IsAssetsReimported.Add(ObjectInfo.bIsReimport); } };
218 Вызывает AsyncHelper->IterateImportedAssets(SourceIndex, FillImportedObjectsFromSource)
219 Вызывает AsyncHelper->IterateImportedSceneObjects(SourceIndex, FillImportedObjectsFromSource)
221 Если (!ensure(NodeUniqueIDs.Num() == ImportedObjects.Num()))
224   Завершает вызов без значения
228 Цикл — for (int32 PipelineIndex = 0; PipelineIndex < AsyncHelper->Pipelines.Num(); ++PipelineIndex)
230   Цикл — for (int32 ObjectIndex = 0; ObjectIndex < ImportedObjects.Num(); ++ObjectIndex)
232     Объявляет — UInterchangePipelineBase* Pipeline = AsyncHelper->Pipelines[PipelineIndex];
233     Вызывает Pipeline->ScriptedExecutePostImportPipeline(NodeContainer, NodeUniqueIDs[ObjectIndex], ImportedObjects[ObjectIndex], IsAssetsReimported[ObjectIndex])
```

<a id="sym-1448456"></a>

## UE::Interchange::FTaskPostImport_GameThread::Execute::__anonc7c748d50202

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskPipeline.cpp, строка 155 · function

```
UE::Interchange::FTaskPostImport_GameThread::Execute::__anonc7c748d50202(const TArray<UE::Interchange::FImportAsyncHelper::FImportedObjectInfo>& ImportedInfos)
```

Лямбда AST · строки 155–165

```
154 Захват лямбды — []
156 Перебор — for (const UE::Interchange::FImportAsyncHelper::FImportedObjectInfo& ObjectInfo : ImportedInfos)
158   Объявляет — UObject* ImportedObject = ObjectInfo.GetImportedObject();
159   Если (ImportedObject && !ObjectInfo.bPostEditChangeCalled)
161     Записывает в ObjectInfo.bPostEditChangeCalled значение true
162     Вызывает ImportedObject->PostEditChange()
```

<a id="sym-1448457"></a>

## UE::Interchange::FTaskPostImport_GameThread::Execute::__anonc7c748d50302

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskPipeline.cpp, строка 178 · function

```
UE::Interchange::FTaskPostImport_GameThread::Execute::__anonc7c748d50302(const TArray<UE::Interchange::FImportAsyncHelper::FImportedObjectInfo>& ImportedInfos)
```

Лямбда AST · строки 178–216

```
177 Захват лямбды — [&AsyncHelper, &NodeUniqueIDs, &ImportedObjects, &IsAssetsReimported, this]
179 Вызывает NodeUniqueIDs.Reserve(NodeUniqueIDs.Num() + ImportedInfos.Num())
180 Вызывает ImportedObjects.Reserve(ImportedObjects.Num() + ImportedInfos.Num())
181 Вызывает IsAssetsReimported.Reserve(IsAssetsReimported.Num() + ImportedInfos.Num())
183 Объявляет — const bool bCallPostImportGameThreadCallback = ensure(AsyncHelper->SourceDatas.IsValidIndex(SourceIndex));
186 Объявляет — UInterchangeFactoryBase::FSetupObjectParams Arguments;
187 Записывает в Arguments.SourceData значение bCallPostImportGameThreadCallback ? AsyncHelper->SourceDatas[SourceIndex] : nullptr
188 Записывает в Arguments.NodeContainer значение AsyncHelper->BaseNodeContainers[SourceIndex].Get()
189 Записывает в Arguments.Pipelines значение AsyncHelper->Pipelines
190 Записывает в Arguments.OriginalPipelines значение AsyncHelper->OriginalPipelines
191 Записывает в Arguments.Translator значение AsyncHelper->Translators[SourceIndex]
193 Перебор — for (const UE::Interchange::FImportAsyncHelper::FImportedObjectInfo& ObjectInfo : ImportedInfos)
195   Объявляет — UObject* ImportedObject = ObjectInfo.GetImportedObject();
198   Если (bCallPostImportGameThreadCallback && ObjectInfo.Factory)
200     Записывает в Arguments.ImportedObject значение ImportedObject
201     Записывает в Arguments.FactoryNode значение ObjectInfo.FactoryNode
202     Записывает в Arguments.NodeUniqueID значение ObjectInfo.FactoryNode ? ObjectInfo.FactoryNode->GetUniqueID() : FString()
203     Записывает в Arguments.bIsReimport значение ObjectInfo.bIsReimport
204     Вызывает ObjectInfo.Factory->FinalizeObject_GameThread(Arguments)
207   Если (!IsValid(ImportedObject))
209     Переходит к следующей итерации — continue;
212   Вызывает NodeUniqueIDs.Add(ObjectInfo.FactoryNode->GetUniqueID())
213   Вызывает ImportedObjects.Add(ObjectInfo.GetImportedObject())
214   Вызывает IsAssetsReimported.Add(ObjectInfo.bIsReimport)
```

<a id="sym-1448458"></a>

## UE::Interchange::FTaskPipeline::FTaskPipeline

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskPipeline.h, строка 23 · function

```
UE::Interchange::FTaskPipeline::FTaskPipeline(TWeakObjectPtr<UInterchangePipelineBase> InPipelineBase,TWeakPtr<FImportAsyncHelper,ESPMode::ThreadSafe> InAsyncHelper)
```

AST · строки 23–27

```
24 Инициализирует — : PipelineBase(InPipelineBase) , WeakAsyncHelper(InAsyncHelper)
26 Пустое тело функции.
```

<a id="sym-1448459"></a>

## UE::Interchange::FTaskPipeline::GetTaskThread

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskPipeline.h, строка 29 · function

```
EInterchangeTaskThread UE::Interchange::FTaskPipeline::GetTaskThread() const
```

AST · строки 29–49

```
31 Объявляет — TSharedPtr<FImportAsyncHelper, ESPMode::ThreadSafe> AsyncHelper = WeakAsyncHelper.Pin();
32 Если (AsyncHelper.IsValid() && AsyncHelper->bRunSynchronous)
34   Возвращает EInterchangeTaskThread::GameThread
37 Если (!ensure(PipelineBase.IsValid()))
39   Возвращает EInterchangeTaskThread::GameThread
43 Если (PipelineBase.Get()->IsScripted())
45   Возвращает EInterchangeTaskThread::GameThread
48 Возвращает PipelineBase.Get()->CanExecuteOnAnyThread(EInterchangePipelineTask::PostTranslator) ? EInterchangeTaskThread::AsyncThread : EInterchangeTaskThread::GameThread
```

<a id="sym-1448460"></a>

## UE::Interchange::FTaskPipeline::Execute

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskPipeline.h, строка 51 · prototype

```
void UE::Interchange::FTaskPipeline::Execute()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448452)

<a id="sym-1448461"></a>

## UE::Interchange::FTaskWaitAssetCompilation_GameThread::FTaskWaitAssetCompilation_GameThread

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskPipeline.h, строка 62 · function

```
UE::Interchange::FTaskWaitAssetCompilation_GameThread::FTaskWaitAssetCompilation_GameThread(int32 InSourceIndex,TWeakPtr<FImportAsyncHelper,ESPMode::ThreadSafe> InAsyncHelper)
```

AST · строки 62–66

```
63 Инициализирует — : SourceIndex(InSourceIndex) , WeakAsyncHelper(InAsyncHelper)
65 Пустое тело функции.
```

<a id="sym-1448462"></a>

## UE::Interchange::FTaskWaitAssetCompilation_GameThread::GetTaskThread

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskPipeline.h, строка 68 · function

```
EInterchangeTaskThread UE::Interchange::FTaskWaitAssetCompilation_GameThread::GetTaskThread() const
```

AST · строки 68–72

```
71 Возвращает EInterchangeTaskThread::GameThread
```

<a id="sym-1448463"></a>

## UE::Interchange::FTaskWaitAssetCompilation_GameThread::Execute

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskPipeline.h, строка 74 · prototype

```
void UE::Interchange::FTaskWaitAssetCompilation_GameThread::Execute()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448453)

<a id="sym-1448464"></a>

## UE::Interchange::FTaskPostImport_GameThread::FTaskPostImport_GameThread

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskPipeline.h, строка 84 · function

```
UE::Interchange::FTaskPostImport_GameThread::FTaskPostImport_GameThread(int32 InSourceIndex,TWeakPtr<FImportAsyncHelper,ESPMode::ThreadSafe> InAsyncHelper)
```

AST · строки 84–88

```
85 Инициализирует — : SourceIndex(InSourceIndex) , WeakAsyncHelper(InAsyncHelper)
87 Пустое тело функции.
```

<a id="sym-1448465"></a>

## UE::Interchange::FTaskPostImport_GameThread::GetTaskThread

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskPipeline.h, строка 90 · function

```
EInterchangeTaskThread UE::Interchange::FTaskPostImport_GameThread::GetTaskThread() const
```

AST · строки 90–93

```
92 Возвращает EInterchangeTaskThread::GameThread
```

<a id="sym-1448466"></a>

## UE::Interchange::FTaskPostImport_GameThread::Execute

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskPipeline.h, строка 95 · prototype

```
void UE::Interchange::FTaskPostImport_GameThread::Execute()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448455)

<a id="sym-1448467"></a>

## UE::Interchange::FTaskTranslator::Execute

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskTranslator.cpp, строка 16 · function

```
void UE::Interchange::FTaskTranslator::Execute()
```

Границы Ctags с фрагментами · строки 16–60

```
18 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::Interchange::FTaskTranslator::DoTask)
19 Ветка препроцессора — #if INTERCHANGE_TRACE_ASYNCHRONOUS_TASK_ENABLED
20   Вызывает INTERCHANGE_TRACE_ASYNCHRONOUS_TASK(TaskTranslator)
24 Объявляет — TOptional<FGCScopeGuard> GCScopeGuard;
25 Если (!IsInGameThread())
27   Вызывает GCScopeGuard.Emplace()
30 Объявляет — TSharedPtr<FImportAsyncHelper, ESPMode::ThreadSafe> AsyncHelper = WeakAsyncHelper.Pin();
31 Вызывает check(AsyncHelper.IsValid())
33 Объявляет — UInterchangeTranslatorBase* Translator = AsyncHelper->Translators.IsValidIndex(SourceIndex) ? AsyncHelper->Translators[SourceIndex] : nullptr;
34 Если (!Translator)
36   Завершает вызов без значения
39 Вызывает check(AsyncHelper->AssetImportResult->GetResults() != nullptr)
40 Вызывает check(Translator->SourceData != nullptr)
41 Вызывает Translator->SetResultsContainer(AsyncHelper->AssetImportResult->GetResults())
43 Если (!AsyncHelper->BaseNodeContainers.IsValidIndex(SourceIndex) || !AsyncHelper->BaseNodeContainers[SourceIndex].IsValid())
45   Завершает вызов без значения
49 Если (AsyncHelper->bCancel)
51   Завершает вызов без значения
55 Объявляет — UInterchangeBaseNodeContainer& BaseNodeContainer = *(AsyncHelper->BaseNodeContainers[SourceIndex].Get());
56 Вызывает Translator->Translate(BaseNodeContainer)
```

<a id="sym-1448468"></a>

## UE::Interchange::FTaskTranslator::FTaskTranslator

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskTranslator.h, строка 22 · function

```
UE::Interchange::FTaskTranslator::FTaskTranslator(int32 InSourceIndex,TWeakPtr<FImportAsyncHelper,ESPMode::ThreadSafe> InAsyncHelper)
```

AST · строки 22–26

```
23 Инициализирует — : SourceIndex(InSourceIndex) , WeakAsyncHelper(InAsyncHelper)
25 Пустое тело функции.
```

<a id="sym-1448469"></a>

## UE::Interchange::FTaskTranslator::GetTaskThread

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskTranslator.h, строка 28 · function

```
EInterchangeTaskThread UE::Interchange::FTaskTranslator::GetTaskThread() const
```

AST · строки 28–37

```
30 Объявляет — TSharedPtr<FImportAsyncHelper, ESPMode::ThreadSafe> AsyncHelper = WeakAsyncHelper.Pin();
31 Если (AsyncHelper.IsValid() && AsyncHelper->bRunSynchronous)
33   Возвращает EInterchangeTaskThread::GameThread
36 Возвращает EInterchangeTaskThread::AsyncThread
```

<a id="sym-1448470"></a>

## UE::Interchange::FTaskTranslator::Execute

Source/Runtime/Interchange/Engine/Private/Tasks/InterchangeTaskTranslator.h, строка 39 · prototype

```
void UE::Interchange::FTaskTranslator::Execute()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448467)

<a id="sym-1448471"></a>

## UInterchangeAnalyticsHandlerBase::CreateAnalyticsIDAttribute

Source/Runtime/Interchange/Engine/Public/InterchangeAnalyticsHandlerBase.h, строка 81 · prototype

```
UE_API FAnalyticsEventAttribute UInterchangeAnalyticsHandlerBase::CreateAnalyticsIDAttribute(FGuid AnalyticsID)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448125)

<a id="sym-1448472"></a>

## UInterchangeAnalyticsHandlerBase::GetDefaultAnalyticsCategoryName

Source/Runtime/Interchange/Engine/Public/InterchangeAnalyticsHandlerBase.h, строка 83 · prototype

```
UE_API FString UInterchangeAnalyticsHandlerBase::GetDefaultAnalyticsCategoryName(EInterchangeAnalyticsDefaultCategory DefaultCategory)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448124)

<a id="sym-1448473"></a>

## UInterchangeAnalyticsHandlerBase::GetPipelineAnalyticsEventIdentifier

Source/Runtime/Interchange/Engine/Public/InterchangeAnalyticsHandlerBase.h, строка 86 · prototype

```
UE_API FString UInterchangeAnalyticsHandlerBase::GetPipelineAnalyticsEventIdentifier()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448126)

<a id="sym-1448474"></a>

## UInterchangeAnalyticsHandlerBase::GetImportResultEventIdentifier

Source/Runtime/Interchange/Engine/Public/InterchangeAnalyticsHandlerBase.h, строка 88 · prototype

```
UE_API FString UInterchangeAnalyticsHandlerBase::GetImportResultEventIdentifier()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448127)

<a id="sym-1448475"></a>

## UInterchangeAnalyticsHandlerBase::SetGUID

Source/Runtime/Interchange/Engine/Public/InterchangeAnalyticsHandlerBase.h, строка 94 · prototype

```
UE_API void UInterchangeAnalyticsHandlerBase::SetGUID(const FGuid & InGUID)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448128)

Комментарий исходника

```
Can only be set once per instance of the Analytics Handler.
```

<a id="sym-1448476"></a>

## UInterchangeAnalyticsHandlerBase::Append

Source/Runtime/Interchange/Engine/Public/InterchangeAnalyticsHandlerBase.h, строка 99 · prototype

```
UE_API void UInterchangeAnalyticsHandlerBase::Append(const FString & Identifier,const TArray<FAnalyticsEventAttribute> & ToAdd)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448129)

Комментарий исходника

```
Adds an array of attributes to the event identifier in a thread safe manner.
```

<a id="sym-1448477"></a>

## UInterchangeAnalyticsHandlerBase::Add

Source/Runtime/Interchange/Engine/Public/InterchangeAnalyticsHandlerBase.h, строка 104 · prototype

```
UE_API void UInterchangeAnalyticsHandlerBase::Add(const FString & Identifier,const FAnalyticsEventAttribute & Entry)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448130)

Комментарий исходника

```
Add the analytics attribute to an event identifier in a thread safe manner.
```

<a id="sym-1448478"></a>

## UInterchangeAnalyticsHandlerBase::Clear

Source/Runtime/Interchange/Engine/Public/InterchangeAnalyticsHandlerBase.h, строка 109 · prototype

```
UE_API void UInterchangeAnalyticsHandlerBase::Clear(const FString & Identifier)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448131)

Комментарий исходника

```
Clears accumulated attributes for an event identifier. Useful in Translator Analytic Events context.
```

<a id="sym-1448479"></a>

## UInterchangeAnalyticsHandlerBase::Flush

Source/Runtime/Interchange/Engine/Public/InterchangeAnalyticsHandlerBase.h, строка 114 · prototype

```
UE_API void UInterchangeAnalyticsHandlerBase::Flush()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448132)

Комментарий исходника

```
Send Accumulated Analytics.
```

<a id="sym-1448480"></a>

## UInterchangeAnalyticsHandlerBase::Send

Source/Runtime/Interchange/Engine/Public/InterchangeAnalyticsHandlerBase.h, строка 119 · prototype

```
void UInterchangeAnalyticsHandlerBase::Send(const TArray<UInterchangePipelineBase * > & Pipelines,const int32 AsyncHelperUniqueId)
```

Явное объявление · строки 119–119

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1448481"></a>

## UInterchangeAssetImportData::PostLoad

Source/Runtime/Interchange/Engine/Public/InterchangeAssetImportData.h, строка 25 · prototype

```
void UInterchangeAssetImportData::PostLoad()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448135)

Комментарий исходника

```
Begin UObject interface
```

<a id="sym-1448482"></a>

## UInterchangeAssetImportData::Serialize

Source/Runtime/Interchange/Engine/Public/InterchangeAssetImportData.h, строка 26 · prototype

```
void UInterchangeAssetImportData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448141)

<a id="sym-1448483"></a>

## UInterchangeAssetImportData::ConvertAssetImportDataToNewOwner

Source/Runtime/Interchange/Engine/Public/InterchangeAssetImportData.h, строка 30 · prototype

```
bool UInterchangeAssetImportData::ConvertAssetImportDataToNewOwner(UObject * Owner)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448142)

<a id="sym-1448484"></a>

## UInterchangeAssetImportData::ScriptGetFirstFilename

Source/Runtime/Interchange/Engine/Public/InterchangeAssetImportData.h, строка 37 · function

```
FString UInterchangeAssetImportData::ScriptGetFirstFilename() const
```

AST · строки 37–45

```
40 Ветка препроцессора — #if WITH_EDITORONLY_DATA
41   Возвращает GetFirstFilename()
42   Ветка препроцессора — #else
43     Возвращает FString()
```

<a id="sym-1448485"></a>

## UInterchangeAssetImportData::ScriptExtractFilenames

Source/Runtime/Interchange/Engine/Public/InterchangeAssetImportData.h, строка 51 · function

```
TArray<FString> UInterchangeAssetImportData::ScriptExtractFilenames() const
```

AST · строки 51–59

```
54 Ветка препроцессора — #if WITH_EDITORONLY_DATA
55   Возвращает ExtractFilenames()
56   Ветка препроцессора — #else
57     Возвращает TArray<FString>()
```

<a id="sym-1448486"></a>

## UInterchangeAssetImportData::ScriptExtractDisplayLabels

Source/Runtime/Interchange/Engine/Public/InterchangeAssetImportData.h, строка 65 · function

```
TArray<FString> UInterchangeAssetImportData::ScriptExtractDisplayLabels() const
```

AST · строки 65–73

```
67 Объявляет — TArray<FString> TempDisplayLabels;
69 Ветка препроцессора — #if WITH_EDITORONLY_DATA
70   Вызывает ExtractDisplayLabels(TempDisplayLabels)
72 Возвращает TempDisplayLabels
```

<a id="sym-1448487"></a>

## UInterchangeAssetImportData::AppendAssetRegistryTags

Source/Runtime/Interchange/Engine/Public/InterchangeAssetImportData.h, строка 78 · function

```
void UInterchangeAssetImportData::AppendAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags)
```

AST · строки 78–83

```
80 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
81 Вызывает Super::AppendAssetRegistryTags(OutTags)
82 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1448488"></a>

## UInterchangeAssetImportData::AppendAssetRegistryTags

Source/Runtime/Interchange/Engine/Public/InterchangeAssetImportData.h, строка 88 · function

```
void UInterchangeAssetImportData::AppendAssetRegistryTags(FAssetRegistryTagsContext Context)
```

AST · строки 88–109

```
90 Если (const UInterchangeBaseNodeContainer* NodeContainerTmp = GetNodeContainer())
92   Если (NodeContainerTmp->IsNodeUidValid(NodeUniqueID))
94     Если (const UInterchangeBaseNode* Node = GetStoredNode(NodeUniqueID))
96       Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
97       Объявляет — TArray<UObject::FAssetRegistryTag> DeprecatedFunctionTags;
98       Вызывает Node->AppendAssetRegistryTags(DeprecatedFunctionTags)
99       Перебор — for (UObject::FAssetRegistryTag& Tag : DeprecatedFunctionTags)
101         Вызывает Context.AddTag(MoveTemp(Tag))
103       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
104       Вызывает Node->AppendAssetRegistryTags(Context)
108 Вызывает Super::AppendAssetRegistryTags(Context)
```

<a id="sym-1448489"></a>

## UInterchangeAssetImportData::GetFromObject

Source/Runtime/Interchange/Engine/Public/InterchangeAssetImportData.h, строка 118 · function

```
UInterchangeAssetImportData * UInterchangeAssetImportData::GetFromObject(UObject * Object)
```

AST · строки 118–134

```
120 Если (Object)
122   Объявляет — TArray<UObject*> SubObjects;
123   Вызывает GetObjectsWithOuter(Object, SubObjects)
124   Перебор — for (UObject* SubObject : SubObjects)
126     Если (UInterchangeAssetImportData* AssetImportData = Cast<UInterchangeAssetImportData>(SubObject))
128       Возвращает AssetImportData
133 Возвращает nullptr
```

<a id="sym-1448490"></a>

## UInterchangeAssetImportData::GetNodeContainer

Source/Runtime/Interchange/Engine/Public/InterchangeAssetImportData.h, строка 142 · prototype

```
UInterchangeBaseNodeContainer * UInterchangeAssetImportData::GetNodeContainer() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448143)

<a id="sym-1448491"></a>

## UInterchangeAssetImportData::SetNodeContainer

Source/Runtime/Interchange/Engine/Public/InterchangeAssetImportData.h, строка 145 · prototype

```
void UInterchangeAssetImportData::SetNodeContainer(UInterchangeBaseNodeContainer * InNodeContainer) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448144)

<a id="sym-1448492"></a>

## UInterchangeAssetImportData::GetPipelines

Source/Runtime/Interchange/Engine/Public/InterchangeAssetImportData.h, строка 151 · prototype

```
TArray<UObject * > UInterchangeAssetImportData::GetPipelines() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448148)

Комментарий исходника

```
Returns Array of non-null pipelines
```

<a id="sym-1448493"></a>

## UInterchangeAssetImportData::GetNumberOfPipelines

Source/Runtime/Interchange/Engine/Public/InterchangeAssetImportData.h, строка 154 · prototype

```
int32 UInterchangeAssetImportData::GetNumberOfPipelines() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448149)

<a id="sym-1448494"></a>

## UInterchangeAssetImportData::SetPipelines

Source/Runtime/Interchange/Engine/Public/InterchangeAssetImportData.h, строка 157 · prototype

```
void UInterchangeAssetImportData::SetPipelines(const TArray<UObject * > & InPipelines)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448147)

<a id="sym-1448495"></a>

## UInterchangeAssetImportData::GetStoredNode

Source/Runtime/Interchange/Engine/Public/InterchangeAssetImportData.h, строка 161 · prototype

```
const UInterchangeBaseNode * UInterchangeAssetImportData::GetStoredNode(const FString & InNodeUniqueId) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448150)

<a id="sym-1448496"></a>

## UInterchangeAssetImportData::GetStoredFactoryNode

Source/Runtime/Interchange/Engine/Public/InterchangeAssetImportData.h, строка 164 · prototype

```
UInterchangeFactoryBaseNode * UInterchangeAssetImportData::GetStoredFactoryNode(const FString & InNodeUniqueId) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448151)

<a id="sym-1448497"></a>

## UInterchangeAssetImportData::GetTranslatorSettings

Source/Runtime/Interchange/Engine/Public/InterchangeAssetImportData.h, строка 167 · prototype

```
const UInterchangeTranslatorSettings * UInterchangeAssetImportData::GetTranslatorSettings() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448145)

<a id="sym-1448498"></a>

## UInterchangeAssetImportData::SetTranslatorSettings

Source/Runtime/Interchange/Engine/Public/InterchangeAssetImportData.h, строка 170 · prototype

```
void UInterchangeAssetImportData::SetTranslatorSettings(UInterchangeTranslatorSettings * TranslatorSettings) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448146)

<a id="sym-1448499"></a>

## UInterchangeAssetImportData::BackupSourceData

Source/Runtime/Interchange/Engine/Public/InterchangeAssetImportData.h, строка 173 · prototype

```
void UInterchangeAssetImportData::BackupSourceData() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448156)

Комментарий исходника

```
Won't overwrite an existing backup. Backup has to be cleared before a new one can be stored.
```

<a id="sym-1448500"></a>

## UInterchangeAssetImportData::ClearBackupSourceData

Source/Runtime/Interchange/Engine/Public/InterchangeAssetImportData.h, строка 174 · prototype

```
void UInterchangeAssetImportData::ClearBackupSourceData() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448157)

<a id="sym-1448501"></a>

## UInterchangeAssetImportData::ReinstateBackupSourceData

Source/Runtime/Interchange/Engine/Public/InterchangeAssetImportData.h, строка 175 · prototype

```
void UInterchangeAssetImportData::ReinstateBackupSourceData()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448158)

<a id="sym-1448502"></a>

## UInterchangeAssetImportData::ProcessContainerCache

Source/Runtime/Interchange/Engine/Public/InterchangeAssetImportData.h, строка 192 · prototype

```
void UInterchangeAssetImportData::ProcessContainerCache() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448152)

<a id="sym-1448503"></a>

## UInterchangeAssetImportData::ProcessPipelinesCache

Source/Runtime/Interchange/Engine/Public/InterchangeAssetImportData.h, строка 193 · prototype

```
void UInterchangeAssetImportData::ProcessPipelinesCache() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448154)

<a id="sym-1448504"></a>

## UInterchangeAssetImportData::ProcessDeprecatedData

Source/Runtime/Interchange/Engine/Public/InterchangeAssetImportData.h, строка 194 · prototype

```
void UInterchangeAssetImportData::ProcessDeprecatedData() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448155)

<a id="sym-1448505"></a>

## UInterchangeAssetImportData::ProcessTranslatorCache

Source/Runtime/Interchange/Engine/Public/InterchangeAssetImportData.h, строка 195 · prototype

```
void UInterchangeAssetImportData::ProcessTranslatorCache() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448153)

<a id="sym-1448506"></a>

## UInterchangeAssetImportData::GetPipelineClassPerName

Source/Runtime/Interchange/Engine/Public/InterchangeAssetImportData.h, строка 206 · prototype

```
TMap<FString,UClass * > UInterchangeAssetImportData::GetPipelineClassPerName()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448134)

Комментарий исходника

```
#todo_interchange: TODO: Move to as a IntercnageManager utility method
```

<a id="sym-1448507"></a>

## UInterchangeAssetImportDataConverterBase::CanConvertClass

Source/Runtime/Interchange/Engine/Public/InterchangeAssetImportData.h, строка 219 · function

```
bool UInterchangeAssetImportDataConverterBase::CanConvertClass(const UClass * SourceClass,const UClass * DestinationClass) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 219–219

```
219 Возвращает false
```

<a id="sym-1448508"></a>

## UInterchangeAssetImportDataConverterBase::ConvertImportData

Source/Runtime/Interchange/Engine/Public/InterchangeAssetImportData.h, строка 230 · function

```
bool UInterchangeAssetImportDataConverterBase::ConvertImportData(UObject * Asset,const FString & TargetExtension) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 230–233

```
232 Возвращает false
```

<a id="sym-1448509"></a>

## UInterchangeAssetImportDataConverterBase::ConvertImportData

Source/Runtime/Interchange/Engine/Public/InterchangeAssetImportData.h, строка 241 · function

```
bool UInterchangeAssetImportDataConverterBase::ConvertImportData(const UObject * SourceImportData,const UClass * DestinationClass,UObject ** DestinationImportData) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 241–244

```
243 Возвращает false
```

<a id="sym-1448510"></a>

## UInterchangeBlueprintPipelineBase::UInterchangeBlueprintPipelineBase

Source/Runtime/Interchange/Engine/Public/InterchangeBlueprintPipelineBase.h, строка 19 · function

```
UInterchangeBlueprintPipelineBase::UInterchangeBlueprintPipelineBase()
```

AST · строки 19–24

```
21 Записывает в ParentClass значение UInterchangePipelineBase::StaticClass()
23 Записывает в bRecompileOnLoad значение true
```

<a id="sym-1448511"></a>

## UInterchangeEditorUtilitiesBase::SaveAsset

Source/Runtime/Interchange/Engine/Public/InterchangeEditorUtilitiesBase.h, строка 16 · function

```
bool UInterchangeEditorUtilitiesBase::SaveAsset(UObject * Asset) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–19

```
18 Возвращает false
```

<a id="sym-1448512"></a>

## UInterchangeEditorUtilitiesBase::IsRuntimeOrPIE

Source/Runtime/Interchange/Engine/Public/InterchangeEditorUtilitiesBase.h, строка 21 · function

```
bool UInterchangeEditorUtilitiesBase::IsRuntimeOrPIE() const
```

AST · строки 21–28

```
23 Ветка препроцессора — #if WITH_EDITOR
24   Возвращает false
25   Ветка препроцессора — #else
26     Возвращает true
```

<a id="sym-1448513"></a>

## UInterchangeEditorUtilitiesBase::ClearEditorSelection

Source/Runtime/Interchange/Engine/Public/InterchangeEditorUtilitiesBase.h, строка 30 · function

```
bool UInterchangeEditorUtilitiesBase::ClearEditorSelection() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–33

```
32 Возвращает false
```

<a id="sym-1448514"></a>

## UInterchangeFilePickerBase::ScriptedFilePickerForTranslatorAssetType

Source/Runtime/Interchange/Engine/Public/InterchangeFilePickerBase.h, строка 49 · prototype

```
bool UInterchangeFilePickerBase::ScriptedFilePickerForTranslatorAssetType(const EInterchangeTranslatorAssetType TranslatorAssetType,const FInterchangeFilePickerParameters & Parameters,TArray<FString> & OutFilenames)
```

Явное объявление · строки 49–49

```
49 Событие UInterchangeFilePickerBase::ScriptedFilePickerForTranslatorAssetType допускает переопределение в Blueprint. Нативная точка реализации — ScriptedFilePickerForTranslatorAssetType_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1449.md#sym-1448515)

<a id="sym-1448515"></a>

## UInterchangeFilePickerBase::ScriptedFilePickerForTranslatorAssetType_Implementation

Source/Runtime/Interchange/Engine/Public/InterchangeFilePickerBase.h, строка 52 · function

```
bool UInterchangeFilePickerBase::ScriptedFilePickerForTranslatorAssetType_Implementation(const EInterchangeTranslatorAssetType TranslatorAssetType,const FInterchangeFilePickerParameters & Parameters,TArray<FString> & OutFilenames)
```

Возвращает результат FilePickerForTranslatorAssetType с аргументами TranslatorAssetType, Parameters, OutFilenames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–56

```
55 Возвращает FilePickerForTranslatorAssetType(TranslatorAssetType, Parameters, OutFilenames)
```

<a id="sym-1448516"></a>

## UInterchangeFilePickerBase::ScriptedFilePickerForTranslatorType

Source/Runtime/Interchange/Engine/Public/InterchangeFilePickerBase.h, строка 62 · prototype

```
bool UInterchangeFilePickerBase::ScriptedFilePickerForTranslatorType(const EInterchangeTranslatorType TranslatorType,const FInterchangeFilePickerParameters & Parameters,TArray<FString> & OutFilenames)
```

Явное объявление · строки 62–62

```
62 Событие UInterchangeFilePickerBase::ScriptedFilePickerForTranslatorType допускает переопределение в Blueprint. Нативная точка реализации — ScriptedFilePickerForTranslatorType_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1449.md#sym-1448517)

<a id="sym-1448517"></a>

## UInterchangeFilePickerBase::ScriptedFilePickerForTranslatorType_Implementation

Source/Runtime/Interchange/Engine/Public/InterchangeFilePickerBase.h, строка 65 · function

```
bool UInterchangeFilePickerBase::ScriptedFilePickerForTranslatorType_Implementation(const EInterchangeTranslatorType TranslatorAssetType,const FInterchangeFilePickerParameters & Parameters,TArray<FString> & OutFilenames)
```

Возвращает результат FilePickerForTranslatorType с аргументами TranslatorAssetType, Parameters, OutFilenames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–69

```
68 Возвращает FilePickerForTranslatorType(TranslatorAssetType, Parameters, OutFilenames)
```

<a id="sym-1448518"></a>

## UInterchangeFilePickerBase::FilePickerForTranslatorAssetType

Source/Runtime/Interchange/Engine/Public/InterchangeFilePickerBase.h, строка 80 · function

```
bool UInterchangeFilePickerBase::FilePickerForTranslatorAssetType(const EInterchangeTranslatorAssetType TranslatorAssetType,const FInterchangeFilePickerParameters & Parameters,TArray<FString> & OutFilenames)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–80

```
80 Возвращает false
```

<a id="sym-1448519"></a>

## UInterchangeFilePickerBase::FilePickerForTranslatorType

Source/Runtime/Interchange/Engine/Public/InterchangeFilePickerBase.h, строка 88 · function

```
bool UInterchangeFilePickerBase::FilePickerForTranslatorType(const EInterchangeTranslatorType TranslatorType,const FInterchangeFilePickerParameters & Parameters,TArray<FString> & OutFilenames)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 88–88

```
88 Возвращает false
```

<a id="sym-1448520"></a>

## UE::Interchange::FFactoryCommon::FUpdateImportAssetDataParameters::FUpdateImportAssetDataParameters

Source/Runtime/Interchange/Engine/Public/InterchangeImportCommon.h, строка 44 · prototype

```
UE_API UE::Interchange::FFactoryCommon::FUpdateImportAssetDataParameters::FUpdateImportAssetDataParameters(UObject * InAssetImportDataOuter,UAssetImportData * InAssetImportData,const UInterchangeSourceData * InSourceData,FString InNodeUniqueID,UInterchangeBaseNodeContainer * InNodeContainer,const TArray<UObject * > & InPipelines,const UInterchangeTranslatorBase * InTranslator)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448170)

<a id="sym-1448521"></a>

## UE::Interchange::FFactoryCommon::UpdateImportAssetData

Source/Runtime/Interchange/Engine/Public/InterchangeImportCommon.h, строка 58 · prototype

```
UE_API UAssetImportData * UE::Interchange::FFactoryCommon::UpdateImportAssetData(FUpdateImportAssetDataParameters & Parameters)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448171)

Комментарий исходника

```
Update the AssetImportData source file of the specified asset in the parameters. Also update the node container and the node unique id.
If the AssetImportData is null it will create one. If the AssetImportData is not an UInterchangeAssetImportData it will create a new one.
@return The source data that should be stored on the asset or nullptr if a parameter is invalid
```

<a id="sym-1448522"></a>

## UE::Interchange::FFactoryCommon::UpdateImportAssetData

Source/Runtime/Interchange/Engine/Public/InterchangeImportCommon.h, строка 66 · prototype

```
UE_API UAssetImportData * UE::Interchange::FFactoryCommon::UpdateImportAssetData(FUpdateImportAssetDataParameters & Parameters,TFunctionRef<void (UInterchangeAssetImportData *)> CustomFileSourceUpdate)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448173)

Комментарий исходника

```
Update the AssetImportData of the specified asset in the parameters. Also update the node container and the node unique id.
If the AssetImportData is null it will create one. If the AssetImportData is not an UInterchangeAssetImportData it will create a new one.
The file source update is done by calling the function parameter CustomFileSourceUpdate, so its the client responsability to properly update the file source.
@return The source data that should be stored on the asset or nullptr if a parameter is invalid
```

<a id="sym-1448523"></a>

## UE::Interchange::FFactoryCommon::FSetImportAssetDataParameters::FSetImportAssetDataParameters

Source/Runtime/Interchange/Engine/Public/InterchangeImportCommon.h, строка 74 · prototype

```
UE_API UE::Interchange::FFactoryCommon::FSetImportAssetDataParameters::FSetImportAssetDataParameters(UObject * InAssetImportDataOuter,UAssetImportData * InAssetImportData,const UInterchangeSourceData * InSourceData,FString InNodeUniqueID,UInterchangeBaseNodeContainer * InNodeContainer,const TArray<UObject * > & InPipelines,const UInterchangeTranslatorBase * InTranslator)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448174)

<a id="sym-1448524"></a>

## UE::Interchange::FFactoryCommon::SetImportAssetData

Source/Runtime/Interchange/Engine/Public/InterchangeImportCommon.h, строка 88 · prototype

```
UE_API UAssetImportData * UE::Interchange::FFactoryCommon::SetImportAssetData(FSetImportAssetDataParameters & Parameters)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448175)

Комментарий исходника

```
Set the AssetImportData source file of the specified asset in the parameters. Also update the node container and the node unique id.
If the AssetImportData is null it will create one. If the AssetImportData is not an UInterchangeAssetImportData it will create a new one.
@return The source data that should be stored on the asset or nullptr if a parameter is invalid
```

<a id="sym-1448525"></a>

## UE::Interchange::FFactoryCommon::GetSourceFilenames

Source/Runtime/Interchange/Engine/Public/InterchangeImportCommon.h, строка 94 · prototype

```
UE_API bool UE::Interchange::FFactoryCommon::GetSourceFilenames(const UAssetImportData * AssetImportData,TArray<FString> & OutSourceFilenames)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448179)

Комментарий исходника

```
Fills the OutSourceFilenames array with the list of source files contained in the asset source data.
Returns true if the operation was successful.
```

<a id="sym-1448526"></a>

## UE::Interchange::FFactoryCommon::BackupSourceData

Source/Runtime/Interchange/Engine/Public/InterchangeImportCommon.h, строка 99 · prototype

```
UE_API void UE::Interchange::FFactoryCommon::BackupSourceData(const UAssetImportData * AssetImportData)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448176)

Комментарий исходника

```
Backups the SourceData. Primary usage for re-instating SourceData on Re-Import cancellation.
```

<a id="sym-1448527"></a>

## UE::Interchange::FFactoryCommon::ReinstateSourceData

Source/Runtime/Interchange/Engine/Public/InterchangeImportCommon.h, строка 104 · prototype

```
UE_API void UE::Interchange::FFactoryCommon::ReinstateSourceData(UAssetImportData * AssetImportData)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448177)

Комментарий исходника

```
Reinstates the backedup SourceData. Primary usage for re-instating SourceData on Re-Import cancellation.
```

<a id="sym-1448528"></a>

## UE::Interchange::FFactoryCommon::ClearBackupSourceData

Source/Runtime/Interchange/Engine/Public/InterchangeImportCommon.h, строка 109 · prototype

```
UE_API void UE::Interchange::FFactoryCommon::ClearBackupSourceData(const UAssetImportData * AssetImportData)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448178)

Комментарий исходника

```
Clears the backedup SourceData. Primary usage for re-instating SourceData on Re-Import cancellation.
```

<a id="sym-1448529"></a>

## UE::Interchange::FFactoryCommon::SetSourceFilename

Source/Runtime/Interchange/Engine/Public/InterchangeImportCommon.h, строка 114 · prototype

```
UE_API bool UE::Interchange::FFactoryCommon::SetSourceFilename(UAssetImportData * AssetImportData,const FString & SourceFilename,int32 SourceIndex,const FString & SourceLabel=FString ())
```

[Разбор связанной реализации](symbols-1449.md#sym-1448180)

Комментарий исходника

```
Sets the SourceFileName value at the specified index.
```

<a id="sym-1448530"></a>

## UE::Interchange::FFactoryCommon::SetReimportSourceIndex

Source/Runtime/Interchange/Engine/Public/InterchangeImportCommon.h, строка 119 · prototype

```
UE_API bool UE::Interchange::FFactoryCommon::SetReimportSourceIndex(const UObject * Object,UAssetImportData * AssetImportData,int32 SourceIndex)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448181)

Комментарий исходника

```
Set the object's reimport source at the specified index value.
```

<a id="sym-1448531"></a>

## UE::Interchange::FFactoryCommon::ApplyReimportStrategyToAsset

Source/Runtime/Interchange/Engine/Public/InterchangeImportCommon.h, строка 126 · prototype

```
UE_API void UE::Interchange::FFactoryCommon::ApplyReimportStrategyToAsset(UObject * Asset,const UInterchangeFactoryBaseNode * PreviousAssetNode,const UInterchangeFactoryBaseNode * CurrentAssetNode,UInterchangeFactoryBaseNode * PipelineAssetNode)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448182)

Комментарий исходника

```
Apply the current strategy to the PipelineAssetNode
```

<a id="sym-1448532"></a>

## UE::Interchange::FFactoryCommon::GetObjectToReimport

Source/Runtime/Interchange/Engine/Public/InterchangeImportCommon.h, строка 141 · prototype

```
UE_API UObject * UE::Interchange::FFactoryCommon::GetObjectToReimport(UInterchangeFactoryBase * Factory,UObject * ReimportObject,const UInterchangeFactoryBaseNode & FactoryNode,const FString & PackageName,const FString & AssetName,const FString & SubPathString=FString ())
```

[Разбор связанной реализации](symbols-1449.md#sym-1448183)

Комментарий исходника

```
If the ReimportObject is a UInterchangeSceneImportAsset, returns the UObject which asset path
is //PackageName.AssetName[:SubPathString].
Returns ReimportObject otherwise.
@param ReimportObject: Object that a reimport has been initialized from
@param FactoryNode: Factory node being reimported
@param PackageName: Package path of the actual object to reimport
@param AssetName: Asset name of the actual object to reimport
@param SubPathString: Optional subobject name
```

<a id="sym-1448533"></a>

## UE::Interchange::FFactoryCommon::GetFactoryNode

Source/Runtime/Interchange/Engine/Public/InterchangeImportCommon.h, строка 152 · prototype

```
UE_API const UInterchangeFactoryBaseNode * UE::Interchange::FFactoryCommon::GetFactoryNode(UObject * ReimportObject,const FString & PackageName,const FString & AssetName,const FString & SubPathString=FString ())
```

[Разбор связанной реализации](symbols-1449.md#sym-1448184)

Комментарий исходника

```
If the ReimportObject is a UInterchangeSceneImportAsset, returns the factory node
associated with the asset which path is //PackageName.AssetName[:SubPathString].
Returns nullptr otherwise.
@param ReimportObject: Object that a reimport has been initialized from
@param PackageName: Package path of the actual object to reimport
@param AssetName: Asset name of the actual object to reimport
@param SubPathString: Optional subobject name
```

<a id="sym-1448534"></a>

## UE::Interchange::FFactoryCommon::CanProceedWithFactoryNode

Source/Runtime/Interchange/Engine/Public/InterchangeImportCommon.h, строка 171 · prototype

```
bool UE_API UE::Interchange::FFactoryCommon::CanProceedWithFactoryNode(UInterchangeFactoryBaseNode & FactoryNode,UObject * ReimportObject,UObject * ObjectToReimport,const FString & PackageName,const FString & AssetName,const FString & SubPathString=FString ())
```

[Разбор связанной реализации](symbols-1449.md#sym-1448185)

Комментарий исходника

```
Evaluates whether or not a factory should be called on a factory node in a given reimport context.
@param FactoryNode: Factory node to evaluate
@param ReimportObject: Object a reimport has been initialized from
@param ObjectToReimport: Actual object to reimport
@param PackageName: Package path of the object associated with the factory node to reimport
@param AssetName: Asset name of the object associated with the factory node to reimport
@param SubPathString: Optional subobject name
Returns:
	- true if it is an import. ReimportObject is null.
     - true if, based on its path, object associated with the factory node was not part of the previous import.
	- true if factory node was part of the previous import and ObjectToReimport is null but
		FactoryNode has been flagged as required for the reimport
	- true ObjectToReimport is not null
	- false otherwise
@note The path of the missing associated object will be set on the factory node if ObjectToReimport is null
```

<a id="sym-1448535"></a>

## UE::Interchange::FFactoryCommon::AsyncFindObject

Source/Runtime/Interchange/Engine/Public/InterchangeImportCommon.h, строка 175 · prototype

```
UE_API UObject * UE::Interchange::FFactoryCommon::AsyncFindObject(UInterchangeFactoryBaseNode * FactoryNode,const UClass * FactoryClass,UObject * Parent,const FString & AssetName)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448186)

Комментарий исходника

```
Factory helper use to find the object we have create in the game thread when we do the async part of the factory import.
```

<a id="sym-1448536"></a>

## FInterchangeResetParameters::FInterchangeResetParameters

Source/Runtime/Interchange/Engine/Public/InterchangeImportReset.h, строка 52 · prototype

```
FInterchangeResetParameters::FInterchangeResetParameters(const UInterchangeSceneImportAsset * InSceneImportAsset)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448191)

<a id="sym-1448537"></a>

## FInterchangeResetParameters::FInterchangeResetParameters

Source/Runtime/Interchange/Engine/Public/InterchangeImportReset.h, строка 53 · prototype

```
FInterchangeResetParameters::FInterchangeResetParameters(const UInterchangeSceneImportAsset * InSceneImportAsset,TUniquePtr<FInterchangeResetContextData> InResetContextData)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448192)

<a id="sym-1448538"></a>

## FInterchangeResetParameters::~FInterchangeResetParameters

Source/Runtime/Interchange/Engine/Public/InterchangeImportReset.h, строка 54 · prototype

```
FInterchangeResetParameters::~FInterchangeResetParameters()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448193)

<a id="sym-1448539"></a>

## FInterchangeResetParameters::AddObjectInstanceToReset

Source/Runtime/Interchange/Engine/Public/InterchangeImportReset.h, строка 56 · prototype

```
void FInterchangeResetParameters::AddObjectInstanceToReset(const UInterchangeFactoryBaseNode * FactoryNode,UObject * ObjectToReset)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448196)

<a id="sym-1448540"></a>

## FInterchangeResetParameters::SetupFactoryNode

Source/Runtime/Interchange/Engine/Public/InterchangeImportReset.h, строка 58 · prototype

```
void FInterchangeResetParameters::SetupFactoryNode(const UInterchangeFactoryBaseNode * FactoryNode)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448197)

<a id="sym-1448541"></a>

## FInterchangeResetParameters::GetFactoryForNode

Source/Runtime/Interchange/Engine/Public/InterchangeImportReset.h, строка 59 · prototype

```
TObjectPtr<UInterchangeFactoryBase> FInterchangeResetParameters::GetFactoryForNode(const UInterchangeFactoryBaseNode * FactoryNode) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448194)

<a id="sym-1448542"></a>

## FInterchangeResetParameters::GetObjectInstancesForFactoryNode

Source/Runtime/Interchange/Engine/Public/InterchangeImportReset.h, строка 60 · prototype

```
TArray<TObjectPtr<UObject>> FInterchangeResetParameters::GetObjectInstancesForFactoryNode(const UInterchangeFactoryBaseNode * FactoryNode)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448195)

<a id="sym-1448543"></a>

## FInterchangeResetParameters::GetBaseNodeContainer

Source/Runtime/Interchange/Engine/Public/InterchangeImportReset.h, строка 63 · prototype

```
const UInterchangeBaseNodeContainer * FInterchangeResetParameters::GetBaseNodeContainer() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448198)

<a id="sym-1448544"></a>

## FInterchangeResetParameters::GetSceneImportAsset

Source/Runtime/Interchange/Engine/Public/InterchangeImportReset.h, строка 64 · prototype

```
const UInterchangeSceneImportAsset * FInterchangeResetParameters::GetSceneImportAsset() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448199)

<a id="sym-1448545"></a>

## FInterchangeResetParameters::GetResultsContainer

Source/Runtime/Interchange/Engine/Public/InterchangeImportReset.h, строка 65 · prototype

```
const UInterchangeResultsContainer * FInterchangeResetParameters::GetResultsContainer() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448200)

<a id="sym-1448546"></a>

## FInterchangeReset::ExecuteReset

Source/Runtime/Interchange/Engine/Public/InterchangeImportReset.h, строка 85 · prototype

```
void FInterchangeReset::ExecuteReset(FInterchangeResetParameters & ResetObjectParameters)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448201)

<a id="sym-1448547"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 49 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FOnObjectImportDoneDynamic,UObject *,Object)
```

Явное объявление · строки 49–49

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnObjectImportDoneDynamic,UObject *,Object). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1448548"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 50 · prototype

```
DECLARE_DELEGATE_OneParam(FOnObjectImportDoneNative,UObject *)
```

Явное объявление · строки 50–50

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnObjectImportDoneNative,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1448549"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 52 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FOnImportDoneDynamic,const TArray<UObject * > &,Objects)
```

Явное объявление · строки 52–52

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnImportDoneDynamic,const TArray<UObject * > &,Objects). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1448550"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 53 · prototype

```
DECLARE_DELEGATE_OneParam(FOnImportDoneNative,const TArray<UObject * > &)
```

Явное объявление · строки 53–53

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnImportDoneNative,const TArray<UObject * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1448551"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 56 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnImportStarted)
```

Явное объявление · строки 56–56

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnImportStarted). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1448552"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 58 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnImportFinished)
```

Явное объявление · строки 58–58

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnImportFinished). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1448553"></a>

## DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 71 · prototype

```
ESanitizeNameTypeFlags DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FOnSanitizeName,FString &,const ESanitizeNameTypeFlags)
```

[Одноимённые определения макроса](macros.md#macro-379)

Комментарий исходника

```
Thread safe delegate since this can be broadcast in any thread
```

<a id="sym-1448554"></a>

## UE::Interchange::FScopedInterchangeImportEnableState::FScopedInterchangeImportEnableState

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 80 · prototype

```
UE_API UE::Interchange::FScopedInterchangeImportEnableState::FScopedInterchangeImportEnableState(const bool bScopeValue)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448210)

<a id="sym-1448555"></a>

## UE::Interchange::FScopedInterchangeImportEnableState::~FScopedInterchangeImportEnableState

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 81 · prototype

```
UE_API UE::Interchange::FScopedInterchangeImportEnableState::~FScopedInterchangeImportEnableState()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448211)

<a id="sym-1448556"></a>

## UE::Interchange::FScopedSourceData::FScopedSourceData

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 89 · prototype

```
UE_API UE::Interchange::FScopedSourceData::FScopedSourceData(const FString & Filename)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448212)

<a id="sym-1448557"></a>

## UE::Interchange::FScopedSourceData::~FScopedSourceData

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 90 · prototype

```
UE_API UE::Interchange::FScopedSourceData::~FScopedSourceData()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448213)

<a id="sym-1448558"></a>

## UE::Interchange::FScopedSourceData::GetSourceData

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 91 · prototype

```
UE_API UInterchangeSourceData * UE::Interchange::FScopedSourceData::GetSourceData() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448214)

<a id="sym-1448559"></a>

## UE::Interchange::FScopedTranslator::FScopedTranslator

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 99 · prototype

```
UE_API UE::Interchange::FScopedTranslator::FScopedTranslator(const UInterchangeSourceData * SourceData)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448215)

<a id="sym-1448560"></a>

## UE::Interchange::FScopedTranslator::~FScopedTranslator

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 100 · prototype

```
UE_API UE::Interchange::FScopedTranslator::~FScopedTranslator()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448216)

<a id="sym-1448561"></a>

## UE::Interchange::FScopedTranslator::GetTranslator

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 101 · prototype

```
UE_API UInterchangeTranslatorBase * UE::Interchange::FScopedTranslator::GetTranslator()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448217)

<a id="sym-1448562"></a>

## UE::Interchange::FScopedBaseNodeContainer::FScopedBaseNodeContainer

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 110 · prototype

```
UE_API UE::Interchange::FScopedBaseNodeContainer::FScopedBaseNodeContainer()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448218)

<a id="sym-1448563"></a>

## UE::Interchange::FScopedBaseNodeContainer::~FScopedBaseNodeContainer

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 111 · prototype

```
UE_API UE::Interchange::FScopedBaseNodeContainer::~FScopedBaseNodeContainer()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448219)

<a id="sym-1448564"></a>

## UE::Interchange::FScopedBaseNodeContainer::GetBaseNodeContainer

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 112 · prototype

```
UE_API UInterchangeBaseNodeContainer * UE::Interchange::FScopedBaseNodeContainer::GetBaseNodeContainer()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448220)

<a id="sym-1448565"></a>

## UE::Interchange::FImportResult::FImportResult

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 152 · prototype

```
UE_API UE::Interchange::FImportResult::FImportResult()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448246)

<a id="sym-1448566"></a>

## UE::Interchange::FImportResult::FImportResult

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 154 · prototype

```
UE::Interchange::FImportResult::FImportResult(FImportResult &&)
```

Явное объявление · строки 154–154

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1448567"></a>

## UE::Interchange::FImportResult::operator =

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 155 · prototype

```
FImportResult & UE::Interchange::FImportResult::operator =(FImportResult &&)
```

Явное объявление · строки 155–155

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1448568"></a>

## UE::Interchange::FImportResult::FImportResult

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 157 · prototype

```
UE::Interchange::FImportResult::FImportResult(const FImportResult &)
```

Явное объявление · строки 157–157

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1448569"></a>

## UE::Interchange::FImportResult::operator =

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 158 · prototype

```
FImportResult & UE::Interchange::FImportResult::operator =(const FImportResult &)
```

Явное объявление · строки 158–158

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1448570"></a>

## UE::Interchange::FImportResult::~FImportResult

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 160 · prototype

```
UE::Interchange::FImportResult::~FImportResult()
```

Явное объявление · строки 160–160

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1448571"></a>

## UE::Interchange::FImportResult::GetStatus

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 170 · prototype

```
UE_API EStatus UE::Interchange::FImportResult::GetStatus() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448247)

<a id="sym-1448572"></a>

## UE::Interchange::FImportResult::IsValid

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 172 · prototype

```
UE_API bool UE::Interchange::FImportResult::IsValid() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448248)

<a id="sym-1448573"></a>

## UE::Interchange::FImportResult::SetInProgress

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 174 · prototype

```
UE_API void UE::Interchange::FImportResult::SetInProgress()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448249)

<a id="sym-1448574"></a>

## UE::Interchange::FImportResult::SetDone

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 175 · prototype

```
UE_API void UE::Interchange::FImportResult::SetDone()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448250)

<a id="sym-1448575"></a>

## UE::Interchange::FImportResult::WaitUntilDone

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 176 · prototype

```
UE_API void UE::Interchange::FImportResult::WaitUntilDone(bool bSynchronous=false)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448251)

<a id="sym-1448576"></a>

## UE::Interchange::FImportResult::GetImportedObjects

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 181 · prototype

```
UE_API const TArray<UObject * > & UE::Interchange::FImportResult::GetImportedObjects() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448252)

Комментарий исходника

```
Assets are only made available once they have been completely imported (passed through the entire import pipeline).
While the status isn't EStatus::Done, the list can grow between subsequent calls.
FAssetImportResult holds a reference to the assets so that they aren't garbage collected.
```

<a id="sym-1448577"></a>

## UE::Interchange::FImportResult::GetFirstAssetOfClass

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 184 · prototype

```
UE_API UObject * UE::Interchange::FImportResult::GetFirstAssetOfClass(UClass * InClass) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448253)

Комментарий исходника

```
Helper to get the first asset of a certain class. Use when expecting a single asset of that class to be imported, because the order isn't deterministic.
```

<a id="sym-1448578"></a>

## UE::Interchange::FImportResult::GetResults

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 187 · function

```
UInterchangeResultsContainer * UE::Interchange::FImportResult::GetResults() const
```

AST · строки 187–187

```
187 Возвращает Results
```

<a id="sym-1448579"></a>

## UE::Interchange::FImportResult::AddImportedObject

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 190 · prototype

```
UE_API void UE::Interchange::FImportResult::AddImportedObject(UObject * ImportedObject)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448254)

Комментарий исходника

```
Adds an asset to the list of imported assets.
```

<a id="sym-1448580"></a>

## UE::Interchange::FImportResult::OnDone

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 193 · prototype

```
UE_API void UE::Interchange::FImportResult::OnDone(TFunction<void (FImportResult &)> Callback)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448256)

Комментарий исходника

```
Callback when the status switches to done.
```

<a id="sym-1448581"></a>

## UE::Interchange::FImportResult::SetAsyncHelper

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 196 · prototype

```
UE_API void UE::Interchange::FImportResult::SetAsyncHelper(TWeakPtr<class FImportAsyncHelper> InAsyncHelper)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448258)

Комментарий исходника

```
Set the async helper that own this import result
```

<a id="sym-1448582"></a>

## UE::Interchange::FImportResult::AddReferencedObjects

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 207 · prototype

```
UE_API void UE::Interchange::FImportResult::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448257)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1448583"></a>

## UE::Interchange::FImportResult::GetReferencerName

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 208 · function

```
FString UE::Interchange::FImportResult::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "UE::Interchange::FImportResult". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает TEXT("UE::Interchange::FImportResult")
```

<a id="sym-1448584"></a>

## UE::Interchange::FImportAsyncHelper::CreateImportResultAnalyticsInfo

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 233 · prototype

```
FInterchangeImportResultAnalyticsInfo UE::Interchange::FImportAsyncHelper::CreateImportResultAnalyticsInfo(FImportAsyncHelper & AsyncHelper)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448221)

<a id="sym-1448585"></a>

## UE::Interchange::FImportAsyncHelper::FImportAsyncHelper

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 236 · prototype

```
UE::Interchange::FImportAsyncHelper::FImportAsyncHelper()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448222)

<a id="sym-1448586"></a>

## UE::Interchange::FImportAsyncHelper::~FImportAsyncHelper

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 238 · prototype

```
UE::Interchange::FImportAsyncHelper::~FImportAsyncHelper()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448223)

<a id="sym-1448587"></a>

## UE::Interchange::FImportAsyncHelper::AddReferencedObjects

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 241 · prototype

```
void UE::Interchange::FImportAsyncHelper::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448224)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1448588"></a>

## UE::Interchange::FImportAsyncHelper::GetReferencerName

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 242 · function

```
FString UE::Interchange::FImportAsyncHelper::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "UE::Interchange::FImportAsyncHelper". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает TEXT("UE::Interchange::FImportAsyncHelper")
```

<a id="sym-1448589"></a>

## UE::Interchange::FImportAsyncHelper::IsClassImportAllowed

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 282 · prototype

```
bool UE::Interchange::FImportAsyncHelper::IsClassImportAllowed(UClass * Class)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448225)

Комментарий исходника

```
Return true if we can import this class, or false otherwise.
```

<a id="sym-1448590"></a>

## UE::Interchange::FImportAsyncHelper::GetCreatedPackage

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 284 · prototype

```
UPackage * UE::Interchange::FImportAsyncHelper::GetCreatedPackage(const FString & PackageName) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448226)

<a id="sym-1448591"></a>

## UE::Interchange::FImportAsyncHelper::AddCreatedPackage

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 285 · prototype

```
void UE::Interchange::FImportAsyncHelper::AddCreatedPackage(const FString & PackageName,UPackage * Package)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448227)

<a id="sym-1448592"></a>

## UE::Interchange::FImportAsyncHelper::GetCreatedFactory

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 287 · prototype

```
UInterchangeFactoryBase * UE::Interchange::FImportAsyncHelper::GetCreatedFactory(const FString & FactoryNodeUniqueId) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448228)

<a id="sym-1448593"></a>

## UE::Interchange::FImportAsyncHelper::AddCreatedFactory

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 288 · prototype

```
void UE::Interchange::FImportAsyncHelper::AddCreatedFactory(const FString & FactoryNodeUniqueId,UInterchangeFactoryBase * Factory)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448229)

<a id="sym-1448594"></a>

## UE::Interchange::FImportAsyncHelper::FImportedObjectInfo::GetImportedObject

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 295 · function

```
UObject * UE::Interchange::FImportAsyncHelper::FImportedObjectInfo::GetImportedObject() const
```

AST с фрагментами · строки 295–300

```
297 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ImportedObject.TryLoad();
299 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1448595"></a>

## UE::Interchange::FImportAsyncHelper::FImportedObjectInfo::SetImportedObject

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 302 · function

```
void UE::Interchange::FImportAsyncHelper::FImportedObjectInfo::SetImportedObject(UObject * InImportedObject)
```

AST с фрагментами · строки 302–307

```
304 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ImportedObject = InImportedObject;
306 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1448596"></a>

## UE::Interchange::FImportAsyncHelper::AddDefaultImportedAssetGetRef

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 315 · prototype

```
UE_API FImportedObjectInfo & UE::Interchange::FImportAsyncHelper::AddDefaultImportedAssetGetRef(int32 SourceIndex)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448230)

<a id="sym-1448597"></a>

## UE::Interchange::FImportAsyncHelper::FindImportedAssets

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 316 · prototype

```
const FImportedObjectInfo * UE::Interchange::FImportAsyncHelper::FindImportedAssets(int32 SourceIndex,TFunction<bool (const FImportedObjectInfo & ImportedObjects)> Predicate) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1448598"></a>

## UE::Interchange::FImportAsyncHelper::IterateImportedAssets

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 317 · prototype

```
void UE::Interchange::FImportAsyncHelper::IterateImportedAssets(int32 SourceIndex,TFunction<void (const TArray<FImportedObjectInfo> & ImportedObjects)> Callback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1448599"></a>

## UE::Interchange::FImportAsyncHelper::IterateImportedAssetsPerSourceIndex

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 318 · prototype

```
void UE::Interchange::FImportAsyncHelper::IterateImportedAssetsPerSourceIndex(TFunction<void (int32 SourceIndex,const TArray<FImportedObjectInfo> & ImportedObjects)> Callback) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 486](symbols-1449.md#sym-1448238)

<a id="sym-1448600"></a>

## UE::Interchange::FImportAsyncHelper::AddDefaultImportedSceneObjectGetRef

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 320 · prototype

```
FImportedObjectInfo & UE::Interchange::FImportAsyncHelper::AddDefaultImportedSceneObjectGetRef(int32 SourceIndex)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448234)

<a id="sym-1448601"></a>

## UE::Interchange::FImportAsyncHelper::FindImportedSceneObjects

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 321 · prototype

```
const FImportedObjectInfo * UE::Interchange::FImportAsyncHelper::FindImportedSceneObjects(int32 SourceIndex,TFunction<bool (const FImportedObjectInfo & ImportedObjects)> Predicate) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1448602"></a>

## UE::Interchange::FImportAsyncHelper::IterateImportedSceneObjects

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 322 · prototype

```
void UE::Interchange::FImportAsyncHelper::IterateImportedSceneObjects(int32 SourceIndex,TFunction<void (const TArray<FImportedObjectInfo> & ImportedObjects)> Callback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1448603"></a>

## UE::Interchange::FImportAsyncHelper::IterateImportedSceneObjectsPerSourceIndex

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 323 · prototype

```
void UE::Interchange::FImportAsyncHelper::IterateImportedSceneObjectsPerSourceIndex(TFunction<void (int32 SourceIndex,const TArray<FImportedObjectInfo> & ImportedObjects)> Callback) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 489](symbols-1449.md#sym-1448238)

<a id="sym-1448604"></a>

## UE::Interchange::FImportAsyncHelper::IsImportingObject

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 328 · prototype

```
bool UE::Interchange::FImportAsyncHelper::IsImportingObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448238)

Комментарий исходника

```
Return true if the Object is imported by this async import, or false otherwise.
```

<a id="sym-1448605"></a>

## UE::Interchange::FImportAsyncHelper::ReleaseTranslatorsSource

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 338 · prototype

```
void UE::Interchange::FImportAsyncHelper::ReleaseTranslatorsSource()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448240)

<a id="sym-1448606"></a>

## UE::Interchange::FImportAsyncHelper::GetCompletionTaskGraphEvent

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 343 · prototype

```
TArray<uint64> UE::Interchange::FImportAsyncHelper::GetCompletionTaskGraphEvent()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448241)

Комментарий исходника

```
Wait synchronously after the graph parsing task is done, and return the GraphEventArray up to the completion TaskGraphEvent.
```

<a id="sym-1448607"></a>

## UE::Interchange::FImportAsyncHelper::InitCancel

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 345 · prototype

```
void UE::Interchange::FImportAsyncHelper::InitCancel()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448242)

<a id="sym-1448608"></a>

## UE::Interchange::FImportAsyncHelper::CleanUp

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 347 · prototype

```
void UE::Interchange::FImportAsyncHelper::CleanUp()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448243)

<a id="sym-1448609"></a>

## UE::Interchange::FImportAsyncHelper::ExtractImportedObjectsPerSourceIndex

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 355 · prototype

```
TMap<int32,TArray<TObjectPtr<UObject>>> UE::Interchange::FImportAsyncHelper::ExtractImportedObjectsPerSourceIndex(TMap<int32,TArray<FImportedObjectInfo>> & InObjectInfoPerSourceIndex)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448245)

<a id="sym-1448610"></a>

## UE::Interchange::GeneratePipelineInstance

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 380 · prototype

```
UE_API UInterchangePipelineBase * UE::Interchange::GeneratePipelineInstance(const FSoftObjectPath & PipelineInstance)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448259)

Комментарий исходника

```
This function takes an asset that represents a pipeline and generates a UInterchangePipelineBase asset.
```

<a id="sym-1448611"></a>

## UInterchangePipelineStackOverride::AddPythonPipeline

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 397 · prototype

```
UE_API void UInterchangePipelineStackOverride::AddPythonPipeline(UInterchangePythonPipelineBase * PipelineBase)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448260)

<a id="sym-1448612"></a>

## UInterchangePipelineStackOverride::AddBlueprintPipeline

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 400 · prototype

```
UE_API void UInterchangePipelineStackOverride::AddBlueprintPipeline(UInterchangeBlueprintPipelineBase * PipelineBase)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448261)

<a id="sym-1448613"></a>

## UInterchangePipelineStackOverride::AddPipeline

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 403 · prototype

```
UE_API void UInterchangePipelineStackOverride::AddPipeline(UInterchangePipelineBase * PipelineBase)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448262)

<a id="sym-1448614"></a>

## FImportAssetParameters::GENERATED_USTRUCT_BODY

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 409 · prototype

```
FImportAssetParameters::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1448615"></a>

## UInterchangeManager::UInterchangeManager

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 480 · prototype

```
UInterchangeManager::UInterchangeManager(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448263)

<a id="sym-1448616"></a>

## UInterchangeManager::GetInterchangeManagerScripted

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 488 · function

```
UInterchangeManager * UInterchangeManager::GetInterchangeManagerScripted()
```

AST · строки 488–491

```
490 Возвращает &GetInterchangeManager()
```

<a id="sym-1448617"></a>

## UInterchangeManager::GetInterchangeManager

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 494 · prototype

```
UE_API UInterchangeManager & UInterchangeManager::GetInterchangeManager()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448264)

Комментарий исходника

```
Return the Interchange Manager singleton.
```

<a id="sym-1448618"></a>

## UInterchangeManager::IsInterchangeImportEnabled

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 497 · prototype

```
UE_API bool UInterchangeManager::IsInterchangeImportEnabled()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448310)

Комментарий исходника

```
Return the CVar that enables or disables Interchange.
```

<a id="sym-1448619"></a>

## UInterchangeManager::SetInterchangeImportEnabled

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 499 · prototype

```
UE_API void UInterchangeManager::SetInterchangeImportEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448311)

Комментарий исходника

```
Set the CVar that enables or disables Interchange.
```

<a id="sym-1448620"></a>

## UInterchangeManager::IsImporting

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 502 · prototype

```
UE_API bool UInterchangeManager::IsImporting()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448312)

Комментарий исходника

```
Checks if there are any imports in progress.
```

<a id="sym-1448621"></a>

## UInterchangeManager::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 505 · prototype

```
UInterchangeManager::DECLARE_MULTICAST_DELEGATE_OneParam(FInterchangeOnAssetPostImport,UObject *)
```

Явное объявление · строки 505–505

```
Объявляет многоадресный делегат. Аргументы объявления — (FInterchangeOnAssetPostImport,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1448622"></a>

## UInterchangeManager::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 507 · prototype

```
UInterchangeManager::DECLARE_MULTICAST_DELEGATE_OneParam(FInterchangeOnAssetPostReimport,UObject *)
```

Явное объявление · строки 507–507

```
Объявляет многоадресный делегат. Аргументы объявления — (FInterchangeOnAssetPostReimport,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1448623"></a>

## UInterchangeManager::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 509 · prototype

```
UInterchangeManager::DECLARE_MULTICAST_DELEGATE_OneParam(FInterchangeOnBatchImportComplete,TStrongObjectPtr<UInterchangeResultsContainer>)
```

Явное объявление · строки 509–509

```
Объявляет многоадресный делегат. Аргументы объявления — (FInterchangeOnBatchImportComplete,TStrongObjectPtr<UInterchangeResultsContainer>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1448624"></a>

## UInterchangeManager::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 512 · prototype

```
UInterchangeManager::DECLARE_MULTICAST_DELEGATE_TwoParams(FInterchangeOnImportedObjectsAvailable,FSourceIndexObjectsMap,FSourceIndexObjectsMap)
```

Явное объявление · строки 512–512

```
Объявляет многоадресный делегат. Аргументы объявления — (FInterchangeOnImportedObjectsAvailable,FSourceIndexObjectsMap,FSourceIndexObjectsMap). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1448625"></a>

## UInterchangeManager::SanitizeNameInline

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 535 · prototype

```
UE_API void UInterchangeManager::SanitizeNameInline(FString & NameToSanitize,const ESanitizeNameTypeFlags NameType)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448313)

<a id="sym-1448626"></a>

## UInterchangeManager::RegisterTranslator

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 544 · prototype

```
UE_API bool UInterchangeManager::RegisterTranslator(const UClass * TranslatorClass)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448267)

Комментарий исходника

```
All translators must be registered with the manager.
@Param Translator - The UClass of the translator you want to register.
@return true if the translator class can be registered, or false otherwise.

@Note If you register the same class multiple times, this returns true for every call.
@Note The order in which the translators are registered will be the same as the order used to select a translator to import a file.
```

<a id="sym-1448627"></a>

## UInterchangeManager::RegisterFactory

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 553 · prototype

```
UE_API bool UInterchangeManager::RegisterFactory(const UClass * Factory)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448268)

Комментарий исходника

```
All factories must be registered with the manager.
@Param Factory - The UClass of the factory you want to register.
@return true if the factory class can be registered, or false otherwise.

@Note If you register the same class multiple time, this returns true for every call.
```

<a id="sym-1448628"></a>

## UInterchangeManager::RegisterWriter

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 562 · prototype

```
UE_API bool UInterchangeManager::RegisterWriter(const UClass * Writer)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448269)

Комментарий исходника

```
All writers must be registered with the manager,
@Param Writer - The UClass of the writer you want to register,
@return true if the writer class can be registered, or false otherwise.

@Note If you register the same class multiple time, this returns true for every call.
```

<a id="sym-1448629"></a>

## UInterchangeManager::RegisterImportDataConverter

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 571 · prototype

```
UE_API bool UInterchangeManager::RegisterImportDataConverter(const UClass * Converter)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448270)

Комментарий исходника

```
All converters must be registered with the manager.
@Param Converter - The UClass of the converter you want to register.
@return true if the converter class can be registered, or false otherwise.

@Note If you register the same class multiple time, this returns true for every call.
```

<a id="sym-1448630"></a>

## UInterchangeManager::ConvertImportData

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 579 · prototype

```
UE_API bool UInterchangeManager::ConvertImportData(UObject * Asset,const FString & Extension) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448271)

Комментарий исходника

```
Call all the registered converters to see if any converter can convert the data.
@Param Asset - The asset we want to convert the import data.
@Param Extension - The file extension we want to import.
@return true if one of the converter has converted the data, or false otherwise.
```

<a id="sym-1448631"></a>

## UInterchangeManager::ConvertImportData

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 587 · prototype

```
UE_API bool UInterchangeManager::ConvertImportData(const UObject * SourceImportData,FImportAssetParameters & ImportAssetParameters) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448273)

Комментарий исходника

```
Call all the registered converter, until one can convert the source import data to UInterchangeAssetImportData
@Param SourceImportData - The source import data options.
@Param ImportAssetParameters - The interchange import asset parameters.
@return true if one of the converter has convert the data. False otherwise.
```

<a id="sym-1448632"></a>

## UInterchangeManager::ConvertImportData

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 596 · prototype

```
UE_API bool UInterchangeManager::ConvertImportData(const UObject * SourceImportData,const UClass * DestinationClass,UObject ** DestinationImportData) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448272)

Комментарий исходника

```
Call all the registered converter, until one can convert the source data to the destination
@Param SourceImportData - The source import data options.
@Param DestinationImportData - The destination import data options we have to create and fill.
@Param DestinationClass - The class representing the DestinationImportData
@return true if one of the converter has convert the data. False otherwise.
```

<a id="sym-1448633"></a>

## UInterchangeManager::GetSupportedFormats

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 602 · prototype

```
UE_API TArray<FString> UInterchangeManager::GetSupportedFormats(const EInterchangeTranslatorType ForTranslatorType) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448274)

Комментарий исходника

```
Returns the list of supported formats for a given translator type.
```

<a id="sym-1448634"></a>

## UInterchangeManager::GetSupportedAssetTypeFormats

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 608 · prototype

```
UE_API TArray<FString> UInterchangeManager::GetSupportedAssetTypeFormats(const EInterchangeTranslatorAssetType ForTranslatorAssetType,const EInterchangeTranslatorType ForTranslatorType=EInterchangeTranslatorType::Invalid,bool bStrictMatchTranslatorType=false) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448275)

Комментарий исходника

```
Returns the list of formats supporting the specified translator asset type.
```

<a id="sym-1448635"></a>

## UInterchangeManager::GetSupportedFormatsForObject

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 615 · prototype

```
UE_API TArray<FString> UInterchangeManager::GetSupportedFormatsForObject(const UObject * Object,int32 SourceFileIndex) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448276)

Комментарий исходника

```
Returns the list of supported formats for a given Object.
```

<a id="sym-1448636"></a>

## UInterchangeManager::CanTranslateSourceData

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 626 · prototype

```
UE_API bool UInterchangeManager::CanTranslateSourceData(const UInterchangeSourceData * SourceData,bool bSceneImportOnly=false) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448277)

Комментарий исходника

```
Check whether there is a registered translator for this source data.
This allows us to bypass the original asset tools system to import supported assets.
@Param SourceData - The source data input we want to translate to Uod.
@return True if there is a registered translator that can handle handle this source data, or false otherwise, when bSceneImportOnly is false.
Otherwise, returns true only if the translator supports level import
@Note: Temporary until FBX level import is production ready
```

<a id="sym-1448637"></a>

## UInterchangeManager::CanReimport

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 634 · prototype

```
UE_API bool UInterchangeManager::CanReimport(const UObject * Object,TArray<FString> & OutFilenames) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448278)

Комментарий исходника

```
Returns true if Interchange can create this type of asset and is able to translate its source files.
@Param Object - The object we want to reimport.
@Param OutFilenames - An array that is filled with the object's source filenames if the operation is successful.
```

<a id="sym-1448638"></a>

## UInterchangeManager::ImportAsset

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 648 · prototype

```
UE_API bool UInterchangeManager::ImportAsset(const FString & ContentPath,const UInterchangeSourceData * SourceData,const FImportAssetParameters & ImportAssetParameters,TArray<UObject * > & OutImportedObjects)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448281)

Комментарий исходника

```
Call this to start a synchronous asset import process.
This process can import many different assets into the game content.

@Param ContentPath - The path where the imported assets will be created.
@Param SourceData - The source data input to translate.
@param ImportAssetParameters - All parameters that need to be passed to the import asset function.
@return true if the import succeeds, or false otherwise.

@Note - In blueprint depending on the event you use to start the import its possible to have a deadlock, use the async function if its what you are experimenting
```

<a id="sym-1448639"></a>

## UInterchangeManager::ImportAsset

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 660 · prototype

```
UE_API bool UInterchangeManager::ImportAsset(const FString & ContentPath,const UInterchangeSourceData * SourceData,const FImportAssetParameters & ImportAssetParameters)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448282)

Комментарий исходника

```
Call this to start a synchronous asset import process.
This process can import many different assets into the game content.

@Param ContentPath - The path where the imported assets will be created.
@Param SourceData - The source data input to translate.
@param ImportAssetParameters - All parameters that need to be passed to the import asset function.
@return true if the import succeeds, or false otherwise.
```

<a id="sym-1448640"></a>

## UInterchangeManager::ImportAssetWithResult

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 671 · prototype

```
UE_API UE::Interchange::FAssetImportResultRef UInterchangeManager::ImportAssetWithResult(const FString & ContentPath,const UInterchangeSourceData * SourceData,const FImportAssetParameters & ImportAssetParameters)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448283)

Комментарий исходника

```
Call this to start a synchronous asset import process.
This process can import many different assets into the game content.

@Param ContentPath - The path where the imported assets will be created.
@Param SourceData - The source data input to translate.
@param ImportAssetParameters - All parameters that need to be passed to the import asset function.
@return return an import result which can be use to know when the asynchronous import is terminate.
```

<a id="sym-1448641"></a>

## UInterchangeManager::ImportAssetAsync

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 682 · prototype

```
UE_API UE::Interchange::FAssetImportResultRef UInterchangeManager::ImportAssetAsync(const FString & ContentPath,const UInterchangeSourceData * SourceData,const FImportAssetParameters & ImportAssetParameters)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448284)

Комментарий исходника

```
Call this to start an asynchronous asset import process.
This process can import many different assets into the game content.

@Param ContentPath - The path where the imported assets will be created.
@Param SourceData - The source data input to translate.
@param ImportAssetParameters - All parameters that need to be passed to the import asset function.
@return return an import result which can be use to know when the asynchronous import is terminate.
```

<a id="sym-1448642"></a>

## UInterchangeManager::ScriptedImportAssetAsync

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 694 · prototype

```
UE_API bool UInterchangeManager::ScriptedImportAssetAsync(const FString & ContentPath,const UInterchangeSourceData * SourceData,const FImportAssetParameters & ImportAssetParameters)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448285)

Комментарий исходника

```
Call this from blueprint or python to start an asynchronous asset import process.
This process can import many different assets into the game content.

@Param ContentPath - The path where the imported assets will be created.
@Param SourceData - The source data input to translate.
@param ImportAssetParameters - All parameters that need to be passed to the import asset function.
@return true if the import was started, or false otherwise.
```

<a id="sym-1448643"></a>

## UInterchangeManager::ReimportAsset

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 711 · prototype

```
UE_API bool UInterchangeManager::ReimportAsset(UObject * ObjectToReimport,const FImportAssetParameters & ImportAssetParameters,TArray<UObject * > & OutImportedObjects)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448287)

Комментарий исходника

```
Call this to start a synchronous asset re-import process.
This process can re-import many different assets into the game content.

@Param ObjectToReimport - The object to re-import.
@param ImportAssetParameters - All parameters that need to be passed to the import asset function.
@return true if the import succeeds, or false otherwise.

@Note - The interchange manager will by default use the last file use to re-import the ObjectToReimport. If the file doesn't exist
        and the bAutomated flag is:
        - true, the function will return false and log a warning
        - false, a dialog will ask 
@Note - In blueprint depending on the event you use to start the import its possible to have a deadlock, use the async function if its what you are experimenting
```

<a id="sym-1448644"></a>

## UInterchangeManager::ReimportAssetAsync

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 722 · prototype

```
UE_API UE::Interchange::FAssetImportResultRef UInterchangeManager::ReimportAssetAsync(UObject * ObjectToReimport,const FImportAssetParameters & ImportAssetParameters)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448288)

Комментарий исходника

```
Call this to start an asynchronous asset import process.
This process can import many different assets into the game content.

@Param ContentPath - The path where the imported assets will be created.
@Param SourceData - The source data input to translate.
@param ImportAssetParameters - All parameters that need to be passed to the import asset function.
@return return an import result which can be use to know when the asynchronous import is terminate.
```

<a id="sym-1448645"></a>

## UInterchangeManager::ScriptedReimportAssetAsync

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 739 · prototype

```
UE_API bool UInterchangeManager::ScriptedReimportAssetAsync(UObject * ObjectToReimport,const FImportAssetParameters & ImportAssetParameters)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448289)

Комментарий исходника

```
Call this from blueprint or python to start an asynchronous asset import process.
This process can import many different assets into the game content.

@Param ObjectToReimport - The object to re-import.
@param ImportAssetParameters - All parameters that need to be passed to the import asset function.
@return true if the import was started, or false otherwise.

@Note - The interchange manager will by default use the last file use to re-import the ObjectToReimport. If the file doesn't exist
        and the bAutomated flag is:
        - true, the function will return false and log a warning
        - false, a dialog will ask 
@Note - If you need an event for when the import is done use the ImportAssetParameters events.
```

<a id="sym-1448646"></a>

## UInterchangeManager::ImportScene

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 753 · prototype

```
UE_API bool UInterchangeManager::ImportScene(const FString & ContentPath,const UInterchangeSourceData * SourceData,const FImportAssetParameters & ImportAssetParameters)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448290)

Комментарий исходника

```
Call this to start a synchronous scene import process.
This process can import many different assets and their transforms (USceneComponent).

@Param ContentPath - The path where the imported assets will be created.
@Param SourceData - The source data input to translate. This object will be duplicated to allow thread-safe operations.
@param ImportAssetParameters - All parameters that need to be passed to the import asset function.
@return true if the import succeeds, or false otherwise.

@Note - In blueprint depending on the event you use to start the import its possible to have a deadlock, use the async function if its what you are experimenting
```

<a id="sym-1448647"></a>

## UInterchangeManager::ScriptedImportSceneAsync

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 765 · prototype

```
UE_API bool UInterchangeManager::ScriptedImportSceneAsync(const FString & ContentPath,const UInterchangeSourceData * SourceData,const FImportAssetParameters & ImportAssetParameters)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448291)

Комментарий исходника

```
Call this to start a asynchronous scene import process.
This process can import many different assets and their transforms (USceneComponent).

@Param ContentPath - The path where the imported assets will be created.
@Param SourceData - The source data input to translate. This object will be duplicated to allow thread-safe operations.
@param ImportAssetParameters - All parameters that need to be passed to the import asset function.
@return true if the import was started, or false otherwise.
```

<a id="sym-1448648"></a>

## UInterchangeManager::ImportSceneAsync

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 777 · prototype

```
UE_API TTuple<UE::Interchange::FAssetImportResultRef,UE::Interchange::FSceneImportResultRef> UInterchangeManager::ImportSceneAsync(const FString & ContentPath,const UInterchangeSourceData * SourceData,const FImportAssetParameters & ImportAssetParameters)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448292)

<a id="sym-1448649"></a>

## UInterchangeManager::ExportAsset

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 787 · prototype

```
UE_API bool UInterchangeManager::ExportAsset(const UObject * Asset,bool bIsAutomated=false)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448315)

Комментарий исходника

```
Call this to start an asset export process. The caller must specify a source data.

@Param Asset - The asset to export.
@Param bIsAutomated - If true, the exporter will not show any UI or dialogs.
@return true if the export succeeds, or false otherwise.
```

<a id="sym-1448650"></a>

## UInterchangeManager::ExportScene

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 796 · prototype

```
UE_API bool UInterchangeManager::ExportScene(const UObject * World,bool bIsAutomated=false)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448316)

Комментарий исходника

```
Call this to start a scene export process. The caller must specify a source data.
@Param World - The scene to export.
@Param bIsAutomated - If true, the import process will not show any UI or dialogs.
@return true if the export succeeds, or false otherwise.
```

<a id="sym-1448651"></a>

## UInterchangeManager::CreateSourceData

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 804 · prototype

```
UE_API UInterchangeSourceData * UInterchangeManager::CreateSourceData(const FString & InFileName)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448317)

Комментарий исходника

```
Script helper to create a source data object that points to a file on disk.
@Param InFilename: Specify a file on disk.
@return: A new UInterchangeSourceData.
```

<a id="sym-1448652"></a>

## UInterchangeManager::GetRegisteredFactoryClass

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 812 · prototype

```
UE_API const UClass * UInterchangeManager::GetRegisteredFactoryClass(const UClass * ClassToMake) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448318)

Комментарий исходника

```
Script helper to get a registered factory for a specified class.
@Param FactoryClass: The class whose registered factory you want to find.
@return: The registered factory class if found, or NULL if no registered factory was found.
```

<a id="sym-1448653"></a>

## UInterchangeManager::InitAsyncHelper

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 818 · prototype

```
UE_API void UInterchangeManager::InitAsyncHelper(TSharedRef<UE::Interchange::FImportAsyncHelper,ESPMode::ThreadSafe> & AsyncHelper,const UE::Interchange::FImportAsyncHelperData & Data,const FImportAssetParameters & ImportAssetParameters)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448319)

Комментарий исходника

```
Initializes an FImportAsyncHelper with correct task data and import asset parameters. The Async Helper is deleted when ReleaseAsyncHelper is called.
@param Data - The data to pass to the different import tasks.
```

<a id="sym-1448654"></a>

## UInterchangeManager::ReleaseAsyncHelper

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 821 · prototype

```
UE_API void UInterchangeManager::ReleaseAsyncHelper(TWeakPtr<UE::Interchange::FImportAsyncHelper,ESPMode::ThreadSafe> AsyncHelper)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448320)

Комментарий исходника

```
Delete the specified AsyncHelper and remove it from the array that was holding it.
```

<a id="sym-1448655"></a>

## UInterchangeManager::GetAsyncHelper

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 827 · prototype

```
UE_API TSharedPtr<UE::Interchange::FImportAsyncHelper,ESPMode::ThreadSafe> UInterchangeManager::GetAsyncHelper(int32 UniqueId)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448322)

Комментарий исходника

```
Return a pointer to an FImportAsyncHelper that is the specified UniqueId. Return an empty shared pointer if the unique id is not matching any async helper
The return asynchelper should be release before the end of the import process to make sure all resource are release when the import is completed.
```

<a id="sym-1448656"></a>

## UInterchangeManager::GetTranslatorForSourceData

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 835 · prototype

```
UE_API UInterchangeTranslatorBase * UInterchangeManager::GetTranslatorForSourceData(const UInterchangeSourceData * SourceData) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448323)

Комментарий исходника

```
Return the first translator that can translate the source data.
@Param SourceData - The source data that you want a translator for.
@return return a matching translator, or nullptr if no translators exist for the source data.
```

<a id="sym-1448657"></a>

## UInterchangeManager::IsInterchangeActive

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 841 · prototype

```
UE_API bool UInterchangeManager::IsInterchangeActive()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448324)

Комментарий исходника

```
Return true if Interchange is actively importing or exporting, or false otherwise.
```

<a id="sym-1448658"></a>

## UInterchangeManager::WarnIfInterchangeIsActive

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 849 · prototype

```
UE_API bool UInterchangeManager::WarnIfInterchangeIsActive()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448325)

Комментарий исходника

```
Return false if Interchange is not actively importing or exporting.
If Interchange is active, it will display a notification to let the user know they can cancel the asynchronous import/export
to be able to complete the operation they requested. (This is called by the exit editor operation.)
```

<a id="sym-1448659"></a>

## UInterchangeManager::GetAssetImportData

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 855 · prototype

```
UE_API UInterchangeAssetImportData * UInterchangeManager::GetAssetImportData(UObject * Asset) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448326)

Комментарий исходника

```
Returns the list of supported formats for a given translator type.
```

<a id="sym-1448660"></a>

## UInterchangeManager::CanTranslateSourceDataWithPayloadInterface

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 862 · prototype

```
UE_API bool UInterchangeManager::CanTranslateSourceDataWithPayloadInterface(const UInterchangeSourceData * SourceData,const UClass * PayloadInterfaceClass) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448327)

Комментарий исходника

```
Check whether there is a translator registered that can translate the source data with the specified PayloadInterface.
@Param SourceData - The source data input you want to translate to Uod.
@return true if the source data can be translated using the specified PayloadInterface, or false otherwise.
```

<a id="sym-1448661"></a>

## UInterchangeManager::GetTranslatorSupportingPayloadInterfaceForSourceData

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 870 · prototype

```
UE_API UInterchangeTranslatorBase * UInterchangeManager::GetTranslatorSupportingPayloadInterfaceForSourceData(const UInterchangeSourceData * SourceData,const UClass * PayloadInterfaceClass) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448328)

Комментарий исходника

```
Return the first translator that can translate the source data with the specified PayloadInterface.
@Param SourceData - The source data that you want a translator for.
@Param PayloadInterfaceClass - The PayloadInterface that the translator must implement.
@return return a matching translator that implements the specified PayloadInterface, or nullptr if none exists.
```

<a id="sym-1448662"></a>

## UInterchangeManager::IsObjectBeingImported

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 877 · prototype

```
UE_API bool UInterchangeManager::IsObjectBeingImported(UObject * Object) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448307)

Комментарий исходника

```
Return true if the object is being imported, or false otherwise. If the user imports multiple file in the same folder, it's possible to
have the same asset name in two different files.
```

<a id="sym-1448663"></a>

## UInterchangeManager::EnqueuePostImportTask

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 884 · prototype

```
UE_API bool UInterchangeManager::EnqueuePostImportTask(TSharedPtr<FInterchangePostImportTask> PostImportTask)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448308)

Комментарий исходника

```
Queue task that are not directly a import or re-import of assets.
The post import tasks are execute only when the QueuedTasks is empty (no more import task running)
Example: if a skeletal mesh re-import cannot apply the existing alternate skinning data, it will enqueue a post import task to re-import those alternate skinning files.
```

<a id="sym-1448664"></a>

## UInterchangeManager::SetReplaceExistingAlldialogAnswer

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 891 · prototype

```
UE_API void UInterchangeManager::SetReplaceExistingAlldialogAnswer(bool bReplaceExistingAllDialogAnswer)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448335)

Комментарий исходника

```
Sets the bReplaceExistingAllDialogAnswer which is responsible for:
if the Import process will override or not all existing assets this Import stack tries to override.
```

<a id="sym-1448665"></a>

## UInterchangeManager::ResetReplaceExistingAlldialogAnswerSet

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 896 · prototype

```
UE_API void UInterchangeManager::ResetReplaceExistingAlldialogAnswerSet()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448336)

Комментарий исходника

```
Checks if the bReplaceExistingAllDialogAnswer.
```

<a id="sym-1448666"></a>

## UInterchangeManager::GetReplaceExistingAlldialogAnswer

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 901 · prototype

```
UE_API TOptional<bool> UInterchangeManager::GetReplaceExistingAlldialogAnswer()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448337)

Комментарий исходника

```
Gets the bReplaceExistingAllDialogAnswer.
```

<a id="sym-1448667"></a>

## UInterchangeManager::SetEditorUtilities

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 906 · prototype

```
UE_API void UInterchangeManager::SetEditorUtilities(UClass * EditorUtilitiesClass)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448304)

Комментарий исходника

```
Set the editor utilities, those are use for editor operation like saving an asset.
```

<a id="sym-1448668"></a>

## UInterchangeManager::GetEditorUtilities

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 911 · prototype

```
UE_API UInterchangeEditorUtilitiesBase * UInterchangeManager::GetEditorUtilities() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448305)

Комментарий исходника

```
Get the editor utilities, those are use for editor operation like saving an asset.
```

<a id="sym-1448669"></a>

## UInterchangeManager::CanUseTranslator

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 916 · prototype

```
UE_API bool UInterchangeManager::CanUseTranslator(UInterchangeTranslatorBase * Translator) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448306)

Комментарий исходника

```
Check if a non-parallel translator is unlocked for using.
```

<a id="sym-1448670"></a>

## UInterchangeManager::SetAnalyticsHandlerClass

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 921 · prototype

```
UE_API void UInterchangeManager::SetAnalyticsHandlerClass(const TSoftClassPtr<UInterchangeAnalyticsHandlerBase> & InAnalyticsHandlerClass)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448302)

Комментарий исходника

```
Sets class to use for analytics. This will create a new object during import and use for the Analytics.
```

<a id="sym-1448671"></a>

## UInterchangeManager::IsAttended

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 926 · prototype

```
UE_API bool UInterchangeManager::IsAttended()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448329)

Комментарий исходника

```
Return true if Interchange can show UI.
```

<a id="sym-1448672"></a>

## UInterchangeManager::FindPipelineCandidate

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 933 · prototype

```
UE_API void UInterchangeManager::FindPipelineCandidate(TArray<UClass * > & PipelineCandidates)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448330)

Комментарий исходника

```
Find all pipeline candidates (C++, Blueprint, and Python).
@Param SourceData - The source data you need a translator for.
@return return a matching translator, or nullptr if there is no match.
```

<a id="sym-1448673"></a>

## UInterchangeManager::CancelAllTasks

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 941 · prototype

```
UE_API void UInterchangeManager::CancelAllTasks()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448331)

Комментарий исходника

```
This function cancels all tasks and finishes them as fast as possible.
We use this if the user cancels the work or if the editor exits.
@note - This is a asynchronous call. Tasks will be completed (canceled) soon.
```

<a id="sym-1448674"></a>

## UInterchangeManager::WaitUntilAllTasksDone

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 947 · prototype

```
UE_API void UInterchangeManager::WaitUntilAllTasksDone(bool bCancel)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448332)

Комментарий исходника

```
Wait synchronously until all tasks are done.
```

<a id="sym-1448675"></a>

## UInterchangeManager::SetActiveMode

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 954 · prototype

```
UE_API void UInterchangeManager::SetActiveMode(bool IsActive)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448333)

Комментарий исходника

```
If we set the mode to active, we will setup the timer and add the thread that will block the GC.
If the we set the mode to inactive, we will remove the timer and finish the thread that blocks the GC.
```

<a id="sym-1448676"></a>

## UInterchangeManager::StartQueuedTasks

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 960 · prototype

```
UE_API void UInterchangeManager::StartQueuedTasks(bool bCancelAllTasks=false)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448279)

Комментарий исходника

```
Start tasks until we reach the taskgraph worker number.
@param bCancelAllTasks - If true, we will start all tasks but with the cancel state set, so tasks will complete fast and call the completion task.
```

<a id="sym-1448677"></a>

## UInterchangeManager::ImportInternal

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 966 · prototype

```
UE_API TTuple<UE::Interchange::FAssetImportResultRef,UE::Interchange::FSceneImportResultRef> UInterchangeManager::ImportInternal(const FString & ContentPath,const UInterchangeSourceData * SourceData,const FImportAssetParameters & ImportAssetParameters,const UE::Interchange::EImportType ImportType)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448293)

<a id="sym-1448678"></a>

## UInterchangeManager::ValidateReimportParameter

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 968 · prototype

```
TOptional<FString> UInterchangeManager::ValidateReimportParameter(UObject * ObjectToReimport,const FImportAssetParameters & ImportAssetParameters,bool bRunSynchronous)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448286)

<a id="sym-1448679"></a>

## UInterchangeManager::GetImportTaskCount

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 970 · prototype

```
int32 UInterchangeManager::GetImportTaskCount() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448338)

<a id="sym-1448680"></a>

## UInterchangeManager::GetImportTaskForIndex

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 971 · prototype

```
TSharedPtr<UE::Interchange::FImportAsyncHelper,ESPMode::ThreadSafe> UInterchangeManager::GetImportTaskForIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448339)

<a id="sym-1448681"></a>

## UInterchangeManager::GetImportTaskForAsyncHelperUniqueId

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 972 · prototype

```
TSharedPtr<UE::Interchange::FImportAsyncHelper,ESPMode::ThreadSafe> UInterchangeManager::GetImportTaskForAsyncHelperUniqueId(int32 AsyncHelperUniqueId) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448340)

<a id="sym-1448682"></a>

## UInterchangeManager::AddImportTask

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 974 · prototype

```
int32 UInterchangeManager::AddImportTask(TSharedPtr<UE::Interchange::FImportAsyncHelper,ESPMode::ThreadSafe> ImportTask)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448341)

Комментарий исходника

```
Return the index in the ImportTasks array
```

<a id="sym-1448683"></a>

## UInterchangeManager::RemoveImportTask

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 975 · prototype

```
void UInterchangeManager::RemoveImportTask(TSharedPtr<UE::Interchange::FImportAsyncHelper,ESPMode::ThreadSafe> ImportTask)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448342)

<a id="sym-1448684"></a>

## UInterchangeManager::RemoveImportTask

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 976 · prototype

```
void UInterchangeManager::RemoveImportTask(int32 AsyncHelperUniqueId)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448343)

<a id="sym-1448685"></a>

## UInterchangeManager::CreateAnalyticsHandler

Source/Runtime/Interchange/Engine/Public/InterchangeManager.h, строка 979 · prototype

```
TStrongObjectPtr<UInterchangeAnalyticsHandlerBase> UInterchangeManager::CreateAnalyticsHandler(const FString & ImportFilePath)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448303)

<a id="sym-1448686"></a>

## FInterchangeSkeletalMeshAlternateSkinWeightPostImportTask::FInterchangeSkeletalMeshAlternateSkinWeightPostImportTask

Source/Runtime/Interchange/Engine/Public/InterchangeMeshUtilities.h, строка 20 · prototype

```
UE_API FInterchangeSkeletalMeshAlternateSkinWeightPostImportTask::FInterchangeSkeletalMeshAlternateSkinWeightPostImportTask(USkeletalMesh * InSkeletalMesh)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448345)

<a id="sym-1448687"></a>

## FInterchangeSkeletalMeshAlternateSkinWeightPostImportTask::~FInterchangeSkeletalMeshAlternateSkinWeightPostImportTask

Source/Runtime/Interchange/Engine/Public/InterchangeMeshUtilities.h, строка 22 · prototype

```
FInterchangeSkeletalMeshAlternateSkinWeightPostImportTask::~FInterchangeSkeletalMeshAlternateSkinWeightPostImportTask()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1448688"></a>

## FInterchangeSkeletalMeshAlternateSkinWeightPostImportTask::Execute

Source/Runtime/Interchange/Engine/Public/InterchangeMeshUtilities.h, строка 24 · prototype

```
UE_API void FInterchangeSkeletalMeshAlternateSkinWeightPostImportTask::Execute()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448346)

<a id="sym-1448689"></a>

## FInterchangeSkeletalMeshAlternateSkinWeightPostImportTask::DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/Interchange/Engine/Public/InterchangeMeshUtilities.h, строка 28 · prototype

```
FInterchangeSkeletalMeshAlternateSkinWeightPostImportTask::DECLARE_DELEGATE_RetVal_TwoParams(bool,FInterchangeReimportAlternateSkinWeight,USkeletalMesh *,int32 LodIndex)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FInterchangeReimportAlternateSkinWeight,USkeletalMesh *,int32 LodIndex). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1448690"></a>

## FInterchangeSkeletalMeshAlternateSkinWeightPostImportTask::AddLodToReimportAlternate

Source/Runtime/Interchange/Engine/Public/InterchangeMeshUtilities.h, строка 31 · prototype

```
UE_API bool FInterchangeSkeletalMeshAlternateSkinWeightPostImportTask::AddLodToReimportAlternate(int32 LodToAdd)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448347)

<a id="sym-1448691"></a>

## UInterchangeMeshUtilities::ShowMeshFilePicker

Source/Runtime/Interchange/Engine/Public/InterchangeMeshUtilities.h, строка 54 · prototype

```
bool UInterchangeMeshUtilities::ShowMeshFilePicker(FString & OutFilename,const FText & Title)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448348)

Комментарий исходника

```
This function pop a file picker with all meshes supported format.

@param OutFilename - The filename the user pick.
#param Title - The picker dialog title.
@Return - return true if the users successfully pick a file, false if something went wrong or the user cancel.
```

<a id="sym-1448692"></a>

## UInterchangeMeshUtilities::ImportCustomLod

Source/Runtime/Interchange/Engine/Public/InterchangeMeshUtilities.h, строка 66 · prototype

```
TFuture<bool> UInterchangeMeshUtilities::ImportCustomLod(UObject * MeshObject,const int32 LodIndex,const UInterchangeSourceData * SourceData,bool bAsync)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448349)

Комментарий исходника

```
This function import a mesh from the source data and add/replace the MeshObject LOD (at LodIndex) with the imported mesh LOD data.

@Param MeshObject - The Mesh we want to add the lod
@Param LodIndex - The index of the LOD we want to replace or add
@Param SourceData - The source to import the custom LOD
@param bAsync - If true the future will not be set when the function return and the import will be asynchronous.
@Return - return future boolean which will be true if it successfully add or replace the MeshObject LOD at LodIndex with the imported data.
```

<a id="sym-1448693"></a>

## UInterchangeMeshUtilities::ImportMorphTarget

Source/Runtime/Interchange/Engine/Public/InterchangeMeshUtilities.h, строка 79 · prototype

```
TFuture<bool> UInterchangeMeshUtilities::ImportMorphTarget(USkeletalMesh * SkeletalMesh,const int32 LodIndex,const UInterchangeSourceData * SourceData,bool bAsync,const FString & MorphTargetName)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448353)

Комментарий исходника

```
This function import a morph target from the source data and add/replace the skeletal mesh morph target.

@Param SkeletalMesh - The target skeletal mesh we want to add the morph targets
@Param LodIndex - The index of the LOD we want to replace or add the morph targets
@Param SourceData - The source to import the morph targets
@Param bAsync - If true the future will not be set when the function return and the import will be asynchronous.
@Param MorphTargetName - If not empty we will use this name to create the morph target, if there is already an existing morph target it will be re-import
@Return - return future boolean which will be true if it successfully add or replace the skeletal mesh morph target at LodIndex with the imported data.
```

<a id="sym-1448694"></a>

## UInterchangeMeshUtilities::ScriptedImportMorphTarget

Source/Runtime/Interchange/Engine/Public/InterchangeMeshUtilities.h, строка 92 · function

```
bool UInterchangeMeshUtilities::ScriptedImportMorphTarget(USkeletalMesh * SkeletalMesh,const int32 LodIndex,const UInterchangeSourceData * SourceData,const FString & MorphTargetName) const
```

AST · строки 92–96

```
94 Объявляет — constexpr bool bAsyncFalse = false;
95 Возвращает ImportMorphTarget(SkeletalMesh, LodIndex, SourceData, bAsyncFalse, MorphTargetName).Get()
```

<a id="sym-1448695"></a>

## UInterchangeMeshUtilities::InternalImportCustomLod

Source/Runtime/Interchange/Engine/Public/InterchangeMeshUtilities.h, строка 101 · prototype

```
TFuture<bool> UInterchangeMeshUtilities::InternalImportCustomLod(TSharedPtr<TPromise<bool>> Promise,UObject * MeshObject,const int32 LodIndex,const UInterchangeSourceData * SourceData,bool bAsync)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448350)

<a id="sym-1448696"></a>

## UInterchangePipelineConfigurationBase::ScriptedShowPipelineConfigurationDialog

Source/Runtime/Interchange/Engine/Public/InterchangePipelineConfigurationBase.h, строка 47 · prototype

```
EInterchangePipelineConfigurationDialogResult UInterchangePipelineConfigurationBase::ScriptedShowPipelineConfigurationDialog(TArray<FInterchangeStackInfo> & PipelineStacks,TArray<UInterchangePipelineBase * > & OutPipelines,UInterchangeSourceData * SourceData,UInterchangeTranslatorBase * Translator,UInterchangeBaseNodeContainer * BaseNodeContainer)
```

Явное объявление · строки 47–47

```
47 Событие UInterchangePipelineConfigurationBase::ScriptedShowPipelineConfigurationDialog допускает переопределение в Blueprint. Нативная точка реализации — ScriptedShowPipelineConfigurationDialog_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1449.md#sym-1448697)

<a id="sym-1448697"></a>

## UInterchangePipelineConfigurationBase::ScriptedShowPipelineConfigurationDialog_Implementation

Source/Runtime/Interchange/Engine/Public/InterchangePipelineConfigurationBase.h, строка 54 · function

```
EInterchangePipelineConfigurationDialogResult UInterchangePipelineConfigurationBase::ScriptedShowPipelineConfigurationDialog_Implementation(TArray<FInterchangeStackInfo> & PipelineStacks,TArray<UInterchangePipelineBase * > & OutPipelines,UInterchangeSourceData * SourceData,UInterchangeTranslatorBase * Translator,UInterchangeBaseNodeContainer * BaseNodeContainer)
```

AST · строки 54–73

```
61 Объявляет — FPipelineConfigurationDialogParams DialogParams{ .PipelineStacks = PipelineStacks, .OutPipelines = OutPipelines, .SourceData = SourceData, .Translator = Translator, .BaseNodeContainer = BaseNodeContainer, .ReimportAsset = nullptr, .bReimport = false, .bSceneImport = false, .bInvokedThroughTestPlan = false, };
72 Возвращает ShowPipelineDialog_Internal(DialogParams)
```

<a id="sym-1448698"></a>

## UInterchangePipelineConfigurationBase::ScriptedShowScenePipelineConfigurationDialog

Source/Runtime/Interchange/Engine/Public/InterchangePipelineConfigurationBase.h, строка 79 · prototype

```
EInterchangePipelineConfigurationDialogResult UInterchangePipelineConfigurationBase::ScriptedShowScenePipelineConfigurationDialog(TArray<FInterchangeStackInfo> & PipelineStacks,TArray<UInterchangePipelineBase * > & OutPipelines,UInterchangeSourceData * SourceData,UInterchangeTranslatorBase * Translator,UInterchangeBaseNodeContainer * BaseNodeContainer)
```

Явное объявление · строки 79–79

```
79 Событие UInterchangePipelineConfigurationBase::ScriptedShowScenePipelineConfigurationDialog допускает переопределение в Blueprint. Нативная точка реализации — ScriptedShowScenePipelineConfigurationDialog_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1449.md#sym-1448699)

<a id="sym-1448699"></a>

## UInterchangePipelineConfigurationBase::ScriptedShowScenePipelineConfigurationDialog_Implementation

Source/Runtime/Interchange/Engine/Public/InterchangePipelineConfigurationBase.h, строка 86 · function

```
EInterchangePipelineConfigurationDialogResult UInterchangePipelineConfigurationBase::ScriptedShowScenePipelineConfigurationDialog_Implementation(TArray<FInterchangeStackInfo> & PipelineStacks,TArray<UInterchangePipelineBase * > & OutPipelines,UInterchangeSourceData * SourceData,UInterchangeTranslatorBase * Translator,UInterchangeBaseNodeContainer * BaseNodeContainer)
```

AST · строки 86–106

```
93 Объявляет — FPipelineConfigurationDialogParams DialogParams{ .PipelineStacks = PipelineStacks, .OutPipelines = OutPipelines, .SourceData = SourceData, .Translator = Translator, .BaseNodeContainer = BaseNodeContainer, .ReimportAsset = nullptr, .bReimport = false, .bSceneImport = true, .bInvokedThroughTestPlan = false, };
105 Возвращает ShowPipelineDialog_Internal(DialogParams)
```

<a id="sym-1448700"></a>

## UInterchangePipelineConfigurationBase::ScriptedShowReimportPipelineConfigurationDialog

Source/Runtime/Interchange/Engine/Public/InterchangePipelineConfigurationBase.h, строка 112 · prototype

```
EInterchangePipelineConfigurationDialogResult UInterchangePipelineConfigurationBase::ScriptedShowReimportPipelineConfigurationDialog(TArray<FInterchangeStackInfo> & PipelineStacks,TArray<UInterchangePipelineBase * > & OutPipelines,UInterchangeSourceData * SourceData,UInterchangeTranslatorBase * Translator,UInterchangeBaseNodeContainer * BaseNodeContainer,UObject * ReimportAsset,bool bSceneImport=false)
```

Явное объявление · строки 112–112

```
112 Событие UInterchangePipelineConfigurationBase::ScriptedShowReimportPipelineConfigurationDialog допускает переопределение в Blueprint. Нативная точка реализации — ScriptedShowReimportPipelineConfigurationDialog_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1449.md#sym-1448701)

<a id="sym-1448701"></a>

## UInterchangePipelineConfigurationBase::ScriptedShowReimportPipelineConfigurationDialog_Implementation

Source/Runtime/Interchange/Engine/Public/InterchangePipelineConfigurationBase.h, строка 121 · function

```
EInterchangePipelineConfigurationDialogResult UInterchangePipelineConfigurationBase::ScriptedShowReimportPipelineConfigurationDialog_Implementation(TArray<FInterchangeStackInfo> & PipelineStacks,TArray<UInterchangePipelineBase * > & OutPipelines,UInterchangeSourceData * SourceData,UInterchangeTranslatorBase * Translator,UInterchangeBaseNodeContainer * BaseNodeContainer,UObject * ReimportAsset,bool bSceneImport=false)
```

AST · строки 121–143

```
130 Объявляет — FPipelineConfigurationDialogParams DialogParams{ .PipelineStacks = PipelineStacks, .OutPipelines = OutPipelines, .SourceData = SourceData, .Translator = Translator, .BaseNodeContainer = BaseNodeContainer, .ReimportAsset = ReimportAsset, .bReimport = true, .bSceneImport = bSceneImport, .bInvokedThroughTestPlan = false, };
142 Возвращает ShowPipelineDialog_Internal(DialogParams)
```

<a id="sym-1448702"></a>

## UInterchangePipelineConfigurationBase::ScriptedShowTestPlanConfigurationDialog

Source/Runtime/Interchange/Engine/Public/InterchangePipelineConfigurationBase.h, строка 149 · prototype

```
EInterchangePipelineConfigurationDialogResult UInterchangePipelineConfigurationBase::ScriptedShowTestPlanConfigurationDialog(TArray<FInterchangeStackInfo> & PipelineStacks,TArray<UInterchangePipelineBase * > & OutPipelines,UInterchangeSourceData * SourceData,UInterchangeTranslatorBase * Translator,UInterchangeBaseNodeContainer * BaseNodeContainer,UObject * ReimportAsset,bool bSceneImport=false,bool bReimport=false)
```

Явное объявление · строки 149–149

```
149 Событие UInterchangePipelineConfigurationBase::ScriptedShowTestPlanConfigurationDialog допускает переопределение в Blueprint. Нативная точка реализации — ScriptedShowTestPlanConfigurationDialog_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1449.md#sym-1448703)

<a id="sym-1448703"></a>

## UInterchangePipelineConfigurationBase::ScriptedShowTestPlanConfigurationDialog_Implementation

Source/Runtime/Interchange/Engine/Public/InterchangePipelineConfigurationBase.h, строка 159 · function

```
EInterchangePipelineConfigurationDialogResult UInterchangePipelineConfigurationBase::ScriptedShowTestPlanConfigurationDialog_Implementation(TArray<FInterchangeStackInfo> & PipelineStacks,TArray<UInterchangePipelineBase * > & OutPipelines,UInterchangeSourceData * SourceData,UInterchangeTranslatorBase * Translator,UInterchangeBaseNodeContainer * BaseNodeContainer,UObject * ReimportAsset,bool bSceneImport=false,bool bReimport=false)
```

AST · строки 159–182

```
169 Объявляет — FPipelineConfigurationDialogParams DialogParams{ .PipelineStacks = PipelineStacks, .OutPipelines = OutPipelines, .SourceData = SourceData, .Translator = Translator, .BaseNodeContainer = BaseNodeContainer, .ReimportAsset = ReimportAsset, .bReimport = bReimport, .bSceneImport = bSceneImport, .bInvokedThroughTestPlan = true, };
181 Возвращает ShowPipelineDialog_Internal(DialogParams)
```

<a id="sym-1448704"></a>

## UInterchangePipelineConfigurationBase::ShowPipelineDialog_Internal

Source/Runtime/Interchange/Engine/Public/InterchangePipelineConfigurationBase.h, строка 200 · function

```
EInterchangePipelineConfigurationDialogResult UInterchangePipelineConfigurationBase::ShowPipelineDialog_Internal(FPipelineConfigurationDialogParams & InParams)
```

AST · строки 200–204

```
203 Возвращает EInterchangePipelineConfigurationDialogResult::Cancel
```

<a id="sym-1448705"></a>

## UInterchangeProjectSettings::PostEditChangeProperty

Source/Runtime/Interchange/Engine/Public/InterchangeProjectSettings.h, строка 218 · prototype

```
void UInterchangeProjectSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448358)

<a id="sym-1448706"></a>

## FInterchangeProjectSettingsUtils::GetImportSettings

Source/Runtime/Interchange/Engine/Public/InterchangeProjectSettings.h, строка 225 · prototype

```
const FInterchangeImportSettings & FInterchangeProjectSettingsUtils::GetImportSettings(const UInterchangeProjectSettings & InterchangeProjectSettings,const bool bIsSceneImport)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448359)

<a id="sym-1448707"></a>

## FInterchangeProjectSettingsUtils::GetMutableImportSettings

Source/Runtime/Interchange/Engine/Public/InterchangeProjectSettings.h, строка 226 · prototype

```
FInterchangeImportSettings & FInterchangeProjectSettingsUtils::GetMutableImportSettings(UInterchangeProjectSettings & InterchangeProjectSettings,const bool bIsSceneImport)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448360)

<a id="sym-1448708"></a>

## FInterchangeProjectSettingsUtils::GetDefaultImportSettings

Source/Runtime/Interchange/Engine/Public/InterchangeProjectSettings.h, строка 227 · prototype

```
const FInterchangeImportSettings & FInterchangeProjectSettingsUtils::GetDefaultImportSettings(const bool bIsSceneImport)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448361)

<a id="sym-1448709"></a>

## FInterchangeProjectSettingsUtils::GetMutableDefaultImportSettings

Source/Runtime/Interchange/Engine/Public/InterchangeProjectSettings.h, строка 228 · prototype

```
FInterchangeImportSettings & FInterchangeProjectSettingsUtils::GetMutableDefaultImportSettings(const bool bIsSceneImport)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448362)

<a id="sym-1448710"></a>

## FInterchangeProjectSettingsUtils::GetDefaultPipelineStackName

Source/Runtime/Interchange/Engine/Public/InterchangeProjectSettings.h, строка 230 · prototype

```
FName FInterchangeProjectSettingsUtils::GetDefaultPipelineStackName(const bool bIsSceneImport,const UInterchangeSourceData & SourceData)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448363)

<a id="sym-1448711"></a>

## FInterchangeProjectSettingsUtils::SetDefaultPipelineStackName

Source/Runtime/Interchange/Engine/Public/InterchangeProjectSettings.h, строка 231 · prototype

```
void FInterchangeProjectSettingsUtils::SetDefaultPipelineStackName(const bool bIsSceneImport,const UInterchangeSourceData & SourceData,const FName StackName)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448364)

<a id="sym-1448712"></a>

## FInterchangeProjectSettingsUtils::ShouldShowPipelineStacksConfigurationDialog

Source/Runtime/Interchange/Engine/Public/InterchangeProjectSettings.h, строка 233 · prototype

```
bool FInterchangeProjectSettingsUtils::ShouldShowPipelineStacksConfigurationDialog(const bool bIsSceneImport,const bool bReImport,const UInterchangeSourceData & SourceData)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448365)

<a id="sym-1448713"></a>

## FInterchangeProjectSettingsUtils::GetUsedGroup

Source/Runtime/Interchange/Engine/Public/InterchangeProjectSettings.h, строка 235 · prototype

```
const FInterchangeGroup & FInterchangeProjectSettingsUtils::GetUsedGroup(FInterchangeGroup::EUsedGroupStatus & UsedGroupStatus)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448368)

<a id="sym-1448714"></a>

## FInterchangeProjectSettingsUtils::GetGroupNames

Source/Runtime/Interchange/Engine/Public/InterchangeProjectSettings.h, строка 237 · prototype

```
TArray<FName> FInterchangeProjectSettingsUtils::GetGroupNames()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448369)

<a id="sym-1448715"></a>

## UInterchangeProjectSettingsScript::GetPipelineArrayFromPipelineStack

Source/Runtime/Interchange/Engine/Public/InterchangeProjectSettings.h, строка 251 · prototype

```
UE_API TArray<UInterchangePipelineBase * > UInterchangeProjectSettingsScript::GetPipelineArrayFromPipelineStack(const FInterchangePipelineStack & InterchangePipelineStack)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448370)

Комментарий исходника

```
Pipeline stack store SoftObjectPath which are not supported in python, you can use this function to retrieve the object from FInterchangePipelineStack.

@note: It return duplicated pipeline objects
```

<a id="sym-1448716"></a>

## UInterchangeProjectSettingsScript::GetPipelineArrayFromTranslatorPipelines

Source/Runtime/Interchange/Engine/Public/InterchangeProjectSettings.h, строка 259 · prototype

```
UE_API TArray<UInterchangePipelineBase * > UInterchangeProjectSettingsScript::GetPipelineArrayFromTranslatorPipelines(const FInterchangeTranslatorPipelines & InterchangeTranslatorPipeline)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448371)

Комментарий исходника

```
Pipeline stack store SoftObjectPath which are not supported in python, you can use this function to retrieve the object from FInterchangeTranslatorPipelines.

@note: It return duplicated pipeline objects
```

<a id="sym-1448717"></a>

## UInterchangeProjectSettingsScript::GetPipelineStackFromSourceData

Source/Runtime/Interchange/Engine/Public/InterchangeProjectSettings.h, строка 267 · prototype

```
UE_API TArray<UInterchangePipelineBase * > UInterchangeProjectSettingsScript::GetPipelineStackFromSourceData(const bool bIsSceneImport,const UInterchangeSourceData * SourceData)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448372)

Комментарий исходника

```
Return the default settings pipeline stack for the specified source data.

@note: It return duplicated pipeline objects
```

<a id="sym-1448718"></a>

## UInterchangeEditorSettings::GetUsedGroupUID

Source/Runtime/Interchange/Engine/Public/InterchangeProjectSettings.h, строка 280 · function

```
const FGuid & UInterchangeEditorSettings::GetUsedGroupUID() const
```

Границы Ctags · строки 280–280

```
280 Возвращает UsedGroupUID
```

<a id="sym-1448719"></a>

## UInterchangeEditorSettings::GetUsedGroupName

Source/Runtime/Interchange/Engine/Public/InterchangeProjectSettings.h, строка 283 · function

```
const FName & UInterchangeEditorSettings::GetUsedGroupName() const
```

Границы Ctags · строки 283–283

```
283 Возвращает UsedGroupName
```

<a id="sym-1448720"></a>

## UInterchangeEditorSettings::SetUsedGroupName

Source/Runtime/Interchange/Engine/Public/InterchangeProjectSettings.h, строка 286 · prototype

```
void UInterchangeEditorSettings::SetUsedGroupName(const FName & InUsedGroupName)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448373)

<a id="sym-1448721"></a>

## UInterchangeEditorSettings::UpdateUsedGroupName

Source/Runtime/Interchange/Engine/Public/InterchangeProjectSettings.h, строка 288 · prototype

```
void UInterchangeEditorSettings::UpdateUsedGroupName()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448375)

<a id="sym-1448722"></a>

## UInterchangeEditorSettings::GetSelectableItems

Source/Runtime/Interchange/Engine/Public/InterchangeProjectSettings.h, строка 298 · prototype

```
TArray<FName> UInterchangeEditorSettings::GetSelectableItems() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448374)

<a id="sym-1448723"></a>

## UInterchangeEditorSettings::UpdateUsedGroupUIDFromGroupName

Source/Runtime/Interchange/Engine/Public/InterchangeProjectSettings.h, строка 300 · prototype

```
void UInterchangeEditorSettings::UpdateUsedGroupUIDFromGroupName()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448376)

<a id="sym-1448724"></a>

## UInterchangeEditorSettings::PostEditChangeProperty

Source/Runtime/Interchange/Engine/Public/InterchangeProjectSettings.h, строка 303 · prototype

```
void UInterchangeEditorSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448377)

<a id="sym-1448725"></a>

## UInterchangeEditorSettings::PostInitProperties

Source/Runtime/Interchange/Engine/Public/InterchangeProjectSettings.h, строка 304 · prototype

```
void UInterchangeEditorSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448378)

<a id="sym-1448726"></a>

## UInterchangePythonPipelineBase::PostEditChangeProperty

Source/Runtime/Interchange/Engine/Public/InterchangePythonPipelineBase.h, строка 23 · prototype

```
void UInterchangePythonPipelineBase::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448379)

<a id="sym-1448727"></a>

## UInterchangePythonPipelineAsset::PostLoad

Source/Runtime/Interchange/Engine/Public/InterchangePythonPipelineBase.h, строка 52 · prototype

```
void UInterchangePythonPipelineAsset::PostLoad()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448380)

<a id="sym-1448728"></a>

## UInterchangePythonPipelineAsset::PostEditChangeProperty

Source/Runtime/Interchange/Engine/Public/InterchangePythonPipelineBase.h, строка 54 · prototype

```
void UInterchangePythonPipelineAsset::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448381)

<a id="sym-1448729"></a>

## UInterchangePythonPipelineAsset::GeneratePipeline

Source/Runtime/Interchange/Engine/Public/InterchangePythonPipelineBase.h, строка 57 · prototype

```
void UInterchangePythonPipelineAsset::GeneratePipeline()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448382)

<a id="sym-1448730"></a>

## UInterchangePythonPipelineAsset::SetupFromPipeline

Source/Runtime/Interchange/Engine/Public/InterchangePythonPipelineBase.h, строка 59 · prototype

```
void UInterchangePythonPipelineAsset::SetupFromPipeline(const UInterchangePythonPipelineBase * PythonPipeline,const bool bRegeneratePipeline=true)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448383)

<a id="sym-1448731"></a>

## UInterchangeSceneImportAsset::~UInterchangeSceneImportAsset

Source/Runtime/Interchange/Engine/Public/InterchangeSceneImportAsset.h, строка 25 · prototype

```
UE_API UInterchangeSceneImportAsset::~UInterchangeSceneImportAsset()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448384)

<a id="sym-1448732"></a>

## UInterchangeSceneImportAsset::GetAssetRegistryTags

Source/Runtime/Interchange/Engine/Public/InterchangeSceneImportAsset.h, строка 39 · prototype

```
UE_API void UInterchangeSceneImportAsset::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448386)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1448733"></a>

## UInterchangeSceneImportAsset::GetAssetRegistryTags

Source/Runtime/Interchange/Engine/Public/InterchangeSceneImportAsset.h, строка 41 · prototype

```
UE_API void UInterchangeSceneImportAsset::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448385)

<a id="sym-1448734"></a>

## UInterchangeSceneImportAsset::PostLoad

Source/Runtime/Interchange/Engine/Public/InterchangeSceneImportAsset.h, строка 42 · prototype

```
UE_API void UInterchangeSceneImportAsset::PostLoad()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448387)

<a id="sym-1448735"></a>

## UInterchangeSceneImportAsset::AddAssetUserData

Source/Runtime/Interchange/Engine/Public/InterchangeSceneImportAsset.h, строка 46 · prototype

```
UE_API void UInterchangeSceneImportAsset::AddAssetUserData(UAssetUserData * InUserData)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448391)

Комментарий исходника

```
~ Begin IInterface_AssetUserData Interface
```

<a id="sym-1448736"></a>

## UInterchangeSceneImportAsset::RemoveUserDataOfClass

Source/Runtime/Interchange/Engine/Public/InterchangeSceneImportAsset.h, строка 47 · prototype

```
UE_API void UInterchangeSceneImportAsset::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448393)

<a id="sym-1448737"></a>

## UInterchangeSceneImportAsset::GetAssetUserDataOfClass

Source/Runtime/Interchange/Engine/Public/InterchangeSceneImportAsset.h, строка 48 · prototype

```
UE_API UAssetUserData * UInterchangeSceneImportAsset::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448392)

<a id="sym-1448738"></a>

## UInterchangeSceneImportAsset::GetAssetUserDataArray

Source/Runtime/Interchange/Engine/Public/InterchangeSceneImportAsset.h, строка 49 · prototype

```
UE_API const TArray<UAssetUserData * > * UInterchangeSceneImportAsset::GetAssetUserDataArray() const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448394)

<a id="sym-1448739"></a>

## UInterchangeSceneImportAsset::RegisterWorldRenameCallbacks

Source/Runtime/Interchange/Engine/Public/InterchangeSceneImportAsset.h, строка 53 · prototype

```
UE_API void UInterchangeSceneImportAsset::RegisterWorldRenameCallbacks()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448388)

<a id="sym-1448740"></a>

## UInterchangeSceneImportAsset::UpdateSceneObjects

Source/Runtime/Interchange/Engine/Public/InterchangeSceneImportAsset.h, строка 57 · prototype

```
UE_API void UInterchangeSceneImportAsset::UpdateSceneObjects()
```

[Разбор связанной реализации](symbols-1449.md#sym-1448395)

Комментарий исходника

```
Updates the SceneObjects cache based on the node container stored in AssetImportData
```

<a id="sym-1448741"></a>

## UInterchangeSceneImportAsset::GetSceneObject

Source/Runtime/Interchange/Engine/Public/InterchangeSceneImportAsset.h, строка 67 · prototype

```
UE_API UObject * UInterchangeSceneImportAsset::GetSceneObject(const FString & PackageName,const FString & AssetName,const FString & SubPathString=FString ()) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448397)

Комментарий исходника

```
Returns the UObject which asset path is '//PackageName.AssetName[:SubPathString]'.
Returns nullptr if the asset which path is '//PackageName.AssetName[:SubPathString]' was not part of
the level import cached in this UInterchangeSceneImportAsset.
@param PackageName: Package path of the actual object to reimport
@param AssetName: Asset name of the actual object to reimport
@param SubPathString: Optional subobject name
```

<a id="sym-1448742"></a>

## UInterchangeSceneImportAsset::GetFactoryNode

Source/Runtime/Interchange/Engine/Public/InterchangeSceneImportAsset.h, строка 70 · function

```
const UInterchangeFactoryBaseNode * UInterchangeSceneImportAsset::GetFactoryNode(const FString & PackageName,const FString & AssetName,const FString & SubPathString=FString ()) const
```

Возвращает результат GetFactoryNodeFromPath с аргументами PackageName, AssetName, SubPathString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает GetFactoryNodeFromPath(PackageName, AssetName, SubPathString)
```

<a id="sym-1448743"></a>

## UInterchangeSceneImportAsset::GetFactoryNode

Source/Runtime/Interchange/Engine/Public/InterchangeSceneImportAsset.h, строка 76 · function

```
const UInterchangeFactoryBaseNode * UInterchangeSceneImportAsset::GetFactoryNode(const FSoftObjectPath & ObjectPath) const
```

Возвращает результат GetFactoryNodeFromPath с аргументами ObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает GetFactoryNodeFromPath(ObjectPath)
```

<a id="sym-1448744"></a>

## UInterchangeSceneImportAsset::GetFactoryNodeFromPath

Source/Runtime/Interchange/Engine/Public/InterchangeSceneImportAsset.h, строка 89 · prototype

```
UE_API const UInterchangeFactoryBaseNode * UInterchangeSceneImportAsset::GetFactoryNodeFromPath(const FString & PackageName,const FString & AssetName,const FString & SubPathString=FString ()) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448398)

Комментарий исходника

```
Returns the factory node associated with the asset which path is '//PackageName.AssetName[:SubPathString]'.
Returns nullptr if the asset which path is '//PackageName.AssetName[:SubPathString]' was not part of
the level import cached in this UInterchangeSceneImportAsset.
@param PackageName: Package path of the actual object to reimport
@param AssetName: Asset name of the actual object to reimport
@param SubPathString: Optional subobject name
```

<a id="sym-1448745"></a>

## UInterchangeSceneImportAsset::GetFactoryNodeFromPath

Source/Runtime/Interchange/Engine/Public/InterchangeSceneImportAsset.h, строка 91 · prototype

```
UE_API const UInterchangeFactoryBaseNode * UInterchangeSceneImportAsset::GetFactoryNodeFromPath(const FSoftObjectPath & ObjectPath) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448399)

<a id="sym-1448746"></a>

## UInterchangeSceneImportAsset::GetFactoryNodeFromUniqueID

Source/Runtime/Interchange/Engine/Public/InterchangeSceneImportAsset.h, строка 98 · prototype

```
UE_API const UInterchangeFactoryBaseNode * UInterchangeSceneImportAsset::GetFactoryNodeFromUniqueID(const FString & InNodeUniqueId) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448400)

Комментарий исходника

```
Returns the factory node associated with a Node UID.
@param InNodeUniqueId: Unique ID of the Node
@return Factory Node if available or nullptr.
```

<a id="sym-1448747"></a>

## UInterchangeSceneImportAsset::GetFactoryNodesOfClass

Source/Runtime/Interchange/Engine/Public/InterchangeSceneImportAsset.h, строка 104 · prototype

```
UE_API TArray<const UInterchangeFactoryBaseNode * > UInterchangeSceneImportAsset::GetFactoryNodesOfClass(const UClass * Class) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448401)

Комментарий исходника

```
Returns the array of factory nodes corresponding to the given class.
@param Class: Class to be looked for
```

<a id="sym-1448748"></a>

## UInterchangeSceneImportAsset::GetSceneSoftObjectPaths

Source/Runtime/Interchange/Engine/Public/InterchangeSceneImportAsset.h, строка 106 · prototype

```
UE_API void UInterchangeSceneImportAsset::GetSceneSoftObjectPaths(TArray<FSoftObjectPath> & SoftObjectPaths) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448403)

<a id="sym-1448749"></a>

## UInterchangeSceneImportAsset::ContainsObject

Source/Runtime/Interchange/Engine/Public/InterchangeSceneImportAsset.h, строка 108 · prototype

```
UE_API bool UInterchangeSceneImportAsset::ContainsObject(const FSoftObjectPath & SoftObjectPath) const
```

[Разбор связанной реализации](symbols-1449.md#sym-1448404)

<a id="sym-1448750"></a>

## UInterchangeSceneImportAsset::OnPreWorldRename

Source/Runtime/Interchange/Engine/Public/InterchangeSceneImportAsset.h, строка 114 · prototype

```
void UInterchangeSceneImportAsset::OnPreWorldRename(UWorld * World,const TCHAR * InName,UObject * NewOuter,ERenameFlags Flags,bool & bShouldFailRename)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448389)

Комментарий исходника

```
Called before a world is renamed
```

<a id="sym-1448751"></a>

## UInterchangeSceneImportAsset::OnPostWorldRename

Source/Runtime/Interchange/Engine/Public/InterchangeSceneImportAsset.h, строка 117 · prototype

```
void UInterchangeSceneImportAsset::OnPostWorldRename(UWorld * World)
```

[Разбор связанной реализации](symbols-1449.md#sym-1448390)

Комментарий исходника

```
Invoked when a world is successfully renamed. Used to track when a temporary 'Untitled' unsaved map is saved with a new name.
```

<a id="sym-1448752"></a>

## UE::JSON::Private::FJsonStringSet::Place

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 19 · function

```
UE::FSharedString UE::JSON::Private::FJsonStringSet::Place(FStringView Text)
```

AST · строки 19–26

```
21 Вызывает LLM_SCOPE_BYNAME(TEXT("EngineMisc/Json"))
22 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
23 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
24 Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
25 Возвращает Strings.FindOrAdd(Text)
```

<a id="sym-1448753"></a>

## UE::JSON::Private::FJsonStringSet::GetAllocatedSize

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 28 · function

```
SIZE_T UE::JSON::Private::FJsonStringSet::GetAllocatedSize() const
```

AST · строки 28–36

```
30 Объявляет — SIZE_T Size = Strings.GetAllocatedSize();
31 Перебор — for (const UE::FSharedString& String : Strings)
33   Обновляет Size операцией += с String.GetAllocatedSize()
35 Возвращает Size
```

<a id="sym-1448754"></a>

## UE::JSON::Private::FJsonStringSet::FCaseSensitiveStringKeyFuncs::GetKeyHash

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 38 · function

```
uint32 UE::JSON::Private::FJsonStringSet::FCaseSensitiveStringKeyFuncs::GetKeyHash(const UE::FSharedString & Key)
```

Границы Ctags · строки 38–42

```
40 Объявляет — const FXxHash64 Hash = FXxHash64::HashBuffer(*Key, Key.Len());
41 Возвращает GetTypeHash(Hash.Hash)
```

<a id="sym-1448755"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::FJsonObjectSharedStringStorage

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 45 · function

```
UE::JSON::Private::FJsonObjectSharedStringStorage::FJsonObjectSharedStringStorage(TSharedPtr<UE::JSON::Private::FJsonStringSet> StringSet)
```

AST · строки 45–48

```
46 Инициализирует — : StringSet(MoveTemp(StringSet))
47 Пустое тело функции.
```

<a id="sym-1448756"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::GetAllocatedSize

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 50 · function

```
SIZE_T UE::JSON::Private::FJsonObjectSharedStringStorage::GetAllocatedSize() const
```

AST · строки 50–66

```
52 Объявляет — SIZE_T SizeBytes = 0;
54 Обновляет SizeBytes операцией += с Values.GetAllocatedSize()
55 Перебор — for (const TPair<FStringType, TSharedPtr<FJsonValue>>& KV : Values)
57   Обновляет SizeBytes операцией += с KV.Value.IsValid() ? KV.Value->GetMemoryFootprint() : 0
60 Если (StringSet)
62   Обновляет SizeBytes операцией += с StringSet->GetAllocatedSize()
65 Возвращает SizeBytes
```

<a id="sym-1448757"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 68 · function

```
void UE::JSON::Private::FJsonObjectSharedStringStorage::SetField(FStringView FieldName,const TSharedPtr<FJsonValue> & Value)
```

AST · строки 68–71

```
70 Вызывает Values.Add(GetOrAddStringSet()->Place(FieldName), Value)
```

<a id="sym-1448758"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetNumberField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 73 · function

```
void UE::JSON::Private::FJsonObjectSharedStringStorage::SetNumberField(FStringView FieldName,double Number)
```

AST · строки 73–76

```
75 Вызывает SetField(FieldName, MakeShared<FJsonValueNumber>(Number))
```

<a id="sym-1448759"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 78 · function

```
void UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField(FStringView FieldName,const ANSICHAR * StringValue)
```

AST · строки 78–81

```
80 Вызывает SetField(FieldName, MakeShared<TJsonValueString<UTF8CHAR>>(MoveTemp(StringValue)))
```

<a id="sym-1448760"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 83 · function

```
void UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField(FStringView FieldName,const TCHAR * StringValue)
```

AST · строки 83–86

```
85 Вызывает SetField(FieldName, MakeShared<TJsonValueString<TCHAR>>(FString(StringValue)))
```

<a id="sym-1448761"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 88 · function

```
void UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField(FStringView FieldName,const UTF8CHAR * StringValue)
```

AST · строки 88–91

```
90 Вызывает SetField(FieldName, MakeShared<TJsonValueString<UTF8CHAR>>(StringValue))
```

<a id="sym-1448762"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 93 · function

```
void UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField(FStringView FieldName,FString && StringValue)
```

AST · строки 93–96

```
95 Вызывает SetField(FieldName, MakeShared<TJsonValueString<TCHAR>>(MoveTemp(StringValue)))
```

<a id="sym-1448763"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 98 · function

```
void UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField(FStringView FieldName,const FString & StringValue)
```

AST · строки 98–101

```
100 Вызывает SetField(FieldName, MakeShared<TJsonValueString<TCHAR>>(CopyTemp(StringValue)))
```

<a id="sym-1448764"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 103 · function

```
void UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField(FStringView FieldName,FUtf8String && StringValue)
```

AST · строки 103–106

```
105 Вызывает SetField(FieldName, MakeShared<TJsonValueString<UTF8CHAR>>(MoveTemp(StringValue)))
```

<a id="sym-1448765"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 108 · function

```
void UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField(FStringView FieldName,const FUtf8String & StringValue)
```

AST · строки 108–111

```
110 Вызывает SetField(FieldName, MakeShared<TJsonValueString<UTF8CHAR>>(CopyTemp(StringValue)))
```

<a id="sym-1448766"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 113 · function

```
void UE::JSON::Private::FJsonObjectSharedStringStorage::SetStringField(FStringView FieldName,const UE::FSharedString & StringValue)
```

AST · строки 113–116

```
115 Вызывает SetField(FieldName, MakeShared<TJsonValueString<TCHAR>>(FString(StringValue.ToView())))
```

<a id="sym-1448767"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetBoolField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 118 · function

```
void UE::JSON::Private::FJsonObjectSharedStringStorage::SetBoolField(FStringView FieldName,bool InValue)
```

AST · строки 118–121

```
120 Вызывает SetField(FieldName, MakeShared<FJsonValueBoolean>(InValue))
```

<a id="sym-1448768"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetArrayField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 123 · function

```
void UE::JSON::Private::FJsonObjectSharedStringStorage::SetArrayField(FStringView FieldName,TArray<TSharedPtr<FJsonValue>> && Array)
```

AST · строки 123–126

```
125 Вызывает SetField(FieldName, MakeShared<FJsonValueArray>(MoveTemp(Array)))
```

<a id="sym-1448769"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetArrayField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 128 · function

```
void UE::JSON::Private::FJsonObjectSharedStringStorage::SetArrayField(FStringView FieldName,const TArray<TSharedPtr<FJsonValue>> & Array)
```

AST · строки 128–131

```
130 Вызывает SetField(FieldName, MakeShared<FJsonValueArray>(CopyTemp(Array)))
```

<a id="sym-1448770"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetObjectField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 133 · function

```
void UE::JSON::Private::FJsonObjectSharedStringStorage::SetObjectField(FStringView FieldName,TSharedPtr<FJsonObject> && JsonObject)
```

AST · строки 133–143

```
135 Если (JsonObject.IsValid())
137   Вызывает SetField(FieldName, MakeShared<FJsonValueObject>(MoveTemp(JsonObject)))
139 Иначе
141   Вызывает SetField(FieldName, MakeShared<FJsonValueNull>())
```

<a id="sym-1448771"></a>

## UE::JSON::Private::FJsonObjectSharedStringStorage::SetObjectField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 145 · function

```
void UE::JSON::Private::FJsonObjectSharedStringStorage::SetObjectField(FStringView FieldName,const TSharedPtr<FJsonObject> & JsonObject)
```

AST · строки 145–155

```
147 Если (JsonObject.IsValid())
149   Вызывает SetField(FieldName, MakeShared<FJsonValueObject>(CopyTemp(JsonObject)))
151 Иначе
153   Вызывает SetField(FieldName, MakeShared<FJsonValueNull>())
```

<a id="sym-1448772"></a>

## FJsonObject::GetFieldUntyped

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 328 · function

```
const TSharedPtr<FJsonValue> FJsonObject::GetFieldUntyped(FStringView FieldName) const
```

AST · строки 328–336

```
330 Объявляет — const TSharedPtr<FJsonValue>* Ptr = Values.FindByHash(GetTypeHash(FieldName), FieldName);
331 Если (Ptr != nullptr)
333   Возвращает *Ptr
335 Возвращает {}
```

<a id="sym-1448773"></a>

## FJsonObject::GetField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 338 · function

```
TSharedPtr<FJsonValue> FJsonObject::GetField(FStringView FieldName,EJson JsonType) const
```

AST · строки 338–358

```
340 Объявляет — const TSharedPtr<FJsonValue>* Field = Values.FindByHash(GetTypeHash(FieldName), FieldName);
341 Если (Field != nullptr && Field->IsValid())
343   Если (JsonType == EJson::None || (*Field)->Type == JsonType)
345     Возвращает (*Field)
347   Иначе
349     Вызывает UE_LOGF(LogJson, Warning, "Field %.*ls is of the wrong type.", FieldName.Len(), FieldName.GetData())
352 Иначе
354   Вызывает UE_LOGF(LogJson, Warning, "Field %.*ls was not found.", FieldName.Len(), FieldName.GetData())
357 Возвращает MakeShared<FJsonValueNull>()
```

<a id="sym-1448774"></a>

## FJsonObject::TryGetField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 360 · function

```
TSharedPtr<FJsonValue> FJsonObject::TryGetField(FStringView FieldName) const
```

AST · строки 360–364

```
362 Объявляет — const TSharedPtr<FJsonValue>* Field = Values.FindByHash(GetTypeHash(FieldName), FieldName);
363 Возвращает (Field != nullptr && Field->IsValid()) ? *Field : TSharedPtr<FJsonValue>()
```

<a id="sym-1448775"></a>

## FJsonObject::HasField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 366 · function

```
bool FJsonObject::HasField(FStringView FieldName) const
```

AST · строки 366–375

```
368 Объявляет — const TSharedPtr<FJsonValue>* Field = Values.FindByHash(GetTypeHash(FieldName), FieldName);
369 Если (Field && Field->IsValid())
371   Возвращает true
374 Возвращает false
```

<a id="sym-1448776"></a>

## FJsonObject::HasTypedField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 377 · function

```
bool FJsonObject::HasTypedField(FStringView FieldName,EJson JsonType) const
```

AST · строки 377–386

```
379 Объявляет — const TSharedPtr<FJsonValue>* Field = Values.FindByHash(GetTypeHash(FieldName), FieldName);
380 Если (Field && Field->IsValid() && ((*Field)->Type == JsonType))
382   Возвращает true
385 Возвращает false
```

<a id="sym-1448777"></a>

## FJsonObject::RemoveField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 388 · function

```
void FJsonObject::RemoveField(FStringView FieldName)
```

AST · строки 388–391

```
390 Вызывает Values.RemoveByHash(GetTypeHash(FieldName), FieldName)
```

<a id="sym-1448778"></a>

## FJsonObject::RemoveIf

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 393 · function

```
void FJsonObject::RemoveIf(TFunctionRef<bool (const FStringType &,TSharedPtr<const FJsonValue>)> Predicate)
```

AST · строки 393–402

```
395 Цикл — for (typename TMap<FStringType, TSharedPtr<FJsonValue>>::TIterator It(Values); It; ++It)
397   Если (Predicate(It.Key(), It.Value()))
399     Вызывает It.RemoveCurrent()
```

<a id="sym-1448779"></a>

## FJsonObject::GetNumberField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 404 · function

```
double FJsonObject::GetNumberField(FStringView FieldName) const
```

AST · строки 404–407

```
406 Возвращает GetField<EJson::None>(FieldName)->AsNumber()
```

<a id="sym-1448780"></a>

## FJsonObject::GetIntegerField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 409 · function

```
int32 FJsonObject::GetIntegerField(FStringView FieldName) const
```

AST · строки 409–412

```
411 Возвращает (int32)GetNumberField(FieldName)
```

<a id="sym-1448781"></a>

## FJsonObject::TryGetNumberField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 414 · function

```
bool FJsonObject::TryGetNumberField(FStringView FieldName,float & OutNumber) const
```

AST · строки 414–418

```
416 Объявляет — TSharedPtr<FJsonValue> Field = TryGetField(FieldName);
417 Возвращает Field.IsValid() && Field->TryGetNumber(OutNumber)
```

<a id="sym-1448782"></a>

## FJsonObject::TryGetNumberField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 420 · function

```
bool FJsonObject::TryGetNumberField(FStringView FieldName,double & OutNumber) const
```

AST · строки 420–424

```
422 Объявляет — TSharedPtr<FJsonValue> Field = TryGetField(FieldName);
423 Возвращает Field.IsValid() && Field->TryGetNumber(OutNumber)
```

<a id="sym-1448783"></a>

## FJsonObject::TryGetNumberField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 426 · function

```
bool FJsonObject::TryGetNumberField(FStringView FieldName,int8 & OutNumber) const
```

AST · строки 426–430

```
428 Объявляет — TSharedPtr<FJsonValue> Field = TryGetField(FieldName);
429 Возвращает Field.IsValid() && Field->TryGetNumber(OutNumber)
```

<a id="sym-1448784"></a>

## FJsonObject::TryGetNumberField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 432 · function

```
bool FJsonObject::TryGetNumberField(FStringView FieldName,int16 & OutNumber) const
```

AST · строки 432–436

```
434 Объявляет — TSharedPtr<FJsonValue> Field = TryGetField(FieldName);
435 Возвращает Field.IsValid() && Field->TryGetNumber(OutNumber)
```

<a id="sym-1448785"></a>

## FJsonObject::TryGetNumberField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 438 · function

```
bool FJsonObject::TryGetNumberField(FStringView FieldName,int32 & OutNumber) const
```

AST · строки 438–442

```
440 Объявляет — TSharedPtr<FJsonValue> Field = TryGetField(FieldName);
441 Возвращает Field.IsValid() && Field->TryGetNumber(OutNumber)
```

<a id="sym-1448786"></a>

## FJsonObject::TryGetNumberField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 444 · function

```
bool FJsonObject::TryGetNumberField(FStringView FieldName,int64 & OutNumber) const
```

AST · строки 444–448

```
446 Объявляет — TSharedPtr<FJsonValue> Field = TryGetField(FieldName);
447 Возвращает Field.IsValid() && Field->TryGetNumber(OutNumber)
```

<a id="sym-1448787"></a>

## FJsonObject::TryGetNumberField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 450 · function

```
bool FJsonObject::TryGetNumberField(FStringView FieldName,uint8 & OutNumber) const
```

AST · строки 450–454

```
452 Объявляет — TSharedPtr<FJsonValue> Field = TryGetField(FieldName);
453 Возвращает Field.IsValid() && Field->TryGetNumber(OutNumber)
```

<a id="sym-1448788"></a>

## FJsonObject::TryGetNumberField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 456 · function

```
bool FJsonObject::TryGetNumberField(FStringView FieldName,uint16 & OutNumber) const
```

AST · строки 456–460

```
458 Объявляет — TSharedPtr<FJsonValue> Field = TryGetField(FieldName);
459 Возвращает Field.IsValid() && Field->TryGetNumber(OutNumber)
```

<a id="sym-1448789"></a>

## FJsonObject::TryGetNumberField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 462 · function

```
bool FJsonObject::TryGetNumberField(FStringView FieldName,uint32 & OutNumber) const
```

AST · строки 462–466

```
464 Объявляет — TSharedPtr<FJsonValue> Field = TryGetField(FieldName);
465 Возвращает Field.IsValid() && Field->TryGetNumber(OutNumber)
```

<a id="sym-1448790"></a>

## FJsonObject::TryGetNumberField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 468 · function

```
bool FJsonObject::TryGetNumberField(FStringView FieldName,uint64 & OutNumber) const
```

AST · строки 468–472

```
470 Объявляет — TSharedPtr<FJsonValue> Field = TryGetField(FieldName);
471 Возвращает Field.IsValid() && Field->TryGetNumber(OutNumber)
```

<a id="sym-1448791"></a>

## FJsonObject::GetStringField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 474 · function

```
FString FJsonObject::GetStringField(FStringView FieldName) const
```

AST · строки 474–477

```
476 Возвращает GetField<EJson::None>(FieldName)->AsString()
```

<a id="sym-1448792"></a>

## FJsonObject::GetUtf8StringField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 479 · function

```
FUtf8String FJsonObject::GetUtf8StringField(FStringView FieldName) const
```

AST · строки 479–482

```
481 Возвращает GetField<EJson::None>(FieldName)->AsUtf8String()
```

<a id="sym-1448793"></a>

## FJsonObject::TryGetStringField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 484 · function

```
bool FJsonObject::TryGetStringField(FStringView FieldName,FString & OutString) const
```

AST · строки 484–488

```
486 Объявляет — TSharedPtr<FJsonValue> Field = TryGetField(FieldName);
487 Возвращает Field.IsValid() && Field->TryGetString(OutString)
```

<a id="sym-1448794"></a>

## FJsonObject::TryGetStringArrayField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 490 · function

```
bool FJsonObject::TryGetStringArrayField(FStringView FieldName,TArray<FString> & OutArray) const
```

AST · строки 490–519

```
492 Объявляет — TSharedPtr<FJsonValue> Field = TryGetField(FieldName);
494 Если (!Field.IsValid())
496   Возвращает false
499 Объявляет — const TArray< TSharedPtr<FJsonValue> >* Array;
501 Если (!Field->TryGetArray(Array))
503   Возвращает false
506 Цикл — for (int Idx = 0; Idx < Array->Num(); Idx++)
508   Объявляет — FString Element;
510   Если (!(*Array)[Idx]->TryGetString(Element))
512     Возвращает false
515   Вызывает OutArray.Add(Element)
518 Возвращает true
```

<a id="sym-1448795"></a>

## FJsonObject::GetBoolField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 523 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool FJsonObject::GetBoolField(FStringView FieldName) const
```

AST · строки 523–526

```
525 Возвращает GetField<EJson::None>(FieldName)->AsBool()
```

<a id="sym-1448796"></a>

## FJsonObject::TryGetBoolField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 528 · function

```
bool FJsonObject::TryGetBoolField(FStringView FieldName,bool & OutBool) const
```

AST · строки 528–532

```
530 Объявляет — TSharedPtr<FJsonValue> Field = TryGetField(FieldName);
531 Возвращает Field.IsValid() && Field->TryGetBool(OutBool)
```

<a id="sym-1448797"></a>

## FJsonObject::GetArrayField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 534 · function

```
const TArray<TSharedPtr<FJsonValue>> & FJsonObject::GetArrayField(FStringView FieldName) const
```

Границы Ctags · строки 534–537

```
536 Возвращает GetField<EJson::Array>(FieldName)->AsArray()
```

<a id="sym-1448798"></a>

## FJsonObject::TryGetArrayField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 539 · function

```
bool FJsonObject::TryGetArrayField(FStringView FieldName,const TArray<TSharedPtr<FJsonValue>> * & OutArray) const
```

AST · строки 539–543

```
541 Объявляет — TSharedPtr<FJsonValue> Field = TryGetField(FieldName);
542 Возвращает Field.IsValid() && Field->TryGetArray(OutArray)
```

<a id="sym-1448799"></a>

## FJsonObject::GetObjectField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 545 · function

```
const TSharedPtr<FJsonObject> & FJsonObject::GetObjectField(FStringView FieldName) const
```

Границы Ctags · строки 545–548

```
547 Возвращает GetField<EJson::Object>(FieldName)->AsObject()
```

<a id="sym-1448800"></a>

## FJsonObject::TryGetObjectField

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 550 · function

```
bool FJsonObject::TryGetObjectField(FStringView FieldName,const TSharedPtr<FJsonObject> * & OutObject) const
```

AST · строки 550–554

```
552 Объявляет — TSharedPtr<FJsonValue> Field = TryGetField(FieldName);
553 Возвращает Field.IsValid() && Field->TryGetObject(OutObject)
```

<a id="sym-1448801"></a>

## FJsonObject::Duplicate

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 556 · function

```
void FJsonObject::Duplicate(const TSharedPtr<const FJsonObject> & Source,const TSharedPtr<FJsonObject> & Dest)
```

AST · строки 556–565

```
558 Если (Source && Dest)
560   Перебор — for (const TPair<FStringType, TSharedPtr<FJsonValue>>& KV : Source->Values)
562     Вызывает Dest->SetField(KV.Key, FJsonValue::Duplicate(KV.Value))
```

<a id="sym-1448802"></a>

## FJsonObject::Duplicate

Source/Runtime/Json/Private/Dom/JsonObject.cpp, строка 567 · function

```
void FJsonObject::Duplicate(const TSharedPtr<FJsonObject> & Source,TSharedPtr<FJsonObject> & Dest)
```

AST · строки 567–570

```
569 Вызывает Duplicate(ConstCastSharedPtr<const FJsonObject>(Source), Dest)
```

<a id="sym-1448803"></a>

## FJsonValue::FJsonValue

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 6 · function

```
FJsonValue::FJsonValue()
```

AST · строки 6–9

```
7 Инициализирует — : Type(EJson::None)
8 Пустое тело функции.
```

<a id="sym-1448804"></a>

## FJsonValue::~FJsonValue

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 11 · prototype

```
FJsonValue::~FJsonValue()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1448805"></a>

## FJsonValue::AsNumber

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 13 · function

```
double FJsonValue::AsNumber() const
```

AST · строки 13–23

```
15 Объявляет — double Number = 0.0;
17 Если (!TryGetNumber(Number))
19   Вызывает ErrorMessage(TEXT("Number"))
22 Возвращает Number
```

<a id="sym-1448806"></a>

## FJsonValue::AsString

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 26 · function

```
FString FJsonValue::AsString() const
```

AST · строки 26–36

```
28 Объявляет — FString String;
30 Если (!TryGetString(String))
32   Вызывает ErrorMessage(TEXT("String"))
35 Возвращает String
```

<a id="sym-1448807"></a>

## FJsonValue::AsUtf8String

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 38 · function

```
FUtf8String FJsonValue::AsUtf8String() const
```

AST · строки 38–48

```
40 Объявляет — FUtf8String String;
42 Если (!TryGetUtf8String(String))
44   Вызывает ErrorMessage(TEXT("Utf8String"))
47 Возвращает String
```

<a id="sym-1448808"></a>

## FJsonValue::AsBool

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 50 · function

```
bool FJsonValue::AsBool() const
```

AST · строки 50–60

```
52 Объявляет — bool Bool = false;
54 Если (!TryGetBool(Bool))
56   Вызывает ErrorMessage(TEXT("Boolean"))
59 Возвращает Bool
```

<a id="sym-1448809"></a>

## FJsonValue::AsArray

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 63 · function

```
const TArray<TSharedPtr<FJsonValue>> & FJsonValue::AsArray() const
```

Границы Ctags · строки 63–75

```
65 Объявляет — const TArray<TSharedPtr<FJsonValue>>* Array = nullptr;
67 Если (!TryGetArray(Array))
69   Объявляет — static const TArray<TSharedPtr<FJsonValue>> EmptyArray;
70   Записывает в Array значение &EmptyArray
71   Вызывает ErrorMessage(TEXT("Array"))
74 Возвращает *Array
```

<a id="sym-1448810"></a>

## FJsonValue::AsObject

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 78 · function

```
const TSharedPtr<FJsonObject> & FJsonValue::AsObject() const
```

Границы Ctags · строки 78–90

```
80 Объявляет — const TSharedPtr<FJsonObject>* Object = nullptr;
82 Если (!TryGetObject(Object))
84   Объявляет — static const TSharedPtr<FJsonObject> EmptyObject = MakeShared<FJsonObject>();
85   Записывает в Object значение &EmptyObject
86   Вызывает ErrorMessage(TEXT("Object"))
89 Возвращает *Object
```

<a id="sym-1448811"></a>

## TryConvertNumber

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 95 · function

```
bool TryConvertNumber(const FJsonValue & InValue,T & OutNumber)
```

AST · строки 95–107

```
97 Объявляет — double Double;
99 Если (InValue.TryGetNumber(Double) && (Double >= TNumericLimits<T>::Min()) && (Double <= static_cast<double>(TNumericLimits<T>::Max())))
101   Записывает в OutNumber значение static_cast<T>(FMath::RoundHalfFromZero(Double))
103   Возвращает true
106 Возвращает false
```

<a id="sym-1448812"></a>

## TryConvertNumber

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 113 · function

```
bool TryConvertNumber(const FJsonValue & InValue,uint64 & OutNumber)
```

AST · строки 113–123

```
115 Объявляет — double Double;
116 Если (InValue.TryGetNumber(Double) && Double >= 0.0 && Double < 18446744073709551616.0)
118   Записывает в OutNumber значение static_cast<uint64>(FMath::RoundHalfFromZero(Double))
119   Возвращает true
122 Возвращает false
```

<a id="sym-1448813"></a>

## TryConvertNumber

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 126 · function

```
bool TryConvertNumber(const FJsonValue & InValue,int64 & OutNumber)
```

AST · строки 126–136

```
128 Объявляет — double Double;
129 Если (InValue.TryGetNumber(Double) && Double >= -9223372036854775808.0 && Double < 9223372036854775808.0)
131   Записывает в OutNumber значение static_cast<int64>(FMath::RoundHalfFromZero(Double))
132   Возвращает true
135 Возвращает false
```

<a id="sym-1448814"></a>

## FJsonValue::TryGetNumber

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 139 · function

```
bool FJsonValue::TryGetNumber(double & OutNumber) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 139–142

```
141 Возвращает false
```

<a id="sym-1448815"></a>

## FJsonValue::TryGetNumber

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 144 · function

```
bool FJsonValue::TryGetNumber(float & OutNumber) const
```

AST · строки 144–155

```
146 Объявляет — double Double;
148 Если (TryGetNumber(Double))
150   Записывает в OutNumber значение static_cast<float>(Double)
151   Возвращает true
154 Возвращает false
```

<a id="sym-1448816"></a>

## FJsonValue::TryGetNumber

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 157 · function

```
bool FJsonValue::TryGetNumber(uint8 & OutNumber) const
```

Возвращает результат TryConvertNumber с аргументами *this, OutNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает TryConvertNumber(*this, OutNumber)
```

<a id="sym-1448817"></a>

## FJsonValue::TryGetNumber

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 162 · function

```
bool FJsonValue::TryGetNumber(uint16 & OutNumber) const
```

Возвращает результат TryConvertNumber с аргументами *this, OutNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает TryConvertNumber(*this, OutNumber)
```

<a id="sym-1448818"></a>

## FJsonValue::TryGetNumber

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 167 · function

```
bool FJsonValue::TryGetNumber(uint32 & OutNumber) const
```

Возвращает результат TryConvertNumber с аргументами *this, OutNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает TryConvertNumber(*this, OutNumber)
```

<a id="sym-1448819"></a>

## FJsonValue::TryGetNumber

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 172 · function

```
bool FJsonValue::TryGetNumber(uint64 & OutNumber) const
```

Возвращает результат TryConvertNumber с аргументами *this, OutNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает TryConvertNumber(*this, OutNumber)
```

<a id="sym-1448820"></a>

## FJsonValue::TryGetNumber

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 177 · function

```
bool FJsonValue::TryGetNumber(int8 & OutNumber) const
```

Возвращает результат TryConvertNumber с аргументами *this, OutNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает TryConvertNumber(*this, OutNumber)
```

<a id="sym-1448821"></a>

## FJsonValue::TryGetNumber

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 182 · function

```
bool FJsonValue::TryGetNumber(int16 & OutNumber) const
```

Возвращает результат TryConvertNumber с аргументами *this, OutNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает TryConvertNumber(*this, OutNumber)
```

<a id="sym-1448822"></a>

## FJsonValue::TryGetNumber

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 187 · function

```
bool FJsonValue::TryGetNumber(int32 & OutNumber) const
```

Возвращает результат TryConvertNumber с аргументами *this, OutNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает TryConvertNumber(*this, OutNumber)
```

<a id="sym-1448823"></a>

## FJsonValue::TryGetNumber

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 192 · function

```
bool FJsonValue::TryGetNumber(int64 & OutNumber) const
```

Возвращает результат TryConvertNumber с аргументами *this, OutNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает TryConvertNumber(*this, OutNumber)
```

<a id="sym-1448824"></a>

## FJsonValue::TryGetString

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 197 · function

```
bool FJsonValue::TryGetString(FString & OutString) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 197–200

```
199 Возвращает false
```

<a id="sym-1448825"></a>

## FJsonValue::TryGetUtf8String

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 202 · function

```
bool FJsonValue::TryGetUtf8String(FUtf8String & OutString) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 202–205

```
204 Возвращает false
```

<a id="sym-1448826"></a>

## FJsonValue::TryGetBool

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 207 · function

```
bool FJsonValue::TryGetBool(bool & OutBool) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 207–210

```
209 Возвращает false
```

<a id="sym-1448827"></a>

## FJsonValue::TryGetArray

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 212 · function

```
bool FJsonValue::TryGetArray(const TArray<TSharedPtr<FJsonValue>> * & OutArray) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 212–215

```
214 Возвращает false
```

<a id="sym-1448828"></a>

## FJsonValue::TryGetArray

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 217 · function

```
bool FJsonValue::TryGetArray(TArray<TSharedPtr<FJsonValue>> * & OutArray)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 217–220

```
219 Возвращает false
```

<a id="sym-1448829"></a>

## FJsonValue::TryGetObject

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 222 · function

```
bool FJsonValue::TryGetObject(const TSharedPtr<FJsonObject> * & Object) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 222–225

```
224 Возвращает false
```

<a id="sym-1448830"></a>

## FJsonValue::TryGetObject

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 227 · function

```
bool FJsonValue::TryGetObject(TSharedPtr<FJsonObject> * & Object)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 227–230

```
229 Возвращает false
```

<a id="sym-1448831"></a>

## FJsonValue::PreferStringRepresentation

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 232 · function

```
bool FJsonValue::PreferStringRepresentation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 232–235

```
234 Возвращает false
```

<a id="sym-1448832"></a>

## FJsonValue::GetMemoryFootprint

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 237 · function

```
SIZE_T FJsonValue::GetMemoryFootprint() const
```

Возвращает результат sizeof с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает sizeof(*this)
```

<a id="sym-1448833"></a>

## FJsonValue::CompareEqual

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 243 · function

```
bool FJsonValue::CompareEqual(const FJsonValue & Lhs,const FJsonValue & Rhs)
```

AST · строки 243–345

```
245 Если (Lhs.Type != Rhs.Type)
247   Объявляет — const bool bLhsIsSimpleVariant = Lhs.Type == EJson::Boolean || Lhs.Type == EJson::Number || Lhs.Type == EJson::String;
248   Объявляет — const bool bRhsIsSimpleVariant = Rhs.Type == EJson::Boolean || Rhs.Type == EJson::Number || Rhs.Type == EJson::String;
249   Если (bLhsIsSimpleVariant && bRhsIsSimpleVariant)
251     Возвращает UE::Json::ToSimpleJsonVariant(Lhs) == UE::Json::ToSimpleJsonVariant(Rhs)
253   Иначе
255     Возвращает false
259 Выбор ветви — switch (Lhs.Type)
261   Ветка EJson::None
262   Ветка EJson::Null
263     Возвращает true
265   Ветка EJson::String
266     Возвращает Lhs.AsString() == Rhs.AsString()
268   Ветка EJson::Number
269     Возвращает Lhs.AsNumber() == Rhs.AsNumber()
271   Ветка EJson::Boolean
272     Возвращает Lhs.AsBool() == Rhs.AsBool()
274   Ветка EJson::Array
276     Объявляет — const TArray<TSharedPtr<FJsonValue>>& LhsArray = Lhs.AsArray();
277     Объявляет — const TArray<TSharedPtr<FJsonValue>>& RhsArray = Rhs.AsArray();
279     Если (LhsArray.Num() != RhsArray.Num())
281       Возвращает false
285     Цикл — for (int32 i = 0; i < LhsArray.Num(); ++i)
287       Если (!CompareEqual(*LhsArray[i], *RhsArray[i]))
289         Возвращает false
293     Возвращает true
295   Ветка EJson::Object
297     Объявляет — const TSharedPtr<FJsonObject>& LhsObject = Lhs.AsObject();
298     Объявляет — const TSharedPtr<FJsonObject>& RhsObject = Rhs.AsObject();
300     Если (LhsObject.IsValid() != RhsObject.IsValid())
302       Возвращает false
305     Если (LhsObject.IsValid())
307       Если (LhsObject->Values.Num() != RhsObject->Values.Num())
309         Возвращает false
313       Перебор — for (const auto& It : LhsObject->Values)
315         Объявляет — const FJsonObject::FStringType& Key = It.Key;
316         Объявляет — const TSharedPtr<FJsonValue> RhsValue = RhsObject->GetFieldUntyped(Key);
317         Если (!RhsValue.IsValid())
320           Возвращает false
323         Объявляет — const TSharedPtr<FJsonValue>& LhsValue = It.Value;
325         Если (LhsValue.IsValid() != RhsValue.IsValid())
327           Возвращает false
330         Если (LhsValue.IsValid())
332           Если (!CompareEqual(*LhsValue, *RhsValue))
334             Возвращает false
340     Возвращает true
342   Ветка default
343     Возвращает false
```

<a id="sym-1448834"></a>

## DuplicateJsonArray

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 347 · function

```
void DuplicateJsonArray(const TArray<TSharedPtr<FJsonValue>> & Source,TArray<TSharedPtr<FJsonValue>> & Dest)
```

AST · строки 347–353

```
349 Перебор — for (const TSharedPtr<FJsonValue>& Value : Source)
351   Вызывает Dest.Add(FJsonValue::Duplicate(Value))
```

<a id="sym-1448835"></a>

## FJsonValue::Duplicate

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 355 · function

```
TSharedPtr<FJsonValue> FJsonValue::Duplicate(const TSharedPtr<const FJsonValue> & Src)
```

AST · строки 355–358

```
357 Возвращает Duplicate(ConstCastSharedPtr<FJsonValue>(Src))
```

<a id="sym-1448836"></a>

## FJsonValue::Duplicate

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 360 · function

```
TSharedPtr<FJsonValue> FJsonValue::Duplicate(const TSharedPtr<FJsonValue> & Src)
```

AST · строки 360–412

```
362 Выбор ветви — switch (Src->Type)
364   Ветка EJson::Boolean
366     Объявляет — bool BoolValue;
367     Если (Src->TryGetBool(BoolValue))
369       Возвращает MakeShared<FJsonValueBoolean>(BoolValue)
372   Ветка EJson::Number
374     Объявляет — double NumberValue;
375     Если (Src->TryGetNumber(NumberValue))
377       Возвращает MakeShared<FJsonValueNumber>(NumberValue)
380   Ветка EJson::String
382     Объявляет — FString StringValue;
383     Если (Src->TryGetString(StringValue))
385       Возвращает MakeShared<FJsonValueString>(StringValue)
388   Ветка EJson::Object
390     Объявляет — const TSharedPtr<FJsonObject>* ObjectValue;
391     Если (Src->TryGetObject(ObjectValue))
393       Объявляет — TSharedPtr<FJsonObject> NewObject = MakeShared<FJsonObject>();
394       Вызывает FJsonObject::Duplicate(*ObjectValue, NewObject)
395       Возвращает MakeShared<FJsonValueObject>(NewObject)
398   Ветка EJson::Array
400     Объявляет — const TArray<TSharedPtr<FJsonValue>>* ArrayValue;
401     Если (Src->TryGetArray(ArrayValue))
403       Объявляет — TArray<TSharedPtr<FJsonValue>> NewArray;
404       Вызывает DuplicateJsonArray(*ArrayValue, NewArray)
406       Возвращает MakeShared<FJsonValueArray>(NewArray)
411 Возвращает TSharedPtr<FJsonValue>()
```

<a id="sym-1448837"></a>

## FJsonValue::ErrorMessage

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 414 · function

```
void FJsonValue::ErrorMessage(const FString & InType) const
```

AST · строки 414–424

```
416 Если (IsNull())
418   Вызывает UE_LOGF(LogJson, Warning, "Json Value of type '%ls' used as a '%ls'.", *GetType(), *InType)
420 Иначе
422   Вызывает UE_LOGF(LogJson, Error, "Json Value of type '%ls' used as a '%ls'.", *GetType(), *InType)
```

<a id="sym-1448838"></a>

## FJsonValueNumber::FJsonValueNumber

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 426 · function

```
FJsonValueNumber::FJsonValueNumber(double InNumber)
```

AST · строки 426–430

```
427 Инициализирует — : Value(InNumber)
429 Записывает в Type значение EJson::Number
```

<a id="sym-1448839"></a>

## FJsonValueNumber::~FJsonValueNumber

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 432 · prototype

```
FJsonValueNumber::~FJsonValueNumber()
```

Явное объявление · строки 432–432

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1448840"></a>

## FJsonValueNumber::TryGetNumber

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 434 · function

```
bool FJsonValueNumber::TryGetNumber(double & OutNumber) const
```

AST · строки 434–438

```
436 Записывает в OutNumber значение Value
437 Возвращает true
```

<a id="sym-1448841"></a>

## FJsonValueNumber::TryGetBool

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 440 · function

```
bool FJsonValueNumber::TryGetBool(bool & OutBool) const
```

AST · строки 440–444

```
442 Записывает в OutBool значение (Value != 0.0)
443 Возвращает true
```

<a id="sym-1448842"></a>

## FJsonValueNumber::TryGetString

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 446 · function

```
bool FJsonValueNumber::TryGetString(FString & OutString) const
```

AST · строки 446–450

```
448 Записывает в OutString значение FString::SanitizeFloat(Value, 0)
449 Возвращает true
```

<a id="sym-1448843"></a>

## FJsonValueNumber::TryGetUtf8String

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 452 · function

```
bool FJsonValueNumber::TryGetUtf8String(FUtf8String & OutString) const
```

AST · строки 452–456

```
454 Записывает в OutString значение FUtf8String::SanitizeFloat(Value, 0)
455 Возвращает true
```

<a id="sym-1448844"></a>

## FJsonValueNumber::GetMemoryFootprint

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 458 · function

```
SIZE_T FJsonValueNumber::GetMemoryFootprint() const
```

Возвращает результат sizeof с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 458–461

```
460 Возвращает sizeof(*this)
```

<a id="sym-1448845"></a>

## FJsonValueNumber::GetType

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 463 · function

```
FString FJsonValueNumber::GetType() const
```

Возвращает результат TEXT с аргументами "Number". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 463–466

```
465 Возвращает TEXT("Number")
```

<a id="sym-1448846"></a>

## FJsonValueBoolean::FJsonValueBoolean

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 468 · function

```
FJsonValueBoolean::FJsonValueBoolean(bool InBool)
```

AST · строки 468–472

```
469 Инициализирует — : Value(InBool)
471 Записывает в Type значение EJson::Boolean
```

<a id="sym-1448847"></a>

## FJsonValueBoolean::~FJsonValueBoolean

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 474 · prototype

```
FJsonValueBoolean::~FJsonValueBoolean()
```

Явное объявление · строки 474–474

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1448848"></a>

## FJsonValueBoolean::TryGetNumber

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 476 · function

```
bool FJsonValueBoolean::TryGetNumber(double & OutNumber) const
```

AST · строки 476–480

```
478 Записывает в OutNumber значение Value ? 1 : 0
479 Возвращает true
```

<a id="sym-1448849"></a>

## FJsonValueBoolean::TryGetBool

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 482 · function

```
bool FJsonValueBoolean::TryGetBool(bool & OutBool) const
```

AST · строки 482–486

```
484 Записывает в OutBool значение Value
485 Возвращает true
```

<a id="sym-1448850"></a>

## FJsonValueBoolean::TryGetString

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 488 · function

```
bool FJsonValueBoolean::TryGetString(FString & OutString) const
```

AST · строки 488–492

```
490 Записывает в OutString значение Value ? TEXT("true") : TEXT("false")
491 Возвращает true
```

<a id="sym-1448851"></a>

## FJsonValueBoolean::TryGetUtf8String

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 494 · function

```
bool FJsonValueBoolean::TryGetUtf8String(FUtf8String & OutString) const
```

AST · строки 494–498

```
496 Записывает в OutString значение Value ? UTF8TEXT("true") : UTF8TEXT("false")
497 Возвращает true
```

<a id="sym-1448852"></a>

## FJsonValueBoolean::GetMemoryFootprint

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 500 · function

```
SIZE_T FJsonValueBoolean::GetMemoryFootprint() const
```

Возвращает результат sizeof с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 500–503

```
502 Возвращает sizeof(*this)
```

<a id="sym-1448853"></a>

## FJsonValueBoolean::GetType

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 505 · function

```
FString FJsonValueBoolean::GetType() const
```

Возвращает результат TEXT с аргументами "Boolean". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 505–508

```
507 Возвращает TEXT("Boolean")
```

<a id="sym-1448854"></a>

## FJsonValueArray::FJsonValueArray

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 510 · function

```
FJsonValueArray::FJsonValueArray(const TArray<TSharedPtr<FJsonValue>> & InArray)
```

AST · строки 510–514

```
511 Инициализирует — : Value(InArray)
513 Записывает в Type значение EJson::Array
```

<a id="sym-1448855"></a>

## FJsonValueArray::FJsonValueArray

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 516 · function

```
FJsonValueArray::FJsonValueArray(TArray<TSharedPtr<FJsonValue>> && InArray)
```

AST · строки 516–520

```
517 Инициализирует — : Value(MoveTemp(InArray))
519 Записывает в Type значение EJson::Array
```

<a id="sym-1448856"></a>

## FJsonValueArray::~FJsonValueArray

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 522 · prototype

```
FJsonValueArray::~FJsonValueArray()
```

Явное объявление · строки 522–522

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1448857"></a>

## FJsonValueArray::TryGetArray

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 524 · function

```
bool FJsonValueArray::TryGetArray(const TArray<TSharedPtr<FJsonValue>> * & OutArray) const
```

AST · строки 524–528

```
526 Записывает в OutArray значение &Value
527 Возвращает true
```

<a id="sym-1448858"></a>

## FJsonValueArray::TryGetArray

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 530 · function

```
bool FJsonValueArray::TryGetArray(TArray<TSharedPtr<FJsonValue>> * & OutArray)
```

AST · строки 530–534

```
532 Записывает в OutArray значение &Value
533 Возвращает true
```

<a id="sym-1448859"></a>

## FJsonValueArray::GetMemoryFootprint

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 536 · function

```
SIZE_T FJsonValueArray::GetMemoryFootprint() const
```

AST · строки 536–539

```
538 Возвращает sizeof(*this) + GetAllocatedSize()
```

<a id="sym-1448860"></a>

## FJsonValueArray::GetAllocatedSize

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 541 · function

```
SIZE_T FJsonValueArray::GetAllocatedSize() const
```

AST · строки 541–550

```
543 Объявляет — SIZE_T SizeBytes = 0;
544 Обновляет SizeBytes операцией += с Value.GetAllocatedSize()
545 Перебор — for (const TSharedPtr<FJsonValue>& Element : Value)
547   Обновляет SizeBytes операцией += с Element.IsValid() ? Element->GetMemoryFootprint() : 0
549 Возвращает SizeBytes
```

<a id="sym-1448861"></a>

## FJsonValueArray::GetType

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 552 · function

```
FString FJsonValueArray::GetType() const
```

Возвращает результат TEXT с аргументами "Array". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 552–555

```
554 Возвращает TEXT("Array")
```

<a id="sym-1448862"></a>

## FJsonValueObject::FJsonValueObject

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 557 · function

```
FJsonValueObject::FJsonValueObject(TSharedPtr<FJsonObject> InObject)
```

AST · строки 557–561

```
558 Инициализирует — : Value(MoveTemp(InObject))
560 Записывает в Type значение EJson::Object
```

<a id="sym-1448863"></a>

## FJsonValueObject::~FJsonValueObject

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 563 · prototype

```
FJsonValueObject::~FJsonValueObject()
```

Явное объявление · строки 563–563

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1448864"></a>

## FJsonValueObject::TryGetObject

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 565 · function

```
bool FJsonValueObject::TryGetObject(const TSharedPtr<FJsonObject> * & OutObject) const
```

AST · строки 565–569

```
567 Записывает в OutObject значение &Value
568 Возвращает true
```

<a id="sym-1448865"></a>

## FJsonValueObject::TryGetObject

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 571 · function

```
bool FJsonValueObject::TryGetObject(TSharedPtr<FJsonObject> * & OutObject)
```

AST · строки 571–575

```
573 Записывает в OutObject значение &Value
574 Возвращает true
```

<a id="sym-1448866"></a>

## FJsonValueObject::GetMemoryFootprint

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 577 · function

```
SIZE_T FJsonValueObject::GetMemoryFootprint() const
```

AST · строки 577–580

```
579 Возвращает sizeof(*this) + GetAllocatedSize()
```

<a id="sym-1448867"></a>

## FJsonValueObject::GetAllocatedSize

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 582 · function

```
SIZE_T FJsonValueObject::GetAllocatedSize() const
```

AST · строки 582–585

```
584 Возвращает Value.IsValid() ? Value->GetMemoryFootprint() : 0
```

<a id="sym-1448868"></a>

## FJsonValueObject::GetType

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 587 · function

```
FString FJsonValueObject::GetType() const
```

Возвращает результат TEXT с аргументами "Object". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 587–590

```
589 Возвращает TEXT("Object")
```

<a id="sym-1448869"></a>

## FJsonValueNull::FJsonValueNull

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 592 · function

```
FJsonValueNull::FJsonValueNull()
```

Выполняет присваивание Type из EJson::Null. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 592–595

```
594 Записывает в Type значение EJson::Null
```

<a id="sym-1448870"></a>

## FJsonValueNull::~FJsonValueNull

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 597 · prototype

```
FJsonValueNull::~FJsonValueNull()
```

Явное объявление · строки 597–597

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1448871"></a>

## FJsonValueNull::GetMemoryFootprint

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 599 · function

```
SIZE_T FJsonValueNull::GetMemoryFootprint() const
```

Возвращает результат sizeof с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 599–602

```
601 Возвращает sizeof(*this)
```

<a id="sym-1448872"></a>

## FJsonValueNull::GetType

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 604 · function

```
FString FJsonValueNull::GetType() const
```

Возвращает результат TEXT с аргументами "Null". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 604–607

```
606 Возвращает TEXT("Null")
```

<a id="sym-1448873"></a>

## UE::Json::ToSimpleJsonVariant

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 611 · function

```
JsonSimpleValueVariant UE::Json::ToSimpleJsonVariant(const FJsonValue & InJsonValue)
```

AST · строки 611–636

```
613 Если (!InJsonValue.PreferStringRepresentation())
615   Если (InJsonValue.Type == EJson::Boolean)
617     Возвращает JsonSimpleValueVariant(TInPlaceType<bool>(), InJsonValue.AsBool())
619   Иначе
619     Если (InJsonValue.Type == EJson::Number)
621       Объявляет — const double JsonNumber_v = InJsonValue.AsNumber();
624       Если (FString::SanitizeFloat(JsonNumber_v, 0).Contains(TEXT(".")))
626         Возвращает ToSimpleJsonVariant(JsonNumber_v)
628       Иначе
630         Возвращает ToSimpleJsonVariant(FMath::RoundToInt64(JsonNumber_v))
635 Возвращает JsonSimpleValueVariant(TInPlaceType<FString>(), InJsonValue.AsString())
```

<a id="sym-1448874"></a>

## operator ==

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 639 · function

```
bool operator ==(const JsonNumberValueVariants & Lhs,const FString & Rhs)
```

AST · строки 639–653

```
641 Возвращает Rhs.IsNumeric() && ::Visit([Rhs](const auto& StoredNumber) { using StoredNumberType = std::decay_t<decltype(StoredNumber)>; if constexpr (std::is_same_v<StoredNumberType, float> || std::is_same_v<StoredNumberType, double>) { return FString::SanitizeFloat(StoredNumber, 0) == Rhs; } else { return StoredNumber == FCString::Atoi64(*Rhs); } }, Lhs)
```

<a id="sym-1448875"></a>

## operator ==::__anon580af0820102

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 642 · function

```
operator ==::__anon580af0820102(const auto& StoredNumber)
```

Лямбда AST · строки 642–652

```
641 Захват лямбды — [Rhs]
643 Операция — using StoredNumberType = std::decay_t<decltype(StoredNumber)>;
644 Если (std::is_same_v<StoredNumberType, float> || std::is_same_v<StoredNumberType, double>)
646   Возвращает FString::SanitizeFloat(StoredNumber, 0) == Rhs
648 Иначе
650   Возвращает StoredNumber == FCString::Atoi64(*Rhs)
```

<a id="sym-1448876"></a>

## ToString

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 656 · function

```
FString ToString(const JsonNumberValueVariants & InNumberVariant)
```

AST · строки 656–670

```
658 Возвращает ::Visit([](auto& StoredNumber) { using StoredNumberType = std::decay_t<decltype(StoredNumber)>; if constexpr (std::is_same_v<StoredNumberType, float> || std::is_same_v<StoredNumberType, double>) { return FString::SanitizeFloat(StoredNumber, 0); } else { return FString::Printf(TEXT("%lld"), static_cast<int64>(StoredNumber)); } }, InNumberVariant)
```

<a id="sym-1448877"></a>

## ToString::__anon580af0820202

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 659 · function

```
ToString::__anon580af0820202(auto& StoredNumber)
```

Лямбда AST · строки 659–669

```
658 Захват лямбды — []
660 Операция — using StoredNumberType = std::decay_t<decltype(StoredNumber)>;
661 Если (std::is_same_v<StoredNumberType, float> || std::is_same_v<StoredNumberType, double>)
663   Возвращает FString::SanitizeFloat(StoredNumber, 0)
665 Иначе
667   Возвращает FString::Printf(TEXT("%lld"), static_cast<int64>(StoredNumber))
```

<a id="sym-1448878"></a>

## operator ==

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 672 · function

```
bool operator ==(const JsonNumberValueVariants & Lhs,const JsonNumberValueVariants & Rhs)
```

AST · строки 672–692

```
674 Объявляет — const bool bLhsIsFloat = Lhs.IsType<float>() || Lhs.IsType<double>();
675 Объявляет — const bool bRhsIsFloat = Rhs.IsType<float>() || Rhs.IsType<double>();
676 Если (bLhsIsFloat || bRhsIsFloat)
678   Возвращает ToString(Lhs) == ToString(Rhs)
680 Иначе
682   Объявляет — auto CastToInt64Functor = [](auto& StoredNumber) { return static_cast<int64>(StoredNumber); };
687   Объявляет — const int64 LhsValue = ::Visit(CastToInt64Functor, Lhs);
688   Объявляет — const int64 RhsValue = ::Visit(CastToInt64Functor, Rhs);
690   Возвращает LhsValue == RhsValue
```

<a id="sym-1448879"></a>

## operator ==::__anon580af0820302

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 683 · function

```
operator ==::__anon580af0820302(auto& StoredNumber)
```

Лямбда AST · строки 683–685

```
682 Захват лямбды — []
684 Возвращает static_cast<int64>(StoredNumber)
```

<a id="sym-1448880"></a>

## operator ==

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 695 · function

```
bool operator ==(const JsonSimpleValueVariant & Lhs,const JsonSimpleValueVariant & Rhs)
```

AST · строки 695–782

```
697 Если (Lhs.IsType<bool>())
699   Если (Rhs.IsType<bool>())
701     Возвращает Lhs.Get<bool>() == Rhs.Get<bool>()
703   Иначе
703     Если (Rhs.IsType<FString>())
705       Если (Lhs.Get<bool>())
707         Возвращает Rhs.Get<FString>().Equals(TEXT("true"), ESearchCase::IgnoreCase) || Rhs.Get<FString>().Equals(TEXT("1"), ESearchCase::IgnoreCase)
710       Иначе
712         Возвращает Rhs.Get<FString>().Equals(TEXT("false"), ESearchCase::IgnoreCase) || Rhs.Get<FString>().Equals(TEXT("0"), ESearchCase::IgnoreCase)
716     Иначе
718       Возвращает ::Visit([&Lhs](const auto& RhsStoredNumber) { using RhsStoredNumberType = std::decay_t<decltype(RhsStoredNumber)>; if constexpr (std::is_same_v<RhsStoredNumberType, float> || std::is_same_v<RhsStoredNumberType, double>) { if (!FString::SanitizeFloat(RhsStoredNumber, 0).Contains(TEXT("."))) { const int64 RhsStoredNumberAsInt = FMath::RoundToInt64(RhsStoredNumber); if (Lhs.Get<bool>()) { return RhsStoredNumberAsInt == 1; } else { return RhsStoredNumberAsInt == 0; } } else { return false; } } else { if (Lhs.Get<bool>()) { return RhsStoredNumber == 1; } else { return RhsStoredNumber == 0; } } }, Rhs.Get<JsonNumberValueVariants>())
754 Иначе
754   Если (Lhs.IsType<JsonNumberValueVariants>())
756     Если (Rhs.IsType<JsonNumberValueVariants>())
758       Возвращает Lhs.Get<JsonNumberValueVariants>() == Rhs.Get<JsonNumberValueVariants>()
760     Иначе
763       Возвращает Rhs == Lhs
766   Иначе
768     Если (Rhs.IsType<FString>())
770       Возвращает Lhs.Get<FString>().Equals(Rhs.Get<FString>(), ESearchCase::CaseSensitive)
772     Иначе
772       Если (Rhs.IsType<bool>())
775         Возвращает Rhs == Lhs
777       Иначе
779         Возвращает Lhs.Get<FString>() == Rhs.Get<JsonNumberValueVariants>()
```

<a id="sym-1448881"></a>

## operator ==::__anon580af0820402

Source/Runtime/Json/Private/Dom/JsonValue.cpp, строка 719 · function

```
operator ==::__anon580af0820402(const auto& RhsStoredNumber)
```

Лямбда AST · строки 719–751

```
718 Захват лямбды — [&Lhs]
720 Операция — using RhsStoredNumberType = std::decay_t<decltype(RhsStoredNumber)>;
721 Если (std::is_same_v<RhsStoredNumberType, float> || std::is_same_v<RhsStoredNumberType, double>)
723   Если (!FString::SanitizeFloat(RhsStoredNumber, 0).Contains(TEXT(".")))
725     Объявляет — const int64 RhsStoredNumberAsInt = FMath::RoundToInt64(RhsStoredNumber);
726     Если (Lhs.Get<bool>())
728       Возвращает RhsStoredNumberAsInt == 1
730     Иначе
732       Возвращает RhsStoredNumberAsInt == 0
735   Иначе
737     Возвращает false
740 Иначе
742   Если (Lhs.Get<bool>())
744     Возвращает RhsStoredNumber == 1
746   Иначе
748     Возвращает RhsStoredNumber == 0
```

<a id="sym-1448882"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Json/Private/JsonModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogJson)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1448883"></a>

## FJsonModule::StartupModule

Source/Runtime/Json/Private/JsonModule.cpp, строка 22 · function

```
void FJsonModule::StartupModule()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1448884"></a>

## FJsonModule::ShutdownModule

Source/Runtime/Json/Private/JsonModule.cpp, строка 23 · function

```
void FJsonModule::ShutdownModule()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1448885"></a>

## FJsonModule::SupportsDynamicReloading

Source/Runtime/Json/Private/JsonModule.cpp, строка 25 · function

```
bool FJsonModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–28

```
27 Возвращает false
```

<a id="sym-1448886"></a>

## IMPLEMENT_MODULE

Source/Runtime/Json/Private/JsonModule.cpp, строка 32 · prototype

```
IMPLEMENT_MODULE(FJsonModule,Json)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1448887"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Json/Private/JsonUtils/JsonConversion.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogJsonConversion,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1448888"></a>

## UE::Json::Private::ConvertToRapidJsonValueInternal

Source/Runtime/Json/Private/JsonUtils/JsonConversion.cpp, строка 17 · function

```
TOptional<FValue> UE::Json::Private::ConvertToRapidJsonValueInternal(const FJsonValue & SrcValue,FDocument::AllocatorType & Allocator)
```

AST · строки 17–125

```
19 Выбор ветви — switch (SrcValue.Type)
21   Ветка EJson::None
22     Возвращает {}
24   Ветка EJson::Null
25     Возвращает {FValue(rapidjson::kNullType)}
27   Ветка EJson::String
29     Объявляет — FString SrcString;
31     Если (ensure(SrcValue.TryGetString(SrcString)))
33       Объявляет — FValue Result(rapidjson::kStringType);
34       Вызывает Result.SetString(*SrcString, Allocator)
36       Возвращает {MoveTemp(Result)}
39     Возвращает {}
41   Ветка EJson::Number
46     Объявляет — double SrcNumber = 0.0;
47     Если (ensure(SrcValue.TryGetNumber(SrcNumber)))
49       Объявляет — FValue Result(rapidjson::kNumberType);
50       Вызывает Result.SetDouble(SrcNumber)
52       Возвращает {MoveTemp(Result)}
55     Возвращает {}
57   Ветка EJson::Boolean
59     Объявляет — bool SrcBool = false;
60     Если (ensure(SrcValue.TryGetBool(SrcBool)))
62       Возвращает {FValue(SrcBool)}
65     Возвращает {}
67   Ветка EJson::Array
69     Объявляет — const TArray<TSharedPtr<FJsonValue>>* SrcArray = nullptr;
71     Если (SrcValue.TryGetArray(SrcArray))
73       Объявляет — FValue DstArray(rapidjson::kArrayType);
75       Перебор — for (const TSharedPtr<FJsonValue>& SrcArrayValue : *SrcArray)
77         Объявляет — TOptional<FValue> DstArrayValue = ConvertToRapidJsonValueInternal(*SrcArrayValue, Allocator);
78         Если (DstArrayValue.IsSet())
80           Вызывает DstArray.PushBack(MoveTemp(*DstArrayValue), Allocator)
82         Иначе
85           Возвращает {}
89       Возвращает {MoveTemp(DstArray)}
92     Возвращает {}
94   Ветка EJson::Object
96     Объявляет — const TSharedPtr<FJsonObject>* SrcObject = nullptr;
97     Если (SrcValue.TryGetObject(SrcObject))
99       Объявляет — FValue DstObject(rapidjson::kObjectType);
101       Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& Member : (*SrcObject)->Values)
103         Объявляет — TOptional<FValue> DstMember = ConvertToRapidJsonValueInternal(*Member.Value, Allocator);
104         Если (DstMember.IsSet())
106           Объявляет — FValue KeyType(rapidjson::kStringType);
107           Вызывает KeyType.SetString(*Member.Key, Allocator)
108           Вызывает DstObject.AddMember(MoveTemp(KeyType), MoveTemp(*DstMember), Allocator)
110         Иначе
113           Возвращает {}
117       Возвращает {MoveTemp(DstObject)}
120     Возвращает {}
123 Вызывает UE_LOGF(LogJsonConversion, Error, "UE::Json::Private::ConvertToRapidJsonValueInternal Unable to convert unknown default Json type %d", int32{EnumToUnderlyingType(SrcValue.Type)})
124 Возвращает {}
```

<a id="sym-1448889"></a>

## UE::Json::ConvertRapidJsonToSharedJsonValue

Source/Runtime/Json/Private/JsonUtils/JsonConversion.cpp, строка 128 · function

```
TSharedPtr<FJsonValue> UE::Json::ConvertRapidJsonToSharedJsonValue(const FValue & Value)
```

AST · строки 128–194

```
130 Выбор ветви — switch (Value.GetType())
132   Ветка rapidjson::kNullType
133     Возвращает MakeShared<FJsonValueNull>()
135   Ветка rapidjson::kFalseType
136     Возвращает MakeShared<FJsonValueBoolean>(false)
138   Ветка rapidjson::kTrueType
139     Возвращает MakeShared<FJsonValueBoolean>(true)
141   Ветка rapidjson::kObjectType
143     Объявляет — TSharedPtr<FJsonObject> DstObject = MakeShared<FJsonObject>();
145     Объявляет — FConstObject SrcObject = Value.GetObject();
146     Цикл — for (FValue::ConstMemberIterator It = SrcObject.MemberBegin(); It != SrcObject.MemberEnd(); ++It)
148       Объявляет — TSharedPtr<FJsonValue> ChildValue = ConvertRapidJsonToSharedJsonValue(It->value);
149       Если (ChildValue.IsValid())
151         Вызывает DstObject->SetField(It->name.GetString(), MoveTemp(ChildValue))
155     Возвращает MakeShared<FJsonValueObject>(MoveTemp(DstObject))
158   Ветка rapidjson::kArrayType
160     Объявляет — TArray<TSharedPtr<FJsonValue>> DstArray;
162     Перебор — for (const FValue& SrcValue : Value.GetArray())
164       Объявляет — TSharedPtr<FJsonValue> DstValue = ConvertRapidJsonToSharedJsonValue(SrcValue);
165       Если (DstValue.IsValid())
167         Вызывает DstArray.Add(MoveTemp(DstValue))
171     Возвращает MakeShared<FJsonValueArray>(MoveTemp(DstArray))
174   Ветка rapidjson::kStringType
175     Возвращает MakeShared<FJsonValueString>(Value.GetString())
177   Ветка rapidjson::kNumberType
178     Если (Value.IsDouble())
180       Возвращает MakeShared<FJsonValueNumber>(Value.GetDouble())
182     Иначе
182       Если (Value.IsInt64())
184         Возвращает MakeShared<FJsonValueNumber>(static_cast<double>(Value.GetInt64()))
186       Иначе
186         Если (Value.IsUint64())
188           Возвращает MakeShared<FJsonValueNumber>(static_cast<double>(Value.GetUint64()))
192 Вызывает UE_LOGF(LogJsonConversion, Warning, "UE::Json::ConvertRapidJsonToSharedJsonValue Unhandled value type %d", int32(Value.GetType()))
193 Возвращает {}
```

<a id="sym-1448890"></a>

## UE::Json::ConvertRapidJsonToSharedJsonObject

Source/Runtime/Json/Private/JsonUtils/JsonConversion.cpp, строка 196 · function

```
TSharedPtr<FJsonObject> UE::Json::ConvertRapidJsonToSharedJsonObject(FConstObject Object)
```

AST · строки 196–206

```
198 Объявляет — TSharedPtr<FJsonValue> ResultValue = ConvertRapidJsonToSharedJsonValue(Object);
199 Если (!ResultValue.IsValid() || ResultValue->Type != EJson::Object)
201   Вызывает UE_LOGF(LogJsonConversion, Error, "UE::Json::ConvertRapidJsonToSharedJsonObject unable to convert JSON object")
202   Возвращает {}
205 Возвращает ResultValue->AsObject()
```

<a id="sym-1448891"></a>

## UE::Json::ConvertSharedJsonToRapidJsonDocument

Source/Runtime/Json/Private/JsonUtils/JsonConversion.cpp, строка 208 · function

```
TOptional<FDocument> UE::Json::ConvertSharedJsonToRapidJsonDocument(const FJsonObject & SrcObject)
```

AST · строки 208–227

```
210 Объявляет — FDocument DstDocument;
211 Вызывает DstDocument.SetObject()
212 Объявляет — FDocument::AllocatorType& Allocator = DstDocument.GetAllocator();
214 Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& SrcField : SrcObject.Values)
216   Объявляет — TOptional<FValue> DstMember = Private::ConvertToRapidJsonValueInternal(*SrcField.Value, Allocator);
217   Если (DstMember.IsSet())
219     Объявляет — FValue KeyType(rapidjson::kStringType);
220     Вызывает KeyType.SetString(*SrcField.Key, Allocator)
222     Вызывает DstDocument.AddMember(MoveTemp(KeyType), MoveTemp(*DstMember), Allocator)
226 Возвращает MoveTemp(DstDocument)
```

<a id="sym-1448892"></a>

## UE::Json::FJsonPointer::FJsonPointer

Source/Runtime/Json/Private/JsonUtils/JsonPointer.cpp, строка 18 · function

```
UE::Json::FJsonPointer::FJsonPointer(FStringView InPath)
```

AST · строки 18–21

```
20 Вызывает ParsePath(FString(InPath))
```

<a id="sym-1448893"></a>

## UE::Json::FJsonPointer::FJsonPointer

Source/Runtime/Json/Private/JsonUtils/JsonPointer.cpp, строка 23 · function

```
UE::Json::FJsonPointer::FJsonPointer(const FJsonPointer & Other)
```

AST · строки 23–26

```
24 Инициализирует — : PathParts(Other.PathParts)
25 Пустое тело функции.
```

<a id="sym-1448894"></a>

## UE::Json::FJsonPointer::FJsonPointer

Source/Runtime/Json/Private/JsonUtils/JsonPointer.cpp, строка 28 · function

```
UE::Json::FJsonPointer::FJsonPointer(FJsonPointer && Other)
```

AST · строки 28–31

```
29 Инициализирует — : PathParts(MoveTemp(Other.PathParts))
30 Пустое тело функции.
```

<a id="sym-1448895"></a>

## UE::Json::FindPartInJsonValue

Source/Runtime/Json/Private/JsonUtils/JsonPointer.cpp, строка 33 · function

```
TSharedPtr<FJsonValue> UE::Json::FindPartInJsonValue(const TSharedPtr<FJsonValue> & Value,const FString & PathPart)
```

AST · строки 33–73

```
35 Объявляет — TSharedPtr<FJsonValue> NextValue = Value;
37 Объявляет — TArray<TSharedPtr<FJsonValue>>* ArrayPtr = nullptr;
38 Если (NextValue->TryGetArray(ArrayPtr))
40   Если (!PathPart.IsNumeric())
43     Вызывает UE_LOGF(LogJson, Warning, "FJsonPointer::TryGet: JsonValue was an array and expected a numeric part but was a string.")
44     Возвращает nullptr
47   Объявляет — const int32 PartAsIndex = FCString::Atoi(*PathPart);
48   Если (!ArrayPtr->IsValidIndex(PartAsIndex))
51     Вызывает UE_LOGF(LogJson, Warning, "FJsonPointer::TryGet: Array index %d for array is out of range.", PartAsIndex)
52     Возвращает nullptr
55   Записывает в NextValue значение (*ArrayPtr)[PartAsIndex]
57 Иначе
59   Объявляет — const TSharedPtr<FJsonObject>* ObjectPtr;
60   Если (NextValue->TryGetObject(ObjectPtr))
62     Записывает в NextValue значение (*ObjectPtr)->GetFieldUntyped(PathPart)
63     Если (!NextValue.IsValid())
66       Вызывает UE_LOGF(LogJson, Warning, "FJsonPointer::TryGet: Field \"%ls\" not found.", *PathPart)
67       Возвращает {}
72 Возвращает NextValue
```

<a id="sym-1448896"></a>

## UE::Json::FJsonPointer::TryGet

Source/Runtime/Json/Private/JsonUtils/JsonPointer.cpp, строка 75 · function

```
bool UE::Json::FJsonPointer::TryGet(const TSharedPtr<FJsonObject> & RootObject,TSharedPtr<FJsonValue> & OutValue) const
```

AST · строки 75–78

```
77 Возвращает TryGet(MakeShared<FJsonValueObject>(RootObject), OutValue)
```

<a id="sym-1448897"></a>

## UE::Json::FJsonPointer::TryGet

Source/Runtime/Json/Private/JsonUtils/JsonPointer.cpp, строка 80 · function

```
bool UE::Json::FJsonPointer::TryGet(const TSharedPtr<FJsonValue> & RootValue,TSharedPtr<FJsonValue> & OutValue) const
```

AST · строки 80–100

```
82 Если (!IsValid())
84   Возвращает false
87 Объявляет — TSharedPtr<FJsonValue> CurrentValue = RootValue;
89 Цикл — for (int32 Idx = 0; Idx < Length(); ++Idx)
91   Записывает в CurrentValue значение FindPartInJsonValue(CurrentValue, PathParts[Idx])
92   Если (!CurrentValue.IsValid())
94     Возвращает false
98 Записывает в OutValue значение CurrentValue
99 Возвращает true
```

<a id="sym-1448898"></a>

## UE::Json::FJsonPointer::TryGet

Source/Runtime/Json/Private/JsonUtils/JsonPointer.cpp, строка 102 · function

```
bool UE::Json::FJsonPointer::TryGet(const TArray<TSharedPtr<FJsonValue>> & RootValues,TSharedPtr<FJsonValue> & OutValue) const
```

AST · строки 102–125

```
104 Если (!IsValid())
106   Возвращает false
109 Объявляет — const FString& FirstPart = PathParts[0];
110 Если (!FirstPart.IsNumeric())
112   Вызывает UE_LOGF(LogJson, Warning, "FJsonPointer::TryGet: RootObject was an array, but JsonPointer path requested a field \"%ls\".", *FirstPart)
113   Возвращает false
116 Объявляет — const int32 PartAsIndex = FCString::Atoi(*FirstPart);
117 Если (!RootValues.IsValidIndex(PartAsIndex))
120   Вызывает UE_LOGF(LogJson, Warning, "FJsonPointer::TryGet: Array index %d for array %ls is out of range.", PartAsIndex, *FirstPart)
121   Возвращает false
124 Возвращает TryGet(RootValues[PartAsIndex], OutValue)
```

<a id="sym-1448899"></a>

## UE::Json::FJsonPointer::ParsePath

Source/Runtime/Json/Private/JsonUtils/JsonPointer.cpp, строка 127 · function

```
bool UE::Json::FJsonPointer::ParsePath(const FString & InPath)
```

AST · строки 127–157

```
129 Объявляет — TArray<FString> PathStrings;
130 Вызывает InPath.ParseIntoArray(PathStrings, Private::PathDelimiterCharacterStr, false)
132 Если (InPath.IsEmpty())
134   Возвращает false
138 Если (PathStrings[0] == Private::RootCharacterStr)
140   Вызывает PathStrings.RemoveAt(0)
143 Цикл — for (int32 Idx = 0; Idx < PathStrings.Num(); ++Idx)
145   Объявляет — FString PartString = PathStrings[Idx];
146   Если (PartString.IsEmpty())
148     Вызывает PathParts.Empty()
149     Вызывает UE_LOGF(LogJson, Warning, "Path part was empty in JSON pointer \"%ls\"", *InPath)
150     Возвращает false
153   Вызывает PathParts.Add(PartString)
156 Возвращает true
```

<a id="sym-1448900"></a>

## UE::Json::FJsonPointer::Append

Source/Runtime/Json/Private/JsonUtils/JsonPointer.cpp, строка 159 · function

```
void UE::Json::FJsonPointer::Append(FStringView Part)
```

AST · строки 159–162

```
161 Вызывает PathParts.Add(FString(Part))
```

<a id="sym-1448901"></a>

## UE::Json::FJsonPointer::SetArrayIndex

Source/Runtime/Json/Private/JsonUtils/JsonPointer.cpp, строка 164 · function

```
void UE::Json::FJsonPointer::SetArrayIndex(int32 Index)
```

AST · строки 164–169

```
166 Вызывает check(PathParts.Num() > 0)
168 Записывает в PathParts.Last() значение LexToString(Index)
```

<a id="sym-1448902"></a>

## UE::Json::FJsonPointer::GetSubPath

Source/Runtime/Json/Private/JsonUtils/JsonPointer.cpp, строка 171 · function

```
FJsonPointer UE::Json::FJsonPointer::GetSubPath(int32 NumParts) const
```

AST · строки 171–188

```
174 Если (NumParts >= Length())
176   Возвращает *this
179 Объявляет — FJsonPointer SubPath;
180 Вызывает SubPath.PathParts.Reserve(NumParts)
182 Цикл — for (int32 Idx = 0; Idx < NumParts; ++Idx)
184   Вызывает SubPath.PathParts.Add(PathParts[Idx])
187 Возвращает SubPath
```

<a id="sym-1448903"></a>

## UE::Json::FJsonPointer::ToString

Source/Runtime/Json/Private/JsonUtils/JsonPointer.cpp, строка 190 · function

```
FString UE::Json::FJsonPointer::ToString() const
```

AST · строки 190–193

```
192 Возвращает FString(Private::RootCharacterStr) + Private::PathDelimiterCharacterStr + FString::Join(PathParts, Private::PathDelimiterCharacterStr)
```

<a id="sym-1448904"></a>

## UE::Json::FJsonPointer::EscapePart

Source/Runtime/Json/Private/JsonUtils/JsonPointer.cpp, строка 195 · function

```
FString UE::Json::FJsonPointer::EscapePart(const FString & Part)
```

AST · строки 195–200

```
197 Возвращает Part .Replace(TEXT("~"), TEXT("~0")) .Replace(TEXT("/"), TEXT("~1"))
```

<a id="sym-1448905"></a>

## UE::Json::FJsonPointer::UnescapePart

Source/Runtime/Json/Private/JsonUtils/JsonPointer.cpp, строка 202 · function

```
FString UE::Json::FJsonPointer::UnescapePart(const FString & Part)
```

AST · строки 202–208

```
205 Возвращает Part .Replace(TEXT("~1"), TEXT("/")) .Replace(TEXT("~0"), TEXT("~"))
```

<a id="sym-1448906"></a>

## UE::Json::GetStringValue

Source/Runtime/Json/Private/JsonUtils/RapidJsonUtils.cpp, строка 11 · function

```
TOptional<FStringView> UE::Json::GetStringValue(const FValue & Value)
```

AST · строки 11–18

```
13 Если (Value.IsString())
15   Возвращает ValueAsStringView(Value)
17 Возвращает {}
```

<a id="sym-1448907"></a>

## UE::Json::GetBoolField

Source/Runtime/Json/Private/JsonUtils/RapidJsonUtils.cpp, строка 20 · function

```
TOptional<bool> UE::Json::GetBoolField(FConstObject Object,const TCHAR * FieldName)
```

AST · строки 20–29

```
22 Объявляет — FValue::ConstMemberIterator It = Object.FindMember(FieldName);
23 Если (It == Object.MemberEnd() || !It->value.IsBool())
25   Возвращает {}
28 Возвращает It->value.GetBool()
```

<a id="sym-1448908"></a>

## UE::Json::GetInt32Field

Source/Runtime/Json/Private/JsonUtils/RapidJsonUtils.cpp, строка 31 · function

```
TOptional<int32> UE::Json::GetInt32Field(FConstObject Object,const TCHAR * FieldName)
```

AST · строки 31–40

```
33 Объявляет — FValue::ConstMemberIterator It = Object.FindMember(FieldName);
34 Если (It == Object.MemberEnd() || !It->value.IsInt())
36   Возвращает {}
39 Возвращает It->value.GetInt()
```

<a id="sym-1448909"></a>

## UE::Json::GetUint32Field

Source/Runtime/Json/Private/JsonUtils/RapidJsonUtils.cpp, строка 42 · function

```
TOptional<uint32> UE::Json::GetUint32Field(FConstObject Object,const TCHAR * FieldName)
```

AST · строки 42–51

```
44 Объявляет — FValue::ConstMemberIterator It = Object.FindMember(FieldName);
45 Если (It == Object.MemberEnd() || !It->value.IsUint())
47   Возвращает {}
50 Возвращает It->value.GetUint()
```

<a id="sym-1448910"></a>

## UE::Json::GetInt64Field

Source/Runtime/Json/Private/JsonUtils/RapidJsonUtils.cpp, строка 53 · function

```
TOptional<int64> UE::Json::GetInt64Field(FConstObject Object,const TCHAR * FieldName)
```

AST · строки 53–62

```
55 Объявляет — FValue::ConstMemberIterator It = Object.FindMember(FieldName);
56 Если (It == Object.MemberEnd() || !It->value.IsInt64())
58   Возвращает {}
61 Возвращает It->value.GetInt64()
```

<a id="sym-1448911"></a>

## UE::Json::GetUint64Field

Source/Runtime/Json/Private/JsonUtils/RapidJsonUtils.cpp, строка 64 · function

```
TOptional<uint64> UE::Json::GetUint64Field(FConstObject Object,const TCHAR * FieldName)
```

AST · строки 64–73

```
66 Объявляет — FValue::ConstMemberIterator It = Object.FindMember(FieldName);
67 Если (It == Object.MemberEnd() || !It->value.IsUint64())
69   Возвращает {}
72 Возвращает It->value.GetUint64()
```

<a id="sym-1448912"></a>

## UE::Json::GetDoubleField

Source/Runtime/Json/Private/JsonUtils/RapidJsonUtils.cpp, строка 76 · function

```
TOptional<double> UE::Json::GetDoubleField(FConstObject Object,const TCHAR * FieldName)
```

AST · строки 76–85

```
78 Объявляет — FValue::ConstMemberIterator It = Object.FindMember(FieldName);
79 Если (It == Object.MemberEnd() || !It->value.IsDouble())
81   Возвращает {}
84 Возвращает It->value.GetDouble()
```

<a id="sym-1448913"></a>

## UE::Json::GetStringField

Source/Runtime/Json/Private/JsonUtils/RapidJsonUtils.cpp, строка 87 · function

```
TOptional<FStringView> UE::Json::GetStringField(FConstObject Object,const TCHAR * FieldName)
```

AST · строки 87–96

```
89 Объявляет — FValue::ConstMemberIterator It = Object.FindMember(FieldName);
90 Если (It == Object.MemberEnd() || !It->value.IsString())
92   Возвращает {}
95 Возвращает ValueAsStringView(It->value)
```

<a id="sym-1448914"></a>

## UE::Json::HasField

Source/Runtime/Json/Private/JsonUtils/RapidJsonUtils.cpp, строка 98 · function

```
bool UE::Json::HasField(FConstObject Object,const TCHAR * FieldName)
```

AST · строки 98–102

```
100 Объявляет — FValue::ConstMemberIterator It = Object.FindMember(FieldName);
101 Возвращает It != Object.MemberEnd()
```

<a id="sym-1448915"></a>

## UE::Json::HasNullField

Source/Runtime/Json/Private/JsonUtils/RapidJsonUtils.cpp, строка 104 · function

```
bool UE::Json::HasNullField(FConstObject Object,const TCHAR * FieldName)
```

AST · строки 104–108

```
106 Объявляет — FValue::ConstMemberIterator It = Object.FindMember(FieldName);
107 Возвращает It != Object.MemberEnd() && It->value.GetType() == rapidjson::kNullType
```

<a id="sym-1448916"></a>

## UE::Json::GetObjectField

Source/Runtime/Json/Private/JsonUtils/RapidJsonUtils.cpp, строка 110 · function

```
TOptional<FConstObject> UE::Json::GetObjectField(FConstObject Object,const TCHAR * FieldName)
```

AST · строки 110–119

```
112 Объявляет — FValue::ConstMemberIterator It = Object.FindMember(FieldName);
113 Если (It == Object.MemberEnd() || !It->value.IsObject())
115   Возвращает {}
118 Возвращает {It->value.GetObject()}
```

<a id="sym-1448917"></a>

## UE::Json::GetRootObject

Source/Runtime/Json/Private/JsonUtils/RapidJsonUtils.cpp, строка 121 · function

```
TOptional<FConstObject> UE::Json::GetRootObject(const FDocument & Document)
```

AST · строки 121–129

```
123 Если (Document.IsObject())
125   Возвращает {Document.GetObject()}
128 Возвращает {}
```

<a id="sym-1448918"></a>

## UE::Json::GetArrayField

Source/Runtime/Json/Private/JsonUtils/RapidJsonUtils.cpp, строка 131 · function

```
TOptional<FConstArray> UE::Json::GetArrayField(FConstObject Object,const TCHAR * FieldName)
```

AST · строки 131–140

```
133 Объявляет — FValue::ConstMemberIterator It = Object.FindMember(FieldName);
134 Если (It == Object.MemberEnd() || !It->value.IsArray())
136   Возвращает {}
139 Возвращает {It->value.GetArray()}
```

<a id="sym-1448919"></a>

## UE::Json::FindLineNumber

Source/Runtime/Json/Private/JsonUtils/RapidJsonUtils.cpp, строка 142 · function

```
int32 UE::Json::FindLineNumber(const FStringView JsonText,uint32 Offset)
```

AST · строки 142–164

```
145 Объявляет — int32 NCount = 1;
146 Объявляет — int32 RCount = 1;
148 Объявляет — FStringView BeforeError = JsonText.Left(Offset);
151 Перебор — for (TCHAR Current : BeforeError)
153   Если (Current == TCHAR('\n'))
155     Операция — NCount++
157   Иначе
157     Если (Current == TCHAR('\r'))
159       Операция — RCount++
163 Возвращает FMath::Max(NCount, RCount)
```

<a id="sym-1448920"></a>

## UE::Json::FindLineStartOffset

Source/Runtime/Json/Private/JsonUtils/RapidJsonUtils.cpp, строка 166 · function

```
int32 UE::Json::FindLineStartOffset(const FStringView JsonText,uint32 LineNum)
```

AST · строки 166–201

```
168 Если (LineNum <= 1)
170   Возвращает 0
173 Объявляет — int32 CurrentNCount = 0;
174 Объявляет — int32 CurrentRCount = 0;
175 Объявляет — int32 CurrentOffset = 0;
177 Перебор — for (TCHAR Current : JsonText)
179   Операция — ++CurrentOffset
182   Если (Current == TCHAR('\n'))
184     Операция — CurrentNCount++
185     Если (CurrentNCount == LineNum)
187       Возвращает CurrentOffset
190   Иначе
190     Если (Current == TCHAR('\r'))
192       Операция — CurrentRCount++
193       Если (CurrentRCount == LineNum)
195         Возвращает CurrentOffset
200 Возвращает 0
```

<a id="sym-1448921"></a>

## UE::Json::FParseError::CreateMessage

Source/Runtime/Json/Private/JsonUtils/RapidJsonUtils.cpp, строка 205 · function

```
FString UE::Json::FParseError::CreateMessage(const FStringView JsonText) const
```

AST · строки 205–235

```
207 Если (ErrorCode == rapidjson::kParseErrorNone)
210   Если (Offset == InternalError_NotNullTerminated)
212     Возвращает TEXT("JsonText must be null terminated")
214   Иначе
216     Возвращает TEXT("Invalid parse error")
219 Иначе
221   Объявляет — int32 LineNum = FindLineNumber(JsonText, Offset);
223   Объявляет — int32 SnippetStart = FindLineStartOffset(JsonText, LineNum-2);
224   Объявляет — int32 SnippetEnd = FindLineStartOffset(JsonText, LineNum+1);
226   Объявляет — FString Snippet(JsonText.Mid(SnippetStart, SnippetEnd-SnippetStart).TrimStartAndEnd());
228   Возвращает FString::Printf( TEXT("%s, Line %d:\n%s"), GetParseError_En(ErrorCode), LineNum, *Snippet )
```

<a id="sym-1448922"></a>

## UE::Json::Parse

Source/Runtime/Json/Private/JsonUtils/RapidJsonUtils.cpp, строка 243 · function

```
TValueOrError<FDocument,FParseError> UE::Json::Parse(const FStringView JsonText)
```

AST · строки 243–258

```
245 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("UE::Json::Parse")
246 Объявляет — FDocument Result;
247 Вызывает Result.Parse<DefaultParseFlags, FDocumentEncoding>(JsonText.GetData(), JsonText.Len())
249 Если (Result.HasParseError())
251   Возвращает MakeError(FParseError{ .ErrorCode = Result.GetParseError(), .Offset = Result.GetErrorOffset() / sizeof(TCHAR) })
257 Возвращает MakeValue(MoveTemp(Result))
```

<a id="sym-1448923"></a>

## UE::Json::FInSituStream::FInSituStream

Source/Runtime/Json/Private/JsonUtils/RapidJsonUtils.cpp, строка 264 · function

```
UE::Json::FInSituStream::FInSituStream(TArrayView<TCHAR> InJsonText)
```

AST · строки 264–267

```
265 Инициализирует — : JsonText(InJsonText)
266 Пустое тело функции.
```

<a id="sym-1448924"></a>

## UE::Json::FInSituStream::Peek

Source/Runtime/Json/Private/JsonUtils/RapidJsonUtils.cpp, строка 269 · function

```
TCHAR UE::Json::FInSituStream::Peek() const
```

AST · строки 269–276

```
271 Если (ReadCursor < JsonText.Num())
273   Возвращает JsonText[ReadCursor]
275 Возвращает '\0'
```

<a id="sym-1448925"></a>

## UE::Json::FInSituStream::Take

Source/Runtime/Json/Private/JsonUtils/RapidJsonUtils.cpp, строка 278 · function

```
TCHAR UE::Json::FInSituStream::Take()
```

AST · строки 278–285

```
280 Если (ReadCursor < JsonText.Num())
282   Возвращает JsonText[ReadCursor++]
284 Возвращает '\0'
```

<a id="sym-1448926"></a>

## UE::Json::FInSituStream::PutBegin

Source/Runtime/Json/Private/JsonUtils/RapidJsonUtils.cpp, строка 287 · function

```
TCHAR * UE::Json::FInSituStream::PutBegin()
```

AST · строки 287–292

```
289 Записывает в WriteCursor значение ReadCursor
290 Вызывает check (!JsonText.IsEmpty() && WriteCursor < JsonText.Num())
291 Возвращает &JsonText[WriteCursor]
```

<a id="sym-1448927"></a>

## UE::Json::FInSituStream::Put

Source/Runtime/Json/Private/JsonUtils/RapidJsonUtils.cpp, строка 294 · function

```
void UE::Json::FInSituStream::Put(TCHAR C)
```

AST · строки 294–300

```
296 Если (WriteCursor < JsonText.Num())
298   Записывает в JsonText[WriteCursor++] значение C
```

<a id="sym-1448928"></a>

## UE::Json::FInSituStream::PutEnd

Source/Runtime/Json/Private/JsonUtils/RapidJsonUtils.cpp, строка 302 · function

```
size_t UE::Json::FInSituStream::PutEnd(TCHAR * BeganAt)
```

AST · строки 302–306

```
304 Вызывает check (!JsonText.IsEmpty() && WriteCursor <= JsonText.Num())
305 Возвращает &JsonText[WriteCursor] - BeganAt
```

<a id="sym-1448929"></a>

## UE::Json::FInSituStream::Tell

Source/Runtime/Json/Private/JsonUtils/RapidJsonUtils.cpp, строка 308 · function

```
size_t UE::Json::FInSituStream::Tell() const
```

AST · строки 308–311

```
310 Возвращает ReadCursor
```

<a id="sym-1448930"></a>

## UE::Json::ParseInPlace

Source/Runtime/Json/Private/JsonUtils/RapidJsonUtils.cpp, строка 318 · function

```
TValueOrError<FDocument,FParseError> UE::Json::ParseInPlace(TArrayView<TCHAR> JsonText)
```

AST · строки 318–335

```
320 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("UE::Json::ParseInPlace")
322 Объявляет — FDocument Result;
323 Объявляет — FInSituStream Stream(JsonText);
324 Операция — Result.ParseStream<DefaultParseFlags | rapidjson::kParseInsituFlag>(Stream)
326 Если (Result.HasParseError())
328   Возвращает MakeError(FParseError{ .ErrorCode = Result.GetParseError(), .Offset = Result.GetErrorOffset() / sizeof(TCHAR) })
334 Возвращает MakeValue(MoveTemp(Result))
```

<a id="sym-1448931"></a>

## UE::Json::WriteCompact

Source/Runtime/Json/Private/JsonUtils/RapidJsonUtils.cpp, строка 337 · function

```
FString UE::Json::WriteCompact(const FDocument & Document)
```

AST · строки 337–345

```
339 Объявляет — FStringBuffer StringBuffer;
340 Объявляет — FStringWriter StringWriter(StringBuffer);
342 Вызывает Document.Accept(StringWriter)
344 Возвращает StringBuffer.GetString()
```

<a id="sym-1448932"></a>

## UE::Json::WritePretty

Source/Runtime/Json/Private/JsonUtils/RapidJsonUtils.cpp, строка 347 · function

```
FString UE::Json::WritePretty(const FDocument & Document)
```

AST · строки 347–356

```
349 Объявляет — FStringBuffer StringBuffer;
350 Объявляет — FPrettyStringWriter StringWriter(StringBuffer);
351 Вызывает StringWriter.SetIndent('\t', 1)
353 Вызывает Document.Accept(StringWriter)
355 Возвращает StringBuffer.GetString()
```

<a id="sym-1448933"></a>

## UE::Json::GetValueTypeName

Source/Runtime/Json/Private/JsonUtils/RapidJsonUtils.cpp, строка 358 · function

```
const TCHAR * UE::Json::GetValueTypeName(const FValue & Value)
```

AST · строки 358–384

```
360 Выбор ветви — switch (Value.GetType())
362   Ветка rapidjson::kNullType
363     Возвращает TEXT("Null")
365   Ветка rapidjson::kTrueType
366   Ветка rapidjson::kFalseType
367     Возвращает TEXT("Bool")
369   Ветка rapidjson::kNumberType
370     Возвращает TEXT("Number")
372   Ветка rapidjson::kArrayType
373     Возвращает TEXT("Array")
375   Ветка rapidjson::kObjectType
376     Возвращает TEXT("Object")
378   Ветка rapidjson::kStringType
379     Возвращает TEXT("String")
381   Ветка default
382     Возвращает TEXT("Unknown")
```

<a id="sym-1448934"></a>

## FJsonDataBag::Serialize

Source/Runtime/Json/Private/Serialization/JsonDataBag.cpp, строка 7 · function

```
void FJsonDataBag::Serialize(FJsonSerializerBase & Serializer,bool bFlatObject)
```

AST · строки 7–98

```
9 Если (Serializer.IsLoading())
12   Записывает в JsonObject значение Serializer.GetObject()
14 Иначе
16   Если (!bFlatObject)
18     Вызывает Serializer.StartObject()
21   Если (JsonObject.IsValid())
23     Перебор — for (const auto& It : JsonObject->Values)
25       Объявляет — TSharedPtr<FJsonValue> JsonValue = It.Value;
26       Если (JsonValue.IsValid())
28         Выбор ветви — switch (JsonValue->Type)
30           Ветка EJson::Boolean
32             Объявляет — auto Value = JsonValue->AsBool();
33             Вызывает Serializer.Serialize(*It.Key, Value)
34             Выходит из ближайшего цикла или switch — break;
36           Ветка EJson::Number
38             Объявляет — auto Value = JsonValue->AsNumber();
39             Вызывает Serializer.Serialize(*It.Key, Value)
40             Выходит из ближайшего цикла или switch — break;
42           Ветка EJson::String
44             Объявляет — auto Value = JsonValue->AsString();
45             Вызывает Serializer.Serialize(*It.Key, Value)
46             Выходит из ближайшего цикла или switch — break;
48           Ветка EJson::Array
51             Объявляет — FString JsonStr;
52             Если (NumPrintIndents.IsSet())
54               Объявляет — auto Writer = TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>::Create(&JsonStr, *NumPrintIndents);
55               Вызывает FJsonSerializer::Serialize(JsonValue->AsArray(), Writer)
57             Иначе
59               Объявляет — auto Writer = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&JsonStr);
60               Вызывает FJsonSerializer::Serialize(JsonValue->AsArray(), Writer)
63             Вызывает Serializer.WriteIdentifierPrefix(*It.Key)
64             Вызывает Serializer.WriteRawJSONValue(*JsonStr)
65             Выходит из ближайшего цикла или switch — break;
67           Ветка EJson::Object
70             Объявляет — FString JsonStr;
72             Если (NumPrintIndents.IsSet())
74               Объявляет — auto Writer = TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>::Create(&JsonStr, *NumPrintIndents);
75               Вызывает FJsonSerializer::Serialize(JsonValue->AsObject().ToSharedRef(), Writer)
77             Иначе
79               Объявляет — auto Writer = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&JsonStr);
80               Вызывает FJsonSerializer::Serialize(JsonValue->AsObject().ToSharedRef(), Writer)
84             Вызывает Serializer.WriteIdentifierPrefix(*It.Key)
85             Вызывает Serializer.WriteRawJSONValue(*JsonStr)
86             Выходит из ближайшего цикла или switch — break;
93   Если (!bFlatObject)
95     Вызывает Serializer.EndObject()
```

<a id="sym-1448935"></a>

## FJsonDataBag::GetDouble

Source/Runtime/Json/Private/Serialization/JsonDataBag.cpp, строка 100 · function

```
double FJsonDataBag::GetDouble(const FString & Key) const
```

AST · строки 100–104

```
102 Объявляет — const auto Json = GetField(Key);
103 Возвращает Json.IsValid() ? Json->AsNumber() : 0.0
```

<a id="sym-1448936"></a>

## FJsonDataBag::GetString

Source/Runtime/Json/Private/Serialization/JsonDataBag.cpp, строка 106 · function

```
FString FJsonDataBag::GetString(const FString & Key) const
```

AST · строки 106–110

```
108 Объявляет — const auto Json = GetField(Key);
109 Возвращает Json.IsValid() ? Json->AsString() : FString()
```

<a id="sym-1448937"></a>

## FJsonDataBag::GetBool

Source/Runtime/Json/Private/Serialization/JsonDataBag.cpp, строка 112 · function

```
bool FJsonDataBag::GetBool(const FString & Key) const
```

AST · строки 112–116

```
114 Объявляет — const auto Json = GetField(Key);
115 Возвращает Json.IsValid() ? Json->AsBool() : false
```

<a id="sym-1448938"></a>

## FJsonDataBag::GetField

Source/Runtime/Json/Private/Serialization/JsonDataBag.cpp, строка 118 · function

```
TSharedPtr<const FJsonValue> FJsonDataBag::GetField(const FString & Key) const
```

AST · строки 118–125

```
120 Если (JsonObject.IsValid())
122   Возвращает JsonObject->TryGetField(Key)
124 Возвращает TSharedPtr<const FJsonValue>()
```

<a id="sym-1448939"></a>

## FJsonDataBag::SetFieldJson

Source/Runtime/Json/Private/Serialization/JsonDataBag.cpp, строка 127 · function

```
void FJsonDataBag::SetFieldJson(const FString & Key,const TSharedPtr<FJsonValue> & Value)
```

AST · строки 127–134

```
129 Если (!JsonObject.IsValid())
131   Записывает в JsonObject значение MakeShared<FJsonObject>()
133 Вызывает JsonObject->SetField(Key, Value)
```

<a id="sym-1448940"></a>

## FJsonSerializable::~FJsonSerializable

Source/Runtime/Json/Private/Serialization/JsonSerializable.cpp, строка 7 · function

```
FJsonSerializable::~FJsonSerializable()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-1448941"></a>

## FJsonSerializable::ToJson

Source/Runtime/Json/Private/Serialization/JsonSerializable.cpp, строка 11 · function

```
const FString FJsonSerializable::ToJson(bool bPrettyPrint) const
```

AST · строки 11–16

```
15 Возвращает const_cast<FJsonSerializable*>(this)->ToJson(bPrettyPrint)
```

<a id="sym-1448942"></a>

## FJsonSerializable::ToJsonUtf8

Source/Runtime/Json/Private/Serialization/JsonSerializable.cpp, строка 18 · function

```
const FUtf8String FJsonSerializable::ToJsonUtf8(bool bPrettyPrint) const
```

AST · строки 18–23

```
22 Возвращает const_cast<FJsonSerializable*>(this)->ToJsonUtf8(bPrettyPrint)
```

<a id="sym-1448943"></a>

## FJsonSerializablePrivate::ToJsonStringWithType

Source/Runtime/Json/Private/Serialization/JsonSerializable.cpp, строка 28 · function

```
const StringType FJsonSerializablePrivate::ToJsonStringWithType(FJsonSerializable & Json,bool bPrettyPrint)
```

AST · строки 28–47

```
30 Операция — using CharType = typename StringType::ElementType;
31 Объявляет — StringType JsonStr;
32 Если (bPrettyPrint)
34   Объявляет — TSharedRef<TJsonWriter<CharType>> JsonWriter = TJsonWriterFactory<CharType>::Create(&JsonStr);
35   Объявляет — FJsonSerializerWriter<CharType> Serializer(JsonWriter);
36   Вызывает Json.Serialize(Serializer, false)
37   Вызывает JsonWriter->Close()
39 Иначе
41   Объявляет — TSharedRef<TJsonWriter<CharType, TCondensedJsonPrintPolicy<CharType>>> JsonWriter = TJsonWriterFactory<CharType, TCondensedJsonPrintPolicy<CharType>>::Create(&JsonStr);
42   Объявляет — FJsonSerializerWriter<CharType, TCondensedJsonPrintPolicy<CharType>> Serializer(JsonWriter);
43   Вызывает Json.Serialize(Serializer, false)
44   Вызывает JsonWriter->Close()
46 Возвращает JsonStr
```

<a id="sym-1448944"></a>

## FJsonSerializable::ToJson

Source/Runtime/Json/Private/Serialization/JsonSerializable.cpp, строка 50 · function

```
const FString FJsonSerializable::ToJson(bool bPrettyPrint)
```

AST · строки 50–53

```
52 Возвращает FJsonSerializablePrivate::ToJsonStringWithType<FString>(*this, bPrettyPrint)
```

<a id="sym-1448945"></a>

## FJsonSerializable::ToJsonUtf8

Source/Runtime/Json/Private/Serialization/JsonSerializable.cpp, строка 55 · function

```
const FUtf8String FJsonSerializable::ToJsonUtf8(bool bPrettyPrint)
```

AST · строки 55–58

```
57 Возвращает FJsonSerializablePrivate::ToJsonStringWithType<FUtf8String>(*this, bPrettyPrint)
```

<a id="sym-1448946"></a>

## FJsonSerializable::FromJson

Source/Runtime/Json/Private/Serialization/JsonSerializable.cpp, строка 60 · function

```
bool FJsonSerializable::FromJson(const TCHAR * Json)
```

AST · строки 60–63

```
62 Возвращает FromJsonStringView(FStringView(Json))
```

<a id="sym-1448947"></a>

## FJsonSerializable::FromJson

Source/Runtime/Json/Private/Serialization/JsonSerializable.cpp, строка 65 · function

```
bool FJsonSerializable::FromJson(const UTF8CHAR * Json)
```

AST · строки 65–68

```
67 Возвращает FromJsonStringView(FUtf8StringView(Json))
```

<a id="sym-1448948"></a>

## FJsonSerializable::FromJson

Source/Runtime/Json/Private/Serialization/JsonSerializable.cpp, строка 70 · function

```
bool FJsonSerializable::FromJson(const FString & Json)
```

AST · строки 70–73

```
72 Возвращает FromJsonStringView(FStringView(Json))
```

<a id="sym-1448949"></a>

## FJsonSerializable::FromJson

Source/Runtime/Json/Private/Serialization/JsonSerializable.cpp, строка 75 · function

```
bool FJsonSerializable::FromJson(const FUtf8String & Json)
```

AST · строки 75–78

```
77 Возвращает FromJsonStringView(FUtf8StringView(Json))
```

<a id="sym-1448950"></a>

## FJsonSerializable::FromJson

Source/Runtime/Json/Private/Serialization/JsonSerializable.cpp, строка 80 · function

```
bool FJsonSerializable::FromJson(FString && Json)
```

AST · строки 80–93

```
82 Объявляет — TSharedPtr<FJsonObject> JsonObject;
83 Объявляет — TSharedRef<TJsonReader<> > JsonReader = TJsonReaderFactory<>::Create(MoveTemp(Json));
84 Если (FJsonSerializer::Deserialize(JsonReader, JsonObject) && JsonObject.IsValid())
87   Объявляет — FJsonSerializerReader Serializer(JsonObject);
88   Вызывает Serialize(Serializer, false)
89   Возвращает true
91 Вызывает UE_LOGF(LogJson, Warning, "Failed to parse Json from a string: %ls", *JsonReader->GetErrorMessage())
92 Возвращает false
```

<a id="sym-1448951"></a>

## FJsonSerializable::FromJson

Source/Runtime/Json/Private/Serialization/JsonSerializable.cpp, строка 95 · function

```
bool FJsonSerializable::FromJson(FUtf8String && Json)
```

AST · строки 95–98

```
97 Возвращает FromJsonStringView(FUtf8StringView(Json))
```

<a id="sym-1448952"></a>

## UE::JsonSerializable::Private::FromJsonStringView

Source/Runtime/Json/Private/Serialization/JsonSerializable.cpp, строка 104 · function

```
bool UE::JsonSerializable::Private::FromJsonStringView(FJsonSerializable * Serializable,TStringView<CharType> JsonStringView)
```

AST · строки 104–117

```
106 Объявляет — TSharedPtr<FJsonObject> JsonObject;
107 Объявляет — TSharedRef<TJsonReader<CharType> > JsonReader = TJsonReaderFactory<CharType>::CreateFromView(JsonStringView);
108 Если (FJsonSerializer::Deserialize(JsonReader,JsonObject) && JsonObject.IsValid())
111   Объявляет — FJsonSerializerReader Serializer(JsonObject);
112   Вызывает Serializable->Serialize(Serializer, false)
113   Возвращает true
115 Вызывает UE_LOGF(LogJson, Warning, "Failed to parse Json from a string: %ls", *JsonReader->GetErrorMessage())
116 Возвращает false
```

<a id="sym-1448953"></a>

## FJsonSerializable::FromJsonStringView

Source/Runtime/Json/Private/Serialization/JsonSerializable.cpp, строка 121 · function

```
bool FJsonSerializable::FromJsonStringView(FUtf8StringView JsonStringView)
```

Возвращает результат UE::JsonSerializable::Private::FromJsonStringView с аргументами this, JsonStringView. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает UE::JsonSerializable::Private::FromJsonStringView(this, JsonStringView)
```

<a id="sym-1448954"></a>

## FJsonSerializable::FromJsonStringView

Source/Runtime/Json/Private/Serialization/JsonSerializable.cpp, строка 126 · function

```
bool FJsonSerializable::FromJsonStringView(FWideStringView JsonStringView)
```

Возвращает результат UE::JsonSerializable::Private::FromJsonStringView с аргументами this, JsonStringView. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает UE::JsonSerializable::Private::FromJsonStringView(this, JsonStringView)
```

<a id="sym-1448955"></a>

## FJsonSerializable::FromJson

Source/Runtime/Json/Private/Serialization/JsonSerializable.cpp, строка 131 · function

```
bool FJsonSerializable::FromJson(TSharedPtr<FJsonObject> JsonObject)
```

AST · строки 131–140

```
133 Если (JsonObject.IsValid())
135   Объявляет — FJsonSerializerReader Serializer(JsonObject);
136   Вызывает Serialize(Serializer, false)
137   Возвращает true
139 Возвращает false
```

<a id="sym-1448956"></a>

## FJsonSerializerPolicy_JsonObject::GetValueFromState

Source/Runtime/Json/Private/Serialization/JsonSerializer.cpp, строка 5 · function

```
bool FJsonSerializerPolicy_JsonObject::GetValueFromState(const FStackState & State,FValue & OutValue)
```

AST · строки 5–29

```
7 Выбор ветви — switch (State.Type)
9   Ветка EJson::Object
10     Если (!State.Object.IsValid())
12       Возвращает false
14     Записывает в OutValue значение MakeShared<FJsonValueObject>(State.Object)
15     Выходит из ближайшего цикла или switch — break;
16   Ветка EJson::Array
17     Записывает в OutValue значение MakeShared<FJsonValueArray>(State.Array)
18     Выходит из ближайшего цикла или switch — break;
19   Ветка EJson::None
20   Ветка EJson::Null
21   Ветка EJson::String
22   Ветка EJson::Number
23   Ветка EJson::Boolean
24   Ветка default
26     Возвращает false
28 Возвращает true
```

<a id="sym-1448957"></a>

## FJsonSerializerPolicy_JsonObject::GetValueFromState

Source/Runtime/Json/Private/Serialization/JsonSerializer.cpp, строка 31 · function

```
bool FJsonSerializerPolicy_JsonObject::GetValueFromState(const FStackState & State,FArrayOfValues & OutArray)
```

AST · строки 31–42

```
34 Если (State.Type != EJson::Array)
36   Возвращает false
39 Записывает в OutArray значение State.Array
41 Возвращает true
```

<a id="sym-1448958"></a>

## FJsonSerializerPolicy_JsonObject::GetValueFromState

Source/Runtime/Json/Private/Serialization/JsonSerializer.cpp, строка 44 · function

```
bool FJsonSerializerPolicy_JsonObject::GetValueFromState(const FStackState & State,FMapOfValues & OutMap)
```

AST · строки 44–55

```
47 Если (!State.Object.IsValid())
49   Возвращает false
52 Записывает в OutMap значение State.Object
54 Возвращает true
```

<a id="sym-1448959"></a>

## FJsonSerializerPolicy_JsonObject::ResetValue

Source/Runtime/Json/Private/Serialization/JsonSerializer.cpp, строка 57 · function

```
void FJsonSerializerPolicy_JsonObject::ResetValue(FValue & OutValue)
```

Передаёт управление OutValue.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает OutValue.Reset()
```

<a id="sym-1448960"></a>

## FJsonSerializerPolicy_JsonObject::ReadObjectStart

Source/Runtime/Json/Private/Serialization/JsonSerializer.cpp, строка 62 · function

```
void FJsonSerializerPolicy_JsonObject::ReadObjectStart(FStackState & State)
```

AST · строки 62–70

```
64 Записывает в State.Type значение EJson::Object
65 Ветка препроцессора — #if !UE_JSONOBJECT_LEGACY_STRING_KEYS
66   Записывает в State.Object значение MakeShared<FJsonObject>(State.StringSet)
67   Ветка препроцессора — #else
68     Записывает в State.Object значение MakeShared<FJsonObject>()
```

<a id="sym-1448961"></a>

## FJsonSerializerPolicy_JsonObject::ReadObjectEnd

Source/Runtime/Json/Private/Serialization/JsonSerializer.cpp, строка 72 · function

```
void FJsonSerializerPolicy_JsonObject::ReadObjectEnd(FStackState & State,FValue & OutValue)
```

AST · строки 72–75

```
74 Записывает в OutValue значение MakeShared<FJsonValueObject>(State.Object)
```

<a id="sym-1448962"></a>

## FJsonSerializerPolicy_JsonObject::ReadArrayStart

Source/Runtime/Json/Private/Serialization/JsonSerializer.cpp, строка 77 · function

```
void FJsonSerializerPolicy_JsonObject::ReadArrayStart(FStackState & State)
```

Выполняет присваивание State.Type из EJson::Array. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–80

```
79 Записывает в State.Type значение EJson::Array
```

<a id="sym-1448963"></a>

## FJsonSerializerPolicy_JsonObject::ReadArrayEnd

Source/Runtime/Json/Private/Serialization/JsonSerializer.cpp, строка 82 · function

```
void FJsonSerializerPolicy_JsonObject::ReadArrayEnd(FStackState & State,FValue & OutValue)
```

AST · строки 82–85

```
84 Записывает в OutValue значение MakeShared<FJsonValueArray>(State.Array)
```

<a id="sym-1448964"></a>

## FJsonSerializerPolicy_JsonObject::ReadNull

Source/Runtime/Json/Private/Serialization/JsonSerializer.cpp, строка 87 · function

```
void FJsonSerializerPolicy_JsonObject::ReadNull(FValue & OutValue)
```

AST · строки 87–90

```
89 Записывает в OutValue значение MakeShared<FJsonValueNull>()
```

<a id="sym-1448965"></a>

## FJsonSerializerPolicy_JsonObject::AddValueToObject

Source/Runtime/Json/Private/Serialization/JsonSerializer.cpp, строка 92 · function

```
void FJsonSerializerPolicy_JsonObject::AddValueToObject(FStackState & State,const FString & Identifier,FValue & NewValue)
```

Передаёт управление State.Object->SetField с аргументами Identifier, NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает State.Object->SetField(Identifier, NewValue)
```

<a id="sym-1448966"></a>

## FJsonSerializerPolicy_JsonObject::AddValueToArray

Source/Runtime/Json/Private/Serialization/JsonSerializer.cpp, строка 97 · function

```
void FJsonSerializerPolicy_JsonObject::AddValueToArray(FStackState & State,FValue & NewValue)
```

Передаёт управление State.Array.Add с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает State.Array.Add(NewValue)
```

<a id="sym-1448967"></a>

## FJsonSerializerReader::FJsonSerializerReader

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 7 · function

```
FJsonSerializerReader::FJsonSerializerReader(TSharedPtr<FJsonObject> InJsonObject)
```

AST · строки 7–10

```
8 Инициализирует — : JsonObject(InJsonObject)
9 Пустое тело функции.
```

<a id="sym-1448968"></a>

## FJsonSerializerReader::~FJsonSerializerReader

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 12 · function

```
FJsonSerializerReader::~FJsonSerializerReader()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-1448969"></a>

## FJsonSerializerReader::IsLoading

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 16 · function

```
bool FJsonSerializerReader::IsLoading() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–19

```
18 Возвращает true
```

<a id="sym-1448970"></a>

## FJsonSerializerReader::IsSaving

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 21 · function

```
bool FJsonSerializerReader::IsSaving() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–24

```
23 Возвращает false
```

<a id="sym-1448971"></a>

## FJsonSerializerReader::GetObject

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 26 · function

```
TSharedPtr<FJsonObject> FJsonSerializerReader::GetObject()
```

AST · строки 26–29

```
28 Возвращает JsonObject
```

<a id="sym-1448972"></a>

## FJsonSerializerReader::StartObject

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 31 · function

```
void FJsonSerializerReader::StartObject()
```

AST · строки 31–34

```
32 Пустое тело функции.
```

<a id="sym-1448973"></a>

## FJsonSerializerReader::StartObject

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 36 · function

```
void FJsonSerializerReader::StartObject(FStringView Name)
```

AST · строки 36–39

```
37 Пустое тело функции.
```

<a id="sym-1448974"></a>

## FJsonSerializerReader::EndObject

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 41 · function

```
void FJsonSerializerReader::EndObject()
```

AST · строки 41–44

```
42 Пустое тело функции.
```

<a id="sym-1448975"></a>

## FJsonSerializerReader::StartArray

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 46 · function

```
void FJsonSerializerReader::StartArray()
```

AST · строки 46–49

```
47 Пустое тело функции.
```

<a id="sym-1448976"></a>

## FJsonSerializerReader::StartArray

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 51 · function

```
void FJsonSerializerReader::StartArray(FStringView Name)
```

AST · строки 51–54

```
52 Пустое тело функции.
```

<a id="sym-1448977"></a>

## FJsonSerializerReader::EndArray

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 56 · function

```
void FJsonSerializerReader::EndArray()
```

AST · строки 56–59

```
57 Пустое тело функции.
```

<a id="sym-1448978"></a>

## FJsonSerializerReader::Serialize

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 61 · function

```
void FJsonSerializerReader::Serialize(FStringView Name,int32 & Value)
```

AST · строки 61–67

```
63 Если (JsonObject->HasTypedField<EJson::Number>(Name))
65   Вызывает JsonObject->TryGetNumberField(Name, Value)
```

<a id="sym-1448979"></a>

## FJsonSerializerReader::Serialize

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 69 · function

```
void FJsonSerializerReader::Serialize(FStringView Name,uint32 & Value)
```

AST · строки 69–75

```
71 Если (JsonObject->HasTypedField<EJson::Number>(Name))
73   Вызывает JsonObject->TryGetNumberField(Name, Value)
```

<a id="sym-1448980"></a>

## FJsonSerializerReader::Serialize

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 77 · function

```
void FJsonSerializerReader::Serialize(FStringView Name,int64 & Value)
```

AST · строки 77–83

```
79 Если (JsonObject->HasTypedField<EJson::Number>(Name))
81   Вызывает JsonObject->TryGetNumberField(Name, Value)
```

<a id="sym-1448981"></a>

## FJsonSerializerReader::Serialize

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 85 · function

```
void FJsonSerializerReader::Serialize(FStringView Name,bool & Value)
```

AST · строки 85–91

```
87 Если (JsonObject->HasTypedField<EJson::Boolean>(Name))
89   Записывает в Value значение JsonObject->GetBoolField(Name)
```

<a id="sym-1448982"></a>

## FJsonSerializerReader::Serialize

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 93 · function

```
void FJsonSerializerReader::Serialize(FStringView Name,FString & Value)
```

AST · строки 93–99

```
95 Если (JsonObject->HasTypedField<EJson::String>(Name))
97   Записывает в Value значение JsonObject->GetStringField(Name)
```

<a id="sym-1448983"></a>

## FJsonSerializerReader::Serialize

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 101 · function

```
void FJsonSerializerReader::Serialize(FStringView Name,FUtf8String & Value)
```

AST · строки 101–107

```
103 Если (JsonObject->HasTypedField<EJson::String>(Name))
105   Записывает в Value значение JsonObject->GetUtf8StringField(Name)
```

<a id="sym-1448984"></a>

## FJsonSerializerReader::Serialize

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 109 · function

```
void FJsonSerializerReader::Serialize(FStringView Name,FText & Value)
```

AST · строки 109–115

```
111 Если (JsonObject->HasTypedField<EJson::String>(Name))
113   Записывает в Value значение FText::FromString(JsonObject->GetStringField(Name))
```

<a id="sym-1448985"></a>

## FJsonSerializerReader::Serialize

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 117 · function

```
void FJsonSerializerReader::Serialize(FStringView Name,float & Value)
```

AST · строки 117–123

```
119 Если (JsonObject->HasTypedField<EJson::Number>(Name))
121   Записывает в Value значение (float)JsonObject->GetNumberField(Name)
```

<a id="sym-1448986"></a>

## FJsonSerializerReader::Serialize

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 125 · function

```
void FJsonSerializerReader::Serialize(FStringView Name,double & Value)
```

AST · строки 125–131

```
127 Если (JsonObject->HasTypedField<EJson::Number>(Name))
129   Записывает в Value значение JsonObject->GetNumberField(Name)
```

<a id="sym-1448987"></a>

## FJsonSerializerReader::Serialize

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 133 · function

```
void FJsonSerializerReader::Serialize(FStringView Name,FDateTime & Value)
```

AST · строки 133–139

```
135 Если (JsonObject->HasTypedField<EJson::String>(Name))
137   Вызывает FDateTime::ParseIso8601(*JsonObject->GetStringField(Name), Value)
```

<a id="sym-1448988"></a>

## FJsonSerializerReader::Serialize

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 141 · function

```
void FJsonSerializerReader::Serialize(FStringView Name,JsonSimpleValueVariant & InVariant)
```

AST · строки 141–148

```
143 Объявляет — TSharedPtr<FJsonValue> FieldValue = JsonObject->TryGetField(Name);
144 Если (FieldValue.IsValid())
146   Записывает в InVariant значение UE::Json::ToSimpleJsonVariant(*FieldValue)
```

<a id="sym-1448989"></a>

## FJsonSerializerReader::SerializeArray

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 150 · function

```
void FJsonSerializerReader::SerializeArray(FJsonSerializableArray & Array)
```

AST · строки 150–154

```
153 Вызывает check(0 && TEXT("Not implemented"))
```

<a id="sym-1448990"></a>

## FJsonSerializerReader::SerializeArray

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 156 · function

```
void FJsonSerializerReader::SerializeArray(FStringView Name,FJsonSerializableArray & Array)
```

AST · строки 156–167

```
158 Если (JsonObject->HasTypedField<EJson::Array>(Name))
160   Объявляет — TArray< TSharedPtr<FJsonValue> > JsonArray = JsonObject->GetArrayField(Name);
162   Перебор — for (TSharedPtr<FJsonValue>& Value : JsonArray)
164     Вызывает Array.Add(Value->AsString())
```

<a id="sym-1448991"></a>

## FJsonSerializerReader::SerializeArray

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 169 · function

```
void FJsonSerializerReader::SerializeArray(FStringView Name,FJsonSerializableArrayInt & Array)
```

AST · строки 169–180

```
171 Если (JsonObject->HasTypedField<EJson::Array>(Name))
173   Объявляет — TArray< TSharedPtr<FJsonValue> > JsonArray = JsonObject->GetArrayField(Name);
175   Перебор — for (TSharedPtr<FJsonValue>& Value : JsonArray)
177     Вызывает Array.Add((int32)Value->AsNumber())
```

<a id="sym-1448992"></a>

## FJsonSerializerReader::SerializeArray

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 182 · function

```
void FJsonSerializerReader::SerializeArray(FStringView Name,FJsonSerializableArrayFloat & Array)
```

AST · строки 182–193

```
184 Если (JsonObject->HasTypedField<EJson::Array>(Name))
186   Объявляет — TArray< TSharedPtr<FJsonValue> > JsonArray = JsonObject->GetArrayField(Name);
188   Перебор — for (TSharedPtr<FJsonValue>& Value : JsonArray)
190     Вызывает Array.Add((float)Value->AsNumber())
```

<a id="sym-1448993"></a>

## FJsonSerializerReader::SerializeMap

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 195 · function

```
void FJsonSerializerReader::SerializeMap(FStringView Name,FJsonSerializableKeyValueMap & Map)
```

AST · строки 195–206

```
197 Если (JsonObject->HasTypedField<EJson::Object>(Name))
199   Объявляет — TSharedPtr<FJsonObject> JsonMap = JsonObject->GetObjectField(Name);
201   Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& Pair : JsonMap->Values)
203     Вызывает Map.Add(FString(Pair.Key), Pair.Value->AsString())
```

<a id="sym-1448994"></a>

## FJsonSerializerReader::SerializeMap

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 208 · function

```
void FJsonSerializerReader::SerializeMap(FStringView Name,FJsonSerializableKeyValueMapInt & Map)
```

AST · строки 208–220

```
210 Если (JsonObject->HasTypedField<EJson::Object>(Name))
212   Объявляет — TSharedPtr<FJsonObject> JsonMap = JsonObject->GetObjectField(Name);
214   Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& Pair : JsonMap->Values)
216     Объявляет — const int32 Value = (int32)Pair.Value->AsNumber();
217     Вызывает Map.Add(FString(Pair.Key), Value)
```

<a id="sym-1448995"></a>

## FJsonSerializerReader::SerializeMap

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 222 · function

```
void FJsonSerializerReader::SerializeMap(FStringView Name,FJsonSerializableKeyValueMapArrayInt & Map)
```

AST · строки 222–242

```
224 Если (JsonObject->HasTypedField<EJson::Object>(Name))
226   Объявляет — TSharedPtr<FJsonObject> JsonMap = JsonObject->GetObjectField(Name);
228   Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& Pair : JsonMap->Values)
230     Объявляет — FJsonSerializableArrayInt TempArray;
231     Перебор — for (const TSharedPtr<FJsonValue>& ArrayValue : Pair.Value->AsArray())
233       Объявляет — int32 IntValue;
234       Если (ArrayValue.IsValid() && ArrayValue->TryGetNumber(IntValue))
236         Вызывает TempArray.Add(IntValue)
239     Вызывает Map.Add(FString(Pair.Key), TempArray)
```

<a id="sym-1448996"></a>

## FJsonSerializerReader::SerializeMap

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 244 · function

```
void FJsonSerializerReader::SerializeMap(FStringView Name,FJsonSerializableKeyValueMapInt64 & Map)
```

AST · строки 244–256

```
246 Если (JsonObject->HasTypedField<EJson::Object>(Name))
248   Объявляет — TSharedPtr<FJsonObject> JsonMap = JsonObject->GetObjectField(Name);
250   Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& Pair : JsonMap->Values)
252     Объявляет — const int64 Value = (int64)Pair.Value->AsNumber();
253     Вызывает Map.Add(FString(Pair.Key), Value)
```

<a id="sym-1448997"></a>

## FJsonSerializerReader::SerializeMap

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 258 · function

```
void FJsonSerializerReader::SerializeMap(FStringView Name,FJsonSerializableKeyValueMapFloat & Map)
```

AST · строки 258–270

```
260 Если (JsonObject->HasTypedField<EJson::Object>(Name))
262   Объявляет — TSharedPtr<FJsonObject> JsonMap = JsonObject->GetObjectField(Name);
264   Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& Pair : JsonMap->Values)
266     Объявляет — const float Value = (float)Pair.Value->AsNumber();
267     Вызывает Map.Add(FString(Pair.Key), Value)
```

<a id="sym-1448998"></a>

## FJsonSerializerReader::SerializeMap

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 272 · function

```
void FJsonSerializerReader::SerializeMap(FStringView Name,FJsonSerializableKeySimpleValueVariantMap & Map)
```

AST · строки 272–286

```
274 Если (JsonObject->HasTypedField<EJson::Object>(Name))
276   Объявляет — TSharedPtr<FJsonObject> JsonMap = JsonObject->GetObjectField(Name);
278   Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& Pair : JsonMap->Values)
280     Если (Pair.Value.IsValid())
282       Вызывает Map.Add(FString(Pair.Key), UE::Json::ToSimpleJsonVariant(*Pair.Value))
```

<a id="sym-1448999"></a>

## FJsonSerializerReader::SerializeSimpleMap

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 288 · function

```
void FJsonSerializerReader::SerializeSimpleMap(FJsonSerializableKeyValueMap & Map)
```

AST · строки 288–299

```
291 Цикл — for (auto KeyValueIt = JsonObject->Values.CreateConstIterator(); KeyValueIt; ++KeyValueIt)
293   Объявляет — FString Value;
294   Если (KeyValueIt.Value()->TryGetString(Value))
296     Вызывает Map.Add(FString(KeyValueIt.Key()), MoveTemp(Value))
```

<a id="sym-1449000"></a>

## FJsonSerializerReader::SerializeMapSafe

Source/Runtime/Json/Private/Serialization/JsonSerializerReader.cpp, строка 301 · function

```
void FJsonSerializerReader::SerializeMapSafe(FStringView Name,FJsonSerializableKeyValueMap & Map)
```

AST · строки 301–316

```
303 Если (JsonObject->HasTypedField<EJson::Object>(Name))
306   Объявляет — TSharedPtr<FJsonObject> JsonMap = JsonObject->GetObjectField(Name);
307   Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& Pair : JsonMap->Values)
309     Объявляет — FString Value;
310     Если (Pair.Value->TryGetString(Value))
312       Вызывает Map.Add(FString(Pair.Key), MoveTemp(Value))
```

