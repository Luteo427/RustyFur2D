# Записи 569001–570000

[По модулям](README.md) · [Предыдущий том](symbols-0569.md) · [Следующий том](symbols-0571.md)

<a id="sym-569001"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 208 · function

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,UObject * const & Value)
```

AST · строки 208–211

```
210 Возвращает PropertyBag.SetValueObject<UObject>(PropertyName, Value)
```

<a id="sym-569002"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 212 · function

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,UClass * const & Value)
```

Возвращает результат PropertyBag.SetValueClass с аргументами PropertyName, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает PropertyBag.SetValueClass(PropertyName, Value)
```

<a id="sym-569003"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 216 · function

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const FVector & Value)
```

Возвращает результат PropertyBag.SetValueStruct с аргументами PropertyName, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает PropertyBag.SetValueStruct(PropertyName, Value)
```

<a id="sym-569004"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 220 · function

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const FRotator & Value)
```

Возвращает результат PropertyBag.SetValueStruct с аргументами PropertyName, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает PropertyBag.SetValueStruct(PropertyName, Value)
```

<a id="sym-569005"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 224 · function

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const FTransform & Value)
```

Возвращает результат PropertyBag.SetValueStruct с аргументами PropertyName, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает PropertyBag.SetValueStruct(PropertyName, Value)
```

<a id="sym-569006"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 228 · function

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const FVector4 & Value)
```

Возвращает результат PropertyBag.SetValueStruct с аргументами PropertyName, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает PropertyBag.SetValueStruct(PropertyName, Value)
```

<a id="sym-569007"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 232 · function

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const FVector2D & Value)
```

Возвращает результат PropertyBag.SetValueStruct с аргументами PropertyName, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает PropertyBag.SetValueStruct(PropertyName, Value)
```

<a id="sym-569008"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 236 · function

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const FQuat & Value)
```

Возвращает результат PropertyBag.SetValueStruct с аргументами PropertyName, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает PropertyBag.SetValueStruct(PropertyName, Value)
```

<a id="sym-569009"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 241 · function

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const uint64 & Value,const UEnum * Enum)
```

AST · строки 241–245

```
244 Возвращает Enum ? PropertyBag.SetValueEnum(PropertyName, static_cast<uint8>(Value), Enum) : PropertyBag.SetValueByte(PropertyName, static_cast<uint8>(Value))
```

<a id="sym-569010"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 248 · function

```
TValueOrError<FSoftObjectPath *,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

AST · строки 248–251

```
250 Возвращает PropertyBag.GetValueStruct<FSoftObjectPath>(PropertyName)
```

<a id="sym-569011"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 253 · function

```
TValueOrError<FSoftClassPath *,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

AST · строки 253–256

```
255 Возвращает PropertyBag.GetValueStruct<FSoftClassPath>(PropertyName)
```

<a id="sym-569012"></a>

## PCGGraphParametersHelpersPrivate::ThrowBlueprintException

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 25 · function

```
void PCGGraphParametersHelpersPrivate::ThrowBlueprintException(const FText & ErrorMessage)
```

Передаёт управление UPCGBlueprintHelpers::ThrowBlueprintException с аргументами ErrorMessage. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает UPCGBlueprintHelpers::ThrowBlueprintException(ErrorMessage)
```

<a id="sym-569013"></a>

## PCGGraphParametersHelpersPrivate::OnException

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 30 · function

```
void PCGGraphParametersHelpersPrivate::OnException(const EPropertyBagResult Result,const FName PropertyName)
```

AST · строки 30–56

```
32 Объявляет — FText ErrorMessage;
33 Выбор ветви — switch (Result)
35   Ветка EPropertyBagResult::Success
36     Завершает вызов без значения
37   Ветка EPropertyBagResult::TypeMismatch
38     Записывает в ErrorMessage значение FText::Format(LOCTEXT("TypeMismatch", "Parameter {0} is not of the right type."), FText::FromName(PropertyName))
39     Выходит из ближайшего цикла или switch — break;
40   Ветка EPropertyBagResult::OutOfBounds
41     Записывает в ErrorMessage значение FText::Format(LOCTEXT("OutOfBounds", "Parameter {0} is out of bounds."), FText::FromName(PropertyName))
42     Выходит из ближайшего цикла или switch — break;
43   Ветка EPropertyBagResult::PropertyNotFound
44     Записывает в ErrorMessage значение FText::Format(LOCTEXT("PropertyNotFound", "Parameter {0} does not exist."), FText::FromName(PropertyName))
45     Выходит из ближайшего цикла или switch — break;
46   Ветка default
47     Вызывает checkNoEntry()
50 Вызывает ThrowBlueprintException(ErrorMessage)
52 Если (FPlatformMisc::IsDebuggerPresent())
54   Вызывает ensureMsgf(false, TEXT("%s"), *ErrorMessage.ToString())
```

<a id="sym-569014"></a>

## PCGGraphParametersHelpersPrivate::ValidateAndReturnResult

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 61 · function

```
T PCGGraphParametersHelpersPrivate::ValidateAndReturnResult(const UPCGGraphInterface * GraphInterface,const FName PropertyName)
```

AST · строки 61–88

```
63 Если (!GraphInterface)
65   Возвращает T{}
68 Объявляет — const TValueOrError<U, EPropertyBagResult> Result = GraphInterface->GetGraphParameter<U>(PropertyName);
69 Если (Result.HasError())
71   Вызывает OnException(Result.GetError(), PropertyName)
72   Возвращает T{}
75 Если (!std::is_same_v<T, U> && std::is_pointer_v<U>)
77   Операция — static_assert(std::is_same_v<T, std::remove_pointer_t<U>>);
78   Возвращает Result.GetValue() ? *Result.GetValue() : T{}
80 Иначе
80   Если (!std::is_same_v<T, U>)
82     Возвращает T(Result.GetValue())
84   Иначе
86     Возвращает Result.GetValue()
```

<a id="sym-569015"></a>

## PCGGraphParametersHelpersPrivate::ValidateAndSetValue

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 91 · function

```
void PCGGraphParametersHelpersPrivate::ValidateAndSetValue(UPCGGraphInterface * GraphInterface,const FName PropertyName,const T & Value)
```

AST · строки 91–104

```
93 Если (!GraphInterface)
95   Вызывает ThrowBlueprintException(InvalidGraphInterfaceError)
96   Завершает вызов без значения
99 Объявляет — const EPropertyBagResult Result = GraphInterface->SetGraphParameter<T>(PropertyName, Value);
100 Если (Result != EPropertyBagResult::Success)
102   Вызывает OnException(Result, PropertyName)
```

<a id="sym-569016"></a>

## PCGGraphParametersHelpersPrivate::ValidateAndSetValue

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 106 · function

```
void PCGGraphParametersHelpersPrivate::ValidateAndSetValue(UPCGGraphInterface * GraphInterface,const FName PropertyName,const uint64 & Value,const UEnum * Enum)
```

AST · строки 106–119

```
108 Если (!GraphInterface)
110   Вызывает ThrowBlueprintException(InvalidGraphInterfaceError)
111   Завершает вызов без значения
114 Объявляет — const EPropertyBagResult Result = GraphInterface->SetGraphParameter(PropertyName, Value, Enum);
115 Если (Result != EPropertyBagResult::Success)
117   Вызывает OnException(Result, PropertyName)
```

<a id="sym-569017"></a>

## PCGGraphParameter::Helpers::GenerateUniqueName

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 124 · function

```
bool PCGGraphParameter::Helpers::GenerateUniqueName(const UPCGGraphInterface * InGraph,FName & InOutName)
```

AST · строки 124–152

```
126 Если (!InGraph)
128   Возвращает false
131 Если (InOutName == NAME_None)
133   Записывает в InOutName значение PCGGraphParametersHelpersPrivate::NewGraphParameterDefaultName
136 Объявляет — const FInstancedPropertyBag* UserParametersStruct = InGraph->GetUserParametersStruct();
137 Вызывает check(UserParametersStruct)
140 Объявляет — uint64 NameIteration = 1;
141 Цикл с условием — while (UserParametersStruct->FindPropertyDescByName(InOutName))
143   Если (++NameIteration > PCGGraphParametersHelpersPrivate::MaxIncrementalNameIterations)
145     Возвращает false
148   Вызывает InOutName.SetNumber(NameIteration)
151 Возвращает true
```

<a id="sym-569018"></a>

## PCGGraphParameter::Helpers::LogGraphParamNamingErrors

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 154 · function

```
void PCGGraphParameter::Helpers::LogGraphParamNamingErrors(const FName IntendedName,const EPropertyBagAlterationResult Result,const FPCGContext * InContext)
```

AST · строки 154–174

```
156 Выбор ветви — switch (Result)
158   Ветка EPropertyBagAlterationResult::PropertyNameEmpty
159     Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("EmptyPropertyName", "Could not add graph parameter with empty name."), InContext)
160     Завершает вызов без значения
161   Ветка EPropertyBagAlterationResult::PropertyNameInvalidCharacters
162     Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("InvalidCharacters", "Could not add graph parameter '{0}'. It contains invalid characters."), FText::FromName(IntendedName)), InContext)
163     Завершает вызов без значения
164   Ветка EPropertyBagAlterationResult::TargetPropertyAlreadyExists
165     Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("AlreadyExists", "Could not add graph parameter '{0}'. It already exists."), FText::FromName(IntendedName)), InContext)
166     Завершает вызов без значения
167   Ветка EPropertyBagAlterationResult::InternalError
168     Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("InternalError", "Could not add graph parameter '{0}' due to internal problems with the property bag."), FText::FromName(IntendedName)), InContext)
169     Завершает вызов без значения
170   Ветка default
171   Ветка EPropertyBagAlterationResult::Success
172     Завершает вызов без значения
```

<a id="sym-569019"></a>

## UPCGGraphParametersHelpers::IsOverridden

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 181 · function

```
bool UPCGGraphParametersHelpers::IsOverridden(const UPCGGraphInterface * GraphInterface,const FName Name)
```

AST · строки 181–184

```
183 Возвращает GraphInterface && GraphInterface->IsGraphParameterOverridden(Name)
```

<a id="sym-569020"></a>

## UPCGGraphParametersHelpers::GetFloatParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 190 · function

```
float UPCGGraphParametersHelpers::GetFloatParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

AST · строки 190–193

```
192 Возвращает PCGGraphParametersHelpersPrivate::ValidateAndReturnResult<float>(GraphInterface, Name)
```

<a id="sym-569021"></a>

## UPCGGraphParametersHelpers::GetDoubleParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 195 · function

```
double UPCGGraphParametersHelpers::GetDoubleParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

AST · строки 195–198

```
197 Возвращает PCGGraphParametersHelpersPrivate::ValidateAndReturnResult<double>(GraphInterface, Name)
```

<a id="sym-569022"></a>

## UPCGGraphParametersHelpers::GetBoolParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 200 · function

```
bool UPCGGraphParametersHelpers::GetBoolParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

AST · строки 200–203

```
202 Возвращает PCGGraphParametersHelpersPrivate::ValidateAndReturnResult<bool>(GraphInterface, Name)
```

<a id="sym-569023"></a>

## UPCGGraphParametersHelpers::GetByteParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 205 · function

```
uint8 UPCGGraphParametersHelpers::GetByteParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

AST · строки 205–208

```
207 Возвращает PCGGraphParametersHelpersPrivate::ValidateAndReturnResult<uint8>(GraphInterface, Name)
```

<a id="sym-569024"></a>

## UPCGGraphParametersHelpers::GetInt32Parameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 210 · function

```
int32 UPCGGraphParametersHelpers::GetInt32Parameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

AST · строки 210–213

```
212 Возвращает PCGGraphParametersHelpersPrivate::ValidateAndReturnResult<int32>(GraphInterface, Name)
```

<a id="sym-569025"></a>

## UPCGGraphParametersHelpers::GetInt64Parameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 215 · function

```
int64 UPCGGraphParametersHelpers::GetInt64Parameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

AST · строки 215–218

```
217 Возвращает PCGGraphParametersHelpersPrivate::ValidateAndReturnResult<int64>(GraphInterface, Name)
```

<a id="sym-569026"></a>

## UPCGGraphParametersHelpers::GetNameParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 220 · function

```
FName UPCGGraphParametersHelpers::GetNameParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

AST · строки 220–223

```
222 Возвращает PCGGraphParametersHelpersPrivate::ValidateAndReturnResult<FName>(GraphInterface, Name)
```

<a id="sym-569027"></a>

## UPCGGraphParametersHelpers::GetStringParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 225 · function

```
FString UPCGGraphParametersHelpers::GetStringParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

AST · строки 225–228

```
227 Возвращает PCGGraphParametersHelpersPrivate::ValidateAndReturnResult<FString>(GraphInterface, Name)
```

<a id="sym-569028"></a>

## UPCGGraphParametersHelpers::GetEnumParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 230 · function

```
uint8 UPCGGraphParametersHelpers::GetEnumParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

AST · строки 230–233

```
232 Возвращает PCGGraphParametersHelpersPrivate::ValidateAndReturnResult<uint8>(GraphInterface, Name)
```

<a id="sym-569029"></a>

## UPCGGraphParametersHelpers::GetSoftObjectPathParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 235 · function

```
FSoftObjectPath UPCGGraphParametersHelpers::GetSoftObjectPathParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

AST · строки 235–238

```
237 Возвращает PCGGraphParametersHelpersPrivate::ValidateAndReturnResult<FSoftObjectPath>(GraphInterface, Name)
```

<a id="sym-569030"></a>

## UPCGGraphParametersHelpers::GetSoftObjectParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 240 · function

```
TSoftObjectPtr<UObject> UPCGGraphParametersHelpers::GetSoftObjectParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

AST · строки 240–243

```
242 Возвращает PCGGraphParametersHelpersPrivate::ValidateAndReturnResult<TSoftObjectPtr<UObject>>(GraphInterface, Name)
```

<a id="sym-569031"></a>

## UPCGGraphParametersHelpers::GetSoftClassParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 245 · function

```
TSoftClassPtr<UObject> UPCGGraphParametersHelpers::GetSoftClassParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

AST · строки 245–248

```
247 Возвращает PCGGraphParametersHelpersPrivate::ValidateAndReturnResult<TSoftClassPtr<UObject>>(GraphInterface, Name)
```

<a id="sym-569032"></a>

## UPCGGraphParametersHelpers::GetObjectParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 250 · function

```
UObject * UPCGGraphParametersHelpers::GetObjectParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

AST · строки 250–253

```
252 Возвращает PCGGraphParametersHelpersPrivate::ValidateAndReturnResult<UObject*>(GraphInterface, Name)
```

<a id="sym-569033"></a>

## UPCGGraphParametersHelpers::GetClassParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 255 · function

```
UClass * UPCGGraphParametersHelpers::GetClassParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

AST · строки 255–258

```
257 Возвращает PCGGraphParametersHelpersPrivate::ValidateAndReturnResult<UClass*>(GraphInterface, Name)
```

<a id="sym-569034"></a>

## UPCGGraphParametersHelpers::GetVectorParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 260 · function

```
FVector UPCGGraphParametersHelpers::GetVectorParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

AST · строки 260–263

```
262 Возвращает PCGGraphParametersHelpersPrivate::ValidateAndReturnResult<FVector, FVector*>(GraphInterface, Name)
```

<a id="sym-569035"></a>

## UPCGGraphParametersHelpers::GetRotatorParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 265 · function

```
FRotator UPCGGraphParametersHelpers::GetRotatorParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

AST · строки 265–268

```
267 Возвращает PCGGraphParametersHelpersPrivate::ValidateAndReturnResult<FRotator, FRotator*>(GraphInterface, Name)
```

<a id="sym-569036"></a>

## UPCGGraphParametersHelpers::GetTransformParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 270 · function

```
FTransform UPCGGraphParametersHelpers::GetTransformParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

AST · строки 270–273

```
272 Возвращает PCGGraphParametersHelpersPrivate::ValidateAndReturnResult<FTransform, FTransform*>(GraphInterface, Name)
```

<a id="sym-569037"></a>

## UPCGGraphParametersHelpers::GetVector4Parameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 275 · function

```
FVector4 UPCGGraphParametersHelpers::GetVector4Parameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

AST · строки 275–278

```
277 Возвращает PCGGraphParametersHelpersPrivate::ValidateAndReturnResult<FVector4, FVector4*>(GraphInterface, Name)
```

<a id="sym-569038"></a>

## UPCGGraphParametersHelpers::GetVector2DParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 280 · function

```
FVector2D UPCGGraphParametersHelpers::GetVector2DParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

AST · строки 280–283

```
282 Возвращает PCGGraphParametersHelpersPrivate::ValidateAndReturnResult<FVector2D, FVector2D*>(GraphInterface, Name)
```

<a id="sym-569039"></a>

## UPCGGraphParametersHelpers::GetQuaternionParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 285 · function

```
FQuat UPCGGraphParametersHelpers::GetQuaternionParameter(const UPCGGraphInterface * GraphInterface,const FName Name)
```

AST · строки 285–288

```
287 Возвращает PCGGraphParametersHelpersPrivate::ValidateAndReturnResult<FQuat, FQuat*>(GraphInterface, Name)
```

<a id="sym-569040"></a>

## UPCGGraphParametersHelpers::SetFloatParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 294 · function

```
void UPCGGraphParametersHelpers::SetFloatParameter(UPCGGraphInterface * GraphInterface,const FName Name,const float Value)
```

Передаёт управление PCGGraphParametersHelpersPrivate::ValidateAndSetValue с аргументами GraphInterface, Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 294–297

```
296 Вызывает PCGGraphParametersHelpersPrivate::ValidateAndSetValue(GraphInterface, Name, Value)
```

<a id="sym-569041"></a>

## UPCGGraphParametersHelpers::SetDoubleParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 299 · function

```
void UPCGGraphParametersHelpers::SetDoubleParameter(UPCGGraphInterface * GraphInterface,const FName Name,const double Value)
```

Передаёт управление PCGGraphParametersHelpersPrivate::ValidateAndSetValue с аргументами GraphInterface, Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 299–302

```
301 Вызывает PCGGraphParametersHelpersPrivate::ValidateAndSetValue(GraphInterface, Name, Value)
```

<a id="sym-569042"></a>

## UPCGGraphParametersHelpers::SetBoolParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 304 · function

```
void UPCGGraphParametersHelpers::SetBoolParameter(UPCGGraphInterface * GraphInterface,const FName Name,const bool bValue)
```

Передаёт управление PCGGraphParametersHelpersPrivate::ValidateAndSetValue с аргументами GraphInterface, Name, bValue. Сам вызов записан как отдельная инструкция.

AST · строки 304–307

```
306 Вызывает PCGGraphParametersHelpersPrivate::ValidateAndSetValue(GraphInterface, Name, bValue)
```

<a id="sym-569043"></a>

## UPCGGraphParametersHelpers::SetByteParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 309 · function

```
void UPCGGraphParametersHelpers::SetByteParameter(UPCGGraphInterface * GraphInterface,const FName Name,const uint8 Value)
```

Передаёт управление PCGGraphParametersHelpersPrivate::ValidateAndSetValue с аргументами GraphInterface, Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 309–312

```
311 Вызывает PCGGraphParametersHelpersPrivate::ValidateAndSetValue(GraphInterface, Name, Value)
```

<a id="sym-569044"></a>

## UPCGGraphParametersHelpers::SetInt32Parameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 314 · function

```
void UPCGGraphParametersHelpers::SetInt32Parameter(UPCGGraphInterface * GraphInterface,const FName Name,const int32 Value)
```

Передаёт управление PCGGraphParametersHelpersPrivate::ValidateAndSetValue с аргументами GraphInterface, Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 314–317

```
316 Вызывает PCGGraphParametersHelpersPrivate::ValidateAndSetValue(GraphInterface, Name, Value)
```

<a id="sym-569045"></a>

## UPCGGraphParametersHelpers::SetInt64Parameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 319 · function

```
void UPCGGraphParametersHelpers::SetInt64Parameter(UPCGGraphInterface * GraphInterface,const FName Name,const int64 Value)
```

Передаёт управление PCGGraphParametersHelpersPrivate::ValidateAndSetValue с аргументами GraphInterface, Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 319–322

```
321 Вызывает PCGGraphParametersHelpersPrivate::ValidateAndSetValue(GraphInterface, Name, Value)
```

<a id="sym-569046"></a>

## UPCGGraphParametersHelpers::SetNameParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 324 · function

```
void UPCGGraphParametersHelpers::SetNameParameter(UPCGGraphInterface * GraphInterface,const FName Name,const FName Value)
```

Передаёт управление PCGGraphParametersHelpersPrivate::ValidateAndSetValue с аргументами GraphInterface, Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 324–327

```
326 Вызывает PCGGraphParametersHelpersPrivate::ValidateAndSetValue(GraphInterface, Name, Value)
```

<a id="sym-569047"></a>

## UPCGGraphParametersHelpers::SetStringParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 329 · function

```
void UPCGGraphParametersHelpers::SetStringParameter(UPCGGraphInterface * GraphInterface,const FName Name,const FString Value)
```

Передаёт управление PCGGraphParametersHelpersPrivate::ValidateAndSetValue с аргументами GraphInterface, Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 329–332

```
331 Вызывает PCGGraphParametersHelpersPrivate::ValidateAndSetValue(GraphInterface, Name, Value)
```

<a id="sym-569048"></a>

## UPCGGraphParametersHelpers::SetEnumParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 334 · function

```
void UPCGGraphParametersHelpers::SetEnumParameter(UPCGGraphInterface * GraphInterface,const FName Name,const uint8 Value,const UEnum * Enum)
```

Передаёт управление PCGGraphParametersHelpersPrivate::ValidateAndSetValue с аргументами GraphInterface, Name, Value, Enum. Сам вызов записан как отдельная инструкция.

AST · строки 334–337

```
336 Вызывает PCGGraphParametersHelpersPrivate::ValidateAndSetValue(GraphInterface, Name, Value, Enum)
```

<a id="sym-569049"></a>

## UPCGGraphParametersHelpers::SetSoftObjectPathParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 339 · function

```
void UPCGGraphParametersHelpers::SetSoftObjectPathParameter(UPCGGraphInterface * GraphInterface,const FName Name,const FSoftObjectPath & Value)
```

Передаёт управление PCGGraphParametersHelpersPrivate::ValidateAndSetValue с аргументами GraphInterface, Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 339–342

```
341 Вызывает PCGGraphParametersHelpersPrivate::ValidateAndSetValue(GraphInterface, Name, Value)
```

<a id="sym-569050"></a>

## UPCGGraphParametersHelpers::SetSoftObjectParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 344 · function

```
void UPCGGraphParametersHelpers::SetSoftObjectParameter(UPCGGraphInterface * GraphInterface,const FName Name,const TSoftObjectPtr<UObject> & Value)
```

Передаёт управление PCGGraphParametersHelpersPrivate::ValidateAndSetValue с аргументами GraphInterface, Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 344–347

```
346 Вызывает PCGGraphParametersHelpersPrivate::ValidateAndSetValue(GraphInterface, Name, Value)
```

<a id="sym-569051"></a>

## UPCGGraphParametersHelpers::SetSoftClassParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 349 · function

```
void UPCGGraphParametersHelpers::SetSoftClassParameter(UPCGGraphInterface * GraphInterface,const FName Name,const TSoftClassPtr<UObject> & Value)
```

Передаёт управление PCGGraphParametersHelpersPrivate::ValidateAndSetValue с аргументами GraphInterface, Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 349–352

```
351 Вызывает PCGGraphParametersHelpersPrivate::ValidateAndSetValue(GraphInterface, Name, Value)
```

<a id="sym-569052"></a>

## UPCGGraphParametersHelpers::SetObjectParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 354 · function

```
void UPCGGraphParametersHelpers::SetObjectParameter(UPCGGraphInterface * GraphInterface,const FName Name,UObject * Value)
```

Передаёт управление PCGGraphParametersHelpersPrivate::ValidateAndSetValue с аргументами GraphInterface, Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 354–357

```
356 Вызывает PCGGraphParametersHelpersPrivate::ValidateAndSetValue(GraphInterface, Name, Value)
```

<a id="sym-569053"></a>

## UPCGGraphParametersHelpers::SetClassParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 359 · function

```
void UPCGGraphParametersHelpers::SetClassParameter(UPCGGraphInterface * GraphInterface,const FName Name,UClass * Value)
```

Передаёт управление PCGGraphParametersHelpersPrivate::ValidateAndSetValue с аргументами GraphInterface, Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 359–362

```
361 Вызывает PCGGraphParametersHelpersPrivate::ValidateAndSetValue(GraphInterface, Name, Value)
```

<a id="sym-569054"></a>

## UPCGGraphParametersHelpers::SetVectorParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 364 · function

```
void UPCGGraphParametersHelpers::SetVectorParameter(UPCGGraphInterface * GraphInterface,const FName Name,const FVector & Value)
```

Передаёт управление PCGGraphParametersHelpersPrivate::ValidateAndSetValue с аргументами GraphInterface, Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 364–367

```
366 Вызывает PCGGraphParametersHelpersPrivate::ValidateAndSetValue(GraphInterface, Name, Value)
```

<a id="sym-569055"></a>

## UPCGGraphParametersHelpers::SetRotatorParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 369 · function

```
void UPCGGraphParametersHelpers::SetRotatorParameter(UPCGGraphInterface * GraphInterface,const FName Name,const FRotator & Value)
```

Передаёт управление PCGGraphParametersHelpersPrivate::ValidateAndSetValue с аргументами GraphInterface, Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 369–372

```
371 Вызывает PCGGraphParametersHelpersPrivate::ValidateAndSetValue(GraphInterface, Name, Value)
```

<a id="sym-569056"></a>

## UPCGGraphParametersHelpers::SetTransformParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 374 · function

```
void UPCGGraphParametersHelpers::SetTransformParameter(UPCGGraphInterface * GraphInterface,const FName Name,const FTransform & Value)
```

Передаёт управление PCGGraphParametersHelpersPrivate::ValidateAndSetValue с аргументами GraphInterface, Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 374–377

```
376 Вызывает PCGGraphParametersHelpersPrivate::ValidateAndSetValue(GraphInterface, Name, Value)
```

<a id="sym-569057"></a>

## UPCGGraphParametersHelpers::SetVector4Parameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 379 · function

```
void UPCGGraphParametersHelpers::SetVector4Parameter(UPCGGraphInterface * GraphInterface,const FName Name,const FVector4 & Value)
```

Передаёт управление PCGGraphParametersHelpersPrivate::ValidateAndSetValue с аргументами GraphInterface, Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 379–382

```
381 Вызывает PCGGraphParametersHelpersPrivate::ValidateAndSetValue(GraphInterface, Name, Value)
```

<a id="sym-569058"></a>

## UPCGGraphParametersHelpers::SetVector2DParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 384 · function

```
void UPCGGraphParametersHelpers::SetVector2DParameter(UPCGGraphInterface * GraphInterface,const FName Name,const FVector2D & Value)
```

Передаёт управление PCGGraphParametersHelpersPrivate::ValidateAndSetValue с аргументами GraphInterface, Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 384–387

```
386 Вызывает PCGGraphParametersHelpersPrivate::ValidateAndSetValue(GraphInterface, Name, Value)
```

<a id="sym-569059"></a>

## UPCGGraphParametersHelpers::SetQuaternionParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParametersHelpers.cpp, строка 389 · function

```
void UPCGGraphParametersHelpers::SetQuaternionParameter(UPCGGraphInterface * GraphInterface,const FName Name,const FQuat & Value)
```

Передаёт управление PCGGraphParametersHelpersPrivate::ValidateAndSetValue с аргументами GraphInterface, Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 389–392

```
391 Вызывает PCGGraphParametersHelpersPrivate::ValidateAndSetValue(GraphInterface, Name, Value)
```

<a id="sym-569060"></a>

## PCGHLODHelpers::GetHLODLayerAndCrc

Plugins/PCG/Source/PCG/Private/Helpers/PCGHLODHelpers.cpp, строка 20 · function

```
UHLODLayer * PCGHLODHelpers::GetHLODLayerAndCrc(FPCGContext * Context,const FPCGHLODSettings & HLODSettings,AActor * DefaultHLODLayerSource,AActor * TemplateActor,int32 & OutCrc)
```

AST · строки 20–59

```
22 Объявляет — UHLODLayer* HLODLayer = nullptr;
24 Выбор ветви — switch (HLODSettings.HLODSourceType)
26   Ветка EPCGHLODSource::Self
28     Если (ensure(DefaultHLODLayerSource))
30       Записывает в HLODLayer значение DefaultHLODLayerSource->GetHLODLayer()
32     Выходит из ближайшего цикла или switch — break;
34   Ветка EPCGHLODSource::Template
36     Если (ensure(TemplateActor))
38       Записывает в HLODLayer значение TemplateActor->GetHLODLayer()
40     Выходит из ближайшего цикла или switch — break;
42   Ветка EPCGHLODSource::Reference
44     Записывает в HLODLayer значение HLODSettings.HLODLayer
45     Выходит из ближайшего цикла или switch — break;
49 Записывает в OutCrc значение 0
50 Если (HLODLayer)
52   Объявляет — FArchiveCrc32 Ar;
53   Объявляет — FString HLODLayerPath = HLODLayer->GetPathName();
54   Операция — Ar << HLODLayerPath
55   Записывает в OutCrc значение Ar.GetCrc()
58 Возвращает HLODLayer
```

<a id="sym-569061"></a>

## PCGHelpers::ComputeSeed

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 35 · function

```
int PCGHelpers::ComputeSeed(int A)
```

AST · строки 35–38

```
37 Возвращает (A * 196314165U) + 907633515U
```

<a id="sym-569062"></a>

## PCGHelpers::ComputeSeed

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 40 · function

```
int PCGHelpers::ComputeSeed(int A,int B)
```

AST · строки 40–43

```
42 Возвращает ((A * 196314165U) + 907633515U) ^ ((B * 73148459U) + 453816763U)
```

<a id="sym-569063"></a>

## PCGHelpers::ComputeSeed

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 45 · function

```
int PCGHelpers::ComputeSeed(int A,int B,int C)
```

AST · строки 45–48

```
47 Возвращает ((A * 196314165U) + 907633515U) ^ ((B * 73148459U) + 453816763U) ^ ((C * 34731343U) + 453816743U)
```

<a id="sym-569064"></a>

## PCGHelpers::ComputeSeedFromPosition

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 50 · function

```
int PCGHelpers::ComputeSeedFromPosition(const FVector & InPosition)
```

AST · строки 50–53

```
52 Возвращает ComputeSeed(static_cast<int>(InPosition.X), static_cast<int>(InPosition.Y), static_cast<int>(InPosition.Z))
```

<a id="sym-569065"></a>

## PCGHelpers::GetRandomStreamFromSeed

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 55 · function

```
FRandomStream PCGHelpers::GetRandomStreamFromSeed(int32 InSeed,const UPCGSettings * OptionalSettings,const IPCGGraphExecutionSource * OptionalExecutionSource)
```

AST · строки 55–73

```
57 Объявляет — int Seed = InSeed;
59 Если (OptionalSettings && OptionalExecutionSource)
61   Записывает в Seed значение PCGHelpers::ComputeSeed(Seed, OptionalSettings->Seed, OptionalExecutionSource->GetExecutionState().GetSeed())
63 Иначе
63   Если (OptionalSettings)
65     Записывает в Seed значение PCGHelpers::ComputeSeed(Seed, OptionalSettings->Seed)
67   Иначе
67     Если (OptionalExecutionSource)
69       Записывает в Seed значение PCGHelpers::ComputeSeed(Seed, OptionalExecutionSource->GetExecutionState().GetSeed())
72 Возвращает FRandomStream(Seed)
```

<a id="sym-569066"></a>

## PCGHelpers::GetRandomStreamFromTwoSeeds

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 75 · function

```
FRandomStream PCGHelpers::GetRandomStreamFromTwoSeeds(int32 SeedA,int32 SeedB,const UPCGSettings * OptionalSettings,const IPCGGraphExecutionSource * OptionalExecutionSource)
```

AST · строки 75–93

```
77 Объявляет — int Seed = PCGHelpers::ComputeSeed(SeedA, SeedB);
79 Если (OptionalSettings && OptionalExecutionSource)
81   Записывает в Seed значение PCGHelpers::ComputeSeed(Seed, OptionalSettings->Seed, OptionalExecutionSource->GetExecutionState().GetSeed())
83 Иначе
83   Если (OptionalSettings)
85     Записывает в Seed значение PCGHelpers::ComputeSeed(Seed, OptionalSettings->Seed)
87   Иначе
87     Если (OptionalExecutionSource)
89       Записывает в Seed значение PCGHelpers::ComputeSeed(Seed, OptionalExecutionSource->GetExecutionState().GetSeed())
92 Возвращает FRandomStream(Seed)
```

<a id="sym-569067"></a>

## PCGHelpers::IsInsideBounds

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 95 · function

```
bool PCGHelpers::IsInsideBounds(const FBox & InBox,const FVector & InPosition)
```

AST · строки 95–100

```
97 Возвращает (InPosition.X >= InBox.Min.X) && (InPosition.X < InBox.Max.X) && (InPosition.Y >= InBox.Min.Y) && (InPosition.Y < InBox.Max.Y) && (InPosition.Z >= InBox.Min.Z) && (InPosition.Z < InBox.Max.Z)
```

<a id="sym-569068"></a>

## PCGHelpers::IsInsideBoundsXY

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 102 · function

```
bool PCGHelpers::IsInsideBoundsXY(const FBox & InBox,const FVector & InPosition)
```

AST · строки 102–106

```
104 Возвращает (InPosition.X >= InBox.Min.X) && (InPosition.X < InBox.Max.X) && (InPosition.Y >= InBox.Min.Y) && (InPosition.Y < InBox.Max.Y)
```

<a id="sym-569069"></a>

## PCGHelpers::OverlapBounds

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 108 · function

```
FBox PCGHelpers::OverlapBounds(const FBox & InA,const FBox & InB)
```

AST · строки 108–118

```
110 Если (!InA.IsValid || !InB.IsValid)
112   Возвращает FBox(EForceInit::ForceInit)
114 Иначе
116   Возвращает InA.Overlap(InB)
```

<a id="sym-569070"></a>

## PCGHelpers::GetGridBounds

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 120 · function

```
FBox PCGHelpers::GetGridBounds(const AActor * Actor,const IPCGGraphExecutionSource * Source)
```

AST · строки 120–153

```
122 Объявляет — FBox Bounds(EForceInit::ForceInit);
124 Если (const APCGPartitionActor* PartitionActor = Cast<const APCGPartitionActor>(Actor))
127   Записывает в Bounds значение PartitionActor->GetFixedBounds()
129   Объявляет — const IPCGGraphExecutionSource* OriginalSource = Source ? Source->GetExecutionState().GetOriginalSource() : nullptr;
130   Если (OriginalSource)
132     Если (OriginalSource->GetExecutionState().GetTarget() != PartitionActor)
134       Записывает в Bounds значение Bounds.Overlap(OriginalSource->GetExecutionState().GetBounds())
139 Иначе
139   Если (const ALandscapeProxy* LandscapeActor = Cast<const ALandscapeProxy>(Actor))
141     Записывает в Bounds значение GetLandscapeBounds(LandscapeActor)
143   Иначе
143     Если (Actor)
145       Записывает в Bounds значение GetActorBounds(Actor)
147     Иначе
149       Вызывает UE_LOGF(LogPCG, Error, "Actor is invalid in GetGridBounds")
152 Возвращает Bounds
```

<a id="sym-569071"></a>

## PCGHelpers::GetActorBounds

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 155 · function

```
FBox PCGHelpers::GetActorBounds(const AActor * InActor,bool bIgnorePCGCreatedComponents)
```

AST · строки 155–190

```
159 Объявляет — FBox Box(EForceInit::ForceInit);
161 Если (InActor)
163   Если (const APCGPartitionActor* PartitionActor = Cast<const APCGPartitionActor>(InActor))
166     Записывает в Box значение PartitionActor->GetFixedBounds()
168   Иначе
170     Объявляет — const bool bNonColliding = true;
172     Вызывает InActor->ForEachComponent<UPrimitiveComponent>(/*bIncludeFromChildActors=*/true, [bNonColliding, bIgnorePCGCreatedComponents, &Box](const UPrimitiveComponent* InPrimComp) { // Note: we omit the IsRegistered check here (e.g. InPrimComp->IsRegistered() ) // since this can be called in a scope where the components are temporarily unregistered if ((bNonColliding || InPrimComp->IsCollisionEnabled()) && (!bIgnorePCGCreatedComponents || !InPrimComp->ComponentTags.Contains(DefaultPCGTag))) { Box += InPrimComp->Bounds.GetBox(); } })
184 Иначе
186   Вызывает UE_LOGF(LogPCG, Error, "Actor is invalid in GetActorBounds")
189 Возвращает Box
```

<a id="sym-569072"></a>

## PCGHelpers::GetActorBounds::__anon3ecbd5520102

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 173 · function

```
PCGHelpers::GetActorBounds::__anon3ecbd5520102(const UPrimitiveComponent* InPrimComp)
```

Лямбда AST · строки 173–181

```
172 Захват лямбды — [bNonColliding, bIgnorePCGCreatedComponents, &Box]
176 Если ((bNonColliding || InPrimComp->IsCollisionEnabled()) && (!bIgnorePCGCreatedComponents || !InPrimComp->ComponentTags.Contains(DefaultPCGTag)))
179   Обновляет Box операцией += с InPrimComp->Bounds.GetBox()
```

<a id="sym-569073"></a>

## PCGHelpers::GetActorLocalBounds

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 192 · function

```
FBox PCGHelpers::GetActorLocalBounds(const AActor * InActor,bool bIgnorePCGCreatedComponents)
```

AST · строки 192–258

```
196 Объявляет — FBox Box(EForceInit::ForceInit);
198 Если (InActor)
200   Если (const APCGPartitionActor* PartitionActor = Cast<const APCGPartitionActor>(InActor))
203     Записывает в Box значение PartitionActor->GetFixedBounds()
204     Записывает в Box значение Box.MoveTo(FVector::ZeroVector)
206   Иначе
208     Объявляет — const bool bNonColliding = true;
211     Объявляет — FTransform ActorToWorld = InActor->GetTransform();
217     Объявляет — const FVector ScaleSign = FVector( FMath::Sign(InActor->GetTransform().GetScale3D().X), FMath::Sign(InActor->GetTransform().GetScale3D().Y), FMath::Sign(InActor->GetTransform().GetScale3D().Z));
222     Вызывает ActorToWorld.SetScale3D(InActor->GetTransform().GetScale3D().GetAbs())
224     Объявляет — const FTransform WorldToActor = ActorToWorld.Inverse();
226     Вызывает InActor->ForEachComponent<UPrimitiveComponent>(/*bIncludeFromChildActors=*/true, [bNonColliding, bIgnorePCGCreatedComponents, &WorldToActor, &Box](const UPrimitiveComponent* InPrimComp) { // Billboard requires access to its texture prevent this from running outside of game thread if(!InPrimComp->IsA<UBillboardComponent>()) { if ((bNonColliding || InPrimComp->IsCollisionEnabled()) && (!bIgnorePCGCreatedComponents || !InPrimComp->ComponentTags.Contains(DefaultPCGTag))) { const FTransform ComponentToActor = InPrimComp->GetComponentTransform() * WorldToActor; Box += InPrimComp->CalcBounds(ComponentToActor).GetBox(); } } })
241     Цикл — for (int Axis = 0; Axis < 3; ++Axis)
243       Если (ScaleSign[Axis] < 0.0)
245         Обновляет Box.Min[Axis] операцией *= с -1.0
246         Обновляет Box.Max[Axis] операцией *= с -1.0
247         Вызывает Swap(Box.Min[Axis], Box.Max[Axis])
252 Иначе
254   Вызывает UE_LOGF(LogPCG, Error, "Actor is invalid in GetActorLocalBounds")
257 Возвращает Box
```

<a id="sym-569074"></a>

## PCGHelpers::GetActorLocalBounds::__anon3ecbd5520202

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 227 · function

```
PCGHelpers::GetActorLocalBounds::__anon3ecbd5520202(const UPrimitiveComponent* InPrimComp)
```

Лямбда AST · строки 227–238

```
226 Захват лямбды — [bNonColliding, bIgnorePCGCreatedComponents, &WorldToActor, &Box]
229 Если (!InPrimComp->IsA<UBillboardComponent>())
231   Если ((bNonColliding || InPrimComp->IsCollisionEnabled()) && (!bIgnorePCGCreatedComponents || !InPrimComp->ComponentTags.Contains(DefaultPCGTag)))
234     Объявляет — const FTransform ComponentToActor = InPrimComp->GetComponentTransform() * WorldToActor;
235     Обновляет Box операцией += с InPrimComp->CalcBounds(ComponentToActor).GetBox()
```

<a id="sym-569075"></a>

## PCGHelpers::IsRuntimeOrPIE

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 260 · function

```
bool PCGHelpers::IsRuntimeOrPIE()
```

AST · строки 260–267

```
262 Ветка препроцессора — #if WITH_EDITOR
263   Возвращает (GEditor && GEditor->PlayWorld) || GIsPlayInEditorWorld || IsRunningGame()
264   Ветка препроцессора — #else
265     Возвращает true
```

<a id="sym-569076"></a>

## PCGHelpers::GetLandscapeBounds

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 269 · function

```
FBox PCGHelpers::GetLandscapeBounds(const ALandscapeProxy * InLandscape)
```

AST с фрагментами · строки 269–296

```
271 Вызывает check(InLandscape)
273 Если (const ALandscape* Landscape = Cast<const ALandscape>(InLandscape))
276   Если (Landscape->GetLandscapeInfo() == nullptr)
278     Возвращает FBox(EForceInit::ForceInit)
281   Ветка препроцессора — #if WITH_EDITOR
282     Если (!IsRuntimeOrPIE())
284       Возвращает Landscape->GetCompleteBounds()
286     Фрагмент с неоднозначным синтаксисом — else
289   Возвращает Landscape->GetLoadedBounds()
292 Иначе
294   Возвращает InLandscape->GetProxyBounds()
```

<a id="sym-569077"></a>

## PCGHelpers::GetAllLandscapeProxies

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 298 · function

```
TArray<TWeakObjectPtr<ALandscapeProxy>> PCGHelpers::GetAllLandscapeProxies(UWorld * InWorld)
```

AST · строки 298–311

```
300 Объявляет — TArray<TWeakObjectPtr<ALandscapeProxy>> LandscapeProxies;
302 Цикл — for (TObjectIterator<ALandscapeProxy> It; It; ++It)
304   Если (It->GetWorld() == InWorld)
306     Вызывает LandscapeProxies.Add(*It)
310 Возвращает LandscapeProxies
```

<a id="sym-569078"></a>

## PCGHelpers::GetLandscape

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 313 · function

```
ALandscape * PCGHelpers::GetLandscape(UWorld * InWorld,const FBox & InBounds)
```

AST · строки 313–336

```
315 Объявляет — ALandscape* Landscape = nullptr;
317 Если (!InBounds.IsValid)
319   Возвращает Landscape
322 Цикл — for (TObjectIterator<ALandscape> It; It; ++It)
324   Если (IsValid(*It) && It->GetWorld() == InWorld)
326     Объявляет — const FBox LandscapeBounds = GetLandscapeBounds(*It);
327     Если (LandscapeBounds.IsValid && LandscapeBounds.Intersect(InBounds))
329       Записывает в Landscape значение (*It)
330       Выходит из ближайшего цикла или switch — break;
335 Возвращает Landscape
```

<a id="sym-569079"></a>

## PCGHelpers::GetLandscapeProxies

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 338 · function

```
TArray<TWeakObjectPtr<ALandscapeProxy>> PCGHelpers::GetLandscapeProxies(UWorld * InWorld,const FBox & InBounds)
```

AST · строки 338–360

```
340 Объявляет — TArray<TWeakObjectPtr<ALandscapeProxy>> LandscapeProxies;
342 Если (!InBounds.IsValid)
344   Возвращает LandscapeProxies
347 Цикл — for (TObjectIterator<ALandscapeProxy> It; It; ++It)
349   Если (IsValid(*It) && It->GetWorld() == InWorld)
351     Объявляет — const FBox LandscapeBounds = GetLandscapeBounds(*It);
352     Если (LandscapeBounds.IsValid && LandscapeBounds.Intersect(InBounds))
354       Вызывает LandscapeProxies.Add(*It)
359 Возвращает LandscapeProxies
```

<a id="sym-569080"></a>

## PCGHelpers::GetPCGWorldActor

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 362 · function

```
APCGWorldActor * PCGHelpers::GetPCGWorldActor(UWorld * InWorld)
```

AST · строки 362–365

```
364 Возвращает (InWorld && InWorld->GetSubsystem<UPCGSubsystem>()) ? InWorld->GetSubsystem<UPCGSubsystem>()->GetPCGWorldActor() : nullptr
```

<a id="sym-569081"></a>

## PCGHelpers::FindPCGWorldActor

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 367 · function

```
APCGWorldActor * PCGHelpers::FindPCGWorldActor(UWorld * InWorld)
```

AST · строки 367–370

```
369 Возвращает (InWorld && InWorld->GetSubsystem<UPCGSubsystem>()) ? InWorld->GetSubsystem<UPCGSubsystem>()->FindPCGWorldActor() : nullptr
```

<a id="sym-569082"></a>

## PCGHelpers::GetStringArrayFromCommaSeparatedString

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 373 · function

```
TArray<FString> PCGHelpers::GetStringArrayFromCommaSeparatedString(const FString & InCommaSeparatedString,const FPCGContext * InOptionalContext)
```

AST · строки 373–391

```
375 Ветка препроцессора — #if WITH_EDITOR
376   Если (InCommaSeparatedString.Contains(" "))
378     Вызывает PCGLog::LogWarningOnGraph( FText::Format(LOCTEXT( "AttributeOrTagContainsSpace", "The comma separated list '{0}' contains an internal space character, which should no longer be parsed as a separator. \n" "Disable 'bParseOnWhiteSpace' on the node to deprecate and update the behavior."), FText::FromString(InCommaSeparatedString)), InOptionalContext)
387 Объявляет — TArray<FString> Result;
388 Вызывает InCommaSeparatedString.ParseIntoArrayWS(Result, TEXT(","))
390 Возвращает Result
```

<a id="sym-569083"></a>

## PCGHelpers::GetStringArrayFromCommaSeparatedList

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 393 · function

```
TArray<FString> PCGHelpers::GetStringArrayFromCommaSeparatedList(const FString & InCommaSeparatedString)
```

AST · строки 393–404

```
395 Объявляет — TArray<FString> Result;
396 Вызывает InCommaSeparatedString.ParseIntoArray(Result, TEXT(","))
398 Перебор — for (FString& String : Result)
400   Вызывает String.TrimStartAndEndInline()
403 Возвращает Result
```

<a id="sym-569084"></a>

## PCGHelpers::CanBeExpanded

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 407 · function

```
bool PCGHelpers::CanBeExpanded(UClass * ObjectClass)
```

AST · строки 407–418

```
410 Если (!ObjectClass || ObjectClass->GetFName() == TEXT("NiagaraSystem") || ObjectClass->GetFName() == TEXT("NiagaraComponent"))
414   Возвращает false
417 Возвращает true
```

<a id="sym-569085"></a>

## PCGHelpers::GatherDependencies

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 420 · function

```
void PCGHelpers::GatherDependencies(UObject * Object,TSet<TObjectPtr<UObject>> & OutDependencies,int32 MaxDepth,const TArray<UClass * > & InExcludedClasses)
```

AST · строки 420–434

```
422 Объявляет — UClass* ObjectClass = Object ? Object->GetClass() : nullptr;
424 Если (!CanBeExpanded(ObjectClass))
426   Завершает вызов без значения
428 Вызывает checkSlow(ObjectClass)
430 Цикл — for (FProperty* Property = ObjectClass->PropertyLink; Property != nullptr; Property = Property->PropertyLinkNext)
432   Вызывает GatherDependencies(Property, Object, OutDependencies, MaxDepth, InExcludedClasses)
```

<a id="sym-569086"></a>

## PCGHelpers::GatherDependencies

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 437 · function

```
void PCGHelpers::GatherDependencies(FProperty * Property,const void * InContainer,TSet<TObjectPtr<UObject>> & OutDependencies,int32 MaxDepth,const TArray<UClass * > & InExcludedClasses)
```

AST · строки 437–522

```
440 Если (!Property || Property->HasAnyPropertyFlags(CPF_Transient | CPF_DuplicateTransient | CPF_Deprecated))
442   Завершает вызов без значения
445 Объявляет — auto AddToDependenciesAndGatherRecursively = [&OutDependencies, MaxDepth, &InExcludedClasses](UObject* Object) { if (Object && !OutDependencies.Contains(Object)) { // If we explicitly don't want to track this object, early out. if (!Object->GetClass() || !CanBeExpanded(Object->GetClass()) || Algo::AnyOf(InExcludedClasses, [InClass = Object->GetClass()](const UClass* ExcludedClass) { return InClass->IsChildOf(ExcludedClass); })) { return; } OutDependencies.Add(Object); if (MaxDepth != 0) { GatherDependencies(Object, OutDependencies, MaxDepth - 1, InExcludedClasses); } } };
464 Если (!InContainer || !Property)
466   Завершает вызов без значения
469 Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
471   Объявляет — UObject* Object = ObjectProperty->GetPropertyValue_InContainer(InContainer);
472   Вызывает AddToDependenciesAndGatherRecursively(Object)
474 Иначе
474   Если (FWeakObjectProperty* WeakObjectProperty = CastField<FWeakObjectProperty>(Property))
476     Объявляет — FWeakObjectPtr WeakObject = WeakObjectProperty->GetPropertyValue_InContainer(InContainer);
477     Вызывает AddToDependenciesAndGatherRecursively(WeakObject.Get())
479   Иначе
479     Если (FSoftObjectProperty* SoftObjectProperty = CastField<FSoftObjectProperty>(Property))
481       Объявляет — FSoftObjectPtr SoftObject = SoftObjectProperty->GetPropertyValue_InContainer(InContainer);
482       Вызывает AddToDependenciesAndGatherRecursively(SoftObject.Get())
484     Иначе
484       Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
486         Объявляет — const void* StructContainer = StructProperty->ContainerPtrToValuePtr<const void>(InContainer);
487         Цикл — for (TFieldIterator<FProperty> It(StructProperty->Struct); It; ++It)
489           Вызывает GatherDependencies(*It, StructContainer, OutDependencies, MaxDepth, InExcludedClasses)
492       Иначе
492         Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
494           Объявляет — FScriptArrayHelper_InContainer Helper(ArrayProperty, InContainer);
495           Цикл — for (int32 DynamicIndex = 0; DynamicIndex < Helper.Num(); ++DynamicIndex)
497             Объявляет — const void* ValuePtr = Helper.GetRawPtr(DynamicIndex);
498             Вызывает GatherDependencies(ArrayProperty->Inner, ValuePtr, OutDependencies, MaxDepth, InExcludedClasses)
501         Иначе
501           Если (FMapProperty* MapProperty = CastField<FMapProperty>(Property))
503             Объявляет — FScriptMapHelper_InContainer Helper(MapProperty, InContainer);
504             Цикл — for (FScriptMapHelper::FIterator It(Helper); It; ++It)
508               Объявляет — const void* PairKeyValuePtr = Helper.GetKeyPtr(It);
509               Вызывает GatherDependencies(MapProperty->KeyProp, PairKeyValuePtr, OutDependencies, MaxDepth, InExcludedClasses)
510               Вызывает GatherDependencies(MapProperty->ValueProp, PairKeyValuePtr, OutDependencies, MaxDepth, InExcludedClasses)
513           Иначе
513             Если (FSetProperty* SetProperty = CastField<FSetProperty>(Property))
515               Объявляет — FScriptSetHelper_InContainer Helper(SetProperty, InContainer);
516               Цикл — for (FScriptSetHelper::FIterator It(Helper); It; ++It)
518                 Объявляет — const void* ValuePtr = Helper.GetElementPtr(It);
519                 Вызывает GatherDependencies(SetProperty->ElementProp, ValuePtr, OutDependencies, MaxDepth, InExcludedClasses)
```

<a id="sym-569087"></a>

## PCGHelpers::GatherDependencies::__anon3ecbd5520302

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 445 · function

```
PCGHelpers::GatherDependencies::__anon3ecbd5520302(UObject* Object)
```

Лямбда AST · строки 445–462

```
445 Захват лямбды — [&OutDependencies, MaxDepth, &InExcludedClasses]
446 Если (Object && !OutDependencies.Contains(Object))
449   Если (!Object->GetClass() || !CanBeExpanded(Object->GetClass()) || Algo::AnyOf(InExcludedClasses, [InClass = Object->GetClass()](const UClass* ExcludedClass) { return InClass->IsChildOf(ExcludedClass); }))
453     Завершает вызов без значения
456   Вызывает OutDependencies.Add(Object)
457   Если (MaxDepth != 0)
459     Вызывает GatherDependencies(Object, OutDependencies, MaxDepth - 1, InExcludedClasses)
```

<a id="sym-569088"></a>

## PCGHelpers::GatherDependencies::__anon3ecbd5520302::__anon3ecbd5520402

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 451 · function

```
PCGHelpers::GatherDependencies::__anon3ecbd5520302::__anon3ecbd5520402(const UClass* ExcludedClass)
```

Лямбда AST · строки 451–451

```
451 Захват лямбды — [InClass = Object->GetClass()]
451 Возвращает InClass->IsChildOf(ExcludedClass)
```

<a id="sym-569089"></a>

## PCGHelpers::IsInWorldPartitionBuilderCommandletContext

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 524 · function

```
bool PCGHelpers::IsInWorldPartitionBuilderCommandletContext()
```

AST · строки 524–530

```
526 Объявляет — static const UClass* WorldPartitionBuilderCommandletClass = FindObject<UClass>(nullptr, TEXT("/Script/UnrealEd.WorldPartitionBuilderCommandlet"), EFindObjectFlags::ExactClass);
527 Вызывает check(WorldPartitionBuilderCommandletClass)
528 Объявляет — const UClass* RunningCommandletClass = GetRunningCommandletClass();
529 Возвращает RunningCommandletClass && RunningCommandletClass->IsChildOf(WorldPartitionBuilderCommandletClass)
```

<a id="sym-569090"></a>

## PCGHelpers::IsNewObjectAndNotDefault

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 533 · function

```
bool PCGHelpers::IsNewObjectAndNotDefault(const UObject * InObject,bool bCheckHierarchy)
```

AST · строки 533–545

```
535 Объявляет — const UObject* CurrentInspectedObject = InObject;
536 Цикл с условием — while (bCheckHierarchy && CurrentInspectedObject && CurrentInspectedObject->HasAnyFlags(RF_DefaultSubObject))
538   Записывает в CurrentInspectedObject значение CurrentInspectedObject->GetOuter()
544 Возвращает CurrentInspectedObject && !CurrentInspectedObject->HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad | RF_NeedPostLoad)
```

<a id="sym-569091"></a>

## PCGHelpers::GetGenerationGridSizes

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 547 · function

```
bool PCGHelpers::GetGenerationGridSizes(const UPCGGraph * InGraph,const APCGWorldActor * InWorldActor,PCGHiGenGrid::FSizeArray & OutGridSizes,bool & bOutHasUnbounded)
```

AST · строки 547–566

```
549 Записывает в bOutHasUnbounded значение false
551 Если (InGraph && InGraph->IsHierarchicalGenerationEnabled())
553   Вызывает InGraph->GetGridSizes(OutGridSizes, bOutHasUnbounded)
554   Возвращает true
556 Иначе
556   Если (InWorldActor)
558     Вызывает OutGridSizes.Add(InWorldActor->PartitionGridSize)
559     Возвращает true
561   Иначе
563     Вызывает OutGridSizes.Add(PCGHiGenGrid::UnboundedGridSize())
564     Возвращает true
```

<a id="sym-569092"></a>

## PCGHelpers::GetGenerationGridSize

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 568 · function

```
int32 PCGHelpers::GetGenerationGridSize(const IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 568–571

```
570 Возвращает InExecutionSource ? InExecutionSource->GetExecutionState().GetGenerationGridSize() : PCGHiGenGrid::UninitializedGridSize()
```

<a id="sym-569093"></a>

## PCGHelpers::IsRuntimeGeneration

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 573 · function

```
bool PCGHelpers::IsRuntimeGeneration(const IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 573–576

```
575 Возвращает InExecutionSource && InExecutionSource->GetExecutionState().IsManagedByRuntimeGenSystem()
```

<a id="sym-569094"></a>

## PCGHelpers::GetGeneratedActorsFolderPath

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 579 · function

```
void PCGHelpers::GetGeneratedActorsFolderPath(const AActor * InTargetActor,FString & OutFolderPath)
```

AST · строки 579–597

```
581 Если (!InTargetActor)
583   Завершает вызов без значения
587 Объявляет — TStringBuilderWithBuffer<TCHAR, 1024> GeneratedActorsFolder;
589 Объявляет — FName TargetActorFolder = InTargetActor->GetFolderPath();
590 Если (TargetActorFolder != NAME_None)
592   Операция — GeneratedActorsFolder << TargetActorFolder.ToString() << "/"
595 Операция — GeneratedActorsFolder << InTargetActor->GetActorLabel() << "_Generated"
596 Записывает в OutFolderPath значение GeneratedActorsFolder
```

<a id="sym-569095"></a>

## PCGHelpers::GetGeneratedActorsFolderPath

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 599 · function

```
void PCGHelpers::GetGeneratedActorsFolderPath(const AActor * InTargetActor,const FPCGContext * InContext,EPCGAttachOptions AttachOptions,FString & OutFolderPath)
```

AST · строки 599–617

```
601 Если (AttachOptions == EPCGAttachOptions::Attached || AttachOptions == EPCGAttachOptions::NotAttached)
603   Записывает в OutFolderPath значение FString()
605 Иначе
605   Если (AttachOptions == EPCGAttachOptions::InFolder)
607     Вызывает GetGeneratedActorsFolderPath(InTargetActor, OutFolderPath)
609   Иначе
609     Если (AttachOptions == EPCGAttachOptions::InGraphFolder && InContext && InContext->GetStack() && InContext->GetStack()->GetRootGraph())
611       Записывает в OutFolderPath значение InContext->GetStack()->GetRootGraph()->GetName() + "_Generated"
613     Иначе
615       Записывает в OutFolderPath значение TEXT("PCG_Generated_Actors")
```

<a id="sym-569096"></a>

## PCGHelpers::AttachToParent

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 621 · function

```
void PCGHelpers::AttachToParent(AActor * InActorToAttach,AActor * InParent,EPCGAttachOptions AttachOptions,const FString & InGeneratedPath)
```

Передаёт управление AttachToParent с аргументами InActorToAttach, InParent, AttachOptions, nullptr, InGeneratedPath. Сам вызов записан как отдельная инструкция.

AST · строки 621–624

```
623 Вызывает AttachToParent(InActorToAttach, InParent, AttachOptions, nullptr, InGeneratedPath)
```

<a id="sym-569097"></a>

## PCGHelpers::AttachToParent

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 626 · function

```
void PCGHelpers::AttachToParent(AActor * InActorToAttach,AActor * InParent,EPCGAttachOptions AttachOptions,const FPCGContext * InContext,const FString & InGeneratedPath)
```

AST с фрагментами · строки 626–650

```
628 Если (!InParent)
630   Завершает вызов без значения
633 Если (AttachOptions == EPCGAttachOptions::Attached)
635   Вызывает InActorToAttach->AttachToActor(InParent, FAttachmentTransformRules::KeepWorldTransform)
637 Ветка препроцессора — #if WITH_EDITOR
638   Объявляет — else if(AttachOptions != EPCGAttachOptions::NotAttached)
640   Объявляет — FString DefaultFolderPath;
641   Если (InGeneratedPath.IsEmpty())
643     Вызывает GetGeneratedActorsFolderPath(InParent, InContext, AttachOptions, DefaultFolderPath)
646   Объявляет — const FString& FolderPath = (InGeneratedPath.IsEmpty() ? DefaultFolderPath : InGeneratedPath);
647   Вызывает InActorToAttach->SetFolderPath(*FolderPath)
```

<a id="sym-569098"></a>

## PCGHelpers::FindUserFunctions

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 652 · function

```
TArray<UFunction * > PCGHelpers::FindUserFunctions(TSubclassOf<UObject> ObjectClass,const TArray<FName> & FunctionNames,const TArray<const UFunction * > & FunctionPrototypes,const FPCGContext * InContext)
```

AST · строки 652–700

```
654 Объявляет — TArray<UFunction*> Functions;
656 Если (!ObjectClass)
658   Возвращает Functions
661 Перебор — for (FName FunctionName : FunctionNames)
663   Если (FunctionName == NAME_None)
665     Переходит к следующей итерации — continue;
668   Если (UFunction* Function = ObjectClass->FindFunctionByName(FunctionName))
670     Ветка препроцессора — #if WITH_EDITOR
673       Если (ObjectClass->GetDefaultObject()->IsA<AActor>() && !Function->GetBoolMetaData(TEXT("CallInEditor")))
675         Вызывает PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("CallInEditorFailed", "Function '{0}' in class '{1}' requires CallInEditor to be true while in-editor."), FText::FromName(FunctionName), FText::FromName(ObjectClass->GetFName())), InContext)
676         Переходит к следующей итерации — continue;
679     Перебор — for (const UFunction* Prototype : FunctionPrototypes)
681       Если (Function->IsSignatureCompatibleWith(Prototype))
683         Вызывает Functions.Add(Function)
684         Выходит из ближайшего цикла или switch — break;
688     Если (Functions.IsEmpty() || Functions.Last() != Function)
690       Вызывает PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("ParametersIncorrect", "Function '{0}' in class '{1}' has incorrect parameters."), FText::FromName(FunctionName), FText::FromName(ObjectClass->GetFName())), InContext)
693   Иначе
695     Вызывает PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("FunctionNotFound", "Function '{0}' was not found in class '{1}'."), FText::FromName(FunctionName), FText::FromName(ObjectClass->GetFName())), InContext)
699 Возвращает Functions
```

<a id="sym-569099"></a>

## PCGHelpers::GetDensityMergeFunction

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 702 · function

```
TFunction<float (float,float)> PCGHelpers::GetDensityMergeFunction(EPCGDensityMergeOperation InOperation)
```

AST · строки 702–716

```
704 Выбор ветви — switch (InOperation)
706   Ветка EPCGDensityMergeOperation::Set
706     Возвращает [](float A, float B) { return B; }
707   Ветка EPCGDensityMergeOperation::Ignore
707     Возвращает [](float A, float B) { return A; }
708   Ветка EPCGDensityMergeOperation::Minimum
708     Возвращает [](float A, float B) { return FMath::Min(A, B); }
709   Ветка EPCGDensityMergeOperation::Maximum
709     Возвращает [](float A, float B) { return FMath::Max(A, B); }
710   Ветка EPCGDensityMergeOperation::Add
710     Возвращает [](float A, float B) { return A + B; }
711   Ветка EPCGDensityMergeOperation::Subtract
711     Возвращает [](float A, float B) { return A - B; }
712   Ветка EPCGDensityMergeOperation::Multiply
712     Возвращает [](float A, float B) { return A * B; }
713   Ветка EPCGDensityMergeOperation::Divide
713     Возвращает [](float A, float B) { return B != 0.0f ? (A / B) : 0.0f; }
714   Ветка default
714     Вызывает checkNoEntry()
714     Возвращает [](float, float) { return 0.0f; }
```

<a id="sym-569100"></a>

## PCGHelpers::GetDensityMergeFunction::__anon3ecbd5520502

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 706 · function

```
PCGHelpers::GetDensityMergeFunction::__anon3ecbd5520502(float A, float B)
```

Лямбда AST · строки 706–706

```
706 Захват лямбды — []
706 Возвращает B
```

<a id="sym-569101"></a>

## PCGHelpers::GetDensityMergeFunction::__anon3ecbd5520602

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 707 · function

```
PCGHelpers::GetDensityMergeFunction::__anon3ecbd5520602(float A, float B)
```

Лямбда AST · строки 707–707

```
707 Захват лямбды — []
707 Возвращает A
```

<a id="sym-569102"></a>

## PCGHelpers::GetDensityMergeFunction::__anon3ecbd5520702

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 708 · function

```
PCGHelpers::GetDensityMergeFunction::__anon3ecbd5520702(float A, float B)
```

Лямбда AST · строки 708–708

```
708 Захват лямбды — []
708 Возвращает FMath::Min(A, B)
```

<a id="sym-569103"></a>

## PCGHelpers::GetDensityMergeFunction::__anon3ecbd5520802

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 709 · function

```
PCGHelpers::GetDensityMergeFunction::__anon3ecbd5520802(float A, float B)
```

Лямбда AST · строки 709–709

```
709 Захват лямбды — []
709 Возвращает FMath::Max(A, B)
```

<a id="sym-569104"></a>

## PCGHelpers::GetDensityMergeFunction::__anon3ecbd5520902

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 710 · function

```
PCGHelpers::GetDensityMergeFunction::__anon3ecbd5520902(float A, float B)
```

Лямбда AST · строки 710–710

```
710 Захват лямбды — []
710 Возвращает A + B
```

<a id="sym-569105"></a>

## PCGHelpers::GetDensityMergeFunction::__anon3ecbd5520a02

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 711 · function

```
PCGHelpers::GetDensityMergeFunction::__anon3ecbd5520a02(float A, float B)
```

Лямбда AST · строки 711–711

```
711 Захват лямбды — []
711 Возвращает A - B
```

<a id="sym-569106"></a>

## PCGHelpers::GetDensityMergeFunction::__anon3ecbd5520b02

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 712 · function

```
PCGHelpers::GetDensityMergeFunction::__anon3ecbd5520b02(float A, float B)
```

Лямбда AST · строки 712–712

```
712 Захват лямбды — []
712 Возвращает A * B
```

<a id="sym-569107"></a>

## PCGHelpers::GetDensityMergeFunction::__anon3ecbd5520c02

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 713 · function

```
PCGHelpers::GetDensityMergeFunction::__anon3ecbd5520c02(float A, float B)
```

Лямбда AST · строки 713–713

```
713 Захват лямбды — []
713 Возвращает B != 0.0f ? (A / B) : 0.0f
```

<a id="sym-569108"></a>

## PCGHelpers::GetDensityMergeFunction::__anon3ecbd5520d02

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 714 · function

```
PCGHelpers::GetDensityMergeFunction::__anon3ecbd5520d02(float, float)
```

Лямбда AST · строки 714–714

```
714 Захват лямбды — []
714 Возвращает 0.0f
```

<a id="sym-569109"></a>

## PCGHelpers::GetRandomIndices

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 718 · function

```
TArray<int32> PCGHelpers::GetRandomIndices(FRandomStream & RandomStream,const int32 ArraySize,const int32 NumSelections)
```

AST · строки 718–744

```
720 Если (ArraySize < 1 || NumSelections < 1)
722   Возвращает {}
725 Объявляет — const int32 N = FMath::Min(NumSelections, ArraySize);
727 Объявляет — TArray<int32> RandomIndices;
728 Вызывает RandomIndices.Reserve(N)
730 Объявляет — const int32 Max = ArraySize - NumSelections;
731 Цикл — for (int i = 0; i < N; ++i)
733   Вызывает RandomIndices.Emplace(RandomStream.RandRange(0, Max))
736 Вызывает RandomIndices.Sort()
738 Цикл — for (int i = 0; i < RandomIndices.Num(); ++i)
740   Обновляет RandomIndices[i] операцией += с i
743 Возвращает RandomIndices
```

<a id="sym-569110"></a>

## PCGHelpers::IsServer

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 746 · function

```
bool PCGHelpers::IsServer(const UWorld * InWorld)
```

AST · строки 746–749

```
748 Возвращает IsDedicatedServer(InWorld) || IsListenServer(InWorld)
```

<a id="sym-569111"></a>

## PCGHelpers::IsDedicatedServer

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 751 · function

```
bool PCGHelpers::IsDedicatedServer(const UWorld * InWorld)
```

AST · строки 751–762

```
753 Если (InWorld)
755   Объявляет — const ENetMode NetMode = InWorld->GetNetMode();
756   Возвращает NetMode == NM_DedicatedServer
758 Иначе
760   Возвращает false
```

<a id="sym-569112"></a>

## PCGHelpers::IsListenServer

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 764 · function

```
bool PCGHelpers::IsListenServer(const UWorld * InWorld)
```

AST · строки 764–775

```
766 Если (InWorld)
768   Объявляет — const ENetMode NetMode = InWorld->GetNetMode();
769   Возвращает NetMode == NM_ListenServer
771 Иначе
773   Возвращает false
```

<a id="sym-569113"></a>

## PCGHelpers::GetNumberOfElements

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 777 · function

```
int32 PCGHelpers::GetNumberOfElements(const UPCGData * InData,const FPCGMetadataDomainID & InDomainID)
```

AST · строки 777–789

```
779 Если (!InData->IsSupportedMetadataDomainID(InDomainID))
781   Возвращает 0
784 Объявляет — FPCGAttributePropertyInputSelector DomainSelector;
785 Вызывает DomainSelector.SetAttributeName(NAME_None)
786 Вызывает InData->SetDomainFromDomainID(InDomainID, DomainSelector)
787 Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys> DomainKeys = PCGAttributeAccessorHelpers::CreateConstKeys(InData, DomainSelector);
788 Возвращает DomainKeys ? DomainKeys->GetNum() : 0
```

<a id="sym-569114"></a>

## PCGHelpers::DebugDrawGenerationVolume

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 793 · function

```
void PCGHelpers::DebugDrawGenerationVolume(FPCGContext * InContext,const FColor * InOverrideColor)
```

AST · строки 793–842

```
795 Если (!InContext || !InContext->ExecutionSource.IsValid())
797   Завершает вызов без значения
800 Объявляет — const UPCGComponent* Component = Cast<UPCGComponent>(InContext->ExecutionSource.Get());
801 Объявляет — const FColor Color = InOverrideColor ? *InOverrideColor : FColor::MakeRandomSeededColor(Component ? (2 + Component->GetGenerationGridSize()) : 0);
803 Вызывает PCGHelpers::ExecuteOnGameThread(TEXT("Execution debug"), [ExecutionSource = InContext->ExecutionSource, Color]() { LLM_SCOPE_BYTAG(PCG); UWorld* World = ExecutionSource.IsValid() ? ExecutionSource->GetExecutionState().GetWorld() : nullptr; if (!World) { return; } const FBox Bounds = ExecutionSource->GetExecutionState().GetBounds(); const UPCGComponent* ComponentInner = Cast<UPCGComponent>(ExecutionSource.Get()); // Unfortunately DrawDebugString does not work in editor. if (ComponentInner && World->IsGameWorld()) { FString Text; if (ComponentInner->GetGenerationGridSize() == PCGHiGenGrid::UnboundedGridSize()) { if (ComponentInner->GetOwner()) { Text = ComponentInner->GetOwner()->GetName(); } } else { const FIntVector CellCoord = UPCGActorHelpers::GetCellCoord(Bounds.GetCenter(), ComponentInner->GetGenerationGridSize(), ComponentInner->Use2DGrid()); Text = FString::Format(TEXT("{0} ({1}, {2}, {3})"), { ComponentInner->GetGenerationGridSize(), CellCoord.X, CellCoord.Y, CellCoord.Z }); } DrawDebugString(World, Bounds.GetCenter() + FVector(0.0, 0.0, 100.0), Text, /*TestBaseActor=*/nullptr, Color, /*Duration=*/0.0f); } DrawDebugBox(World, Bounds.GetCenter(), Bounds.GetExtent(), Color, /*bPersistentLines=*/false, /*LifeTime=*/0.0f); // Add additional boxes to visually distinguish this vis and make the wireframe look "thicker". DrawDebugBox(World, Bounds.GetCenter(), Bounds.GetExtent() * FVector(0.95, 1.0, 1.0), Color, /*bPersistentLines=*/false, /*LifeTime=*/0.0f); DrawDebugBox(World, Bounds.GetCenter(), Bounds.GetExtent() * FVector(1.0, 0.95, 1.0), Color, /*bPersistentLines=*/false, /*LifeTime=*/0.0f); })
```

<a id="sym-569115"></a>

## PCGHelpers::DebugDrawGenerationVolume::__anon3ecbd5520e02

Plugins/PCG/Source/PCG/Private/Helpers/PCGHelpers.cpp, строка 804 · function

```
PCGHelpers::DebugDrawGenerationVolume::__anon3ecbd5520e02()
```

Лямбда AST · строки 804–841

```
803 Захват лямбды — [ExecutionSource = InContext->ExecutionSource, Color]
805 Вызывает LLM_SCOPE_BYTAG(PCG)
807 Объявляет — UWorld* World = ExecutionSource.IsValid() ? ExecutionSource->GetExecutionState().GetWorld() : nullptr;
808 Если (!World)
810   Завершает вызов без значения
813 Объявляет — const FBox Bounds = ExecutionSource->GetExecutionState().GetBounds();
814 Объявляет — const UPCGComponent* ComponentInner = Cast<UPCGComponent>(ExecutionSource.Get());
817 Если (ComponentInner && World->IsGameWorld())
819   Объявляет — FString Text;
820   Если (ComponentInner->GetGenerationGridSize() == PCGHiGenGrid::UnboundedGridSize())
822     Если (ComponentInner->GetOwner())
824       Записывает в Text значение ComponentInner->GetOwner()->GetName()
827   Иначе
829     Объявляет — const FIntVector CellCoord = UPCGActorHelpers::GetCellCoord(Bounds.GetCenter(), ComponentInner->GetGenerationGridSize(), ComponentInner->Use2DGrid());
830     Записывает в Text значение FString::Format(TEXT("{0} ({1}, {2}, {3})"), { ComponentInner->GetGenerationGridSize(), CellCoord.X, CellCoord.Y, CellCoord.Z })
833   Вызывает DrawDebugString(World, Bounds.GetCenter() + FVector(0.0, 0.0, 100.0), Text, /*TestBaseActor=*/nullptr, Color, /*Duration=*/0.0f)
836 Вызывает DrawDebugBox(World, Bounds.GetCenter(), Bounds.GetExtent(), Color, /*bPersistentLines=*/false, /*LifeTime=*/0.0f)
839 Вызывает DrawDebugBox(World, Bounds.GetCenter(), Bounds.GetExtent() * FVector(0.95, 1.0, 1.0), Color, /*bPersistentLines=*/false, /*LifeTime=*/0.0f)
840 Вызывает DrawDebugBox(World, Bounds.GetCenter(), Bounds.GetExtent() * FVector(1.0, 0.95, 1.0), Color, /*bPersistentLines=*/false, /*LifeTime=*/0.0f)
```

<a id="sym-569116"></a>

## PCGMetadataHelpers::HasSameRoot

Plugins/PCG/Source/PCG/Private/Helpers/PCGMetadataHelpers.cpp, строка 18 · function

```
bool PCGMetadataHelpers::HasSameRoot(const UPCGMetadata * Metadata1,const UPCGMetadata * Metadata2)
```

AST · строки 18–21

```
20 Возвращает Metadata1 && Metadata2 && Metadata1->GetRoot() == Metadata2->GetRoot()
```

<a id="sym-569117"></a>

## PCGMetadataHelpers::HasSameRoot

Plugins/PCG/Source/PCG/Private/Helpers/PCGMetadataHelpers.cpp, строка 23 · function

```
bool PCGMetadataHelpers::HasSameRoot(const FPCGMetadataDomain * Metadata1,const FPCGMetadataDomain * Metadata2)
```

AST · строки 23–26

```
25 Возвращает Metadata1 && Metadata2 && Metadata1->GetRoot() == Metadata2->GetRoot()
```

<a id="sym-569118"></a>

## PCGMetadataHelpers::GetDefaultMetadataDomain

Plugins/PCG/Source/PCG/Private/Helpers/PCGMetadataHelpers.cpp, строка 28 · function

```
FPCGMetadataDomain * PCGMetadataHelpers::GetDefaultMetadataDomain(UPCGMetadata * InMetadata)
```

AST · строки 28–31

```
30 Возвращает InMetadata ? InMetadata->GetDefaultMetadataDomain() : nullptr
```

<a id="sym-569119"></a>

## PCGMetadataHelpers::GetParentMetadata

Plugins/PCG/Source/PCG/Private/Helpers/PCGMetadataHelpers.cpp, строка 33 · function

```
const UPCGMetadata * PCGMetadataHelpers::GetParentMetadata(const UPCGMetadata * Metadata)
```

AST · строки 33–42

```
35 Вызывает check(Metadata)
36 Объявляет — TWeakObjectPtr<const UPCGMetadata> Parent = Metadata->GetParentPtr();
41 Возвращает Parent.Get()
```

<a id="sym-569120"></a>

## PCGMetadataHelpers::GetParentMetadata

Plugins/PCG/Source/PCG/Private/Helpers/PCGMetadataHelpers.cpp, строка 44 · function

```
const FPCGMetadataDomain * PCGMetadataHelpers::GetParentMetadata(const FPCGMetadataDomain * Metadata)
```

AST · строки 44–48

```
46 Вызывает check(Metadata)
47 Возвращает Metadata->GetParent()
```

<a id="sym-569121"></a>

## PCGMetadataHelpers::InitializeMetadataWithDataDomainCopyAndElementsNoCopy

Plugins/PCG/Source/PCG/Private/Helpers/PCGMetadataHelpers.cpp, строка 50 · function

```
void PCGMetadataHelpers::InitializeMetadataWithDataDomainCopyAndElementsNoCopy(const UPCGData * InData,UPCGData * OutData)
```

AST с фрагментами · строки 50–67

```
52 Вызывает check(InData && OutData && InData->ConstMetadata() && OutData->MutableMetadata())
55 Объявляет — const FPCGMetadataDomain* InDataDomain = InData->ConstMetadata()->GetConstMetadataDomain(PCGMetadataDomainID::Data);
56 Объявляет — FPCGMetadataDomain* OutDataDomain = OutData->MutableMetadata()->GetMetadataDomain(PCGMetadataDomainID::Data);
58 Если (InDataDomain && OutDataDomain)
60   Вызывает OutDataDomain->InitializeAsCopy(InDataDomain)
64 Объявляет — const FPCGMetadataDomain* InElementDomain = InData->ConstMetadata()->GetConstMetadataDomain(PCGMetadataDomainID::Elements);
65 Объявляет — FPCGMetadataDomain* OutElementDomain = OutData->MutableMetadata()->GetMetadataDomain(PCGMetadataDomainID::Elements);
66 Вызывает OutElementDomain->AddAttributes(InElementDomain)
```

<a id="sym-569122"></a>

## PCGMetadataHelpers::GetConstMetadata

Plugins/PCG/Source/PCG/Private/Helpers/PCGMetadataHelpers.cpp, строка 69 · function

```
const UPCGMetadata * PCGMetadataHelpers::GetConstMetadata(const UPCGData * InData)
```

AST · строки 69–72

```
71 Возвращает InData ? InData->ConstMetadata() : nullptr
```

<a id="sym-569123"></a>

## PCGMetadataHelpers::GetMutableMetadata

Plugins/PCG/Source/PCG/Private/Helpers/PCGMetadataHelpers.cpp, строка 74 · function

```
UPCGMetadata * PCGMetadataHelpers::GetMutableMetadata(UPCGData * InData)
```

AST · строки 74–77

```
76 Возвращает InData ? InData->MutableMetadata() : nullptr
```

<a id="sym-569124"></a>

## PCGMetadataHelpers::CreateObjectPathGetter

Plugins/PCG/Source/PCG/Private/Helpers/PCGMetadataHelpers.cpp, строка 79 · function

```
bool PCGMetadataHelpers::CreateObjectPathGetter(const FPCGMetadataAttributeBase * InAttributeBase,TFunction<void (int64,FSoftObjectPath &)> & OutGetter)
```

AST · строки 79–107

```
81 Если (!InAttributeBase)
83   Возвращает false
86 Если (InAttributeBase->GetTypeId() == PCG::Private::MetadataTypes<FString>::Id)
88   Записывает в OutGetter значение [InAttributeBase](int64 InMetadataKey, FSoftObjectPath& OutSoftObjectPath) { FString Path = static_cast<const FPCGMetadataAttribute<FString>*>(InAttributeBase)->GetValueFromItemKey(InMetadataKey); OutSoftObjectPath = FSoftObjectPath(Path); }
94   Возвращает true
96 Иначе
96   Если (InAttributeBase->GetTypeId() == PCG::Private::MetadataTypes<FSoftObjectPath>::Id)
98     Записывает в OutGetter значение [InAttributeBase](int64 InMetadataKey, FSoftObjectPath& OutSoftObjectPath) { OutSoftObjectPath = static_cast<const FPCGMetadataAttribute<FSoftObjectPath>*>(InAttributeBase)->GetValueFromItemKey(InMetadataKey); }
103     Возвращает true
106 Возвращает false
```

<a id="sym-569125"></a>

## PCGMetadataHelpers::CreateObjectPathGetter::__anon437444330102

Plugins/PCG/Source/PCG/Private/Helpers/PCGMetadataHelpers.cpp, строка 89 · function

```
PCGMetadataHelpers::CreateObjectPathGetter::__anon437444330102(int64 InMetadataKey, FSoftObjectPath& OutSoftObjectPath)
```

Лямбда AST · строки 89–92

```
88 Захват лямбды — [InAttributeBase]
90 Объявляет — FString Path = static_cast<const FPCGMetadataAttribute<FString>*>(InAttributeBase)->GetValueFromItemKey(InMetadataKey);
91 Записывает в OutSoftObjectPath значение FSoftObjectPath(Path)
```

<a id="sym-569126"></a>

## PCGMetadataHelpers::CreateObjectPathGetter::__anon437444330202

Plugins/PCG/Source/PCG/Private/Helpers/PCGMetadataHelpers.cpp, строка 99 · function

```
PCGMetadataHelpers::CreateObjectPathGetter::__anon437444330202(int64 InMetadataKey, FSoftObjectPath& OutSoftObjectPath)
```

Лямбда AST · строки 99–101

```
98 Захват лямбды — [InAttributeBase]
100 Записывает в OutSoftObjectPath значение static_cast<const FPCGMetadataAttribute<FSoftObjectPath>*>(InAttributeBase)->GetValueFromItemKey(InMetadataKey)
```

<a id="sym-569127"></a>

## PCGMetadataHelpers::CreateObjectOrClassPathGetter

Plugins/PCG/Source/PCG/Private/Helpers/PCGMetadataHelpers.cpp, строка 109 · function

```
bool PCGMetadataHelpers::CreateObjectOrClassPathGetter(const FPCGMetadataAttributeBase * InAttributeBase,TFunction<void (int64,FSoftObjectPath &)> & OutGetter)
```

AST · строки 109–146

```
111 Если (!InAttributeBase)
113   Возвращает false
116 Если (InAttributeBase->GetTypeId() == PCG::Private::MetadataTypes<FString>::Id)
118   Записывает в OutGetter значение [InAttributeBase](int64 InMetadataKey, FSoftObjectPath& OutSoftObjectPath) { FString Path = static_cast<const FPCGMetadataAttribute<FString>*>(InAttributeBase)->GetValueFromItemKey(InMetadataKey); OutSoftObjectPath = FSoftObjectPath(Path); }
124   Возвращает true
126 Иначе
126   Если (InAttributeBase->GetTypeId() == PCG::Private::MetadataTypes<FSoftObjectPath>::Id)
128     Записывает в OutGetter значение [InAttributeBase](int64 InMetadataKey, FSoftObjectPath& OutSoftObjectPath) { OutSoftObjectPath = static_cast<const FPCGMetadataAttribute<FSoftObjectPath>*>(InAttributeBase)->GetValueFromItemKey(InMetadataKey); }
133     Возвращает true
135   Иначе
135     Если (InAttributeBase->GetTypeId() == PCG::Private::MetadataTypes<FSoftClassPath>::Id)
137       Записывает в OutGetter значение [InAttributeBase](int64 InMetadataKey, FSoftObjectPath& OutSoftObjectPath) { OutSoftObjectPath = static_cast<const FPCGMetadataAttribute<FSoftClassPath>*>(InAttributeBase)->GetValueFromItemKey(InMetadataKey); }
142       Возвращает true
145 Возвращает false
```

<a id="sym-569128"></a>

## PCGMetadataHelpers::CreateObjectOrClassPathGetter::__anon437444330302

Plugins/PCG/Source/PCG/Private/Helpers/PCGMetadataHelpers.cpp, строка 119 · function

```
PCGMetadataHelpers::CreateObjectOrClassPathGetter::__anon437444330302(int64 InMetadataKey, FSoftObjectPath& OutSoftObjectPath)
```

Лямбда AST · строки 119–122

```
118 Захват лямбды — [InAttributeBase]
120 Объявляет — FString Path = static_cast<const FPCGMetadataAttribute<FString>*>(InAttributeBase)->GetValueFromItemKey(InMetadataKey);
121 Записывает в OutSoftObjectPath значение FSoftObjectPath(Path)
```

<a id="sym-569129"></a>

## PCGMetadataHelpers::CreateObjectOrClassPathGetter::__anon437444330402

Plugins/PCG/Source/PCG/Private/Helpers/PCGMetadataHelpers.cpp, строка 129 · function

```
PCGMetadataHelpers::CreateObjectOrClassPathGetter::__anon437444330402(int64 InMetadataKey, FSoftObjectPath& OutSoftObjectPath)
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — [InAttributeBase]
130 Записывает в OutSoftObjectPath значение static_cast<const FPCGMetadataAttribute<FSoftObjectPath>*>(InAttributeBase)->GetValueFromItemKey(InMetadataKey)
```

<a id="sym-569130"></a>

## PCGMetadataHelpers::CreateObjectOrClassPathGetter::__anon437444330502

Plugins/PCG/Source/PCG/Private/Helpers/PCGMetadataHelpers.cpp, строка 138 · function

```
PCGMetadataHelpers::CreateObjectOrClassPathGetter::__anon437444330502(int64 InMetadataKey, FSoftObjectPath& OutSoftObjectPath)
```

Лямбда AST · строки 138–140

```
137 Захват лямбды — [InAttributeBase]
139 Записывает в OutSoftObjectPath значение static_cast<const FPCGMetadataAttribute<FSoftClassPath>*>(InAttributeBase)->GetValueFromItemKey(InMetadataKey)
```

<a id="sym-569131"></a>

## PCGMetadataHelpers::CopyAttributes

Plugins/PCG/Source/PCG/Private/Helpers/PCGMetadataHelpers.cpp, строка 150 · function

```
bool PCGMetadataHelpers::CopyAttributes(UPCGData * TargetData,const UPCGData * SourceData,const TArray<TTuple<FPCGAttributePropertyInputSelector,FPCGAttributePropertyOutputSelector,EPCGMetadataTypes>> & AttributeSelectorsWithOutputType,bool bSameOrigin,FPCGContext * OptionalContext)
```

AST · строки 150–402

```
152 Вызывает check(TargetData && SourceData)
153 Объявляет — const UPCGMetadata* SourceMetadata = SourceData->ConstMetadata();
154 Объявляет — UPCGMetadata* TargetMetadata = TargetData->MutableMetadata();
156 Если (!SourceMetadata || !TargetMetadata)
158   Возвращает false
161 Объявляет — bool bSuccess = false;
163 Перебор — for (const auto& [InputSource, OutputTarget, RequestedOutputType] : AttributeSelectorsWithOutputType)
165   Объявляет — const FPCGAttributeIdentifier LocalSourceAttribute = FPCGAttributeIdentifier(InputSource.GetName(), SourceData->GetMetadataDomainIDFromSelector(InputSource));
166   Объявляет — const FPCGAttributeIdentifier LocalDestinationAttribute = FPCGAttributeIdentifier(OutputTarget.GetName(), TargetData->GetMetadataDomainIDFromSelector(OutputTarget));
168   Если (InputSource.GetSelection() == EPCGAttributePropertySelection::Attribute && !SourceMetadata->HasAttribute(LocalSourceAttribute))
170     Вызывает PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("InputMissingAttribute", "Input does not have the '{0}' attribute"), InputSource.GetDisplayText()), OptionalContext)
171     Переходит к следующей итерации — continue;
175   Объявляет — const bool bInputHasAnyExtra = !InputSource.GetExtraNames().IsEmpty();
176   Объявляет — const bool bOutputHasAnyExtra = !OutputTarget.GetExtraNames().IsEmpty();
177   Объявляет — const bool bSourceIsAttribute = InputSource.GetSelection() == EPCGAttributePropertySelection::Attribute;
178   Объявляет — const bool bTargetIsAttribute = OutputTarget.GetSelection() == EPCGAttributePropertySelection::Attribute;
180   Объявляет — const bool bOutputTypeCast = bTargetIsAttribute && !bOutputHasAnyExtra && (RequestedOutputType != EPCGMetadataTypes::Unknown);
182   Объявляет — const bool bNeedAccessors = bInputHasAnyExtra || bOutputHasAnyExtra || !bSourceIsAttribute || !bTargetIsAttribute || bOutputTypeCast;
185   Если (!bNeedAccessors)
187     Если (bSameOrigin && LocalSourceAttribute == LocalDestinationAttribute)
190       Переходит к следующей итерации — continue;
193     Объявляет — const FPCGMetadataAttributeBase* SourceAttribute = SourceMetadata->GetConstAttribute(LocalSourceAttribute);
195     Вызывает check(SourceAttribute)
197     Объявляет — FPCGMetadataDomain* TargetMetadataDomain = TargetMetadata->GetMetadataDomain(LocalDestinationAttribute.MetadataDomain);
198     Если (!TargetMetadataDomain)
200       Вызывает PCGLog::Metadata::LogInvalidMetadataDomain(OutputTarget, OptionalContext)
201       Переходит к следующей итерации — continue;
206     Объявляет — const bool bCopyEntries = bSameOrigin && SourceAttribute->GetMetadataDomain()->GetDomainID() == TargetMetadataDomain->GetDomainID();
207     Объявляет — const bool bKeepParent = bCopyEntries && TargetMetadata->MetadataDomainSupportsParenting(LocalDestinationAttribute.MetadataDomain);
208     Объявляет — const bool bSourceSupportsMultiEntries = SourceMetadata->MetadataDomainSupportsMultiEntries(LocalSourceAttribute.MetadataDomain);
209     Объявляет — const bool bTargetSupportsMultiEntries = TargetMetadata->MetadataDomainSupportsMultiEntries(LocalDestinationAttribute.MetadataDomain);
211     Если (FPCGMetadataAttributeBase* NewAttr = TargetMetadataDomain->CopyAttribute(SourceAttribute, LocalDestinationAttribute.Name, /*bKeepParent=*/bKeepParent, /*bCopyEntries=*/bCopyEntries, /*bCopyValues=*/true))
214       Если (!bCopyEntries)
216         Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys> SourceKeys = PCGAttributeAccessorHelpers::CreateConstKeys(SourceData, InputSource);
217         Объявляет — TUniquePtr<IPCGAttributeAccessorKeys> TargetKeys = PCGAttributeAccessorHelpers::CreateKeys(TargetData, OutputTarget);
220         Вызывает check(SourceKeys && TargetKeys)
222         Если (SourceKeys->GetNum() > 0 && TargetKeys->GetNum() > 0)
224           Объявляет — TArray<const PCGMetadataEntryKey*> AllSourceEntryKeysPtr;
225           Объявляет — TArray<PCGMetadataEntryKey*> AllTargetEntryKeysPtr;
227           Объявляет — int32 NumTargetKeys = bSourceSupportsMultiEntries ? TargetKeys->GetNum() : 1;
229           Вызывает AllSourceEntryKeysPtr.SetNumUninitialized(FMath::Min(SourceKeys->GetNum(), NumTargetKeys))
230           Вызывает AllTargetEntryKeysPtr.SetNumUninitialized(NumTargetKeys)
232           Если (SourceKeys->GetKeys<PCGMetadataEntryKey>(0, AllSourceEntryKeysPtr) && TargetKeys->GetKeys<PCGMetadataEntryKey>(0, AllTargetEntryKeysPtr))
235             Объявляет — TArray<PCGMetadataEntryKey> AllSourceEntryKeys;
236             Вызывает Algo::Transform(AllSourceEntryKeysPtr, AllSourceEntryKeys, [](const PCGMetadataEntryKey* KeyPtr) { return *KeyPtr; })
237             Объявляет — TArray<PCGMetadataValueKey> ValueKeys;
238             Объявляет — TArray<PCGMetadataValueKey> FinalValueKeys;
239             Вызывает ValueKeys.Reserve(AllSourceEntryKeys.Num())
240             Вызывает SourceAttribute->GetValueKeys(TArrayView<const PCGMetadataEntryKey>(AllSourceEntryKeys), ValueKeys)
243             Объявляет — const int32 TargetEntryKeysSize = AllTargetEntryKeysPtr.Num();
244             Если (ValueKeys.Num() >= TargetEntryKeysSize)
246               Записывает в FinalValueKeys значение std::move(ValueKeys)
248             Иначе
250               Вызывает FinalValueKeys.Reserve(TargetEntryKeysSize)
251               Цикл с условием — while (FinalValueKeys.Num() < TargetEntryKeysSize)
253                 Вызывает FinalValueKeys.Append(TArrayView<PCGMetadataValueKey>(ValueKeys.GetData(), FMath::Min(ValueKeys.Num(), TargetEntryKeysSize - FinalValueKeys.Num())))
259             Объявляет — TArray<PCGMetadataEntryKey*> AllTargetEntryKeysPtrTemp;
260             Вызывает AllTargetEntryKeysPtrTemp.Reserve(AllTargetEntryKeysPtr.Num())
261             Цикл — for (int EntryIndex = 0; EntryIndex < AllTargetEntryKeysPtr.Num(); ++EntryIndex)
263               Объявляет — PCGMetadataEntryKey& EntryKey = *AllTargetEntryKeysPtr[EntryIndex];
264               Если (EntryKey == PCGInvalidEntryKey || (bTargetSupportsMultiEntries && EntryKey < TargetMetadataDomain->GetItemKeyCountForParent()))
266                 Вызывает AllTargetEntryKeysPtrTemp.Add(&EntryKey)
270             Если (!AllTargetEntryKeysPtrTemp.IsEmpty())
272               Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGAttributeAccessor::Prepare::AddEntriesInPlace)
273               Вызывает TargetMetadataDomain->AddEntriesInPlace(AllTargetEntryKeysPtrTemp)
276             Вызывает NewAttr->SetValuesFromValueKeys(AllTargetEntryKeysPtr, FinalValueKeys, /*bResetValueOnDefaultValueKey=*/true)
281     Иначе
283       Вызывает PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("FailedCreateNewAttribute", "Failed to create new attribute '{0}'"), OutputTarget.GetDisplayText()), OptionalContext)
284       Переходит к следующей итерации — continue;
287   Иначе
289     Объявляет — TUniquePtr<const IPCGAttributeAccessor> InputAccessor = PCGAttributeAccessorHelpers::CreateConstAccessor(SourceData, InputSource);
290     Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys> InputKeys = PCGAttributeAccessorHelpers::CreateConstKeys(SourceData, InputSource);
292     Если (!InputAccessor.IsValid() || !InputKeys.IsValid())
294       Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(InputSource, OptionalContext)
295       Переходит к следующей итерации — continue;
298     Объявляет — FPCGMetadataAttributeDesc OutputDesc{};
299     Если (bOutputTypeCast)
301       Записывает в OutputDesc.ValueType значение RequestedOutputType
303     Иначе
305       Записывает в OutputDesc значение InputAccessor->GetUnderlyingDesc()
308     Если (bOutputTypeCast && InputAccessor->GetUnderlyingDesc().IsSameType(OutputDesc) && bSameOrigin && LocalSourceAttribute == LocalDestinationAttribute)
311       Переходит к следующей итерации — continue;
315     Если (bOutputTypeCast && !PCG::Private::IsBroadcastableOrConstructible(InputAccessor->GetUnderlyingDesc(), OutputDesc))
317       Вызывает PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("CastInvalid", "Cannot convert InputAttribute '{0}' of type {1} into {2}"), InputSource.GetDisplayText(), InputAccessor->GetUnderlyingDesc().GetTypeText(), OutputDesc.GetTypeText()), OptionalContext)
318       Переходит к следующей итерации — continue;
323     Объявляет — bool bShouldCopyDefaultValue = false;
324     Если (!bOutputHasAnyExtra && bTargetIsAttribute)
326       Объявляет — FPCGMetadataDomain* TargetMetadataDomain = TargetMetadata->GetMetadataDomainFromSelector(OutputTarget);
327       Если (!TargetMetadataDomain)
329         Вызывает PCGLog::Metadata::LogInvalidMetadataDomain(OutputTarget, OptionalContext)
330         Переходит к следующей итерации — continue;
333       Записывает в OutputDesc.Name значение OutputTarget.GetAttributeName()
334       Если (TargetMetadataDomain->HasAttribute(OutputDesc.Name))
336         Вызывает TargetMetadataDomain->DeleteAttribute(OutputDesc.Name)
339       Если (!TargetMetadataDomain->CreateAttribute(OutputDesc))
341         Вызывает PCGLog::Metadata::LogFailToCreateAttributeError(OutputDesc, OptionalContext)
342         Переходит к следующей итерации — continue;
345       Записывает в bShouldCopyDefaultValue значение true
348     Объявляет — TUniquePtr<IPCGAttributeAccessor> OutputAccessor = PCGAttributeAccessorHelpers::CreateAccessor(TargetData, OutputTarget);
349     Объявляет — TUniquePtr<IPCGAttributeAccessorKeys> OutputKeys = PCGAttributeAccessorHelpers::CreateKeys(TargetData, OutputTarget);
351     Если (!OutputAccessor.IsValid() || !OutputKeys.IsValid())
353       Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(OutputTarget, OptionalContext)
354       Переходит к следующей итерации — continue;
357     Если (OutputAccessor->IsReadOnly())
359       Вызывает PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("OutputAccessorIsReadOnly", "Attribute/Property '{0}' is read only."), OutputTarget.GetDisplayText()), OptionalContext)
360       Переходит к следующей итерации — continue;
364     Если (!bOutputTypeCast && !PCG::Private::IsBroadcastableOrConstructible(OutputDesc, OutputAccessor->GetUnderlyingDesc()))
366       Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("CannotConvertTypes", "Cannot convert input type {0} into output type {1}"), OutputDesc.GetTypeText(), OutputAccessor->GetUnderlyingDesc().GetTypeText()), OptionalContext)
367       Переходит к следующей итерации — continue;
371     Объявляет — PCGMetadataElementCommon::FCopyFromAccessorToAccessorParams Params;
372     Записывает в Params.InAccessor значение InputAccessor.Get()
373     Записывает в Params.OutAccessor значение OutputAccessor.Get()
374     Записывает в Params.IterationCount значение PCGMetadataElementCommon::FCopyFromAccessorToAccessorParams::Out
377     Если (bShouldCopyDefaultValue)
379       Объявляет — FPCGAttributeAccessorKeysEntries DefaultEntryKeys{PCGInvalidEntryKey};
380       Записывает в Params.InKeys значение &DefaultEntryKeys
381       Записывает в Params.OutKeys значение &DefaultEntryKeys
382       Записывает в Params.Flags значение EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible | EPCGAttributeAccessorFlags::AllowSetDefaultValue
384       Вызывает PCGMetadataElementCommon::CopyFromAccessorToAccessor(Params)
388     Записывает в Params.InKeys значение InputKeys.Get()
389     Записывает в Params.OutKeys значение OutputKeys.Get()
390     Записывает в Params.Flags значение EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible
391     Если (!PCGMetadataElementCommon::CopyFromAccessorToAccessor(Params))
393       Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("ErrorGettingSettingValues", "Error while getting/setting values"), OptionalContext)
394       Переходит к следующей итерации — continue;
398   Записывает в bSuccess значение true
401 Возвращает bSuccess
```

<a id="sym-569132"></a>

## PCGMetadataHelpers::CopyAttributes::__anon437444330602

Plugins/PCG/Source/PCG/Private/Helpers/PCGMetadataHelpers.cpp, строка 236 · function

```
PCGMetadataHelpers::CopyAttributes::__anon437444330602(const PCGMetadataEntryKey* KeyPtr)
```

Лямбда AST · строки 236–236

```
236 Захват лямбды — []
236 Возвращает *KeyPtr
```

<a id="sym-569133"></a>

## PCGMetadataHelpers::CopyAttribute

Plugins/PCG/Source/PCG/Private/Helpers/PCGMetadataHelpers.cpp, строка 404 · function

```
bool PCGMetadataHelpers::CopyAttribute(const FPCGCopyAttributeParams & InParams)
```

AST · строки 404–417

```
406 Если (!InParams.TargetData || !InParams.SourceData)
408   Возвращает false
411 Объявляет — TArray<TTuple<FPCGAttributePropertyInputSelector, FPCGAttributePropertyOutputSelector, EPCGMetadataTypes>> AttributeSelectors;
412 Объявляет — FPCGAttributePropertyInputSelector InputSource = InParams.InputSource.CopyAndFixLast(InParams.SourceData);
413 Объявляет — FPCGAttributePropertyOutputSelector OutputTarget = InParams.OutputTarget.CopyAndFixSource(&InputSource, InParams.SourceData);
415 Вызывает AttributeSelectors.Emplace(MoveTemp(InputSource), MoveTemp(OutputTarget), InParams.OutputType)
416 Возвращает CopyAttributes(InParams.TargetData, InParams.SourceData, AttributeSelectors, InParams.bSameOrigin, InParams.OptionalContext)
```

<a id="sym-569134"></a>

## PCGMetadataHelpers::FPCGCopyAllAttributesParams::InitializeMappingFromDomainNames

Plugins/PCG/Source/PCG/Private/Helpers/PCGMetadataHelpers.cpp, строка 419 · function

```
void PCGMetadataHelpers::FPCGCopyAllAttributesParams::InitializeMappingFromDomainNames(const TMap<FName,FName> & MetadataDomainsMapping)
```

AST · строки 419–457

```
421 Если (MetadataDomainsMapping.IsEmpty())
423   Вызывает DomainMapping.Empty(1)
424   Записывает в DomainMapping значение {{PCGMetadataDomainID::Default, PCGMetadataDomainID::Default}}
425   Завершает вызов без значения
428 Вызывает DomainMapping.Empty(MetadataDomainsMapping.Num())
430 Если (!SourceData || !TargetData)
432   Завершает вызов без значения
435 Объявляет — FPCGAttributePropertySelector TempSelector{};
437 Перебор — for (const TPair<FName, FName>& It : MetadataDomainsMapping)
439   Вызывает TempSelector.SetDomainName(It.Key)
440   Объявляет — const FPCGMetadataDomainID SourceDomain = SourceData->GetMetadataDomainIDFromSelector(TempSelector);
441   Если (!SourceDomain.IsValid())
443     Вызывает PCGLog::Metadata::LogInvalidMetadataDomain(TempSelector)
444     Переходит к следующей итерации — continue;
447   Вызывает TempSelector.SetDomainName(It.Value)
448   Объявляет — const FPCGMetadataDomainID TargetDomain = TargetData->GetMetadataDomainIDFromSelector(TempSelector);
449   Если (!TargetDomain.IsValid())
451     Вызывает PCGLog::Metadata::LogInvalidMetadataDomain(TempSelector)
452     Переходит к следующей итерации — continue;
455   Вызывает DomainMapping.Emplace(SourceDomain, TargetDomain)
```

<a id="sym-569135"></a>

## PCGMetadataHelpers::FPCGCopyAllAttributesParams::InitializeMappingForAllDomains

Plugins/PCG/Source/PCG/Private/Helpers/PCGMetadataHelpers.cpp, строка 459 · function

```
void PCGMetadataHelpers::FPCGCopyAllAttributesParams::InitializeMappingForAllDomains()
```

AST · строки 459–475

```
461 Вызывает DomainMapping.Reset()
463 Если (!SourceData || !TargetData)
465   Завершает вызов без значения
468 Перебор — for (const FPCGMetadataDomainID SourceDomain : SourceData->GetAllSupportedMetadataDomainIDs())
470   Если (TargetData->IsSupportedMetadataDomainID(SourceDomain))
472     Вызывает DomainMapping.Emplace(SourceDomain, SourceDomain)
```

<a id="sym-569136"></a>

## PCGMetadataHelpers::CopyAllAttributes

Plugins/PCG/Source/PCG/Private/Helpers/PCGMetadataHelpers.cpp, строка 477 · function

```
bool PCGMetadataHelpers::CopyAllAttributes(const UPCGData * SourceData,UPCGData * TargetData,FPCGContext * OptionalContext)
```

AST · строки 477–487

```
479 Объявляет — const FPCGCopyAllAttributesParams InParams { .SourceData = SourceData, .TargetData = TargetData, .OptionalContext = OptionalContext };
486 Возвращает CopyAllAttributes(InParams)
```

<a id="sym-569137"></a>

## PCGMetadataHelpers::CopyAllAttributes

Plugins/PCG/Source/PCG/Private/Helpers/PCGMetadataHelpers.cpp, строка 489 · function

```
bool PCGMetadataHelpers::CopyAllAttributes(const FPCGCopyAllAttributesParams & InParams)
```

AST · строки 489–543

```
491 Если (!InParams.TargetData || !InParams.SourceData)
493   Возвращает false
496 Объявляет — const UPCGMetadata* SourceMetadata = InParams.SourceData->ConstMetadata();
497 Если (!SourceMetadata)
499   Возвращает false
502 Объявляет — TArray<TTuple<FPCGAttributePropertyInputSelector, FPCGAttributePropertyOutputSelector, EPCGMetadataTypes>> AttributeSelectors;
503 Объявляет — TArray<FPCGAttributeIdentifier> AttributeIDs;
504 Объявляет — TArray<EPCGMetadataTypes> AttributeTypes;
505 Вызывает SourceMetadata->GetAllAttributes(AttributeIDs, AttributeTypes)
507 Объявляет — const FPCGMetadataDomainID DefaultSourceDomain = SourceMetadata->GetConstDefaultMetadataDomain()->GetDomainID();
509 Перебор — for (const FPCGAttributeIdentifier& AttributeID : AttributeIDs)
511   Объявляет — const bool bIsDefaultDomain = AttributeID.MetadataDomain == DefaultSourceDomain;
512   Объявляет — const FPCGMetadataDomainID* TargetDomainId = nullptr;
513   Если (!InParams.DomainMapping.IsEmpty())
515     Записывает в TargetDomainId значение InParams.DomainMapping.Find(AttributeID.MetadataDomain)
516     Если (!TargetDomainId && bIsDefaultDomain)
518       Записывает в TargetDomainId значение InParams.DomainMapping.Find(PCGMetadataDomainID::Default)
521     Если (!TargetDomainId && AttributeID.MetadataDomain.IsDefault())
523       Записывает в TargetDomainId значение InParams.DomainMapping.Find(DefaultSourceDomain)
526     Если (!TargetDomainId)
529       Переходит к следующей итерации — continue;
533   Объявляет — TTuple<FPCGAttributePropertyInputSelector, FPCGAttributePropertyOutputSelector, EPCGMetadataTypes>& Selectors = AttributeSelectors.Emplace_GetRef();
534   Вызывает Selectors.Get<0>().SetAttributeName(AttributeID.Name)
535   Вызывает Selectors.Get<1>().SetAttributeName(AttributeID.Name)
536   Записывает в Selectors.Get<2>() значение EPCGMetadataTypes::Unknown
538   Вызывает InParams.SourceData->SetDomainFromDomainID(AttributeID.MetadataDomain, Selectors.Get<0>())
539   Вызывает InParams.TargetData->SetDomainFromDomainID(TargetDomainId ? *TargetDomainId : AttributeID.MetadataDomain, Selectors.Get<1>())
542 Возвращает CopyAttributes(InParams.TargetData, InParams.SourceData, AttributeSelectors, /*bSameOrigin=*/false, InParams.OptionalContext)
```

<a id="sym-569138"></a>

## PCGMetadataHelpers::ComputePointWeightedAttribute

Plugins/PCG/Source/PCG/Private/Helpers/PCGMetadataHelpers.cpp, строка 545 · function

```
void PCGMetadataHelpers::ComputePointWeightedAttribute(FPCGMetadataDomain * InOutMetadata,FPCGPoint & OutPoint,const TArrayView<TPair<const FPCGPoint *,float>> & InWeightedPoints,const FPCGMetadataDomain * InMetadata)
```

AST · строки 545–557

```
547 Вызывает check(InOutMetadata)
548 Объявляет — TArray<TPair<PCGMetadataEntryKey, float>, TInlineAllocator<4>> InWeightedKeys;
549 Вызывает InWeightedKeys.Reserve(InWeightedPoints.Num())
551 Перебор — for (const TPair<const FPCGPoint*, float>& WeightedPoint : InWeightedPoints)
553   Вызывает InWeightedKeys.Emplace(WeightedPoint.Key->MetadataEntry, WeightedPoint.Value)
556 Вызывает InOutMetadata->ComputeWeightedAttribute(OutPoint.MetadataEntry, MakeArrayView(InWeightedKeys), InMetadata)
```

<a id="sym-569139"></a>

## PCGMetadataHelpers::SetPointAttributes

Plugins/PCG/Source/PCG/Private/Helpers/PCGMetadataHelpers.cpp, строка 559 · function

```
void PCGMetadataHelpers::SetPointAttributes(FPCGMetadataDomain * InOutMetadata,const TArrayView<const FPCGPoint> & InPoints,const FPCGMetadataDomain * InMetadata,const TArrayView<FPCGPoint> & OutPoints,FPCGContext * OptionalContext)
```

AST · строки 559–585

```
561 Вызывает check(InOutMetadata)
562 Если (!InMetadata || InMetadata->GetAttributeCount() == 0 || InOutMetadata->GetAttributeCount() == 0)
564   Завершает вызов без значения
567 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGMetadataHelpers::SetPointAttributes)
569 Вызывает check(InPoints.Num() == OutPoints.Num())
572 Объявляет — TArray<PCGMetadataEntryKey, TInlineAllocator<256>> InKeys;
573 Объявляет — TArray<PCGMetadataEntryKey, TInlineAllocator<256>> OutKeys;
575 Вызывает Algo::Transform(InPoints, InKeys, [](const FPCGPoint& Point) { return Point.MetadataEntry; })
576 Вызывает Algo::Transform(OutPoints, OutKeys, [](const FPCGPoint& Point) { return Point.MetadataEntry; })
578 Вызывает InOutMetadata->SetAttributes(InKeys, InMetadata, OutKeys, OptionalContext)
581 Цикл — for (int KeyIndex = 0; KeyIndex < OutKeys.Num(); ++KeyIndex)
583   Записывает в OutPoints[KeyIndex].MetadataEntry значение OutKeys[KeyIndex]
```

<a id="sym-569140"></a>

## PCGMetadataHelpers::SetPointAttributes::__anon437444330702

Plugins/PCG/Source/PCG/Private/Helpers/PCGMetadataHelpers.cpp, строка 575 · function

```
PCGMetadataHelpers::SetPointAttributes::__anon437444330702(const FPCGPoint& Point)
```

Лямбда AST · строки 575–575

```
575 Захват лямбды — []
575 Возвращает Point.MetadataEntry
```

<a id="sym-569141"></a>

## PCGMetadataHelpers::SetPointAttributes::__anon437444330802

Plugins/PCG/Source/PCG/Private/Helpers/PCGMetadataHelpers.cpp, строка 576 · function

```
PCGMetadataHelpers::SetPointAttributes::__anon437444330802(const FPCGPoint& Point)
```

Лямбда AST · строки 576–576

```
576 Захват лямбды — []
576 Возвращает Point.MetadataEntry
```

<a id="sym-569142"></a>

## PCGPointDataHelpers::WeightedAverage

Plugins/PCG/Source/PCG/Private/Helpers/PCGPointDataHelpers.cpp, строка 7 · function

```
void PCGPointDataHelpers::WeightedAverage(const UPCGBasePointData * InPointData,TConstArrayView<TPair<int32,float>> Coefficients,UPCGBasePointData * OutPointData,int32 OutPointIndex,bool bApplyOnMetadata)
```

AST · строки 7–112

```
9 Если (!InPointData || !OutPointData || Coefficients.IsEmpty() || !Algo::AllOf(Coefficients, [InPointData](const TPair<int32, float>& It) { return It.Key >= 0 && It.Key < InPointData->GetNumPoints() && It.Value >= 0.f; }) || OutPointIndex < 0 || OutPointIndex >= OutPointData->GetNumPoints())
16   Завершает вызов без значения
19 Объявляет — EPCGPointNativeProperties Properties = InPointData->GetAllocatedProperties();
20 Если (Properties == EPCGPointNativeProperties::None)
23   Завершает вызов без значения
26 Если (Coefficients.Num() == 1)
28   Вызывает InPointData->CopyPointsTo(OutPointData, Coefficients[0].Key, OutPointIndex, /*Count=*/1)
29   Завершает вызов без значения
32 Объявляет — FConstPCGPointValueRanges InPointValueRanges(InPointData);
34 Вызывает OutPointData->AllocateProperties(Properties)
36 Объявляет — FPCGPointValueRanges OutPointValueRanges(OutPointData, /*bAllocate=*/false);
38 Объявляет — int32 StrongestIndex = INDEX_NONE;
39 Объявляет — float MaxWeight = -1.0f;
40 Объявляет — float SumWeight = 0.0f;
41 Перебор — for (const auto [Index, Weight] : Coefficients)
43   Обновляет SumWeight операцией += с Weight
44   Если (Weight > MaxWeight)
46     Записывает в StrongestIndex значение Index
47     Записывает в MaxWeight значение Weight
51 Если (FMath::IsNearlyZero(SumWeight) || !ensure(StrongestIndex != INDEX_NONE))
54   Вызывает InPointData->CopyPointsTo(OutPointData, Coefficients[0].Key, OutPointIndex, /*Count=*/1)
55   Завершает вызов без значения
58 Объявляет — auto DoAverageIfAllocated = [&Coefficients, Properties, OutPointIndex, SumWeight]<typename T>(TPCGValueRange<T>& ToRange, const TConstPCGValueRange<T>& FromRange, EPCGPointNativeProperties Property) { if (EnumHasAllFlags(Properties, Property)) { T& OutValue = ToRange[OutPointIndex]; OutValue = PCG::Private::MetadataTraits<T>::ZeroValueForWeightedSum(); for (const auto [Index, Weight] : Coefficients) { OutValue = PCG::Private::MetadataTraits<T>::WeightedSum(OutValue, FromRange[Index], Weight / SumWeight); } if constexpr (PCG::Private::MetadataTraits<T>::InterpolationNeedsNormalization) { static_assert(PCG::Private::MetadataTraits<T>::CanNormalize); // We need to normalize the resulting value PCG::Private::MetadataTraits<T>::Normalize(OutValue); } } };
80 Вызывает DoAverageIfAllocated(OutPointValueRanges.TransformRange, InPointValueRanges.TransformRange, EPCGPointNativeProperties::Transform)
81 Вызывает DoAverageIfAllocated(OutPointValueRanges.DensityRange, InPointValueRanges.DensityRange, EPCGPointNativeProperties::Density)
82 Вызывает DoAverageIfAllocated(OutPointValueRanges.BoundsMinRange, InPointValueRanges.BoundsMinRange, EPCGPointNativeProperties::BoundsMin)
83 Вызывает DoAverageIfAllocated(OutPointValueRanges.BoundsMaxRange, InPointValueRanges.BoundsMaxRange, EPCGPointNativeProperties::BoundsMax)
84 Вызывает DoAverageIfAllocated(OutPointValueRanges.ColorRange, InPointValueRanges.ColorRange, EPCGPointNativeProperties::Color)
85 Вызывает DoAverageIfAllocated(OutPointValueRanges.SteepnessRange, InPointValueRanges.SteepnessRange, EPCGPointNativeProperties::Steepness)
88 Если (EnumHasAnyFlags(Properties, EPCGPointNativeProperties::Seed))
90   Записывает в OutPointValueRanges.SeedRange[OutPointIndex] значение InPointValueRanges.SeedRange[StrongestIndex]
93 Если (EnumHasAnyFlags(Properties, EPCGPointNativeProperties::MetadataEntry))
95   Объявляет — const UPCGMetadata* InMetadata = InPointData->ConstMetadata();
96   Объявляет — UPCGMetadata* OutMetadata = OutPointData->MutableMetadata();
98   Если (bApplyOnMetadata && InMetadata && OutMetadata)
100     Записывает в OutPointValueRanges.MetadataEntryRange[OutPointIndex] значение OutMetadata->AddEntry()
101     Объявляет — TArray<TPair<PCGMetadataEntryKey, float>> AttributeCoefficients;
102     Вызывает AttributeCoefficients.Reserve(Coefficients.Num())
103     Вызывает Algo::Transform(Coefficients, AttributeCoefficients, [&Range = InPointValueRanges.MetadataEntryRange](const TPair<int32, float>& It) -> TPair<PCGMetadataEntryKey, float> { return {Range[It.Key], It.Value}; })
105     Вызывает OutMetadata->ComputeWeightedAttribute(OutPointValueRanges.MetadataEntryRange[OutPointIndex], AttributeCoefficients, InMetadata)
107   Иначе
109     Записывает в OutPointValueRanges.MetadataEntryRange[OutPointIndex] значение InPointValueRanges.MetadataEntryRange[StrongestIndex]
```

<a id="sym-569143"></a>

## PCGPointDataHelpers::WeightedAverage::__anonfa30c8f60102

Plugins/PCG/Source/PCG/Private/Helpers/PCGPointDataHelpers.cpp, строка 12 · function

```
PCGPointDataHelpers::WeightedAverage::__anonfa30c8f60102(const TPair<int32, float>& It)
```

Лямбда AST · строки 12–12

```
12 Захват лямбды — [InPointData]
12 Возвращает It.Key >= 0 && It.Key < InPointData->GetNumPoints() && It.Value >= 0.f
```

<a id="sym-569144"></a>

## PCGPointDataHelpers::WeightedAverage::__anonfa30c8f60202

Plugins/PCG/Source/PCG/Private/Helpers/PCGPointDataHelpers.cpp, строка 103 · function

```
TPair<PCGMetadataEntryKey,float> PCGPointDataHelpers::WeightedAverage::__anonfa30c8f60202(const TPair<int32, float>& It)
```

Лямбда AST · строки 103–103

```
103 Захват лямбды — [&Range = InPointValueRanges.MetadataEntryRange]
103 Возвращает {Range[It.Key], It.Value}
```

<a id="sym-569145"></a>

## PCGPointDataHelpers::WeightedAverage

Plugins/PCG/Source/PCG/Private/Helpers/PCGPointDataHelpers.h, строка 23 · prototype

```
void PCGPointDataHelpers::WeightedAverage(const UPCGBasePointData * InPointData,TConstArrayView<TPair<int32,float>> Coefficients,UPCGBasePointData * OutPointData,int32 OutPointIndex,bool bApplyOnMetadata)
```

[Разбор связанной реализации](symbols-0570.md#sym-569142)

Комментарий исходника

```
Do the weighted average of all the input points for allocated properties. Note that unallocated properties are untouched, it is the caller
responsibility to make sure those are copied from in point data to out point data.
@param InPointData          Input point data to read from
@param Coefficients         Array of pairs of input point index and their coefficients
@param OutPointData         Output point data to write to
@param OutPointIndex        Output point index to write to
@param bApplyOnMetadata     If the metadata should also do the average
```

<a id="sym-569146"></a>

## PCGPolygon2DProcessingHelpers::GetPath

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.cpp, строка 14 · function

```
bool PCGPolygon2DProcessingHelpers::GetPath(const UPCGData * InData,const FTransform & PolyTransform,double DiscretizationError,TArray<FVector2D> & OutPath)
```

AST · строки 14–49

```
16 Вызывает OutPath.Reset()
18 Объявляет — TArray<FVector> Positions;
20 Если (const UPCGSplineData* SplineData = Cast<UPCGSplineData>(InData))
22   Объявляет — const double ErrorTolerance = FMath::Max(DiscretizationError, 0.001);
24   Вызывает SplineData->SplineStruct.ConvertSplineToPolyLine(ESplineCoordinateSpace::World, ErrorTolerance, Positions)
26 Иначе
26   Если (const UPCGBasePointData* PointData = Cast<UPCGBasePointData>(InData))
28     Объявляет — const TConstPCGValueRange<FTransform> TransformRange = PointData->GetConstTransformValueRange();
29     Вызывает Positions.Reserve(TransformRange.Num())
30     Перебор — for (const FTransform& Transform : TransformRange)
32       Вызывает Positions.Emplace(Transform.GetLocation())
35   Иначе
38     Возвращает false
41 Вызывает OutPath.Reserve(Positions.Num())
42 Перебор — for (const FVector& Position : Positions)
44   Объявляет — FVector Position2D = PolyTransform.InverseTransformPosition(Position);
45   Вызывает OutPath.Emplace(Position2D.X, Position2D.Y)
48 Возвращает true
```

<a id="sym-569147"></a>

## PCGPolygon2DProcessingHelpers::GetEnclosingPolygonFromPath

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.cpp, строка 51 · function

```
bool PCGPolygon2DProcessingHelpers::GetEnclosingPolygonFromPath(const UPCGData * InData,const FTransform & PolyTransform,double DiscretizationError,UE::Geometry::FAxisAlignedBox2d Bounds,UE::Geometry::FGeneralPolygon2d & OutPoly)
```

AST · строки 51–134

```
57 Объявляет — TArray<FVector2D> Path;
58 Если (!GetPath(InData, PolyTransform, DiscretizationError, Path))
61   Возвращает false
64 Если (Path.Num() < 2)
67   Возвращает false
71 Объявляет — const double SafeBoundarySize = FMath::Max(1.0, 0.01 * FMath::Max(Bounds.Width(), Bounds.Height()));
72 Вызывает Bounds.Expand(SafeBoundarySize)
74 Объявляет — TStaticArray<FVector2D, 4> Corners;
75 Цикл — for (int CornerIndex = 0; CornerIndex < 4; ++CornerIndex)
77   Записывает в Corners[CornerIndex] значение Bounds.GetCorner(CornerIndex)
80 Объявляет — TArray<FVector2D> TargetPoints;
82 Вызывает TargetPoints.Reset()
83 Вызывает TargetPoints.Append(Corners)
84 Вызывает TargetPoints.Add(Path[0])
86 Объявляет — bool bDone = false;
87 Цикл с условием — while (!bDone)
89   Объявляет — FVector2D LastPosition = Path.Last();
90   Объявляет — FVector2D LastDirection = (Path.Last() - Path.Last(1)).GetSafeNormal();
91   Объявляет — double MinAngle = DBL_MAX;
92   Объявляет — int MinIndex = INDEX_NONE;
96   Цикл — for (int TargetIndex = 0; TargetIndex < TargetPoints.Num(); ++TargetIndex)
99     Объявляет — FVector2D TargetDirection = (TargetPoints[TargetIndex] - LastPosition).GetSafeNormal();
100     Объявляет — FVector2D ProjectedVector = FVector2D(TargetDirection | LastDirection, LastDirection ^ TargetDirection);
101     Объявляет — double Angle = FMath::Atan2(ProjectedVector.Y, ProjectedVector.X);
104     Если (Angle < 0)
106       Обновляет Angle операцией += с 2.0 * UE_DOUBLE_PI
109     Вызывает ensure(Angle >= 0)
111     Если (Angle < MinAngle)
113       Записывает в MinAngle значение Angle
114       Записывает в MinIndex значение TargetIndex
120   Если (MinIndex == TargetPoints.Num() - 1)
123     Записывает в bDone значение true
125   Иначе
127     Вызывает Path.Add(TargetPoints[MinIndex])
128     Вызывает TargetPoints.RemoveAt(MinIndex)
132 Записывает в OutPoly значение UE::Geometry::FGeneralPolygon2d(UE::Geometry::FPolygon2d(MoveTemp(Path)))
133 Возвращает true
```

<a id="sym-569148"></a>

## PCGPolygon2DProcessingHelpers::GetPolygons

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.cpp, строка 136 · function

```
TArray<UE::Geometry::FGeneralPolygon2d> PCGPolygon2DProcessingHelpers::GetPolygons(const TArray<const UPCGPolygon2DData * > & InPolygonData,bool & bTransformSet,FTransform & ReferenceTransform)
```

AST · строки 136–147

```
138 Объявляет — TArray<UE::Geometry::FGeneralPolygon2d> OutPolys;
139 Вызывает OutPolys.Reserve(InPolygonData.Num())
141 Перебор — for (const UPCGPolygon2DData* PolyData : InPolygonData)
143   Вызывает AddPolygon(PolyData, OutPolys, bTransformSet, ReferenceTransform)
146 Возвращает OutPolys
```

<a id="sym-569149"></a>

## PCGPolygon2DProcessingHelpers::AddPolygon

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.cpp, строка 149 · function

```
void PCGPolygon2DProcessingHelpers::AddPolygon(const UPCGPolygon2DData * InPolygonData,TArray<UE::Geometry::FGeneralPolygon2d> & OutPolys,bool & bTransformSet,FTransform & ReferenceTransform)
```

Передаёт управление AddPolygon с аргументами InPolygonData, OutPolys, nullptr, nullptr, bTransformSet, ReferenceTransform. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает AddPolygon(InPolygonData, OutPolys, nullptr, nullptr, bTransformSet, ReferenceTransform)
```

<a id="sym-569150"></a>

## PCGPolygon2DProcessingHelpers::AddPolygon

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.cpp, строка 154 · function

```
void PCGPolygon2DProcessingHelpers::AddPolygon(const UPCGPolygon2DData * InPolygonData,TArray<UE::Geometry::FGeneralPolygon2d> & OutPolys,TArray<TArray<PCGMetadataEntryKey>> * OutPolyVertexEntryKeysList,TArray<const UPCGMetadata * > * OutMetadataList,bool & bTransformSet,FTransform & ReferenceTransform)
```

AST · строки 154–226

```
161 Вызывает check(InPolygonData)
162 Объявляет — const UE::Geometry::FGeneralPolygon2d& InPoly = InPolygonData->GetPolygon();
163 Объявляет — const FTransform& InTransform = InPolygonData->GetTransform();
164 Объявляет — TConstArrayView<PCGMetadataEntryKey> InEntryKeys = InPolygonData->GetConstVerticesEntryKeys();
166 Если (OutMetadataList)
168   Вызывает OutMetadataList->Add(InPolygonData->ConstMetadata())
171 Если (!bTransformSet)
173   Вызывает OutPolys.Add(InPoly)
175   Если (OutPolyVertexEntryKeysList)
177     Вызывает OutPolyVertexEntryKeysList->Emplace(InEntryKeys)
180   Записывает в ReferenceTransform значение InTransform
181   Записывает в bTransformSet значение true
183 Иначе
186   Объявляет — UE::Geometry::FGeneralPolygon2d& Poly = OutPolys.Emplace_GetRef();
188   Если (OutPolyVertexEntryKeysList)
190     Вызывает OutPolyVertexEntryKeysList->Emplace(InEntryKeys)
196   Объявляет — const FTransform RelativeTransform = InTransform.GetRelativeTransform(ReferenceTransform);
198   Записывает в Poly значение InPoly
199   Вызывает Poly.Transform([&RelativeTransform](const FVector2D& InVertex) { const FVector TransformedVertex = RelativeTransform.TransformPosition(FVector(InVertex, 0.0)); return FVector2D(TransformedVertex.X, TransformedVertex.Y); })
207   Если (Poly.OuterIsClockwise() != Poly.GetOuter().IsClockwise())
209     Если (OutPolyVertexEntryKeysList)
211       Вызывает PCGPolygon2DData::ReversePolygon(Poly, OutPolyVertexEntryKeysList->Last())
213     Иначе
215       Вызывает Poly.Reverse()
219     Объявляет — UE::Geometry::FPolygon2d TempOuter = Poly.GetOuter();
220     Вызывает Poly.SetOuter(MoveTemp(TempOuter))
223     Вызывает check(Poly.OuterIsClockwise() == InPoly.OuterIsClockwise() || FMath::Abs(Poly.SignedArea()) < UE_KINDA_SMALL_NUMBER)
```

<a id="sym-569151"></a>

## PCGPolygon2DProcessingHelpers::AddPolygon::__anonccfb646d0102

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.cpp, строка 200 · function

```
PCGPolygon2DProcessingHelpers::AddPolygon::__anonccfb646d0102(const FVector2D& InVertex)
```

Лямбда AST · строки 200–203

```
199 Захват лямбды — [&RelativeTransform]
201 Объявляет — const FVector TransformedVertex = RelativeTransform.TransformPosition(FVector(InVertex, 0.0));
202 Возвращает FVector2D(TransformedVertex.X, TransformedVertex.Y)
```

<a id="sym-569152"></a>

## PCGPolygon2DProcessingHelpers::ForAllVertices

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.cpp, строка 228 · function

```
void PCGPolygon2DProcessingHelpers::ForAllVertices(UE::Geometry::FGeneralPolygon2d & InPoly,TFunctionRef<bool (const FVector2D &,int,int,int)> InFunc)
```

AST · строки 228–261

```
230 Объявляет — bool bExit = false;
231 Объявляет — int Offset = 0;
233 Объявляет — auto ProcessPoly = [&InFunc, &Offset](const UE::Geometry::FPolygon2d& Poly, int HoleIndex) -> bool { const TArray<FVector2D>& Vertices = Poly.GetVertices(); for (int VertexIndex = 0; VertexIndex < Vertices.Num(); ++VertexIndex) { if (!InFunc(Vertices[VertexIndex], Offset + VertexIndex, VertexIndex, HoleIndex)) { return false; } } Offset += Vertices.Num(); return true; };
248 Если (!ProcessPoly(InPoly.GetOuter(), -1))
250   Завершает вызов без значения
253 Объявляет — int HoleIndex = 0;
254 Перебор — for (const UE::Geometry::FPolygon2d& Hole : InPoly.GetHoles())
256   Если (!ProcessPoly(Hole, HoleIndex++))
258     Завершает вызов без значения
```

<a id="sym-569153"></a>

## PCGPolygon2DProcessingHelpers::ForAllVertices::__anonccfb646d0202

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.cpp, строка 234 · function

```
bool PCGPolygon2DProcessingHelpers::ForAllVertices::__anonccfb646d0202(const UE::Geometry::FPolygon2d& Poly, int HoleIndex)
```

Лямбда AST · строки 234–246

```
233 Захват лямбды — [&InFunc, &Offset]
235 Объявляет — const TArray<FVector2D>& Vertices = Poly.GetVertices();
236 Цикл — for (int VertexIndex = 0; VertexIndex < Vertices.Num(); ++VertexIndex)
238   Если (!InFunc(Vertices[VertexIndex], Offset + VertexIndex, VertexIndex, HoleIndex))
240     Возвращает false
244 Обновляет Offset операцией += с Vertices.Num()
245 Возвращает true
```

<a id="sym-569154"></a>

## PCGPolygon2DProcessingHelpers::DistanceSquaredToPolygons

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.cpp, строка 263 · function

```
bool PCGPolygon2DProcessingHelpers::DistanceSquaredToPolygons(const FVector2D & InVertex,TArrayView<const UE::Geometry::FGeneralPolygon2d> InPolys,double Tolerance,int & OutPolyIndex,int & OutSegmentIndex,int & OutHoleIndex,double & OutT,double & OutMinDistance,double InitMinDistance)
```

AST · строки 263–310

```
273 Объявляет — int MinPolyIndex = -1;
274 Объявляет — int MinSegmentIndex = -1;
275 Объявляет — int MinHoleIndex = -1;
276 Объявляет — double MinT = 0.0;
277 Объявляет — double MinDistance = InitMinDistance;
279 Цикл — for(int PolyIndex = 0; PolyIndex < InPolys.Num(); ++PolyIndex)
281   Объявляет — int HoleIndex = -1;
282   Объявляет — int SegmentIndex = -1;
283   Объявляет — double T = 0.0;
284   Объявляет — const double Distance = InPolys[PolyIndex].DistanceSquared(InVertex, HoleIndex, SegmentIndex, T);
285   Если (Distance < MinDistance)
287     Записывает в MinDistance значение Distance
288     Записывает в MinPolyIndex значение PolyIndex
289     Записывает в MinSegmentIndex значение SegmentIndex
290     Записывает в MinHoleIndex значение HoleIndex
291     Записывает в MinT значение T
293     Если (Distance < Tolerance)
295       Выходит из ближайшего цикла или switch — break;
300 Если (MinPolyIndex >= 0)
302   Записывает в OutPolyIndex значение MinPolyIndex
303   Записывает в OutSegmentIndex значение MinSegmentIndex
304   Записывает в OutHoleIndex значение MinHoleIndex
305   Записывает в OutT значение MinT
306   Записывает в OutMinDistance значение MinDistance
309 Возвращает MinDistance < Tolerance
```

<a id="sym-569155"></a>

## PCGPolygon2DProcessingHelpers::BuildVertexMapping

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.cpp, строка 313 · function

```
TArray<PolygonVertexMapping> PCGPolygon2DProcessingHelpers::BuildVertexMapping(TArray<UE::Geometry::FGeneralPolygon2d> & Polys,TConstArrayView<UE::Geometry::FGeneralPolygon2d> PrimaryPolygons,TConstArrayView<UE::Geometry::FGeneralPolygon2d> SecondaryPolygons)
```

AST · строки 313–366

```
315 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGPolygon2DProcessingHelpers::BuildVertexMapping)
316 Объявляет — TArray<PolygonVertexMapping> VertexMappings;
317 Вызывает VertexMappings.SetNum(Polys.Num())
319 Цикл — for (int PolyIndex = 0; PolyIndex < Polys.Num(); ++PolyIndex)
321   Объявляет — UE::Geometry::FGeneralPolygon2d& Poly = Polys[PolyIndex];
322   Объявляет — PolygonVertexMapping& PolyVertexMapping = VertexMappings[PolyIndex];
324   Вызывает ForAllVertices(Poly, [&PolyVertexMapping, &PrimaryPolygons, &SecondaryPolygons](const FVector2D& Vertex, int VertexIndex, int SegmentIndex, int HoleIndex) { check(VertexIndex == PolyVertexMapping.Num()); VertexToSourcePolygonMapping& VertexMapping = PolyVertexMapping.Emplace_GetRef(); double MinDistanceToPrimaryPolygons = DBL_MAX; int NearestPolyIndex = -1; double T = 0.0; // Test against primary polygons first bool bDone = DistanceSquaredToPolygons(Vertex, PrimaryPolygons, UE_SMALL_NUMBER, NearestPolyIndex, VertexMapping.SegmentIndex, VertexMapping.HoleIndex, T, MinDistanceToPrimaryPolygons, DBL_MAX); if (PrimaryPolygons.IsValidIndex(NearestPolyIndex)) { VertexMapping.Poly = &PrimaryPolygons[NearestPolyIndex]; } // Otherwise, test against secondary polygons if (!bDone) { double MinDistanceToSecondaryPolygons = DBL_MAX; NearestPolyIndex = -1; bDone = DistanceSquaredToPolygons(Vertex, SecondaryPolygons, UE_SMALL_NUMBER, NearestPolyIndex, VertexMapping.SegmentIndex, VertexMapping.HoleIndex, T, MinDistanceToSecondaryPolygons, MinDistanceToPrimaryPolygons); if (SecondaryPolygons.IsValidIndex(NearestPolyIndex)) { VertexMapping.Poly = &SecondaryPolygons[NearestPolyIndex]; } } // Temporarily, we'll want to ensure here, but if it happened, we might be fine with it, if the final distance is reasonable. if (ensure(VertexMapping.Poly)) { VertexMapping.Ratio = VertexMapping.Poly->Segment(VertexMapping.SegmentIndex, VertexMapping.HoleIndex).ConvertToUnitRange(T); PCGPolygon2DData::GetStartEndVertexIndices(*VertexMapping.Poly, VertexMapping.SegmentIndex, VertexMapping.HoleIndex, VertexMapping.StartVertexIndex, VertexMapping.EndVertexIndex); } return true; // always process all vertices })
365 Возвращает VertexMappings
```

<a id="sym-569156"></a>

## PCGPolygon2DProcessingHelpers::BuildVertexMapping::__anonccfb646d0302

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.cpp, строка 325 · function

```
PCGPolygon2DProcessingHelpers::BuildVertexMapping::__anonccfb646d0302(const FVector2D& Vertex, int VertexIndex, int SegmentIndex, int HoleIndex)
```

Лямбда AST · строки 325–362

```
324 Захват лямбды — [&PolyVertexMapping, &PrimaryPolygons, &SecondaryPolygons]
326 Вызывает check(VertexIndex == PolyVertexMapping.Num())
327 Объявляет — VertexToSourcePolygonMapping& VertexMapping = PolyVertexMapping.Emplace_GetRef();
329 Объявляет — double MinDistanceToPrimaryPolygons = DBL_MAX;
330 Объявляет — int NearestPolyIndex = -1;
331 Объявляет — double T = 0.0;
334 Объявляет — bool bDone = DistanceSquaredToPolygons(Vertex, PrimaryPolygons, UE_SMALL_NUMBER, NearestPolyIndex, VertexMapping.SegmentIndex, VertexMapping.HoleIndex, T, MinDistanceToPrimaryPolygons, DBL_MAX);
336 Если (PrimaryPolygons.IsValidIndex(NearestPolyIndex))
338   Записывает в VertexMapping.Poly значение &PrimaryPolygons[NearestPolyIndex]
342 Если (!bDone)
344   Объявляет — double MinDistanceToSecondaryPolygons = DBL_MAX;
345   Записывает в NearestPolyIndex значение -1
346   Записывает в bDone значение DistanceSquaredToPolygons(Vertex, SecondaryPolygons, UE_SMALL_NUMBER, NearestPolyIndex, VertexMapping.SegmentIndex, VertexMapping.HoleIndex, T, MinDistanceToSecondaryPolygons, MinDistanceToPrimaryPolygons)
348   Если (SecondaryPolygons.IsValidIndex(NearestPolyIndex))
350     Записывает в VertexMapping.Poly значение &SecondaryPolygons[NearestPolyIndex]
355 Если (ensure(VertexMapping.Poly))
357   Записывает в VertexMapping.Ratio значение VertexMapping.Poly->Segment(VertexMapping.SegmentIndex, VertexMapping.HoleIndex).ConvertToUnitRange(T)
358   Вызывает PCGPolygon2DData::GetStartEndVertexIndices(*VertexMapping.Poly, VertexMapping.SegmentIndex, VertexMapping.HoleIndex, VertexMapping.StartVertexIndex, VertexMapping.EndVertexIndex)
361 Возвращает true
```

<a id="sym-569157"></a>

## PCGPolygon2DProcessingHelpers::AddToPolyMetadataInfoMap

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.cpp, строка 368 · function

```
void PCGPolygon2DProcessingHelpers::AddToPolyMetadataInfoMap(PolyToMetadataInfoMap & OutMap,const UE::Geometry::FGeneralPolygon2d & Poly,const UPCGMetadata * Metadata,const TArray<PCGMetadataEntryKey> & EntryKeys)
```

AST · строки 368–371

```
370 Вызывает OutMap.Add(&Poly, MetadataInfo(Metadata, &EntryKeys))
```

<a id="sym-569158"></a>

## PCGPolygon2DProcessingHelpers::AddToPolyMetadataInfoMap

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.cpp, строка 373 · function

```
void PCGPolygon2DProcessingHelpers::AddToPolyMetadataInfoMap(PolyToMetadataInfoMap & OutMap,const TArray<UE::Geometry::FGeneralPolygon2d> & Polys,const TArray<const UPCGMetadata * > & Metadata,const TArray<TArray<PCGMetadataEntryKey>> & EntryKeys)
```

AST · строки 373–380

```
375 Вызывает check(Polys.Num() == Metadata.Num() && Polys.Num() == EntryKeys.Num())
376 Цикл — for (int i = 0; i < Polys.Num(); ++i)
378   Вызывает OutMap.Add(&Polys[i], MetadataInfo(Metadata[i], &EntryKeys[i]))
```

<a id="sym-569159"></a>

## PCGPolygon2DProcessingHelpers::ComputeEntryKeysAndInitializeAttributes

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.cpp, строка 382 · function

```
TArray<PCGMetadataEntryKey> PCGPolygon2DProcessingHelpers::ComputeEntryKeysAndInitializeAttributes(UPCGMetadata * OutMetadata,const PolygonVertexMapping & InVertexMapping,const PolyToMetadataInfoMap & InInfoMap)
```

AST · строки 382–444

```
384 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGPolygon2DProcessingHelpers::ComputeEntryKeys)
385 Объявляет — TArray<PCGMetadataEntryKey> EntryKeys;
386 Вызывает EntryKeys.Reserve(InVertexMapping.Num())
388 Объявляет — TSet<const UPCGMetadata*> VisitedMetadata;
390 Цикл — for (int VertexIndex = 0; VertexIndex < InVertexMapping.Num(); ++VertexIndex)
392   Объявляет — const VertexToSourcePolygonMapping& VertexMapping = InVertexMapping[VertexIndex];
393   Объявляет — PCGMetadataEntryKey& NewKey = EntryKeys.Add_GetRef(PCGInvalidEntryKey);
395   Объявляет — const UE::Geometry::FGeneralPolygon2d* SourcePolygon = VertexMapping.Poly;
396   Если (!SourcePolygon || !InInfoMap.Contains(SourcePolygon))
398     Переходит к следующей итерации — continue;
401   Объявляет — const auto& [SourceMetadata, SourceEntryKeys] = InInfoMap[SourcePolygon];
404   Если (!VisitedMetadata.Contains(SourceMetadata))
406     Вызывает VisitedMetadata.Add(SourceMetadata)
407     Вызывает OutMetadata->AddAttributes(SourceMetadata)
410   Если (SourceEntryKeys->IsEmpty())
412     Переходит к следующей итерации — continue;
415   Если (!SourceEntryKeys->IsValidIndex(VertexMapping.StartVertexIndex) || !SourceEntryKeys->IsValidIndex(VertexMapping.EndVertexIndex))
418     Переходит к следующей итерации — continue;
421   Объявляет — const auto& StartVertexEntryKey = (*SourceEntryKeys)[VertexMapping.StartVertexIndex];
422   Объявляет — const auto& EndVertexEntryKey = (*SourceEntryKeys)[VertexMapping.EndVertexIndex];
424   Если (StartVertexEntryKey != PCGInvalidEntryKey && EndVertexEntryKey != PCGInvalidEntryKey)
426     Вызывает OutMetadata->InitializeOnSet(NewKey)
428     Объявляет — TStaticArray<TPair<PCGMetadataEntryKey, float>, 2> Coefficients;
429     Записывает в Coefficients[0] значение { StartVertexEntryKey, 1.0f - VertexMapping.Ratio }
430     Записывает в Coefficients[1] значение { EndVertexEntryKey, VertexMapping.Ratio }
431     Вызывает OutMetadata->ComputeWeightedAttribute(NewKey, Coefficients, SourceMetadata)
433   Иначе
433     Если (StartVertexEntryKey != PCGInvalidEntryKey)
435       Вызывает OutMetadata->InitializeOnSet(NewKey, StartVertexEntryKey, SourceMetadata)
437     Иначе
437       Если (EndVertexEntryKey != PCGInvalidEntryKey)
439         Вызывает OutMetadata->InitializeOnSet(NewKey, EndVertexEntryKey, SourceMetadata)
443 Возвращает EntryKeys
```

<a id="sym-569160"></a>

## PCGPolygon2DProcessingHelpers::ComputeEntryKeysBySampling

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.cpp, строка 446 · function

```
TArray<PCGMetadataEntryKey> PCGPolygon2DProcessingHelpers::ComputeEntryKeysBySampling(const UPCGSpatialData * InputData,TConstArrayView<FVector> Positions,UPCGMetadata * OutMetadata)
```

AST · строки 446–463

```
448 Вызывает check(InputData)
449 Вызывает check(OutMetadata)
451 Объявляет — TArray<PCGMetadataEntryKey> EntryKeys;
452 Вызывает EntryKeys.Reserve(Positions.Num())
454 Объявляет — const FBox DefaultBox(FVector(-1, -1, -1), FVector(1, 1, 1));
455 Перебор — for (const FVector& Position : Positions)
457   Объявляет — FPCGPoint OutPoint;
458   Вызывает InputData->SamplePoint(FTransform(Position), DefaultBox, OutPoint, OutMetadata)
459   Вызывает EntryKeys.Add(OutPoint.MetadataEntry)
462 Возвращает EntryKeys
```

<a id="sym-569161"></a>

## PCGPolygon2DProcessingHelpers::ComputeEntryKeysByNearestSegmentSampling

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.cpp, строка 465 · function

```
TArray<PCGMetadataEntryKey> PCGPolygon2DProcessingHelpers::ComputeEntryKeysByNearestSegmentSampling(const UPCGSpatialData * InputData,double InSearchRadius,UE::Geometry::FGeneralPolygon2d & InPoly,const FTransform & InPolyTransform,UPCGMetadata * OutMetadata)
```

AST · строки 465–537

```
467 Вызывает check(InputData)
468 Вызывает check(OutMetadata)
470 Объявляет — TArray<PCGMetadataEntryKey> EntryKeys;
471 Вызывает EntryKeys.Reserve(PCGPolygon2DData::PolygonVertexCount(InPoly))
473 Если (const UPCGSplineData* SplineData = Cast<UPCGSplineData>(InputData))
475   Вызывает ForAllVertices(InPoly, [SplineData, &InPolyTransform, OutMetadata, &EntryKeys](const FVector2D& Vertex, int VertexIndex, int SegmentIndex, int HoleIndex) { FVector Position = InPolyTransform.TransformPosition(FVector(Vertex, 0.0)); float InputKey = SplineData->SplineStruct.FindInputKeyClosestToWorldLocation(Position); PCGMetadataEntryKey& EntryKey = EntryKeys.Emplace_GetRef(PCGInvalidEntryKey); SplineData->WriteMetadataToEntry(InputKey, EntryKey, OutMetadata); return true; // always process all points })
487 Иначе
487   Если (const UPCGBasePointData* PointData = Cast<UPCGBasePointData>(InputData))
489     Объявляет — const PCGPointOctree::FPointOctree& Octree = PointData->GetPointOctree();
490     Объявляет — const TConstPCGValueRange<FTransform> PointTransforms = PointData->GetConstTransformValueRange();
491     Объявляет — const TConstPCGValueRange<PCGMetadataEntryKey> PointEntryKeys = PointData->GetConstMetadataEntryValueRange();
492     Объявляет — const UPCGMetadata* SourceMetadata = PointData->ConstMetadata();
494     Вызывает ForAllVertices(InPoly, [&Octree, &PointTransforms, &PointEntryKeys, &InPolyTransform, OutMetadata, &EntryKeys, InSearchRadius, SourceMetadata](const FVector2D& Vertex, int VertexIndex, int SegmentIndex, int HoleIndex) { TArray<TPair<PCGMetadataEntryKey, float>> WeightedSourceEntries; FVector Position = InPolyTransform.TransformPosition(FVector(Vertex, 0.0)); FBoxCenterAndExtent SearchBounds(Position, FVector(InSearchRadius, InSearchRadius, InSearchRadius)); const double SqrSearchRadius = FMath::Square(InSearchRadius); Octree.FindElementsWithBoundsTest(SearchBounds, [&Position, &PointTransforms, &PointEntryKeys, &WeightedSourceEntries, SqrSearchRadius](const PCGPointOctree::FPointRef& PointRef) { const double SquaredDistance = FVector::DistSquared(Position, PointTransforms[PointRef.Index].GetLocation()); if (SquaredDistance < SqrSearchRadius) { WeightedSourceEntries.Emplace(PointEntryKeys[PointRef.Index], 1.0f - (SquaredDistance / SqrSearchRadius)); } }); float TotalWeight = 0.0; for (TPair<PCGMetadataEntryKey, float>& WeightedEntry : WeightedSourceEntries) { TotalWeight += WeightedEntry.Value; } if (TotalWeight > 0) { for (TPair<PCGMetadataEntryKey, float>& WeightedEntry : WeightedSourceEntries) { WeightedEntry.Value /= TotalWeight; } } PCGMetadataEntryKey& EntryKey = EntryKeys.Emplace_GetRef(PCGInvalidEntryKey); OutMetadata->InitializeOnSet(EntryKey); OutMetadata->ComputeWeightedAttribute(EntryKey, WeightedSourceEntries, SourceMetadata); return true; })
531   Иначе
533     Вызывает UE_LOGF(LogPCG, Error, "Unsupported type in PCGPolygon2DProcessingHelpers::ComputeEntryKeysByNearestSegmentSampling")
536 Возвращает EntryKeys
```

<a id="sym-569162"></a>

## PCGPolygon2DProcessingHelpers::ComputeEntryKeysByNearestSegmentSampling::__anonccfb646d0402

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.cpp, строка 476 · function

```
PCGPolygon2DProcessingHelpers::ComputeEntryKeysByNearestSegmentSampling::__anonccfb646d0402(const FVector2D& Vertex, int VertexIndex, int SegmentIndex, int HoleIndex)
```

Лямбда AST · строки 476–485

```
475 Захват лямбды — [SplineData, &InPolyTransform, OutMetadata, &EntryKeys]
477 Объявляет — FVector Position = InPolyTransform.TransformPosition(FVector(Vertex, 0.0));
479 Объявляет — float InputKey = SplineData->SplineStruct.FindInputKeyClosestToWorldLocation(Position);
481 Объявляет — PCGMetadataEntryKey& EntryKey = EntryKeys.Emplace_GetRef(PCGInvalidEntryKey);
482 Вызывает SplineData->WriteMetadataToEntry(InputKey, EntryKey, OutMetadata)
484 Возвращает true
```

<a id="sym-569163"></a>

## PCGPolygon2DProcessingHelpers::ComputeEntryKeysByNearestSegmentSampling::__anonccfb646d0502

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.cpp, строка 495 · function

```
PCGPolygon2DProcessingHelpers::ComputeEntryKeysByNearestSegmentSampling::__anonccfb646d0502(const FVector2D& Vertex, int VertexIndex, int SegmentIndex, int HoleIndex)
```

Лямбда AST · строки 495–529

```
494 Захват лямбды — [&Octree, &PointTransforms, &PointEntryKeys, &InPolyTransform, OutMetadata, &EntryKeys, InSearchRadius, SourceMetadata]
496 Объявляет — TArray<TPair<PCGMetadataEntryKey, float>> WeightedSourceEntries;
497 Объявляет — FVector Position = InPolyTransform.TransformPosition(FVector(Vertex, 0.0));
498 Объявляет — FBoxCenterAndExtent SearchBounds(Position, FVector(InSearchRadius, InSearchRadius, InSearchRadius));
499 Объявляет — const double SqrSearchRadius = FMath::Square(InSearchRadius);
501 Вызывает Octree.FindElementsWithBoundsTest(SearchBounds, [&Position, &PointTransforms, &PointEntryKeys, &WeightedSourceEntries, SqrSearchRadius](const PCGPointOctree::FPointRef& PointRef) { const double SquaredDistance = FVector::DistSquared(Position, PointTransforms[PointRef.Index].GetLocation()); if (SquaredDistance < SqrSearchRadius) { WeightedSourceEntries.Emplace(PointEntryKeys[PointRef.Index], 1.0f - (SquaredDistance / SqrSearchRadius)); } })
510 Объявляет — float TotalWeight = 0.0;
511 Перебор — for (TPair<PCGMetadataEntryKey, float>& WeightedEntry : WeightedSourceEntries)
513   Обновляет TotalWeight операцией += с WeightedEntry.Value
516 Если (TotalWeight > 0)
518   Перебор — for (TPair<PCGMetadataEntryKey, float>& WeightedEntry : WeightedSourceEntries)
520     Обновляет WeightedEntry.Value операцией /= с TotalWeight
524 Объявляет — PCGMetadataEntryKey& EntryKey = EntryKeys.Emplace_GetRef(PCGInvalidEntryKey);
525 Вызывает OutMetadata->InitializeOnSet(EntryKey)
526 Вызывает OutMetadata->ComputeWeightedAttribute(EntryKey, WeightedSourceEntries, SourceMetadata)
528 Возвращает true
```

<a id="sym-569164"></a>

## PCGPolygon2DProcessingHelpers::ComputeEntryKeysByNearestSegmentSampling::__anonccfb646d0502::__anonccfb646d0602

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.cpp, строка 502 · function

```
PCGPolygon2DProcessingHelpers::ComputeEntryKeysByNearestSegmentSampling::__anonccfb646d0502::__anonccfb646d0602(const PCGPointOctree::FPointRef& PointRef)
```

Лямбда AST · строки 502–508

```
501 Захват лямбды — [&Position, &PointTransforms, &PointEntryKeys, &WeightedSourceEntries, SqrSearchRadius]
503 Объявляет — const double SquaredDistance = FVector::DistSquared(Position, PointTransforms[PointRef.Index].GetLocation());
504 Если (SquaredDistance < SqrSearchRadius)
506   Вызывает WeightedSourceEntries.Emplace(PointEntryKeys[PointRef.Index], 1.0f - (SquaredDistance / SqrSearchRadius))
```

<a id="sym-569165"></a>

## PCGPolygon2DProcessingHelpers::GetPath

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.h, строка 17 · prototype

```
bool PCGPolygon2DProcessingHelpers::GetPath(const UPCGData * InData,const FTransform & PolyTransform,double DiscretizationError,TArray<FVector2D> & OutPath)
```

[Разбор связанной реализации](symbols-0570.md#sym-569146)

Комментарий исходника

```
Returns the path representing the input data, projected in the PolyTransform local space.
```

<a id="sym-569166"></a>

## PCGPolygon2DProcessingHelpers::GetEnclosingPolygonFromPath

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.h, строка 20 · prototype

```
bool PCGPolygon2DProcessingHelpers::GetEnclosingPolygonFromPath(const UPCGData * InData,const FTransform & PolyTransform,double DiscretizationError,UE::Geometry::FAxisAlignedBox2d Bounds,UE::Geometry::FGeneralPolygon2d & OutPoly)
```

[Разбор связанной реализации](symbols-0570.md#sym-569147)

Комментарий исходника

```
Gets the path from the input data and builds a closed polygon using provided bounds. Output polygon will be counterclockwise.
```

<a id="sym-569167"></a>

## PCGPolygon2DProcessingHelpers::GetPolygons

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.h, строка 23 · prototype

```
TArray<UE::Geometry::FGeneralPolygon2d> PCGPolygon2DProcessingHelpers::GetPolygons(const TArray<const UPCGPolygon2DData * > & InPolygonData,bool & bTransformSet,FTransform & ReferenceTransform)
```

[Разбор связанной реализации](symbols-0570.md#sym-569148)

Комментарий исходника

```
Returns the polygons from the input data, normalizing their orientation/transforms based on the input/output transform.
```

<a id="sym-569168"></a>

## PCGPolygon2DProcessingHelpers::AddPolygon

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.h, строка 26 · prototype

```
void PCGPolygon2DProcessingHelpers::AddPolygon(const UPCGPolygon2DData * InPolygonData,TArray<UE::Geometry::FGeneralPolygon2d> & OutPolys,bool & bTransformSet,FTransform & ReferenceTransform)
```

[Разбор связанной реализации](symbols-0570.md#sym-569149)

Комментарий исходника

```
Adds & normalizes a polygon to a polygon array, conforming or setting the given transform.
```

<a id="sym-569169"></a>

## PCGPolygon2DProcessingHelpers::AddPolygon

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.h, строка 27 · prototype

```
void PCGPolygon2DProcessingHelpers::AddPolygon(const UPCGPolygon2DData * InPolygonData,TArray<UE::Geometry::FGeneralPolygon2d> & OutPolys,TArray<TArray<PCGMetadataEntryKey>> * OutEntryKeys,TArray<const UPCGMetadata * > * OutMetadataList,bool & bTransformSet,FTransform & ReferenceTransform)
```

[Разбор связанной реализации](symbols-0570.md#sym-569150)

<a id="sym-569170"></a>

## PCGPolygon2DProcessingHelpers::ForAllVertices

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.h, строка 30 · prototype

```
void PCGPolygon2DProcessingHelpers::ForAllVertices(UE::Geometry::FGeneralPolygon2d & InPoly,TFunctionRef<bool (const FVector2D &,int,int,int)> InFunc)
```

[Разбор связанной реализации](symbols-0570.md#sym-569152)

Комментарий исходника

```
Visits all vertices in the polygon, starting from the outer. Return false in the InFunc to exit the loop prematurely.
```

<a id="sym-569171"></a>

## PCGPolygon2DProcessingHelpers::DistanceSquaredToPolygons

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.h, строка 33 · prototype

```
bool PCGPolygon2DProcessingHelpers::DistanceSquaredToPolygons(const FVector2D & InVertex,TArrayView<const UE::Geometry::FGeneralPolygon2d> InPolys,double Tolerance,int & OutPolyIndex,int & OutSegmentIndex,int & OutHoleIndex,double & OutT,double & OutMinDistance,double InitMinDistance=DBL_MAX)
```

[Разбор связанной реализации](symbols-0570.md#sym-569154)

Комментарий исходника

```
Finds the nearest segment in any of the polygons and returns it's information. Note that the Out variables will be written to only if there is a distance found that's smaller than InitMinDistance. Returns true if the vertex found is inside the given tolerance (short-circuits the rest of the visit.)
```

<a id="sym-569172"></a>

## PCGPolygon2DProcessingHelpers::AddToPolyMetadataInfoMap

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.h, строка 39 · prototype

```
void PCGPolygon2DProcessingHelpers::AddToPolyMetadataInfoMap(PolyToMetadataInfoMap & OutMap,const UE::Geometry::FGeneralPolygon2d & Poly,const UPCGMetadata * Metadata,const TArray<PCGMetadataEntryKey> & EntryKeys)
```

[Разбор связанной реализации](symbols-0570.md#sym-569157)

Комментарий исходника

```
Builds a map from polygon pointer to metadata pointer & entry keys
```

<a id="sym-569173"></a>

## PCGPolygon2DProcessingHelpers::AddToPolyMetadataInfoMap

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.h, строка 40 · prototype

```
void PCGPolygon2DProcessingHelpers::AddToPolyMetadataInfoMap(PolyToMetadataInfoMap & OutMap,const TArray<UE::Geometry::FGeneralPolygon2d> & Polys,const TArray<const UPCGMetadata * > & Metadata,const TArray<TArray<PCGMetadataEntryKey>> & EntryKeys)
```

[Разбор связанной реализации](symbols-0570.md#sym-569158)

<a id="sym-569174"></a>

## PCGPolygon2DProcessingHelpers::BuildVertexMapping

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.h, строка 57 · prototype

```
TArray<PolygonVertexMapping> PCGPolygon2DProcessingHelpers::BuildVertexMapping(TArray<UE::Geometry::FGeneralPolygon2d> & Polys,TConstArrayView<UE::Geometry::FGeneralPolygon2d> PrimaryPolygons,TConstArrayView<UE::Geometry::FGeneralPolygon2d> SecondaryPolygons)
```

[Разбор связанной реализации](symbols-0570.md#sym-569155)

Комментарий исходника

```
Builds a mapping for all vertices of all polys to their nearest vertex/edge in the primary & secondary polygons.
Warning: this is an expensive operation.
```

<a id="sym-569175"></a>

## PCGPolygon2DProcessingHelpers::ComputeEntryKeysAndInitializeAttributes

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.h, строка 60 · prototype

```
TArray<PCGMetadataEntryKey> PCGPolygon2DProcessingHelpers::ComputeEntryKeysAndInitializeAttributes(UPCGMetadata * OutMetadata,const PolygonVertexMapping & InVertexMapping,const PolyToMetadataInfoMap & InInfoMap)
```

[Разбор связанной реализации](symbols-0570.md#sym-569159)

Комментарий исходника

```
Collates vertex mapping information to allocate metadata entries with proper interpolation.
```

<a id="sym-569176"></a>

## PCGPolygon2DProcessingHelpers::ComputeEntryKeysBySampling

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.h, строка 63 · prototype

```
TArray<PCGMetadataEntryKey> PCGPolygon2DProcessingHelpers::ComputeEntryKeysBySampling(const UPCGSpatialData * InputData,TConstArrayView<FVector> Positions,UPCGMetadata * OutMetadata)
```

[Разбор связанной реализации](symbols-0570.md#sym-569160)

Комментарий исходника

```
Computes entry keys from given positions and the original input data (spline or points), on a sampling basis. Assumes that the positions are "on" the existing edges.
```

<a id="sym-569177"></a>

## PCGPolygon2DProcessingHelpers::ComputeEntryKeysByNearestSegmentSampling

Plugins/PCG/Source/PCG/Private/Helpers/PCGPolygon2DProcessingHelpers.h, строка 66 · prototype

```
TArray<PCGMetadataEntryKey> PCGPolygon2DProcessingHelpers::ComputeEntryKeysByNearestSegmentSampling(const UPCGSpatialData * InputData,double InSearchRadius,UE::Geometry::FGeneralPolygon2d & InPoly,const FTransform & InPolyTransform,UPCGMetadata * OutMetadata)
```

[Разбор связанной реализации](symbols-0570.md#sym-569161)

Комментарий исходника

```
Computes entry keys for polygon vertices by sampling against nearest segments on spatial data (spline or points).
```

<a id="sym-569178"></a>

## PCGPropertyHelpers::ExpandContainers

Plugins/PCG/Source/PCG/Private/Helpers/PCGPropertyHelpers.cpp, строка 38 · function

```
void PCGPropertyHelpers::ExpandContainers(const ContainerProperty * InContainerProperty,const FirstArrayType & InContainers,SecondArrayType & OutContainers)
```

AST · строки 38–55

```
40 Вызывает check(OutContainers.IsEmpty() && InContainerProperty)
42 Операция — static_assert(std::is_same_v<ContainerProperty, FArrayProperty> || std::is_same_v<ContainerProperty, FSetProperty>);
43 Операция — using FScriptContainerHelper = std::conditional_t<std::is_same_v<ContainerProperty, FArrayProperty>, FScriptArrayHelper_InContainer, FScriptSetHelper_InContainer>;
45 Перебор — for (const void* Container : InContainers)
47   Объявляет — FScriptContainerHelper Helper(InContainerProperty, Container);
48   Объявляет — int32 Offset = OutContainers.Num();
49   Вызывает OutContainers.SetNumUninitialized(OutContainers.Num() + Helper.Num())
50   Цикл — for (int32 DynamicIndex = 0; DynamicIndex < Helper.Num(); ++DynamicIndex)
52     Записывает в OutContainers[Offset + DynamicIndex] значение Helper.GetElementPtr(DynamicIndex)
```

<a id="sym-569179"></a>

## PCGPropertyHelpers::ExtractPropertyChain

Plugins/PCG/Source/PCG/Private/Helpers/PCGPropertyHelpers.cpp, строка 86 · function

```
const FProperty * PCGPropertyHelpers::ExtractPropertyChain(FExtractPropertyChainParams & Params)
```

AST · строки 86–223

```
88 Вызывает check(Params.CurrentClass && Params.OutContainers)
90 Объявляет — const FProperty* Property = PCGPropertyHelpers::FindPropertyByName(Params.CurrentClass, Params.CurrentName);
92 Если (!Property)
94   Если (!Params.bQuiet)
96     Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("PropertyDoesNotExist", "Property '{0}' does not exist in {1}."), FText::FromName(Params.CurrentName), FText::FromName(Params.CurrentClass->GetFName())), Params.OptionalContext)
99   Возвращает nullptr
103 Объявляет — bool bVisible = true;
104 Если (Params.bNeedsToBeVisible)
106   Если (Params.CurrentClass->IsA<UVerseClass>())
108     Если (!Property->HasAnyPropertyFlags(VerseIncludePropertyFlags))
110       Записывает в bVisible значение false
113   Иначе
113     Если (!Property->HasAnyPropertyFlags(IncludePropertyFlags))
115       Записывает в bVisible значение false
119 Если (!bVisible)
121   Если (!Params.bQuiet)
123     Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("PropertyExistsButNotVisible", "Property '{0}' does exist in {1}, but is not visible."), FText::FromName(Params.CurrentName), FText::FromName(Params.CurrentClass->GetFName())), Params.OptionalContext)
126   Возвращает nullptr
129 Объявляет — auto ExtractContainers = [&OutContainers = *Params.OutContainers](UStruct*& NextClass, const auto* ContainerProperty, const FProperty* InnerProperty) -> bool { bool bPropertyNotExtractable = false; const FObjectProperty* InnerObjectProperty = nullptr; if (const FStructProperty* InnerStructProperty = CastField<FStructProperty>(InnerProperty)) { NextClass = InnerStructProperty->Struct; } else if ((InnerObjectProperty = CastField<FObjectProperty>(InnerProperty)) != nullptr) { NextClass = InnerObjectProperty->PropertyClass; } else { bPropertyNotExtractable = true; } // If contents of the container are extractable, do so now by replacing the container entry (e.g. the array/set) with the pointer to its contents if (!bPropertyNotExtractable) { TArray<const void*> Subcontainers; PCGPropertyHelpers::ExpandContainers(ContainerProperty, OutContainers, Subcontainers); // If we have an object, we also need to apply the object indirection on the Subcontainers if (InnerObjectProperty) { for (const void*& OutContainer : Subcontainers) { OutContainer = OutContainer ? InnerObjectProperty->GetObjectPropertyValue_InContainer(OutContainer) : nullptr; } } OutContainers = MoveTemp(Subcontainers); } return bPropertyNotExtractable; };
168 Если (!Params.NextNames.IsEmpty())
170   Объявляет — UStruct* NextClass = nullptr;
171   Объявляет — bool bPropertyNotExtractable = false;
173   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
175     Записывает в NextClass значение StructProperty->Struct
176     Перебор — for (const void*& OutContainer : *Params.OutContainers)
178       Записывает в OutContainer значение OutContainer ? StructProperty->ContainerPtrToValuePtr<void>(OutContainer) : nullptr
181   Иначе
181     Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
183       Записывает в NextClass значение ObjectProperty->PropertyClass
184       Перебор — for (const void*& OutContainer : *Params.OutContainers)
186         Записывает в OutContainer значение OutContainer ? ObjectProperty->GetObjectPropertyValue_InContainer(OutContainer) : nullptr
189     Иначе
189       Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
191         Записывает в bPropertyNotExtractable значение ExtractContainers(NextClass, ArrayProperty, ArrayProperty->Inner)
193       Иначе
193         Если (const FSetProperty* SetProperty = CastField<FSetProperty>(Property))
195           Записывает в bPropertyNotExtractable значение ExtractContainers(NextClass, SetProperty, SetProperty->ElementProp)
197         Иначе
199           Записывает в bPropertyNotExtractable значение true
202   Если (bPropertyNotExtractable)
204     Если (!Params.bQuiet)
206       Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("PropertyIsNotExtractable", "Property '{0}' does exist in {1}, but is not extractable."), FText::FromName(Params.CurrentName), FText::FromName(Params.CurrentClass->GetFName())), Params.OptionalContext)
209     Возвращает nullptr
212   Объявляет — FExtractPropertyChainParams NextParams = Params;
213   Записывает в NextParams.CurrentClass значение NextClass
214   Записывает в NextParams.CurrentName значение FName(Params.NextNames[0])
215   Записывает в NextParams.NextNames значение Params.NextNames.RightChop(1)
217   Возвращает ExtractPropertyChain(NextParams)
219 Иначе
221   Возвращает Property
```

<a id="sym-569180"></a>

## PCGPropertyHelpers::ExtractPropertyChain::__anon6f5b03570102

Plugins/PCG/Source/PCG/Private/Helpers/PCGPropertyHelpers.cpp, строка 130 · function

```
bool PCGPropertyHelpers::ExtractPropertyChain::__anon6f5b03570102(UStruct*& NextClass, const auto* ContainerProperty, const FProperty* InnerProperty)
```

Лямбда AST · строки 130–166

```
129 Захват лямбды — [&OutContainers = *Params.OutContainers]
131 Объявляет — bool bPropertyNotExtractable = false;
132 Объявляет — const FObjectProperty* InnerObjectProperty = nullptr;
134 Если (const FStructProperty* InnerStructProperty = CastField<FStructProperty>(InnerProperty))
136   Записывает в NextClass значение InnerStructProperty->Struct
138 Иначе
138   Если ((InnerObjectProperty = CastField<FObjectProperty>(InnerProperty)) != nullptr)
140     Записывает в NextClass значение InnerObjectProperty->PropertyClass
142   Иначе
144     Записывает в bPropertyNotExtractable значение true
148 Если (!bPropertyNotExtractable)
150   Объявляет — TArray<const void*> Subcontainers;
151   Вызывает PCGPropertyHelpers::ExpandContainers(ContainerProperty, OutContainers, Subcontainers)
154   Если (InnerObjectProperty)
156     Перебор — for (const void*& OutContainer : Subcontainers)
158       Записывает в OutContainer значение OutContainer ? InnerObjectProperty->GetObjectPropertyValue_InContainer(OutContainer) : nullptr
162   Записывает в OutContainers значение MoveTemp(Subcontainers)
165 Возвращает bPropertyNotExtractable
```

<a id="sym-569181"></a>

## PCGPropertyHelpers::FExtractorParameters::FExtractorParameters

Plugins/PCG/Source/PCG/Private/Helpers/PCGPropertyHelpers.cpp, строка 226 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS PCGPropertyHelpers::FExtractorParameters::FExtractorParameters(const void * InContainer,const UStruct * InClass,const FPCGAttributePropertySelector & InPropertySelector,FName InOutputAttributeName,bool bInPropertyNeedsToBeVisible)
```

AST · строки 226–230

```
227 Инициализирует — : Container(InContainer), Class(InClass), OutputAttributeName(InOutputAttributeName), bPropertyNeedsToBeVisible(bInPropertyNeedsToBeVisible)
229 Вызывает PropertySelectors.Add(InPropertySelector)
```

<a id="sym-569182"></a>

## PCGPropertyHelpers::FExtractorParameters::FExtractorParameters

Plugins/PCG/Source/PCG/Private/Helpers/PCGPropertyHelpers.cpp, строка 232 · function

```
PCGPropertyHelpers::FExtractorParameters::FExtractorParameters(const void * InContainer,const UStruct * InClass,const TArray<FPCGAttributePropertySelector> & InPropertySelectors,FName InOutputAttributeName,bool bInPropertyNeedsToBeVisible)
```

AST · строки 232–234

```
233 Инициализирует — : Container(InContainer), Class(InClass), PropertySelectors(InPropertySelectors), OutputAttributeName(InOutputAttributeName), bPropertyNeedsToBeVisible(bInPropertyNeedsToBeVisible)
234 Пустое тело функции.
```

<a id="sym-569183"></a>

## PCGPropertyHelpers::FExtractorParameters::FExtractorParameters

Plugins/PCG/Source/PCG/Private/Helpers/PCGPropertyHelpers.cpp, строка 236 · function

```
PCGPropertyHelpers::FExtractorParameters::FExtractorParameters(const void * InContainer,const UStruct * InClass,const FString & InPropertySelectorString,FName InOutputAttributeName,bool bInPropertyNeedsToBeVisible)
```

AST · строки 236–246

```
237 Инициализирует — : Container(InContainer), Class(InClass), OutputAttributeName(InOutputAttributeName), bPropertyNeedsToBeVisible(bInPropertyNeedsToBeVisible)
239 Объявляет — const TArray<FString> PropertySelectorStrings = PCGHelpers::GetStringArrayFromCommaSeparatedList(InPropertySelectorString);
241 Вызывает PropertySelectors.Reserve(PropertySelectorStrings.Num())
242 Цикл — for (int StringIndex = 0; StringIndex < PropertySelectorStrings.Num(); ++StringIndex)
244   Вызывает PropertySelectors.Add(FPCGAttributePropertySelector::CreateSelectorFromString(PropertySelectorStrings[StringIndex]))
```

<a id="sym-569184"></a>

## PCGPropertyHelpers::GetMetadataTypeFromProperty

Plugins/PCG/Source/PCG/Private/Helpers/PCGPropertyHelpers.cpp, строка 250 · function

```
EPCGMetadataTypes PCGPropertyHelpers::GetMetadataTypeFromProperty(const FProperty * InProperty)
```

Возвращает результат PCGAttributeAccessorHelpers::GetMetadataTypeForProperty с аргументами InProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает PCGAttributeAccessorHelpers::GetMetadataTypeForProperty(InProperty)
```

<a id="sym-569185"></a>

## PCGPropertyHelpers::CreatePropertyBagDescWithMetadataType

Plugins/PCG/Source/PCG/Private/Helpers/PCGPropertyHelpers.cpp, строка 255 · function

```
FPropertyBagPropertyDesc PCGPropertyHelpers::CreatePropertyBagDescWithMetadataType(FName InPropertyName,const EPCGMetadataTypes Type)
```

Возвращает результат CreatePropertyBagDescWithMetadataType с аргументами InPropertyName, FPCGMetadataAttributeDesc{.ValueType = Type}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает CreatePropertyBagDescWithMetadataType(InPropertyName, FPCGMetadataAttributeDesc{.ValueType = Type})
```

<a id="sym-569186"></a>

## PCGPropertyHelpers::CreatePropertyBagDescWithMetadataType

Plugins/PCG/Source/PCG/Private/Helpers/PCGPropertyHelpers.cpp, строка 260 · function

```
FPropertyBagPropertyDesc PCGPropertyHelpers::CreatePropertyBagDescWithMetadataType(FName InPropertyName,const FPCGMetadataAttributeDesc & AttributeDesc)
```

AST · строки 260–370

```
262 Объявляет — auto MetadataTypeToPropertyType = [](const EPCGMetadataTypes InType, const UObject* InTypeObject, EPropertyBagPropertyType& OutType, TObjectPtr<const UObject>& OutTypeObject) { OutType = EPropertyBagPropertyType::Struct; OutTypeObject = InTypeObject; switch (InType) { // Simple Types case EPCGMetadataTypes::Float: OutType = EPropertyBagPropertyType::Float; break; case EPCGMetadataTypes::Double: OutType = EPropertyBagPropertyType::Double; break; case EPCGMetadataTypes::Integer32: OutType = EPropertyBagPropertyType::Int32; break; case EPCGMetadataTypes::Integer64: OutType = EPropertyBagPropertyType::Int64; break; case EPCGMetadataTypes::String: OutType = EPropertyBagPropertyType::String; break; case EPCGMetadataTypes::Boolean: OutType = EPropertyBagPropertyType::Bool; break; case EPCGMetadataTypes::Name: OutType = EPropertyBagPropertyType::Name; break; // Value Type Objects - PropertyType is Struct by default. case EPCGMetadataTypes::SoftObjectPath: OutTypeObject = TBaseStructure<FSoftObjectPath>::Get(); break; case EPCGMetadataTypes::SoftClassPath: OutTypeObject = TBaseStructure<FSoftClassPath>::Get(); break; case EPCGMetadataTypes::Vector: OutTypeObject = TBaseStructure<FVector>::Get(); break; case EPCGMetadataTypes::Vector2: OutTypeObject = TBaseStructure<FVector2d>::Get(); break; case EPCGMetadataTypes::Vector4: OutTypeObject = TBaseStructure<FVector4>::Get(); break; case EPCGMetadataTypes::Transform: OutTypeObject = TBaseStructure<FTransform>::Get(); break; case EPCGMetadataTypes::Quaternion: OutTypeObject = TBaseStructure<FQuat>::Get(); break; case EPCGMetadataTypes::Rotator: OutTypeObject = TBaseStructure<FRotator>::Get(); break; case EPCGMetadataTypes::Struct: // Nothing to do, already set up break; case EPCGMetadataTypes::Object: OutType = EPropertyBagPropertyType::Object; break; case EPCGMetadataTypes::SoftObject: OutType = EPropertyBagPropertyType::SoftObject; break; case EPCGMetadataTypes::Class: OutType = EPropertyBagPropertyType::Class; break; case EPCGMetadataTypes::SoftClass: OutType = EPropertyBagPropertyType::SoftClass; break; case EPCGMetadataTypes::Enum: OutType = EPropertyBagPropertyType::Enum; break; default: OutType = EPropertyBagPropertyType::None; break; } };
340 Объявляет — FPropertyBagPropertyDesc Result{};
341 Записывает в Result.Name значение InPropertyName
342 Вызывает MetadataTypeToPropertyType(AttributeDesc.ValueType, AttributeDesc.ValueTypeObject, Result.ValueType, Result.ValueTypeObject)
343 Вызывает MetadataTypeToPropertyType(AttributeDesc.KeyType, AttributeDesc.KeyTypeObject, Result.KeyType, Result.KeyTypeObject)
345 Перебор — for (const EPCGMetadataAttributeContainerTypes ContainerType : AttributeDesc.ContainerTypes)
347   Объявляет — EPropertyBagContainerType PropertyBagContainerType = EPropertyBagContainerType::None;
348   Выбор ветви — switch (ContainerType)
350     Ветка EPCGMetadataAttributeContainerTypes::Array
351       Записывает в PropertyBagContainerType значение EPropertyBagContainerType::Array
352       Выходит из ближайшего цикла или switch — break;
353     Ветка EPCGMetadataAttributeContainerTypes::Set
354       Записывает в PropertyBagContainerType значение EPropertyBagContainerType::Set
355       Выходит из ближайшего цикла или switch — break;
356     Ветка EPCGMetadataAttributeContainerTypes::Map
357       Записывает в PropertyBagContainerType значение EPropertyBagContainerType::Map
358       Выходит из ближайшего цикла или switch — break;
359     Ветка default
360       Выходит из ближайшего цикла или switch — break;
363   Если (PropertyBagContainerType != EPropertyBagContainerType::None)
365     Вызывает Result.ContainerTypes.Add(PropertyBagContainerType)
369 Возвращает Result
```

<a id="sym-569187"></a>

## PCGPropertyHelpers::CreatePropertyBagDescWithMetadataType::__anon6f5b03570202

Plugins/PCG/Source/PCG/Private/Helpers/PCGPropertyHelpers.cpp, строка 263 · function

```
PCGPropertyHelpers::CreatePropertyBagDescWithMetadataType::__anon6f5b03570202(const EPCGMetadataTypes InType, const UObject* InTypeObject, EPropertyBagPropertyType& OutType, TObjectPtr<const UObject>& OutTypeObject)
```

Лямбда AST · строки 263–338

```
262 Захват лямбды — []
264 Записывает в OutType значение EPropertyBagPropertyType::Struct
265 Записывает в OutTypeObject значение InTypeObject
267 Выбор ветви — switch (InType)
270   Ветка EPCGMetadataTypes::Float
271     Записывает в OutType значение EPropertyBagPropertyType::Float
272     Выходит из ближайшего цикла или switch — break;
273   Ветка EPCGMetadataTypes::Double
274     Записывает в OutType значение EPropertyBagPropertyType::Double
275     Выходит из ближайшего цикла или switch — break;
276   Ветка EPCGMetadataTypes::Integer32
277     Записывает в OutType значение EPropertyBagPropertyType::Int32
278     Выходит из ближайшего цикла или switch — break;
279   Ветка EPCGMetadataTypes::Integer64
280     Записывает в OutType значение EPropertyBagPropertyType::Int64
281     Выходит из ближайшего цикла или switch — break;
282   Ветка EPCGMetadataTypes::String
283     Записывает в OutType значение EPropertyBagPropertyType::String
284     Выходит из ближайшего цикла или switch — break;
285   Ветка EPCGMetadataTypes::Boolean
286     Записывает в OutType значение EPropertyBagPropertyType::Bool
287     Выходит из ближайшего цикла или switch — break;
288   Ветка EPCGMetadataTypes::Name
289     Записывает в OutType значение EPropertyBagPropertyType::Name
290     Выходит из ближайшего цикла или switch — break;
292   Ветка EPCGMetadataTypes::SoftObjectPath
293     Записывает в OutTypeObject значение TBaseStructure<FSoftObjectPath>::Get()
294     Выходит из ближайшего цикла или switch — break;
295   Ветка EPCGMetadataTypes::SoftClassPath
296     Записывает в OutTypeObject значение TBaseStructure<FSoftClassPath>::Get()
297     Выходит из ближайшего цикла или switch — break;
298   Ветка EPCGMetadataTypes::Vector
299     Записывает в OutTypeObject значение TBaseStructure<FVector>::Get()
300     Выходит из ближайшего цикла или switch — break;
301   Ветка EPCGMetadataTypes::Vector2
302     Записывает в OutTypeObject значение TBaseStructure<FVector2d>::Get()
303     Выходит из ближайшего цикла или switch — break;
304   Ветка EPCGMetadataTypes::Vector4
305     Записывает в OutTypeObject значение TBaseStructure<FVector4>::Get()
306     Выходит из ближайшего цикла или switch — break;
307   Ветка EPCGMetadataTypes::Transform
308     Записывает в OutTypeObject значение TBaseStructure<FTransform>::Get()
309     Выходит из ближайшего цикла или switch — break;
310   Ветка EPCGMetadataTypes::Quaternion
311     Записывает в OutTypeObject значение TBaseStructure<FQuat>::Get()
312     Выходит из ближайшего цикла или switch — break;
313   Ветка EPCGMetadataTypes::Rotator
314     Записывает в OutTypeObject значение TBaseStructure<FRotator>::Get()
315     Выходит из ближайшего цикла или switch — break;
316   Ветка EPCGMetadataTypes::Struct
318     Выходит из ближайшего цикла или switch — break;
319   Ветка EPCGMetadataTypes::Object
320     Записывает в OutType значение EPropertyBagPropertyType::Object
321     Выходит из ближайшего цикла или switch — break;
322   Ветка EPCGMetadataTypes::SoftObject
323     Записывает в OutType значение EPropertyBagPropertyType::SoftObject
324     Выходит из ближайшего цикла или switch — break;
325   Ветка EPCGMetadataTypes::Class
326     Записывает в OutType значение EPropertyBagPropertyType::Class
327     Выходит из ближайшего цикла или switch — break;
328   Ветка EPCGMetadataTypes::SoftClass
329     Записывает в OutType значение EPropertyBagPropertyType::SoftClass
330     Выходит из ближайшего цикла или switch — break;
331   Ветка EPCGMetadataTypes::Enum
332     Записывает в OutType значение EPropertyBagPropertyType::Enum
333     Выходит из ближайшего цикла или switch — break;
334   Ветка default
335     Записывает в OutType значение EPropertyBagPropertyType::None
336     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-569188"></a>

## PCGPropertyHelpers::ExtractPropertyAsAttributeSet

Plugins/PCG/Source/PCG/Private/Helpers/PCGPropertyHelpers.cpp, строка 372 · function

```
UPCGParamData * PCGPropertyHelpers::ExtractPropertyAsAttributeSet(const PCGPropertyHelpers::FExtractorParameters & Parameters,FPCGContext * OptionalContext,TSet<FSoftObjectPath> * OptionalObjectTraversed,bool bQuiet)
```

AST · строки 372–710

```
374 Вызывает check(Parameters.Container && Parameters.Class)
376 Объявляет — TConstArrayView<FPCGAttributePropertySelector> PropertySelectors = MakeArrayView(Parameters.PropertySelectors);
377 Объявляет — static const FPCGAttributePropertySelector DefaultSelector{};
380 Если (PropertySelectors.IsEmpty())
382   Записывает в PropertySelectors значение MakeArrayView(&DefaultSelector, 1)
385 Объявляет — UPCGParamData* ParamData = nullptr;
386 Объявляет — UPCGMetadata* Metadata = nullptr;
387 Объявляет — TArray<PCGMetadataEntryKey> Entries;
388 Объявляет — bool bValidOperation = true;
389 Объявляет — bool bIgnoreOutputAttributeName = (PropertySelectors.Num() > 1);
391 Объявляет — const bool bContainerIsObject = Cast<UClass>(Parameters.Class) != nullptr;
392 Объявляет — const bool bContainerIsStruct = Cast<UScriptStruct>(Parameters.Class) != nullptr;
394 Перебор — for (const FPCGAttributePropertySelector& PropertySelector : PropertySelectors)
396   Объявляет — TArray<const void*> Containers = { Parameters.Container };
397   Объявляет — const FProperty* Property = nullptr;
398   Объявляет — const FName PropertyName = PropertySelector.GetName();
399   Объявляет — const bool bExtractRoot = PropertyName == NAME_None;
401   Если (!bExtractRoot)
403     Объявляет — FExtractPropertyChainParams Params = { .CurrentClass = Parameters.Class, .CurrentName = PropertyName, .NextNames = PropertySelector.GetExtraNames(), .bNeedsToBeVisible = Parameters.bPropertyNeedsToBeVisible, .OutContainers = &Containers, .OptionalContext = OptionalContext, .bQuiet = bQuiet, };
414     Записывает в Property значение ExtractPropertyChain(Params)
415     Если (!Property)
417       Возвращает nullptr
421   Объявляет — const FProperty* OriginalProperty = Property;
424   Объявляет — const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property);
425   Объявляет — const FSetProperty* SetProperty = CastField<FSetProperty>(Property);
426   Объявляет — const bool bShouldFlattenArrays = Parameters.ContainerExtractorBehavior != EPCGContainerExtractorBehavior::NoFlattenLast;
427   Объявляет — const bool bPropertyIsAContainer = ArrayProperty || SetProperty;
429   Если (ArrayProperty && bShouldFlattenArrays)
431     Записывает в Property значение ArrayProperty->Inner
433   Иначе
433     Если (SetProperty && bShouldFlattenArrays)
435       Записывает в Property значение SetProperty->ElementProp
438   Операция — using ExtractablePropertyTuple = TTuple<FString /*PropertyName*/, const FProperty* /*PropertyToExtract*/, const FProperty* /*ContainerProperty*/>;
439   Объявляет — TArray<ExtractablePropertyTuple> ExtractableProperties;
442   Объявляет — const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property);
443   Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(Property);
445   Объявляет — bool bShouldExtractObject = Parameters.ObjectExtractorBehavior == EPCGObjectExtractorBehavior::Extract && ((bContainerIsObject && !Property) || ObjectProperty);
447   Объявляет — bool bShouldExtractStruct = false;
448   Если (Parameters.StructExtractorBehavior == EPCGStructExtractorBehavior::ExtractRootOnly)
451     Записывает в bShouldExtractStruct значение (bContainerIsStruct && !Property) || (StructProperty != nullptr && !PCGAttributeAccessorHelpers::IsPropertyAccessorSupported(Property))
453   Иначе
453     Если (Parameters.StructExtractorBehavior == EPCGStructExtractorBehavior::Extract)
455       Записывает в bShouldExtractStruct значение (bContainerIsStruct && !Property) || (StructProperty != nullptr)
459   Объявляет — const bool bShouldExtract = (bShouldFlattenArrays || !bPropertyIsAContainer) && (bExtractRoot || bShouldExtractStruct || bShouldExtractObject);
461   Если (bShouldExtract)
463     Объявляет — const UStruct* UnderlyingClass = nullptr;
464     Объявляет — const FProperty* ContainerProperty = nullptr;
466     Если (bExtractRoot)
468       Записывает в UnderlyingClass значение Parameters.Class
470     Иначе
470       Если (StructProperty)
472         Записывает в UnderlyingClass значение StructProperty->Struct
473         Записывает в ContainerProperty значение Property
475       Иначе
475         Если (ObjectProperty)
477           Записывает в UnderlyingClass значение ObjectProperty->PropertyClass
478           Записывает в ContainerProperty значение Property
481     Вызывает check(UnderlyingClass)
485     Объявляет — PCGSettingsHelpers::FPCGGetAllOverridableParamsConfig Config;
486     Записывает в Config.bUseSeed значение true
487     Записывает в Config.bExcludeSuperProperties значение true
488     Записывает в Config.bExtractArrays значение Parameters.ContainerExtractorBehavior != EPCGContainerExtractorBehavior::FlattenLastAndDiscardNested
489     Записывает в Config.bDiscardLeafStructProperty значение Parameters.StructExtractorBehavior == EPCGStructExtractorBehavior::ExtractRootOnly
490     Записывает в Config.MaxStructDepth значение 0
492     Если (Parameters.bPropertyNeedsToBeVisible)
494       Записывает в Config.ShouldKeepPropertyFunc значение [](const FProperty* InProperty, int32) -> bool { return InProperty && InProperty->HasAnyPropertyFlags(IncludePropertyFlags) && !InProperty->HasAnyPropertyFlags(ExcludePropertyFlags); }
496     Объявляет — TArray<FPCGSettingsOverridableParam> AllChildProperties = PCGSettingsHelpers::GetAllOverridableParams(UnderlyingClass, Config);
498     Перебор — for (const FPCGSettingsOverridableParam& Param : AllChildProperties)
500       Если (ensure(!Param.PropertiesNames.IsEmpty()) && ensure(!Param.Properties.IsEmpty()) && ensure(Param.Properties[0]))
502         Вызывает ExtractableProperties.Emplace(Param.PropertiesNames[0].ToString(), Param.Properties[0], ContainerProperty)
506   Иначе
509     Объявляет — const bool bIsSourceName = Parameters.OutputAttributeName == PCGMetadataAttributeConstants::SourceNameAttributeName || Parameters.OutputAttributeName == PCGMetadataAttributeConstants::SourceAttributeName;
510     Объявляет — FString AttributeName;
511     Если (bIgnoreOutputAttributeName || bIsSourceName)
514       Если (const UStruct* StructOwner = Property->GetOwnerStruct())
516         Записывает в AttributeName значение StructOwner->GetAuthoredNameForField(OriginalProperty)
519       Если (AttributeName.IsEmpty())
521         Записывает в AttributeName значение Property->GetName()
524     Иначе
526       Записывает в AttributeName значение Parameters.OutputAttributeName.ToString()
529     Вызывает ExtractableProperties.Emplace(std::move(AttributeName), Property, nullptr)
532   Если (ExtractableProperties.IsEmpty())
534     Если (!bQuiet)
536       Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("NoPropertiesFound", "No properties found to extract"), OptionalContext)
539     Возвращает nullptr
543   Объявляет — TArray<const void*, TInlineAllocator<16>> ExpandedContainers;
544   Объявляет — TArrayView<const void*> ElementAddresses;
545   Если (SetProperty && bShouldFlattenArrays)
547     Вызывает ExpandContainers(SetProperty, Containers, ExpandedContainers)
548     Записывает в ElementAddresses значение MakeArrayView(ExpandedContainers)
550   Иначе
550     Если (ArrayProperty && bShouldFlattenArrays)
552       Вызывает ExpandContainers(ArrayProperty, Containers, ExpandedContainers)
553       Записывает в ElementAddresses значение MakeArrayView(ExpandedContainers)
555     Иначе
557       Записывает в ElementAddresses значение MakeArrayView(Containers)
561   Если (Algo::AnyOf(ElementAddresses, [](const void* Addr) { return Addr == nullptr; }))
563     Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("NullPtrContainer", "Some resolved objects were not assigned (null pointers), some results are discarded"), OptionalContext)
564     Возвращает nullptr
567   Если (!ParamData)
570     Записывает в ParamData значение FPCGContext::NewObject_AnyThread<UPCGParamData>(OptionalContext)
571     Вызывает check(!Metadata)
572     Записывает в Metadata значение ParamData->MutableMetadata()
573     Вызывает check(Metadata)
576     Объявляет — TArray<PCGMetadataEntryKey, TInlineAllocator<16>> ParentEntries;
577     Вызывает ParentEntries.Init(PCGInvalidEntryKey, ElementAddresses.Num())
578     Записывает в Entries значение Metadata->AddEntries(ParentEntries)
580   Иначе
582     Если (Entries.Num() != ElementAddresses.Num())
584       Если (!bQuiet)
586         Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("InvalidCardinality", "Unable to extract because some properties are of mismatched sizes"), OptionalContext)
589       Возвращает nullptr
593   Перебор — for (ExtractablePropertyTuple& ExtractableProperty : ExtractableProperties)
595     Объявляет — FString AttributeNameStr = ExtractableProperty.Get<0>();
596     Объявляет — FName AttributeName = NAME_None;
597     Объявляет — const FProperty* FinalProperty = ExtractableProperty.Get<1>();
598     Объявляет — const FProperty* ContainerProperty = ExtractableProperty.Get<2>();
601     Вызывает FPCGMetadataAttributeBase::SanitizeName(AttributeNameStr)
602     Если (Parameters.bStrictSanitizeOutputAttributeNames)
604       Записывает в AttributeName значение MakeObjectNameFromDisplayLabel(AttributeNameStr, NAME_None)
606     Иначе
608       Записывает в AttributeName значение *AttributeNameStr
611     Объявляет — TUniquePtr<const IPCGAttributeAccessor> PropertyAccessor;
613     Объявляет — auto CreateAccessor = [ContainerProperty, FinalProperty](bool bUseGenericAccessors) { if (ContainerProperty) { return PCGAttributeAccessorHelpers::CreatePropertyChainAccessor({ContainerProperty, FinalProperty}, bUseGenericAccessors); } else { return PCGAttributeAccessorHelpers::CreatePropertyAccessor(FinalProperty, bUseGenericAccessors); } };
626     Записывает в PropertyAccessor значение CreateAccessor(/*bUseGenericAccessors=*/false)
627     Если (!PropertyAccessor)
629       Записывает в PropertyAccessor значение CreateAccessor(/*bUseGenericAccessors=*/true)
632     Если (!PropertyAccessor)
634       Если (!bQuiet)
636         Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("ErrorCreatingPropertyAccessor", "Error while creating an attribute for property '{0}'. The property type is not supported by PCG."), FText::FromString(FinalProperty->GetName())), OptionalContext)
639       Записывает в bValidOperation значение false
640       Выходит из ближайшего цикла или switch — break;
643     Объявляет — const FPCGAttributeAccessorKeysGenericPtrs PropertyAccessorKeys{ElementAddresses};
644     Объявляет — const FPCGAttributePropertySelector AttributeSelector = FPCGAttributePropertySelector::CreateAttributeSelector(AttributeName);
646     Объявляет — PCGAttributeAccessorHelpers::FPCGCreateAccessorWithAttributeCreationParams AttributeCreationParams = { .InData = ParamData, .InSelector = &AttributeSelector, .InMatchingAccessor = PropertyAccessor.Get(), .InMatchingKeysForDefaultValue = PropertyAccessorKeys.GetNum() > 0 ? &PropertyAccessorKeys : nullptr };
654     Объявляет — const TUniquePtr<IPCGAttributeAccessor> AttributeAccessor = PCGAttributeAccessorHelpers::CreateAccessorWithAttributeCreation(AttributeCreationParams);
655     Объявляет — FPCGAttributeAccessorKeysEntries AttributeKeys{TArrayView<PCGMetadataEntryKey>(Entries)};
657     Если (!AttributeAccessor)
659       Если (!bQuiet)
661         Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("ErrorCreatingAttribute", "Error while creating an attribute for property '{0}'. Attribute creation failed."), FText::FromString(FinalProperty->GetName())), OptionalContext)
664       Записывает в bValidOperation значение false
665       Выходит из ближайшего цикла или switch — break;
668     Объявляет — PCGMetadataElementCommon::FCopyFromAccessorToAccessorParams Params = { .IterationCount = PCGMetadataElementCommon::FCopyFromAccessorToAccessorParams::Out, .InAccessor = PropertyAccessor.Get(), .InKeys = &PropertyAccessorKeys, .OutAccessor = AttributeAccessor.Get(), .OutKeys = &AttributeKeys, .Flags = EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible };
678     Если (!PCGMetadataElementCommon::CopyFromAccessorToAccessor(Params))
680       Записывает в bValidOperation значение false
681       Выходит из ближайшего цикла или switch — break;
684     Если (bShouldExtract && OptionalObjectTraversed && ObjectProperty)
686       Объявляет — TArray<FSoftObjectPath> ObjectPaths;
687       Вызывает ObjectPaths.SetNum(ElementAddresses.Num())
688       Если (PropertyAccessor->GetRange<FSoftObjectPath>(ObjectPaths, 0, PropertyAccessorKeys, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible))
690         Перебор — for (const FSoftObjectPath& ObjectPath : ObjectPaths)
692           Объявляет — const UObject* Object = ObjectPath.ResolveObject();
693           Если (IsValid(Object))
695             Вызывает OptionalObjectTraversed->Add(Object)
703   Если (!bValidOperation)
705     Выходит из ближайшего цикла или switch — break;
709 Возвращает bValidOperation ? ParamData : nullptr
```

<a id="sym-569189"></a>

## PCGPropertyHelpers::ExtractPropertyAsAttributeSet::__anon6f5b03570302

Plugins/PCG/Source/PCG/Private/Helpers/PCGPropertyHelpers.cpp, строка 494 · function

```
bool PCGPropertyHelpers::ExtractPropertyAsAttributeSet::__anon6f5b03570302(const FProperty* InProperty, int32)
```

Лямбда AST · строки 494–494

```
494 Захват лямбды — []
494 Возвращает InProperty && InProperty->HasAnyPropertyFlags(IncludePropertyFlags) && !InProperty->HasAnyPropertyFlags(ExcludePropertyFlags)
```

<a id="sym-569190"></a>

## PCGPropertyHelpers::ExtractPropertyAsAttributeSet::__anon6f5b03570402

Plugins/PCG/Source/PCG/Private/Helpers/PCGPropertyHelpers.cpp, строка 561 · function

```
PCGPropertyHelpers::ExtractPropertyAsAttributeSet::__anon6f5b03570402(const void* Addr)
```

Лямбда AST · строки 561–561

```
561 Захват лямбды — []
561 Возвращает Addr == nullptr
```

<a id="sym-569191"></a>

## PCGPropertyHelpers::ExtractPropertyAsAttributeSet::__anon6f5b03570502

Plugins/PCG/Source/PCG/Private/Helpers/PCGPropertyHelpers.cpp, строка 614 · function

```
PCGPropertyHelpers::ExtractPropertyAsAttributeSet::__anon6f5b03570502(bool bUseGenericAccessors)
```

Лямбда AST · строки 614–623

```
613 Захват лямбды — [ContainerProperty, FinalProperty]
615 Если (ContainerProperty)
617   Возвращает PCGAttributeAccessorHelpers::CreatePropertyChainAccessor({ContainerProperty, FinalProperty}, bUseGenericAccessors)
619 Иначе
621   Возвращает PCGAttributeAccessorHelpers::CreatePropertyAccessor(FinalProperty, bUseGenericAccessors)
```

<a id="sym-569192"></a>

## PCGPropertyHelpers::ExtractAttributeSetAsArrayOfStructs

Plugins/PCG/Source/PCG/Private/Helpers/PCGPropertyHelpers.cpp, строка 712 · function

```
TArray<FInstancedStruct> PCGPropertyHelpers::ExtractAttributeSetAsArrayOfStructs(const UPCGParamData * InParamData,const UScriptStruct * InStruct,const TMap<FName,TTuple<FName,bool>> * OptionalNameMapping,FPCGContext * OptionalContext)
```

AST · строки 712–737

```
714 Если (!ensure(InParamData && InStruct))
716   Возвращает {}
719 Объявляет — const int32 NumElements = InParamData->ConstMetadata()->GetItemCountForChild();
721 Если (NumElements == 0)
723   Возвращает {}
726 Объявляет — TArray<FInstancedStruct> Result;
727 Объявляет — TArray<void*> ResultContainers;
728 Вызывает Result.Reserve(NumElements)
729 Вызывает ResultContainers.Reserve(NumElements)
730 Цикл — for (int32 i = 0; i < NumElements; i++)
732   Объявляет — FInstancedStruct& InstancedStruct = Result.Emplace_GetRef(InStruct);
733   Вызывает ResultContainers.Add(InstancedStruct.GetMutableMemory())
736 Возвращает ExtractAttributeSetToContainers(InParamData, InStruct, ResultContainers, OptionalNameMapping, OptionalContext) ? Result : TArray<FInstancedStruct>{}
```

<a id="sym-569193"></a>

## PCGPropertyHelpers::ExtractAttributeSetToContainers

Plugins/PCG/Source/PCG/Private/Helpers/PCGPropertyHelpers.cpp, строка 739 · function

```
bool PCGPropertyHelpers::ExtractAttributeSetToContainers(const UPCGParamData * InParamData,const UStruct * InStruct,TArrayView<void * > InContainers,const TMap<FName,TTuple<FName,bool>> * OptionalNameMapping,FPCGContext * OptionalContext)
```

AST · строки 739–874

```
741 Если (!ensure(InParamData && InStruct))
743   Возвращает false
746 Если (InContainers.IsEmpty() || InParamData->ConstMetadata()->GetItemCountForChild() != InContainers.Num())
748   Возвращает false
751 Объявляет — PCGSettingsHelpers::FPCGGetAllOverridableParamsConfig Config;
752 Записывает в Config.bExcludeSuperProperties значение false
753 Записывает в Config.ShouldKeepPropertyFunc значение [](const FProperty* InProperty, int32) { return InProperty && InProperty->HasAnyPropertyFlags(CPF_Edit); }
755 Записывает в Config.bExtractArrays значение false
756 Записывает в Config.MaxContainersNum значение 1
757 Объявляет — TArray<FPCGSettingsOverridableParam> AllProperties = PCGSettingsHelpers::GetAllOverridableParams(InStruct, Config);
761 Объявляет — TSet<FName> MatchedAttributes;
762 Объявляет — TMap<FName, TArray<FString>> Ambiguities;
764 Перебор — for (FPCGSettingsOverridableParam& OverridableProperty : AllProperties)
766   Объявляет — const FProperty* CurrProperty = !OverridableProperty.Properties.IsEmpty() ? OverridableProperty.Properties.Last() : nullptr;
768   Если (!CurrProperty || !PCGAttributeAccessorHelpers::IsPropertyAccessorSupported(CurrProperty))
770     Переходит к следующей итерации — continue;
773   Объявляет — FString PropertyPath = OverridableProperty.GetPropertyPath();
774   Объявляет — const FName SimplePropertyName = OverridableProperty.PropertiesNames.Last();
777   Объявляет — TArray<FName, TInlineAllocator<2>> TentativePropertyNames = {*PropertyPath};
778   Вызывает TentativePropertyNames.AddUnique(SimplePropertyName)
780   Объявляет — TUniquePtr<const IPCGAttributeAccessor> Accessor;
781   Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys> Keys;
782   Объявляет — bool bCanBeDefaulted = true;
783   Объявляет — bool bAmbiguityDetected = false;
786   Объявляет — FName MatchedPropertyName = NAME_None;
787   Перебор — for (FName& PropertyName: TentativePropertyNames)
789     Объявляет — const TTuple<FName, bool>* It = OptionalNameMapping ? OptionalNameMapping->Find(PropertyName) : nullptr;
790     Объявляет — const bool bHasNameMapping = It != nullptr;
791     Если (bHasNameMapping)
793       Записывает в PropertyName значение It->Get<0>()
794       Записывает в bCanBeDefaulted значение It->Get<1>()
797     Объявляет — FPCGAttributePropertySelector Selector = FPCGAttributePropertySelector::CreateAttributeSelector(PropertyName);
798     Записывает в Accessor значение PCGAttributeAccessorHelpers::CreateConstAccessor(InParamData, Selector)
799     Записывает в Keys значение PCGAttributeAccessorHelpers::CreateConstKeys(InParamData, Selector)
801     Если (Accessor && Keys)
807       Если (OverridableProperty.bHasNameClash && !bHasNameMapping && PropertyName != PropertyPath)
809         Вызывает Ambiguities.FindOrAdd(SimplePropertyName).Add(PropertyPath)
810         Записывает в bAmbiguityDetected значение true
813       Записывает в MatchedPropertyName значение PropertyName
814       Выходит из ближайшего цикла или switch — break;
818   Если (bAmbiguityDetected)
820     Переходит к следующей итерации — continue;
823   Если (!Accessor || !Keys)
825     Если (!bCanBeDefaulted)
827       Объявляет — TArray<FText> TentativePropertyNamesAsText;
828       Вызывает TentativePropertyNamesAsText.Reserve(TentativePropertyNames.Num())
829       Вызывает Algo::Transform(TentativePropertyNames, TentativePropertyNamesAsText, FText::FromName)
830       Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("FailToFindProperty", "Failed to find attribute in param data for overrides. Tested {0}"), FText::Join(INVTEXT(","), TentativePropertyNamesAsText)), OptionalContext)
831       Возвращает false
833     Иначе
835       Переходит к следующей итерации — continue;
839   Вызывает MatchedAttributes.Add(MatchedPropertyName)
841   Объявляет — TUniquePtr<IPCGAttributeAccessor> StructAccessor = PCGAttributeAccessorHelpers::CreatePropertyChainAccessor(MoveTemp(OverridableProperty.Properties));
842   Объявляет — FPCGAttributeAccessorKeysGenericPtrs StructKeys(InContainers);
844   Объявляет — PCGMetadataElementCommon::FCopyFromAccessorToAccessorParams Params = { .IterationCount = PCGMetadataElementCommon::FCopyFromAccessorToAccessorParams::In, .InAccessor = Accessor.Get(), .InKeys = Keys.Get(), .OutAccessor = StructAccessor.Get(), .OutKeys = &StructKeys, .Flags = EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible, };
854   Если (!PCGMetadataElementCommon::CopyFromAccessorToAccessor(Params))
856     Возвращает false
861 Перебор — for (const auto& [PropertyName, AmbiguousProperties] : Ambiguities)
863   Если (!MatchedAttributes.Contains(PropertyName))
865     Перебор — for (const FString& PropertyPath : AmbiguousProperties)
867       Вызывает PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("AmbiguityProperty", "Found attribute {0} in param data for overrides, but the property {1} need to be specified with the full path as there are multiple properties that are named {0}."), FText::FromName(PropertyName), FText::FromString(PropertyPath)), OptionalContext)
873 Возвращает true
```

<a id="sym-569194"></a>

## PCGPropertyHelpers::ExtractAttributeSetToContainers::__anon6f5b03570602

Plugins/PCG/Source/PCG/Private/Helpers/PCGPropertyHelpers.cpp, строка 753 · function

```
PCGPropertyHelpers::ExtractAttributeSetToContainers::__anon6f5b03570602(const FProperty* InProperty, int32)
```

Лямбда AST · строки 753–753

```
753 Захват лямбды — []
753 Возвращает InProperty && InProperty->HasAnyPropertyFlags(CPF_Edit)
```

<a id="sym-569195"></a>

## PCGPropertyHelpers::FindPropertyByName

Plugins/PCG/Source/PCG/Private/Helpers/PCGPropertyHelpers.cpp, строка 876 · function

```
const FProperty * PCGPropertyHelpers::FindPropertyByName(const UStruct * InStruct,const FName InName)
```

AST · строки 876–890

```
878 Если (!InStruct)
880   Возвращает nullptr
882 Иначе
882   Если (InStruct->IsA<UUserDefinedStruct>() || InStruct->IsA<UVerseClass>())
884     Возвращает FindPropertyByNameEx(InStruct, InName)
886   Иначе
888     Возвращает FindFProperty<FProperty>(InStruct, InName)
```

<a id="sym-569196"></a>

## PCGPropertyHelpers::FindPropertyByNameEx

Plugins/PCG/Source/PCG/Private/Helpers/PCGPropertyHelpers.cpp, строка 892 · function

```
const FProperty * PCGPropertyHelpers::FindPropertyByNameEx(const UStruct * InStruct,const FName InName)
```

AST · строки 892–918

```
894 Если (!InStruct)
896   Возвращает nullptr
899 Объявляет — TArray<FName, TInlineAllocator<2>> NamesToLookFor = { InName };
901 Если (!InName.IsValidXName())
903   Вызывает NamesToLookFor.Add(MakeObjectNameFromDisplayLabel(InName.ToString(), NAME_None))
906 Цикл — for (TFieldIterator<const FProperty> PropIt(InStruct, EFieldIterationFlags::IncludeSuper); PropIt; ++PropIt)
908   Объявляет — const FString PropertyNameStr = InStruct->GetAuthoredNameForField(*PropIt);
909   Объявляет — const FName PropertyName = *PropertyNameStr;
910   Если (NamesToLookFor.Contains(PropertyName) || (!PropertyName.IsValidXName() && NamesToLookFor.Contains(MakeObjectNameFromDisplayLabel(PropertyNameStr, NAME_None))))
913     Возвращает *PropIt
917 Возвращает nullptr
```

<a id="sym-569197"></a>

## PCGSettingsHelpers::DeprecationBreakOutParamsToNewPin

Plugins/PCG/Source/PCG/Private/Helpers/PCGSettingsHelpers.cpp, строка 17 · function

```
void PCGSettingsHelpers::DeprecationBreakOutParamsToNewPin(UPCGNode * InOutNode,TArray<TObjectPtr<UPCGPin>> & InputPins,TArray<TObjectPtr<UPCGPin>> & OutputPins)
```

AST · строки 17–69

```
20 Если (!InOutNode || InputPins.IsEmpty() || !InputPins[0] || InputPins[0]->Properties.AllowedTypes != EPCGDataType::Any)
22   Завершает вызов без значения
26 Если (InOutNode->GetInputPin(PCGPinConstants::DefaultParamsLabel))
28   Завершает вызов без значения
32 Если (!InOutNode->GetSettings() || InOutNode->GetSettings()->OverridableParams().IsEmpty())
34   Завершает вызов без значения
37 Объявляет — UPCGPin* InPin = InputPins[0];
40 Объявляет — UPCGPin* NewParamsPin = NewObject<UPCGPin>(InOutNode);
41 Записывает в NewParamsPin->Node значение InOutNode
42 Записывает в NewParamsPin->Properties.AllowedTypes значение EPCGDataType::Param
43 Записывает в NewParamsPin->Properties.Label значение PCGPinConstants::DefaultParamsLabel
44 Записывает в NewParamsPin->Properties.bAllowMultipleData значение true
45 Вызывает NewParamsPin->Properties.SetAllowMultipleConnections(true)
46 Вызывает InputPins.Add(NewParamsPin)
49 Объявляет — TArray<UPCGPin*> UpstreamParamPins;
50 Перебор — for (const UPCGEdge* Connection : InPin->Edges)
52   Если (Connection->InputPin && Connection->InputPin->Properties.AllowedTypes == EPCGDataType::Param)
54     Вызывает UpstreamParamPins.Add(Connection->InputPin)
59 Перебор — for (UPCGPin* Pin : UpstreamParamPins)
61   Вызывает InPin->BreakEdgeTo(Pin)
64   Если (!NewParamsPin->IsConnected())
66     Вызывает NewParamsPin->AddEdgeTo(Pin)
```

<a id="sym-569198"></a>

## PCGSettingsHelpers::GetAllOverridableParams_Internal

Plugins/PCG/Source/PCG/Private/Helpers/PCGSettingsHelpers.cpp, строка 72 · function

```
TArray<FPCGSettingsOverridableParam> PCGSettingsHelpers::GetAllOverridableParams_Internal(const UStruct * InClass,const FPCGGetAllOverridableParamsConfig & InConfig,TArray<const FProperty *,TInlineAllocator<N>> & InAlreadySeenProperties,int32 Depth)
```

Текст тела в диапазоне Ctags · строки 72–356

```
74 Строка реализации — TArray<FName> LabelCache;
76 Строка реализации — TArray<FPCGSettingsOverridableParam> Res;
78 Строка реализации — check(InClass);
80 Строка реализации — auto GatherAliases = [](const FProperty* InProperty, FPCGSettingsOverridableParam& InParam) -> void
82 Директива препроцессора — #if WITH_EDITOR
83 Условие в исходнике — if (InProperty->HasMetaData(PCGObjectMetadata::OverrideAliases))
85 Строка реализации — FPCGPropertyAliases Result;
86 Строка реализации — TArray<FString> TempStringArray;
87 Строка реализации — const FString& AliasesStr = InProperty->GetMetaData(PCGObjectMetadata::OverrideAliases);
88 Строка реализации — AliasesStr.ParseIntoArray(TempStringArray, TEXT(","));
90 Условие в исходнике — if (!TempStringArray.IsEmpty())
92 Строка реализации — Algo::Transform(TempStringArray, Result.Aliases, [](const FString& In) -> FName { return FName(In); });
94 Строка реализации — InParam.MapOfAliases.Emplace(0, std::move(Result));
97 Директива препроцессора — #endif // WITH_EDITOR
100 Строка реализации — const UStruct* StopClass = InConfig.bExcludeSuperProperties ? InClass->GetSuperStruct() : InConfig.StopClass;
101 Цикл — for (const UStruct* CurClass = InClass; CurClass != nullptr && (StopClass == nullptr || CurClass  != StopClass); CurClass = CurClass->GetSuperStruct())
103 Цикл — for (TFieldIterator<FProperty> InputIt(CurClass, EFieldIteratorFlags::ExcludeSuper, EFieldIteratorFlags::ExcludeDeprecated); InputIt; ++InputIt)
105 Строка реализации — const FProperty* Property = *InputIt;
106 Условие в исходнике — if (!Property)
108 Строка реализации — continue;
111 Строка реализации — bool bValid = true;
113 Директива препроцессора — #if WITH_EDITOR
114 Строка реализации — auto HasMetadata = [Property](const TArray<FName>& InValues, bool bIsConjunction) -> bool
116 Строка реализации — bool bFound = false;
117 Цикл — for (const FName& Metadata : InValues)
119 Условие в исходнике — if (Property->HasMetaData(Metadata) && !bIsConjunction)
121 Строка реализации — bFound = true;
122 Условие в исходнике — if (!bIsConjunction)
124 Строка реализации — break;
127 Альтернативная ветвь — else if (bIsConjunction)
129 Строка реализации — bFound = false;
130 Строка реализации — break;
134 Возвращает — return bFound;
137 Строка реализации — PRAGMA_DISABLE_DEPRECATION_WARNINGS
138 Условие в исходнике — if (!InConfig.IncludeMetadataValues.IsEmpty())
140 Строка реализации — bValid &= HasMetadata(InConfig.IncludeMetadataValues, InConfig.bIncludeMetadataIsConjunction);
143 Условие в исходнике — if (!InConfig.ExcludeMetadataValues.IsEmpty())
145 Строка реализации — bValid &= !HasMetadata(InConfig.ExcludeMetadataValues, InConfig.bExcludeMetadataIsConjunction);
147 Строка реализации — PRAGMA_ENABLE_DEPRECATION_WARNINGS
148 Директива препроцессора — #endif // WITH_EDITOR
150 Строка реализации — auto HasPropertyFlags = [Property](uint64 InFlags, bool bIsConjunction) -> bool
152 Возвращает — return bIsConjunction ? Property->HasAllPropertyFlags(InFlags) : Property->HasAnyPropertyFlags(InFlags);
155 Строка реализации — PRAGMA_DISABLE_DEPRECATION_WARNINGS
156 Условие в исходнике — if (InConfig.IncludePropertyFlags != 0)
158 Строка реализации — bValid &= HasPropertyFlags(InConfig.IncludePropertyFlags, InConfig.bIncludePropertyFlagsIsConjunction);
161 Условие в исходнике — if (InConfig.ExcludePropertyFlags != 0)
163 Строка реализации — bValid &= !HasPropertyFlags(InConfig.ExcludePropertyFlags, InConfig.bExcludePropertyFlagsIsConjunction);
165 Строка реализации — PRAGMA_ENABLE_DEPRECATION_WARNINGS
168 Условие в исходнике — if (!InConfig.bUseSeed && Property->GetOwnerClass() && Property->GetOwnerClass()->IsChildOf<UPCGSettings>())
170 Строка реализации — bValid &= (Property->GetFName() != GET_MEMBER_NAME_CHECKED(UPCGSettings, Seed));
173 Условие в исходнике — if (InConfig.ShouldKeepPropertyFunc.IsSet())
175 Строка реализации — bValid &= InConfig.ShouldKeepPropertyFunc(Property, Depth);
178 Условие в исходнике — if (!bValid)
180 Строка реализации — continue;
183 Строка реализации — auto RecursiveExtraction = [&InConfig, &Res, &LabelCache, Property, InClass, &GatherAliases, &InAlreadySeenProperties, Depth](const UStruct* NextClass, const FProperty* ContainerProperty)
186 Условие в исходнике — if (InConfig.MaxStructDepth == 0 || (ContainerProperty && InConfig.MaxContainersNum == 0))
188 Возвращает — return;
192 Строка реализации — FPCGGetAllOverridableParamsConfig RecurseConfig = InConfig;
193 Строка реализации — InAlreadySeenProperties.Add(ContainerProperty ? ContainerProperty : Property);
194 Строка реализации — RecurseConfig.bUseSeed = true;
198 Строка реализации — TArray<FString> ChildPropertiesFiltering;
199 Директива препроцессора — #if WITH_EDITOR
200 Строка реализации — PRAGMA_DISABLE_DEPRECATION_WARNINGS
201 Строка реализации — RecurseConfig.IncludeMetadataValues.Remove(PCGObjectMetadata::Overridable);
202 Строка реализации — RecurseConfig.IncludeMetadataValues.Remove(PCGObjectMetadata::OverridableCPUAndGPU);
203 Строка реализации — RecurseConfig.IncludeMetadataValues.Remove(PCGObjectMetadata::OverridableCPUAndGPUWithReadback);
204 Строка реализации — PRAGMA_ENABLE_DEPRECATION_WARNINGS
206 Условие в исходнике — if (Property->HasMetaData(PCGObjectMetadata::OverridableChildProperties))
208 Строка реализации — const FString& ChildPropertiesMetadata = Property->GetMetaData(PCGObjectMetadata::OverridableChildProperties);
209 Строка реализации — ChildPropertiesFiltering = PCGHelpers::GetStringArrayFromCommaSeparatedList(ChildPropertiesMetadata);
211 Директива препроцессора — #endif // WITH_EDITOR
213 Условие в исходнике — if (RecurseConfig.MaxStructDepth > 0)
215 Строка реализации — RecurseConfig.MaxStructDepth--;
218 Условие в исходнике — if (ContainerProperty && RecurseConfig.MaxContainersNum > 0)
220 Строка реализации — RecurseConfig.MaxContainersNum--;
223 Цикл — for (FPCGSettingsOverridableParam& ChildParam : GetAllOverridableParams_Internal(NextClass, RecurseConfig, InAlreadySeenProperties, Depth + 1))
225 Строка реализации — FName Label = ChildParam.Label;
226 Строка реализации — bool bHasNameClash = false;
227 Строка реализации — const int32 CachedLabelIndex = LabelCache.IndexOfByKey(Label);
228 Условие в исходнике — if (CachedLabelIndex != INDEX_NONE)
231 Строка реализации — Res[CachedLabelIndex].bHasNameClash = true;
232 Строка реализации — Res[CachedLabelIndex].Label = FName(Res[CachedLabelIndex].GetPropertyPath());
233 Строка реализации — bHasNameClash = true;
236 Строка реализации — LabelCache.AddUnique(Label);
239 Условие в исходнике — if (!ChildPropertiesFiltering.IsEmpty() && !ChildPropertiesFiltering.Contains(ChildParam.GetPropertyPath()))
241 Строка реализации — continue;
244 Строка реализации — FPCGSettingsOverridableParam& Param = Res.Emplace_GetRef();
245 Строка реализации — Param.PropertiesNames.Add(*Property->GetAuthoredName());
246 Строка реализации — Param.PropertiesNames.Append(std::move(ChildParam.PropertiesNames));
247 Строка реализации — Param.NumContainers = ChildParam.NumContainers;
248 Условие в исходнике — if (ContainerProperty)
250 Строка реализации — Param.NumContainers++;
251 Строка реализации — Param.Properties.Add(ContainerProperty);
254 Строка реализации — Param.Properties.Add(Property);
255 Строка реализации — Param.Properties.Append(std::move(ChildParam.Properties));
256 Строка реализации — Param.PropertyClass = InClass;
257 Директива препроцессора — #if WITH_EDITOR
258 Строка реализации — Param.UnderlyingType = ChildParam.UnderlyingType;
259 Директива препроцессора — #endif //WITH_EDITOR
261 Условие в исходнике — if (!ChildParam.bHasNameClash && !bHasNameClash)
263 Строка реализации — Param.Label = Label;
265 Альтернативная ветвь — else
267 Строка реализации — Param.Label = FName(Param.GetPropertyPath());
268 Строка реализации — Param.bHasNameClash = true;
270 Директива препроцессора — #if WITH_EDITOR
271 Строка реализации — Param.bSupportsGPU = ChildParam.bSupportsGPU;
272 Строка реализации — Param.bRequiresGPUReadback = ChildParam.bRequiresGPUReadback;
273 Строка реализации — GatherAliases(Property, Param);
275 Цикл — for (TPair<int32, FPCGPropertyAliases>& It : ChildParam.MapOfAliases)
277 Строка реализации — Param.MapOfAliases.Emplace(It.Key + 1, std::move(It.Value));
279 Директива препроцессора — #endif // WITH_EDITOR
282 Строка реализации — InAlreadySeenProperties.Pop(EAllowShrinking::No);
285 Строка реализации — const FProperty* OriginalProperty = Property;
286 Строка реализации — const FProperty* ContainerProperty = nullptr;
287 Условие в исходнике — if (InConfig.bExtractArrays)
289 Условие в исходнике — if (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
291 Строка реализации — ContainerProperty = ArrayProperty;
292 Строка реализации — Property = ArrayProperty->Inner;
303 Строка реализации — const bool bCanRecurse = InConfig.MaxStructDepth != 0 && (!ContainerProperty || InConfig.MaxContainersNum != 0);
304 Строка реализации — const bool bIsPropertySupportedByOldAccessors = PCGAttributeAccessorHelpers::IsPropertyAccessorSupported(Property);
305 Строка реализации — const bool bIsPropertySupportedByNewAccessors = PCGAttributeAccessorHelpers::IsPropertyAccessorSupported(Property, /*bUseGenericAccessors=*/true);
306 Строка реализации — const bool bShouldExtractObject = Property->IsA<FObjectProperty>() && !InAlreadySeenProperties.Contains(OriginalProperty) && (InConfig.bExtractObjects || Property->HasAllPropertyFlags(CPF_InstancedReference));
308 Условие в исходнике — if (bShouldExtractObject)
310 Строка реализации — RecursiveExtraction(CastFieldChecked<FObjectProperty>(Property)->PropertyClass, ContainerProperty);
312 Альтернативная ветвь — else if (bIsPropertySupportedByOldAccessors || (!bCanRecurse && bIsPropertySupportedByNewAccessors && !InConfig.bDiscardLeafStructProperty))
314 Строка реализации — FName Label = NAME_None;
315 Строка реализации — bool bHasNameClash = false;
317 Строка реализации — Label = *Property->GetAuthoredName();
318 Строка реализации — const int32 CachedLabelIndex = LabelCache.IndexOfByKey(Label);
319 Условие в исходнике — if (CachedLabelIndex != INDEX_NONE)
322 Строка реализации — Res[CachedLabelIndex].bHasNameClash = true;
323 Строка реализации — Res[CachedLabelIndex].Label = FName(Res[CachedLabelIndex].GetPropertyPath());
324 Строка реализации — bHasNameClash = true;
327 Строка реализации — LabelCache.AddUnique(Label);
329 Строка реализации — FPCGSettingsOverridableParam& Param = Res.Emplace_GetRef();
330 Строка реализации — Param.PropertiesNames.Add(*Property->GetAuthoredName());
331 Условие в исходнике — if (ContainerProperty)
333 Строка реализации — Param.Properties.Add(ContainerProperty);
334 Строка реализации — Param.NumContainers = 1;
337 Строка реализации — Param.Properties.Add(Property);
338 Строка реализации — Param.PropertyClass = InClass;
339 Строка реализации — Param.bHasNameClash = bHasNameClash;
340 Строка реализации — Param.Label = bHasNameClash ? FName(Param.GetPropertyPath()) : Label;
341 Директива препроцессора — #if WITH_EDITOR
342 Строка реализации — Param.bSupportsGPU = OriginalProperty->HasMetaData(PCGObjectMetadata::OverridableCPUAndGPU) || Property->HasMetaData(PCGObjectMetadata::OverridableCPUAndGPUWithReadback);
343 Строка реализации — Param.bRequiresGPUReadback = OriginalProperty->HasMetaData(PCGObjectMetadata::OverridableCPUAndGPUWithReadback);
344 Строка реализации — GatherAliases(OriginalProperty, Param);
345 Строка реализации — Param.UnderlyingType = PCGAttributeAccessorHelpers::GetMetadataTypeForProperty(Property);
346 Директива препроцессора — #endif // WITH_EDITOR
348 Альтернативная ветвь — else if (const FStructProperty* StructProperty = CastField<FStructProperty>(Property); StructProperty && bCanRecurse)
350 Строка реализации — RecursiveExtraction(StructProperty->Struct, ContainerProperty);
355 Возвращает — return Res;
```

<a id="sym-569199"></a>

## PCGSettingsHelpers::GetAllOverridableParams_Internal::__anonec75a0a30102

Plugins/PCG/Source/PCG/Private/Helpers/PCGSettingsHelpers.cpp, строка 81 · function

```
void PCGSettingsHelpers::GetAllOverridableParams_Internal::__anonec75a0a30102(const FProperty* InProperty, FPCGSettingsOverridableParam& InParam)
```

Лямбда AST · строки 81–98

```
80 Захват лямбды — []
82 Ветка препроцессора — #if WITH_EDITOR
83   Если (InProperty->HasMetaData(PCGObjectMetadata::OverrideAliases))
85     Объявляет — FPCGPropertyAliases Result;
86     Объявляет — TArray<FString> TempStringArray;
87     Объявляет — const FString& AliasesStr = InProperty->GetMetaData(PCGObjectMetadata::OverrideAliases);
88     Вызывает AliasesStr.ParseIntoArray(TempStringArray, TEXT(","))
90     Если (!TempStringArray.IsEmpty())
92       Вызывает Algo::Transform(TempStringArray, Result.Aliases, [](const FString& In) -> FName { return FName(In); })
94       Вызывает InParam.MapOfAliases.Emplace(0, std::move(Result))
```

<a id="sym-569200"></a>

## PCGSettingsHelpers::GetAllOverridableParams_Internal::__anonec75a0a30102::__anonec75a0a30202

Plugins/PCG/Source/PCG/Private/Helpers/PCGSettingsHelpers.cpp, строка 92 · function

```
FName PCGSettingsHelpers::GetAllOverridableParams_Internal::__anonec75a0a30102::__anonec75a0a30202(const FString& In)
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — []
92 Возвращает FName(In)
```

<a id="sym-569201"></a>

## PCGSettingsHelpers::GetAllOverridableParams_Internal::__anonec75a0a30302

Plugins/PCG/Source/PCG/Private/Helpers/PCGSettingsHelpers.cpp, строка 115 · function

```
bool PCGSettingsHelpers::GetAllOverridableParams_Internal::__anonec75a0a30302(const TArray<FName>& InValues, bool bIsConjunction)
```

Лямбда AST · строки 115–135

```
114 Захват лямбды — [Property]
116 Объявляет — bool bFound = false;
117 Перебор — for (const FName& Metadata : InValues)
119   Если (Property->HasMetaData(Metadata) && !bIsConjunction)
121     Записывает в bFound значение true
122     Если (!bIsConjunction)
124       Выходит из ближайшего цикла или switch — break;
127   Иначе
127     Если (bIsConjunction)
129       Записывает в bFound значение false
130       Выходит из ближайшего цикла или switch — break;
134 Возвращает bFound
```

<a id="sym-569202"></a>

## PCGSettingsHelpers::GetAllOverridableParams_Internal::__anonec75a0a30402

Plugins/PCG/Source/PCG/Private/Helpers/PCGSettingsHelpers.cpp, строка 151 · function

```
bool PCGSettingsHelpers::GetAllOverridableParams_Internal::__anonec75a0a30402(uint64 InFlags, bool bIsConjunction)
```

Лямбда AST · строки 151–153

```
150 Захват лямбды — [Property]
152 Возвращает bIsConjunction ? Property->HasAllPropertyFlags(InFlags) : Property->HasAnyPropertyFlags(InFlags)
```

<a id="sym-569203"></a>

## PCGSettingsHelpers::GetAllOverridableParams_Internal::__anonec75a0a30502

Plugins/PCG/Source/PCG/Private/Helpers/PCGSettingsHelpers.cpp, строка 184 · function

```
PCGSettingsHelpers::GetAllOverridableParams_Internal::__anonec75a0a30502(const UStruct* NextClass, const FProperty* ContainerProperty)
```

Лямбда AST с фрагментами · строки 184–283

```
183 Захват лямбды — [&InConfig, &Res, &LabelCache, Property, InClass, &GatherAliases, &InAlreadySeenProperties, Depth]
186 Если (InConfig.MaxStructDepth == 0 || (ContainerProperty && InConfig.MaxContainersNum == 0))
188   Завершает вызов без значения
192 Объявляет — FPCGGetAllOverridableParamsConfig RecurseConfig = InConfig;
193 Вызывает InAlreadySeenProperties.Add(ContainerProperty ? ContainerProperty : Property)
194 Записывает в RecurseConfig.bUseSeed значение true
198 Объявляет — TArray<FString> ChildPropertiesFiltering;
199 Ветка препроцессора — #if WITH_EDITOR
200   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS RecurseConfig.IncludeMetadataValues.Remove(PCGObjectMetadata::Overridable);
202   Вызывает RecurseConfig.IncludeMetadataValues.Remove(PCGObjectMetadata::OverridableCPUAndGPU)
203   Вызывает RecurseConfig.IncludeMetadataValues.Remove(PCGObjectMetadata::OverridableCPUAndGPUWithReadback)
204   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (Property->HasMetaData(PCGObjectMetadata::OverridableChildProperties))
208   Объявляет — const FString& ChildPropertiesMetadata = Property->GetMetaData(PCGObjectMetadata::OverridableChildProperties);
209   Записывает в ChildPropertiesFiltering значение PCGHelpers::GetStringArrayFromCommaSeparatedList(ChildPropertiesMetadata)
213 Если (RecurseConfig.MaxStructDepth > 0)
215   Операция — RecurseConfig.MaxStructDepth--
218 Если (ContainerProperty && RecurseConfig.MaxContainersNum > 0)
220   Операция — RecurseConfig.MaxContainersNum--
223 Перебор — for (FPCGSettingsOverridableParam& ChildParam : GetAllOverridableParams_Internal(NextClass, RecurseConfig, InAlreadySeenProperties, Depth + 1))
225   Объявляет — FName Label = ChildParam.Label;
226   Объявляет — bool bHasNameClash = false;
227   Объявляет — const int32 CachedLabelIndex = LabelCache.IndexOfByKey(Label);
228   Если (CachedLabelIndex != INDEX_NONE)
231     Записывает в Res[CachedLabelIndex].bHasNameClash значение true
232     Записывает в Res[CachedLabelIndex].Label значение FName(Res[CachedLabelIndex].GetPropertyPath())
233     Записывает в bHasNameClash значение true
236   Вызывает LabelCache.AddUnique(Label)
239   Если (!ChildPropertiesFiltering.IsEmpty() && !ChildPropertiesFiltering.Contains(ChildParam.GetPropertyPath()))
241     Переходит к следующей итерации — continue;
244   Объявляет — FPCGSettingsOverridableParam& Param = Res.Emplace_GetRef();
245   Вызывает Param.PropertiesNames.Add(*Property->GetAuthoredName())
246   Вызывает Param.PropertiesNames.Append(std::move(ChildParam.PropertiesNames))
247   Записывает в Param.NumContainers значение ChildParam.NumContainers
248   Если (ContainerProperty)
250     Операция — Param.NumContainers++
251     Вызывает Param.Properties.Add(ContainerProperty)
254   Вызывает Param.Properties.Add(Property)
255   Вызывает Param.Properties.Append(std::move(ChildParam.Properties))
256   Записывает в Param.PropertyClass значение InClass
257   Ветка препроцессора — #if WITH_EDITOR
258     Записывает в Param.UnderlyingType значение ChildParam.UnderlyingType
261   Если (!ChildParam.bHasNameClash && !bHasNameClash)
263     Записывает в Param.Label значение Label
265   Иначе
267     Записывает в Param.Label значение FName(Param.GetPropertyPath())
268     Записывает в Param.bHasNameClash значение true
270   Ветка препроцессора — #if WITH_EDITOR
271     Записывает в Param.bSupportsGPU значение ChildParam.bSupportsGPU
272     Записывает в Param.bRequiresGPUReadback значение ChildParam.bRequiresGPUReadback
273     Вызывает GatherAliases(Property, Param)
275     Перебор — for (TPair<int32, FPCGPropertyAliases>& It : ChildParam.MapOfAliases)
277       Вызывает Param.MapOfAliases.Emplace(It.Key + 1, std::move(It.Value))
282 Вызывает InAlreadySeenProperties.Pop(EAllowShrinking::No)
```

<a id="sym-569204"></a>

## PCGSettingsHelpers::GetAllOverridableParams

Plugins/PCG/Source/PCG/Private/Helpers/PCGSettingsHelpers.cpp, строка 358 · function

```
TArray<FPCGSettingsOverridableParam> PCGSettingsHelpers::GetAllOverridableParams(const UStruct * InClass,const FPCGGetAllOverridableParamsConfig & InConfig)
```

AST · строки 358–365

```
360 Объявляет — constexpr uint32 InlineAllocator = 16;
362 Объявляет — TArray<const FProperty*, TInlineAllocator<InlineAllocator>> AlreadySeenProperties;
364 Возвращает GetAllOverridableParams_Internal(InClass, InConfig, AlreadySeenProperties, 0)
```

<a id="sym-569205"></a>

## PCGSettingsHelpers::FPinTypeScopeHelper::FPinTypeScopeHelper

Plugins/PCG/Source/PCG/Private/Helpers/PCGSettingsHelpers.cpp, строка 371 · function

```
PCGSettingsHelpers::FPinTypeScopeHelper::FPinTypeScopeHelper()
```

AST · строки 371–378

```
373 Если (!bVisitedPinsMapExists)
375   Записывает в bClearMapOnDestruction значение true
376   Записывает в bVisitedPinsMapExists значение true
```

<a id="sym-569206"></a>

## PCGSettingsHelpers::FPinTypeScopeHelper::~FPinTypeScopeHelper

Plugins/PCG/Source/PCG/Private/Helpers/PCGSettingsHelpers.cpp, строка 380 · function

```
PCGSettingsHelpers::FPinTypeScopeHelper::~FPinTypeScopeHelper()
```

AST · строки 380–387

```
382 Если (bClearMapOnDestruction)
384   Вызывает VisitedPinsMap.Empty()
385   Записывает в bVisitedPinsMapExists значение false
```

<a id="sym-569207"></a>

## PCGSettingsHelpers::FPinTypeScopeHelper::GetCurrentPinType

Plugins/PCG/Source/PCG/Private/Helpers/PCGSettingsHelpers.cpp, строка 389 · function

```
EPCGDataType PCGSettingsHelpers::FPinTypeScopeHelper::GetCurrentPinType(const UPCGPin * InPin) const
```

AST с фрагментами · строки 389–394

```
391 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GetCurrentPinTypeID(InPin);
393 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-569208"></a>

## PCGSettingsHelpers::FPinTypeScopeHelper::GetCurrentPinTypeID

Plugins/PCG/Source/PCG/Private/Helpers/PCGSettingsHelpers.cpp, строка 396 · function

```
FPCGDataTypeIdentifier PCGSettingsHelpers::FPinTypeScopeHelper::GetCurrentPinTypeID(const UPCGPin * InPin) const
```

AST · строки 396–419

```
399 Вызывает ensure(bVisitedPinsMapExists)
400 Если (FPCGDataTypeIdentifier* ExistingResult = bVisitedPinsMapExists ? VisitedPinsMap.Find(InPin) : nullptr)
402   Возвращает *ExistingResult
404 Иначе
404   Если (InPin)
406     Объявляет — FPCGDataTypeIdentifier PinResult = InPin->GetCurrentTypesID();
408     Если (bVisitedPinsMapExists)
410       Вызывает VisitedPinsMap.Add(InPin, PinResult)
413     Возвращает PinResult
415   Иначе
417     Возвращает {}
```

<a id="sym-569209"></a>

## UPCGSettingsHelpers::GetCommonlyUsedProperties

Plugins/PCG/Source/PCG/Private/Helpers/PCGSettingsHelpers.cpp, строка 422 · function

```
TArray<FPCGSettingsPropertyDefinition> UPCGSettingsHelpers::GetCommonlyUsedProperties(TSubclassOf<UPCGSettings> InSettingsClass)
```

Границы Ctags · строки 422–450

```
424 Объявляет — using namespace PCGSettingsHelpers;
426 Объявляет — FPCGGetAllOverridableParamsConfig Config;
427 Записывает в Config.ShouldKeepPropertyFunc значение [](const FProperty* InProperty, int32) -> bool { return InProperty && InProperty->HasAnyPropertyFlags(CPF_Edit) && !InProperty->HasAnyPropertyFlags(CPF_AdvancedDisplay); }
428 Записывает в Config.StopClass значение UPCGSettings::StaticClass()
430 Объявляет — TArray<FPCGSettingsPropertyDefinition> Properties;
431 Перебор — for (const FPCGSettingsOverridableParam& Param : GetAllOverridableParams(InSettingsClass, Config))
433   Объявляет — const FProperty* Property = Param.Properties.IsEmpty() ? nullptr : Param.Properties[0];
434   Если (Property)
436     Объявляет — FString Tooltip;
437     Ветка препроцессора — #if WITH_EDITOR
438       Записывает в Tooltip значение Property->GetToolTipText().ToString()
441     Вызывает Properties.Add(FPCGSettingsPropertyDefinition{ Param.Label.ToString() , Param.GetPropertyPath(), Tooltip, Property->GetCPPType() })
449 Возвращает Properties
```

<a id="sym-569210"></a>

## UPCGSettingsHelpers::GetCommonlyUsedProperties::__anonec75a0a30602

Plugins/PCG/Source/PCG/Private/Helpers/PCGSettingsHelpers.cpp, строка 427 · function

```
bool UPCGSettingsHelpers::GetCommonlyUsedProperties::__anonec75a0a30602(const FProperty* InProperty, int32)
```

Лямбда AST · строки 427–427

```
427 Захват лямбды — []
427 Возвращает InProperty && InProperty->HasAnyPropertyFlags(CPF_Edit) && !InProperty->HasAnyPropertyFlags(CPF_AdvancedDisplay)
```

<a id="sym-569211"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::CreateAndInitialize

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 36 · prototype

```
FCollapsingInformation PCGSubgraphHelpersExtra::FCollapsingInformation::CreateAndInitialize(const TArray<UPCGNode * > & InNodesToCollapse,const FInstancedPropertyBag & InGraphParameters,UPCGGraph * InOriginalGraph,TSubclassOf<UPCGBaseSubgraphSettings> InSubgraphSettingsClass)
```

[Разбор связанной реализации](symbols-0570.md#sym-569230)

Комментарий исходника

```
First pass on the nodes to collapse, gathering information about special nodes like Graph Parameters.
```

<a id="sym-569212"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::ValidateCollapseIsNotIntroducingCycle

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 37 · prototype

```
bool PCGSubgraphHelpersExtra::FCollapsingInformation::ValidateCollapseIsNotIntroducingCycle()
```

[Разбор связанной реализации](symbols-0570.md#sym-569249)

<a id="sym-569213"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::SetNewGraphAndUpdatePositions

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 39 · prototype

```
void PCGSubgraphHelpersExtra::FCollapsingInformation::SetNewGraphAndUpdatePositions(UPCGGraph * NewGraph)
```

[Разбор связанной реализации](symbols-0570.md#sym-569231)

<a id="sym-569214"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::CopyAndRemapEmbeddedSubgraphs

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 41 · prototype

```
void PCGSubgraphHelpersExtra::FCollapsingInformation::CopyAndRemapEmbeddedSubgraphs()
```

[Разбор связанной реализации](symbols-0570.md#sym-569234)

<a id="sym-569215"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::AddDiscoveredGraphParameters

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 42 · prototype

```
void PCGSubgraphHelpersExtra::FCollapsingInformation::AddDiscoveredGraphParameters()
```

[Разбор связанной реализации](symbols-0570.md#sym-569232)

<a id="sym-569216"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::CopyNodes

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 43 · prototype

```
void PCGSubgraphHelpersExtra::FCollapsingInformation::CopyNodes(const TArray<UObject * > & ExtraNodesToCollapse)
```

[Разбор связанной реализации](symbols-0570.md#sym-569235)

<a id="sym-569217"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::DeleteNodes

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 44 · prototype

```
void PCGSubgraphHelpersExtra::FCollapsingInformation::DeleteNodes(const TArray<UObject * > & ExtraNodesToCollapse)
```

[Разбор связанной реализации](symbols-0570.md#sym-569236)

<a id="sym-569218"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::CreateSubgraphNodeAndConnectRemainingPins

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 45 · prototype

```
void PCGSubgraphHelpersExtra::FCollapsingInformation::CreateSubgraphNodeAndConnectRemainingPins()
```

[Разбор связанной реализации](symbols-0570.md#sym-569239)

<a id="sym-569219"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::ReconnectAllNodes

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 51 · prototype

```
void PCGSubgraphHelpersExtra::FCollapsingInformation::ReconnectAllNodes()
```

[Разбор связанной реализации](symbols-0570.md#sym-569240)

Комментарий исходника

```
Go through all the collapsed nodes and reconnect all of them according to the original connections.
Will also handle any special cases (named reroutes, graph parameters, ...)
```

<a id="sym-569220"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::CleanUpOriginalEdges

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 54 · prototype

```
void PCGSubgraphHelpersExtra::FCollapsingInformation::CleanUpOriginalEdges()
```

[Разбор связанной реализации](symbols-0570.md#sym-569241)

Комментарий исходника

```
After reconnection, clean up edges that needs to be cleaned up
```

<a id="sym-569221"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::HasEnoughValidNodes

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 56 · function

```
bool PCGSubgraphHelpersExtra::FCollapsingInformation::HasEnoughValidNodes()
```

AST · строки 56–56

```
56 Возвращает ValidNodesToCollapse.Num() > 1
```

<a id="sym-569222"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::FCollapsingInformation

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 60 · prototype

```
PCGSubgraphHelpersExtra::FCollapsingInformation::FCollapsingInformation()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-569223"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::ConnectPinsBetweenSubgraphBoundaries

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 93 · prototype

```
bool PCGSubgraphHelpersExtra::FCollapsingInformation::ConnectPinsBetweenSubgraphBoundaries(UPCGPin * OriginalPin,UPCGPin * NewInsidePin,UPCGPin * OutsidePin,bool bIsSubgraphInputBoundary)
```

[Разбор связанной реализации](symbols-0570.md#sym-569244)

Комментарий исходника

```
Connect two pins that cross the subgraph boundaries. The Inside Pin is the pin that is inside the subgraph (NewGraph) and outside pin the pin in the main graph.
bIsSubgraphInputBoundary is set if it is the input boundary that is crossed. Otherwise, it is the output boundary.
Returns true if a new custom pin was added, false otherwise.
```

<a id="sym-569224"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::CreateNewCustomPin

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 101 · prototype

```
FName PCGSubgraphHelpersExtra::FCollapsingInformation::CreateNewCustomPin(UPCGGraph * InGraph,const UPCGPin * InPinToClone,bool bIsInput)
```

[Разбор связанной реализации](symbols-0570.md#sym-569242)

Комментарий исходника

```
Function that will create a new pin in the input / output node of the subgraph, with a unique name that will
be the related to the pin passed as argument. It will be formatted like this:
"{OptionalNodeName} {PinName} {OptionalIndex}"
OptionalNodeName and OptionalIndex are added if there are any name clash.
```

<a id="sym-569225"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::ReconnectNode

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 103 · prototype

```
void PCGSubgraphHelpersExtra::FCollapsingInformation::ReconnectNode(UPCGNode * NewNode,UPCGPin * OriginalPin)
```

[Разбор связанной реализации](symbols-0570.md#sym-569243)

<a id="sym-569226"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::ConnectGraphParameterGetterToSubgraphInput

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 119 · prototype

```
bool PCGSubgraphHelpersExtra::FCollapsingInformation::ConnectGraphParameterGetterToSubgraphInput(const UPCGUserParameterGetSettings * InSettings,UPCGNode * InNode)
```

[Разбор связанной реализации](symbols-0570.md#sym-569245)

Комментарий исходника

```
If a graph parameter getter is collapse, this will connect the original getter to the override pin on the subgraph node (it's not a real connect, just adding to OutsideSubgraphPinToSubgraphPinLabelMapping, for placeholder).
returns true if it is the first time we see that graph parameter.
```

<a id="sym-569227"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::HandleExternalGraphParameterGetter

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 125 · prototype

```
void PCGSubgraphHelpersExtra::FCollapsingInformation::HandleExternalGraphParameterGetter(UPCGPin * OriginalInsidePin,UPCGPin * NewInsidePin,UPCGPin * OutsidePin)
```

[Разбор связанной реализации](symbols-0570.md#sym-569246)

Комментарий исходника

```
Special handling if a graph parameter getter is outside the subgraph. If the graph parameter is part of the subgraph, we will use the getter inside the subgraph for the same parameter.
Otherwise, it is a normal boundary cross.
```

<a id="sym-569228"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::HandleReconnectNamedRerouteDeclaration

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 131 · prototype

```
void PCGSubgraphHelpersExtra::FCollapsingInformation::HandleReconnectNamedRerouteDeclaration(UPCGNode * OriginalNode,const UPCGNamedRerouteDeclarationSettings * OriginalSettings)
```

[Разбор связанной реализации](symbols-0570.md#sym-569247)

<a id="sym-569229"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::HandleReconnectNamedRerouteUsage

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 132 · prototype

```
void PCGSubgraphHelpersExtra::FCollapsingInformation::HandleReconnectNamedRerouteUsage(UPCGNode * OriginalNode,const UPCGNamedRerouteUsageSettings * OriginalSettings)
```

[Разбор связанной реализации](symbols-0570.md#sym-569248)

<a id="sym-569230"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::CreateAndInitialize

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 138 · function

```
FCollapsingInformation PCGSubgraphHelpersExtra::FCollapsingInformation::CreateAndInitialize(const TArray<UPCGNode * > & InNodesToCollapse,const FInstancedPropertyBag & InGraphParameters,UPCGGraph * InOriginalGraph,TSubclassOf<UPCGBaseSubgraphSettings> InSubgraphSettingsClass)
```

AST · строки 138–210

```
140 Вызывает check(InOriginalGraph)
142 Объявляет — FCollapsingInformation CollapseInfo{};
143 Записывает в CollapseInfo.GraphParameters значение &InGraphParameters
144 Записывает в CollapseInfo.OriginalGraph значение InOriginalGraph
146 Если (InSubgraphSettingsClass)
148   Записывает в CollapseInfo.SubgraphSettingsClass значение InSubgraphSettingsClass
151 Перебор — for (UPCGNode* PCGNode : InNodesToCollapse)
153   Вызывает check(PCGNode)
155   Объявляет — const UPCGSettings* NodeSettings = PCGNode->GetSettings();
158   Если (!NodeSettings || NodeSettings->IsA<UPCGGraphInputOutputSettings>())
160     Переходит к следующей итерации — continue;
163   Объявляет — bool bShouldRemove = true;
165   Если (const UPCGUserParameterGetSettings* GetSettings = Cast<UPCGUserParameterGetSettings>(NodeSettings))
167     Записывает в bShouldRemove значение false
170     Объявляет — const bool bAlreadyDiscovered = !CollapseInfo.ConnectGraphParameterGetterToSubgraphInput(GetSettings, PCGNode);
171     Если (bAlreadyDiscovered)
173       Вызывает CollapseInfo.SuperfluousNodes.Add(PCGNode)
177   Если (const UPCGBaseSubgraphSettings* SubgraphSettings = Cast<UPCGBaseSubgraphSettings>(NodeSettings))
179     Если (SubgraphSettings->GetSubgraph() && SubgraphSettings->GetSubgraph()->IsEmbeddedSubgraph())
181       Вызывает CollapseInfo.EmbeddedSubgraphNodes.Add(PCGNode)
185   Вызывает CollapseInfo.ValidNodesToCollapse.Add(PCGNode)
187   Ветка препроцессора — #if WITH_EDITOR
189     Обновляет CollapseInfo.AveragePosition.X операцией += с PCGNode->PositionX
190     Обновляет CollapseInfo.AveragePosition.Y операцией += с PCGNode->PositionY
191     Записывает в CollapseInfo.MinX значение FMath::Min(CollapseInfo.MinX, PCGNode->PositionX)
192     Записывает в CollapseInfo.MaxX значение FMath::Max(CollapseInfo.MaxX, PCGNode->PositionY)
195   Если (bShouldRemove)
197     Вызывает CollapseInfo.NodesToRemove.Add(PCGNode)
201 Ветка препроцессора — #if WITH_EDITOR
202   Если (CollapseInfo.ValidNodesToCollapse.Num() > 1)
205     Обновляет CollapseInfo.AveragePosition операцией /= с CollapseInfo.ValidNodesToCollapse.Num()
209 Возвращает CollapseInfo
```

<a id="sym-569231"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::SetNewGraphAndUpdatePositions

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 212 · function

```
void PCGSubgraphHelpersExtra::FCollapsingInformation::SetNewGraphAndUpdatePositions(UPCGGraph * InNewGraph)
```

AST · строки 212–225

```
214 Вызывает check(InNewGraph)
215 Записывает в NewGraph значение InNewGraph
217 Ветка препроцессора — #if WITH_EDITOR
219   Объявляет — constexpr int32 Padding = 300;
220   Записывает в NewGraph->GetInputNode()->PositionX значение MinX - Padding
221   Записывает в NewGraph->GetInputNode()->PositionY значение AveragePosition.Y
222   Записывает в NewGraph->GetOutputNode()->PositionX значение MaxX + Padding
223   Записывает в NewGraph->GetOutputNode()->PositionY значение AveragePosition.Y
```

<a id="sym-569232"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::AddDiscoveredGraphParameters

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 227 · function

```
void PCGSubgraphHelpersExtra::FCollapsingInformation::AddDiscoveredGraphParameters()
```

AST · строки 227–233

```
229 Вызывает check(OriginalGraph && NewGraph)
230 Объявляет — TArray<FPropertyBagPropertyDesc> GraphParametersUsed;
231 Вызывает Algo::Transform(GraphParametersDescToNodeGetters, GraphParametersUsed, [](const auto& It) { check(It.Key); return *It.Key; })
232 Вызывает NewGraph->AddUserParameters(GraphParametersUsed, OriginalGraph)
```

<a id="sym-569233"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::AddDiscoveredGraphParameters::__anon46f5332e0102

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 231 · function

```
PCGSubgraphHelpersExtra::FCollapsingInformation::AddDiscoveredGraphParameters::__anon46f5332e0102(const auto& It)
```

Лямбда AST · строки 231–231

```
231 Захват лямбды — []
231 Вызывает check(It.Key)
231 Возвращает *It.Key
```

<a id="sym-569234"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::CopyAndRemapEmbeddedSubgraphs

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 235 · function

```
void PCGSubgraphHelpersExtra::FCollapsingInformation::CopyAndRemapEmbeddedSubgraphs()
```

AST · строки 235–268

```
237 Вызывает check(OriginalGraph && NewGraph)
240 Если (NewGraph->GetEmbeddedParentGraph() == OriginalGraph)
242   Завершает вызов без значения
245 Объявляет — TArray<UPCGGraph*> EmbeddedSubgraphsToCopy;
246 Перебор — for (UPCGNode* EmbeddedSubgraphNode : EmbeddedSubgraphNodes)
248   Объявляет — UPCGBaseSubgraphSettings* SubgraphSettings = CastChecked<UPCGBaseSubgraphSettings>(EmbeddedSubgraphNode->GetSettings());
249   Объявляет — UPCGGraph* EmbeddedSubgraph = SubgraphSettings->GetSubgraph();
250   Вызывает check(EmbeddedSubgraph && EmbeddedSubgraph->IsEmbeddedSubgraph())
251   Вызывает EmbeddedSubgraphsToCopy.AddUnique(EmbeddedSubgraph)
254 Вызывает DuplicatedEmbeddedSubgraphs.Empty()
255 Вызывает NewGraph->DuplicateEmbeddedSubgraphs(EmbeddedSubgraphsToCopy, DuplicatedEmbeddedSubgraphs)
257 Перебор — for (UPCGNode* EmbeddedSubgraphNode : EmbeddedSubgraphNodes)
259   Вызывает check(OriginalToNewNodesMapping.Contains(EmbeddedSubgraphNode))
260   Объявляет — UPCGNode* NewEmbeddedSubgraphNode = OriginalToNewNodesMapping[EmbeddedSubgraphNode];
261   Вызывает check(NewEmbeddedSubgraphNode)
263   Объявляет — UPCGBaseSubgraphSettings* SubgraphSettings = CastChecked<UPCGBaseSubgraphSettings>(NewEmbeddedSubgraphNode->GetSettings());
264   Объявляет — UPCGGraph* DuplicatedEmbeddedSubgraph = DuplicatedEmbeddedSubgraphs.FindChecked(SubgraphSettings->GetSubgraph());
266   Вызывает SubgraphSettings->SetSubgraph(DuplicatedEmbeddedSubgraph)
```

<a id="sym-569235"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::CopyNodes

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 270 · function

```
void PCGSubgraphHelpersExtra::FCollapsingInformation::CopyNodes(const TArray<UObject * > & ExtraNodesToCollapse)
```

AST · строки 270–306

```
272 Вызывает check(NewGraph)
273 Перебор — for (UPCGNode* PCGNode : ValidNodesToCollapse)
275   Вызывает check(PCGNode)
278   Объявляет — UPCGNode* NewNode = NewGraph->ReconstructNewNode(PCGNode);
279   Вызывает check(NewNode)
281   Записывает в NewNode->NodeTitle значение PCGNode->NodeTitle
282   Вызывает OriginalToNewNodesMapping.Emplace(PCGNode, NewNode)
285 Ветка препроцессора — #if WITH_EDITOR
287   Объявляет — TArray<TObjectPtr<const UObject>> NewExtraGraphNodes;
288   Объявляет — TArray<FPCGGraphCommentNodeData> NewCommentNodes;
290   Перебор — for (const UObject* ExtraNode : ExtraNodesToCollapse)
293     Если (const UEdGraphNode_Comment* CommentNode = Cast<const UEdGraphNode_Comment>(ExtraNode))
295       Вызывает NewCommentNodes.Emplace_GetRef().InitializeFromCommentNode(*CommentNode)
297     Иначе
299       Вызывает NewExtraGraphNodes.Add(DuplicateObject(ExtraNode, NewGraph))
303   Вызывает NewGraph->SetExtraEditorNodes(NewExtraGraphNodes)
304   Вызывает NewGraph->SetCommentNodes(std::move(NewCommentNodes))
```

<a id="sym-569236"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::DeleteNodes

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 308 · function

```
void PCGSubgraphHelpersExtra::FCollapsingInformation::DeleteNodes(const TArray<UObject * > & ExtraNodesToCollapse)
```

AST · строки 308–348

```
310 Вызывает check(OriginalGraph)
313 Вызывает OriginalGraph->RemoveNodes(NodesToRemove)
315 Ветка препроцессора — #if WITH_EDITOR
316   Перебор — for (const UObject* ExtraNode : ExtraNodesToCollapse)
319     Если (const UEdGraphNode_Comment* CommentNode = Cast<const UEdGraphNode_Comment>(ExtraNode))
321       Вызывает OriginalGraph->RemoveCommentNode(CommentNode->NodeGuid)
323     Иначе
325       Вызывает OriginalGraph->RemoveExtraEditorNode(ExtraNode)
331 Объявляет — TArray<UPCGNode*> SuperfluousNodesToRemove;
332 Вызывает SuperfluousNodesToRemove.Reserve(SuperfluousNodes.Num())
333 Перебор — for (UPCGNode* SuperfluousNode : SuperfluousNodes)
335   Вызывает check(SuperfluousNode)
337   Объявляет — bool bHasAnyEdges = Algo::AnyOf(SuperfluousNode->GetInputPins(), [](const UPCGPin* InPin) { return InPin && InPin->EdgeCount() > 0; }) || Algo::AnyOf(SuperfluousNode->GetOutputPins(), [](const UPCGPin* InPin) { return InPin && InPin->EdgeCount() > 0; });
340   Если (!bHasAnyEdges)
342     Вызывает SuperfluousNodesToRemove.Add(SuperfluousNode)
347 Вызывает OriginalGraph->RemoveNodes(SuperfluousNodesToRemove)
```

<a id="sym-569237"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::DeleteNodes::__anon46f5332e0202

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 337 · function

```
PCGSubgraphHelpersExtra::FCollapsingInformation::DeleteNodes::__anon46f5332e0202(const UPCGPin* InPin)
```

Лямбда AST · строки 337–337

```
337 Захват лямбды — []
337 Возвращает InPin && InPin->EdgeCount() > 0
```

<a id="sym-569238"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::DeleteNodes::__anon46f5332e0302

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 338 · function

```
PCGSubgraphHelpersExtra::FCollapsingInformation::DeleteNodes::__anon46f5332e0302(const UPCGPin* InPin)
```

Лямбда AST · строки 338–338

```
338 Захват лямбды — []
338 Возвращает InPin && InPin->EdgeCount() > 0
```

<a id="sym-569239"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::CreateSubgraphNodeAndConnectRemainingPins

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 350 · function

```
void PCGSubgraphHelpersExtra::FCollapsingInformation::CreateSubgraphNodeAndConnectRemainingPins()
```

AST · строки 350–383

```
352 Вызывает check(OriginalGraph && NewGraph)
354 Объявляет — UPCGSettings* DefaultNodeSettings = nullptr;
355 Объявляет — UPCGNode* SubgraphNode = OriginalGraph->AddNodeOfType(SubgraphSettingsClass, DefaultNodeSettings);
356 Объявляет — UPCGBaseSubgraphSettings* DefaultSubgraphSettings = CastChecked<UPCGBaseSubgraphSettings>(DefaultNodeSettings);
357 Вызывает DefaultSubgraphSettings->SetSubgraph(NewGraph)
359 Вызывает check(SubgraphNode)
361 Ветка препроцессора — #if WITH_EDITOR
362   Записывает в SubgraphNode->PositionX значение AveragePosition.X
363   Записывает в SubgraphNode->PositionY значение AveragePosition.Y
366 Вызывает SubgraphNode->UpdateAfterSettingsChangeDuringCreation()
368 Перебор — for (const auto& [OutsidePin, SubgraphPinLabel] : OutsideSubgraphPinToSubgraphPinLabel)
370   Вызывает check(OutsidePin)
371   Объявляет — UPCGNode* OutsideNode = OutsidePin->Node;
372   Вызывает check(OutsideNode)
374   Если (OutsidePin->IsOutputPin())
376     Вызывает OutsidePin->AddEdgeTo(SubgraphNode->GetInputPin(SubgraphPinLabel))
378   Иначе
380     Вызывает SubgraphNode->GetOutputPin(SubgraphPinLabel)->AddEdgeTo(OutsidePin)
```

<a id="sym-569240"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::ReconnectAllNodes

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 385 · function

```
void PCGSubgraphHelpersExtra::FCollapsingInformation::ReconnectAllNodes()
```

AST · строки 385–415

```
387 Перебор — for (UPCGNode* OriginalNode : ValidNodesToCollapse)
389   Вызывает check(OriginalToNewNodesMapping.Contains(OriginalNode))
390   Объявляет — UPCGNode* NewNode = OriginalToNewNodesMapping[OriginalNode];
391   Вызывает check(NewNode)
394   Если (const UPCGNamedRerouteDeclarationSettings* OriginalDeclSettings = Cast<UPCGNamedRerouteDeclarationSettings>(OriginalNode->GetSettings()))
396     Вызывает HandleReconnectNamedRerouteDeclaration(OriginalNode, OriginalDeclSettings)
397     Переходит к следующей итерации — continue;
399   Иначе
399     Если (const UPCGNamedRerouteUsageSettings* OriginalUsageSettings = Cast<UPCGNamedRerouteUsageSettings>(OriginalNode->GetSettings()))
401       Вызывает HandleReconnectNamedRerouteUsage(OriginalNode, OriginalUsageSettings)
402       Переходит к следующей итерации — continue;
405   Перебор — for (UPCGPin* OriginalInputPin : OriginalNode->GetInputPins())
407     Вызывает ReconnectNode(NewNode, OriginalInputPin)
410   Перебор — for (UPCGPin* OriginalOutputPin : OriginalNode->GetOutputPins())
412     Вызывает ReconnectNode(NewNode, OriginalOutputPin)
```

<a id="sym-569241"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::CleanUpOriginalEdges

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 417 · function

```
void PCGSubgraphHelpersExtra::FCollapsingInformation::CleanUpOriginalEdges()
```

AST · строки 417–426

```
419 Перебор — for (UPCGPin* OriginalPin : OriginalPinsToBreakEdges)
421   Если (ensure(OriginalPin))
423     Вызывает OriginalPin->BreakAllEdges()
```

<a id="sym-569242"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::CreateNewCustomPin

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 428 · function

```
FName PCGSubgraphHelpersExtra::FCollapsingInformation::CreateNewCustomPin(UPCGGraph * InGraph,const UPCGPin * InPinToClone,bool bIsInput)
```

AST · строки 428–478

```
430 Вызывает check(InGraph && InPinToClone)
432 Объявляет — UPCGNode* NewInputOutputNode = bIsInput ? InGraph->GetInputNode() : InGraph->GetOutputNode();
433 Объявляет — UPCGGraphInputOutputSettings* NewInputOutputSettings = CastChecked<UPCGGraphInputOutputSettings>(NewInputOutputNode->GetSettings());
434 Объявляет — const UPCGNode* PinToCloneNode = InPinToClone->Node;
435 Объявляет — const UPCGSettings* PinToCloneSettings = PinToCloneNode ? PinToCloneNode->GetSettings() : nullptr;
436 Вызывает check(PinToCloneNode && PinToCloneSettings)
439 Объявляет — FString NewName = InPinToClone->Properties.Label.ToString();
440 Если (NameCollisionMapping.Contains(NewName))
443   Записывает в NewName значение PinToCloneNode->GetNodeTitle(EPCGNodeTitleType::ListView).ToString() + " " + NewName
444   Если (NameCollisionMapping.Contains(NewName))
446     Обновляет NewName операцией += с " " + FString::FormatAsNumber(++NameCollisionMapping[NewName])
448   Иначе
450     Вызывает NameCollisionMapping.Emplace(NewName, 1)
453 Иначе
455   Вызывает NameCollisionMapping.Emplace(NewName, 1)
458 Объявляет — FPCGPinProperties NewProperties = InPinToClone->Properties;
461 Если (!InPinToClone->IsOutputPin())
463   Объявляет — const FPCGDataTypeIdentifier FirstPinTypeUnion = PinToCloneSettings->GetTypeUnionIDOfIncidentEdges(InPinToClone->Properties.Label);
464   Если (FirstPinTypeUnion.IsValid())
466     Записывает в NewProperties.AllowedTypes значение FirstPinTypeUnion
469 Иначе
471   Записывает в NewProperties.AllowedTypes значение PinToCloneSettings->GetCurrentPinTypesID(InPinToClone)
474 Записывает в NewProperties.Label значение FName(NewName)
475 Записывает в NewProperties значение NewInputOutputSettings->AddPin(NewProperties)
476 Вызывает NewInputOutputNode->UpdateAfterSettingsChangeDuringCreation()
477 Возвращает NewProperties.Label
```

<a id="sym-569243"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::ReconnectNode

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 480 · function

```
void PCGSubgraphHelpersExtra::FCollapsingInformation::ReconnectNode(UPCGNode * NewNode,UPCGPin * OriginalPin)
```

AST · строки 480–524

```
482 Вызывает check(NewGraph && NewNode && OriginalPin)
483 Объявляет — const bool bIsInput = !OriginalPin->IsOutputPin();
485 Объявляет — UPCGPin* NewPin = bIsInput ? NewNode->GetInputPin(OriginalPin->Properties.Label) : NewNode->GetOutputPin(OriginalPin->Properties.Label);
486 Вызывает check(NewPin)
488 Перебор — for (UPCGEdge* Edge : OriginalPin->Edges)
490   Вызывает check(Edge)
491   Объявляет — UPCGPin* OtherOriginalPin = bIsInput ? Edge->InputPin : Edge->OutputPin;
492   Вызывает check(OtherOriginalPin)
494   Объявляет — const UPCGNode* OtherOriginalNode = OtherOriginalPin->Node;
495   Вызывает check(OtherOriginalNode)
498   Если (UPCGNode** OtherNewNodePtr = OriginalToNewNodesMapping.Find(OtherOriginalNode))
500     Если (bIsInput)
502       Вызывает check(OtherOriginalPin->IsOutputPin())
503       Объявляет — UPCGPin* OtherNewPin = (*OtherNewNodePtr)->GetOutputPin(OtherOriginalPin->Properties.Label);
504       Вызывает check(OtherNewPin)
505       Вызывает OtherNewPin->AddEdgeTo(NewPin)
508   Иначе
510     Если (const UPCGUserParameterGetSettings* GraphParameterSettings = Cast<const UPCGUserParameterGetSettings>(OtherOriginalNode->GetSettings()))
512       Вызывает HandleExternalGraphParameterGetter(OriginalPin, NewPin, OtherOriginalPin)
514     Иначе
514       Если (Cast<const UPCGUserParameterGetSettings>(NewNode->GetSettings()) != nullptr)
518       Иначе
520         Вызывает ConnectPinsBetweenSubgraphBoundaries(OriginalPin, NewPin, OtherOriginalPin, bIsInput)
```

<a id="sym-569244"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::ConnectPinsBetweenSubgraphBoundaries

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 527 · function

```
bool PCGSubgraphHelpersExtra::FCollapsingInformation::ConnectPinsBetweenSubgraphBoundaries(UPCGPin * OriginalInsidePin,UPCGPin * NewInsidePin,UPCGPin * OutsidePin,bool bIsSubgraphInputBoundary)
```

AST · строки 527–573

```
529 Вызывает check(OriginalInsidePin && NewInsidePin && OutsidePin && NewGraph)
531 Объявляет — bool bCustomPinCreated = false;
535 Объявляет — UPCGPin* EdgeInputPin = bIsSubgraphInputBoundary ? OutsidePin : OriginalInsidePin;
536 Объявляет — UPCGPin** SubgraphIOPinPtr = SubgraphInsidePinToInputOutputPinMapping.Find(EdgeInputPin);
537 Объявляет — UPCGPin* SubgraphIOPin = nullptr;
538 Если (!SubgraphIOPinPtr)
540   Объявляет — FName SubgraphPinLabel = CreateNewCustomPin(NewGraph, EdgeInputPin, bIsSubgraphInputBoundary);
541   Записывает в SubgraphIOPin значение bIsSubgraphInputBoundary ? NewGraph->GetInputNode()->GetOutputPin(SubgraphPinLabel) : NewGraph->GetOutputNode()->GetInputPin(SubgraphPinLabel)
542   Вызывает check(SubgraphIOPin)
543   Вызывает SubgraphInsidePinToInputOutputPinMapping.Emplace(EdgeInputPin, SubgraphIOPin)
545   Записывает в bCustomPinCreated значение true
547 Иначе
549   Записывает в SubgraphIOPin значение *SubgraphIOPinPtr
552 Вызывает check(SubgraphIOPin)
555 Если (bCustomPinCreated || !bIsSubgraphInputBoundary)
557   Вызывает OutsideSubgraphPinToSubgraphPinLabel.Emplace(OutsidePin, SubgraphIOPin->Properties.Label)
560 Если (bCustomPinCreated || bIsSubgraphInputBoundary)
562   Если (bIsSubgraphInputBoundary)
564     Вызывает SubgraphIOPin->AddEdgeTo(NewInsidePin)
566   Иначе
568     Вызывает NewInsidePin->AddEdgeTo(SubgraphIOPin)
572 Возвращает bCustomPinCreated
```

<a id="sym-569245"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::ConnectGraphParameterGetterToSubgraphInput

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 575 · function

```
bool PCGSubgraphHelpersExtra::FCollapsingInformation::ConnectGraphParameterGetterToSubgraphInput(const UPCGUserParameterGetSettings * InSettings,UPCGNode * InNode)
```

AST · строки 575–593

```
577 Вызывает check(InSettings && InNode)
578 Объявляет — const FPropertyBagPropertyDesc* PropertyDesc = GraphParameters->FindPropertyDescByID(InSettings->PropertyGuid);
580 Если (ensure(PropertyDesc) && !GraphParametersDescToNodeGetters.Contains(PropertyDesc))
582   Вызывает GraphParametersDescToNodeGetters.Emplace(PropertyDesc, InNode)
583   Вызывает check(InNode->GetOutputPins().Num() == 1)
584   Объявляет — UPCGPin* GraphParameterPin = InNode->GetOutputPins()[0];
585   Вызывает check(GraphParameterPin)
586   Вызывает OutsideSubgraphPinToSubgraphPinLabel.Emplace(GraphParameterPin, GraphParameterPin->Properties.Label)
588   Возвращает true
592 Возвращает false
```

<a id="sym-569246"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::HandleExternalGraphParameterGetter

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 595 · function

```
void PCGSubgraphHelpersExtra::FCollapsingInformation::HandleExternalGraphParameterGetter(UPCGPin * OriginalInsidePin,UPCGPin * NewInsidePin,UPCGPin * OutsidePin)
```

AST · строки 595–620

```
597 Вызывает check(OriginalInsidePin && NewInsidePin && OutsidePin)
598 Объявляет — UPCGNode* ExternalGraphParameterNode = OutsidePin->Node;
599 Вызывает check(ExternalGraphParameterNode)
600 Объявляет — const UPCGUserParameterGetSettings* Settings = CastChecked<const UPCGUserParameterGetSettings>(ExternalGraphParameterNode->GetSettings());
602 Объявляет — const FPropertyBagPropertyDesc* PropertyDesc = GraphParameters->FindPropertyDescByID(Settings->PropertyGuid);
603 Вызывает check(PropertyDesc)
606 Если (UPCGNode** ExistingGraphParameterNode = GraphParametersDescToNodeGetters.Find(PropertyDesc))
608   Вызывает check(*ExistingGraphParameterNode)
609   Объявляет — UPCGNode* ExistingGraphParameterNodeInsideSubgraph = OriginalToNewNodesMapping.FindChecked(*ExistingGraphParameterNode);
610   Вызывает check(ExistingGraphParameterNodeInsideSubgraph && ExistingGraphParameterNodeInsideSubgraph->GetOutputPins().Num() == 1)
612   Вызывает ExistingGraphParameterNodeInsideSubgraph->GetOutputPins()[0]->AddEdgeTo(NewInsidePin)
613   Вызывает SuperfluousNodes.Add(ExternalGraphParameterNode)
616 Иначе
618   Вызывает ConnectPinsBetweenSubgraphBoundaries(OriginalInsidePin, NewInsidePin, OutsidePin, /*bIsSubgraphInputBoundary=*/true)
```

<a id="sym-569247"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::HandleReconnectNamedRerouteDeclaration

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 622 · function

```
void PCGSubgraphHelpersExtra::FCollapsingInformation::HandleReconnectNamedRerouteDeclaration(UPCGNode * OriginalDeclNode,const UPCGNamedRerouteDeclarationSettings * OriginalDeclSettings)
```

AST · строки 622–674

```
624 Вызывает check(OriginalDeclNode && OriginalDeclSettings)
625 Объявляет — UPCGNode* NewDeclNode = OriginalToNewNodesMapping.FindChecked(OriginalDeclNode);
626 Вызывает check(NewDeclNode)
629 Перебор — for (UPCGPin* OriginalInputPin : OriginalDeclNode->GetInputPins())
631   Вызывает ReconnectNode(NewDeclNode, OriginalInputPin)
635 Объявляет — UPCGPin* InvisiblePin = OriginalDeclNode->GetOutputPin(PCGNamedRerouteConstants::InvisiblePinLabel);
636 Вызывает check(InvisiblePin)
637 Перебор — for (UPCGPin* OriginalOutputPin : OriginalDeclNode->GetOutputPins())
639   Если (!ensure(OriginalOutputPin) || OriginalOutputPin == InvisiblePin)
641     Переходит к следующей итерации — continue;
644   Вызывает ReconnectNode(NewDeclNode, OriginalOutputPin)
650 Перебор — for (const UPCGEdge* Edge : InvisiblePin->Edges)
652   Объявляет — const UPCGPin* OtherPin = Edge->OutputPin;
653   Вызывает check(OtherPin && OtherPin != InvisiblePin)
654   Объявляет — const UPCGNode* OtherNode = OtherPin->Node;
655   Вызывает check(OtherNode)
656   Объявляет — const UPCGNamedRerouteUsageSettings* OtherUsageSettings = Cast<UPCGNamedRerouteUsageSettings>(OtherNode->GetSettings());
657   Если (!OriginalToNewNodesMapping.Contains(OtherNode) && OtherUsageSettings && NodesToRemove.Contains(OriginalDeclNode))
659     Вызывает NodesToRemove.RemoveSwap(OriginalDeclNode)
660     Объявляет — UPCGPin* OriginalInputPin = OriginalDeclNode->GetInputPin(PCGPinConstants::DefaultInputLabel);
661     Вызывает check(OriginalInputPin)
662     Вызывает OriginalPinsToBreakEdges.Add(OriginalInputPin)
664     Объявляет — UPCGPin* OriginalOutputPin = OriginalDeclNode->GetOutputPin(PCGPinConstants::DefaultOutputLabel);
665     Вызывает check(OriginalOutputPin)
666     Вызывает OriginalPinsToBreakEdges.Add(OriginalOutputPin)
668     Объявляет — UPCGPin* NewOutputPin = NewDeclNode->GetOutputPin(PCGPinConstants::DefaultOutputLabel);
669     Вызывает check(NewOutputPin)
670     Вызывает ConnectPinsBetweenSubgraphBoundaries(OriginalOutputPin, NewOutputPin, OriginalInputPin, /*bIsInput=*/false)
671     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-569248"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::HandleReconnectNamedRerouteUsage

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 676 · function

```
void PCGSubgraphHelpersExtra::FCollapsingInformation::HandleReconnectNamedRerouteUsage(UPCGNode * OriginalUsageNode,const UPCGNamedRerouteUsageSettings * OriginalUsageSettings)
```

AST с фрагментами · строки 676–722

```
678 Фрагмент с неоднозначным синтаксисом — check(OriginalUsageNode && OriginalUsageSettings)
679 Объявляет — UPCGNode* NewUsageNode = OriginalToNewNodesMapping.FindChecked(OriginalUsageNode);
680 Вызывает check(NewUsageNode)
681 Объявляет — UPCGNamedRerouteUsageSettings* NewUsageSettings = CastChecked<UPCGNamedRerouteUsageSettings>(NewUsageNode->GetSettings());
683 Объявляет — const UPCGNamedRerouteDeclarationSettings* OriginalDeclSettings = OriginalUsageSettings->Declaration;
684 Если (!ensure(OriginalDeclSettings))
686   Завершает вызов без значения
689 Объявляет — UPCGNode* OriginalDeclNode = CastChecked<UPCGNode>(OriginalDeclSettings->GetOuter());
690 Объявляет — UPCGNode* NewDeclNode = nullptr;
691 Если (UPCGNode** NewDeclNodePtr = OriginalToNewNodesMapping.Find(OriginalDeclNode))
693   Записывает в NewDeclNode значение *NewDeclNodePtr
695 Иначе
698   Записывает в NewDeclNode значение NewGraph->ReconstructNewNode(OriginalDeclNode)
699   Вызывает check(NewDeclNode)
700   Записывает в NewDeclNode->NodeTitle значение OriginalDeclNode->NodeTitle
701   Вызывает OriginalToNewNodesMapping.Emplace(OriginalDeclNode, NewDeclNode)
703   Объявляет — UPCGPin* OriginalOutputPin = OriginalDeclNode->GetOutputPin(PCGPinConstants::DefaultOutputLabel);
704   Объявляет — UPCGPin* NewInputPin = NewDeclNode->GetInputPin(PCGPinConstants::DefaultInputLabel);
705   Вызывает check(OriginalOutputPin && NewInputPin)
706   Вызывает ConnectPinsBetweenSubgraphBoundaries(OriginalOutputPin, NewInputPin, OriginalOutputPin, /*bIsInput=*/true)
710 Вызывает check(NewDeclNode)
711 Записывает в NewUsageSettings->Declaration значение CastChecked<UPCGNamedRerouteDeclarationSettings>(NewDeclNode->GetSettings())
712 Объявляет — UPCGPin* InvisiblePin = NewDeclNode->GetOutputPin(PCGNamedRerouteConstants::InvisiblePinLabel);
713 Объявляет — UPCGPin* InputUsagePin = NewUsageNode->GetInputPin(PCGPinConstants::DefaultInputLabel);
714 Вызывает check(InvisiblePin && InputUsagePin)
715 Вызывает InvisiblePin->AddEdgeTo(InputUsagePin)
718 Перебор — for (UPCGPin* OriginalOutputPin : OriginalUsageNode->GetOutputPins())
720   Вызывает ReconnectNode(NewUsageNode, OriginalOutputPin)
```

<a id="sym-569249"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::ValidateCollapseIsNotIntroducingCycle

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 725 · function

```
bool PCGSubgraphHelpersExtra::FCollapsingInformation::ValidateCollapseIsNotIntroducingCycle()
```

AST · строки 725–791

```
727 Объявляет — const TSet<UPCGNode*> NodesToCollapse{ ValidNodesToCollapse };
729 Перебор — for (const UPCGNode* Node : NodesToCollapse)
731   Если (!Node)
733     Переходит к следующей итерации — continue;
738   Объявляет — TSet<const UPCGNode*> SeenNodes;
740   Объявляет — auto Visitor = [&NodesToCollapse, &SeenNodes](const UPCGNode* CurrentNode, bool bInSubgraphBoundary, auto&& VisitorRecurse) -> bool { if (!CurrentNode || SeenNodes.Contains(CurrentNode)) { //Nothing to do return true; } SeenNodes.Add(CurrentNode); for (const UPCGPin* OutputPin : CurrentNode->GetOutputPins()) { if (!OutputPin) { continue; } for (const UPCGEdge* Edge : OutputPin->Edges) { if (!Edge) { continue; } if (const UPCGNode* OtherNode = Edge->OutputPin ? Edge->OutputPin->Node : nullptr) { const bool bNodeInSubgraphBoundary = NodesToCollapse.Contains(OtherNode); if (!bInSubgraphBoundary && bNodeInSubgraphBoundary) { // We crossed twice, we can't collapse return false; } if (!VisitorRecurse(OtherNode, bNodeInSubgraphBoundary, VisitorRecurse)) { return false; } } } } return true; };
784   Если (!Visitor(Node, /*bIsInSubgraphBoundary=*/true, Visitor))
786     Возвращает false
790 Возвращает true
```

<a id="sym-569250"></a>

## PCGSubgraphHelpersExtra::FCollapsingInformation::ValidateCollapseIsNotIntroducingCycle::__anon46f5332e0402

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 741 · function

```
bool PCGSubgraphHelpersExtra::FCollapsingInformation::ValidateCollapseIsNotIntroducingCycle::__anon46f5332e0402(const UPCGNode* CurrentNode, bool bInSubgraphBoundary, auto&& VisitorRecurse)
```

Лямбда AST · строки 741–782

```
740 Захват лямбды — [&NodesToCollapse, &SeenNodes]
742 Если (!CurrentNode || SeenNodes.Contains(CurrentNode))
745   Возвращает true
748 Вызывает SeenNodes.Add(CurrentNode)
750 Перебор — for (const UPCGPin* OutputPin : CurrentNode->GetOutputPins())
752   Если (!OutputPin)
754     Переходит к следующей итерации — continue;
757   Перебор — for (const UPCGEdge* Edge : OutputPin->Edges)
759     Если (!Edge)
761       Переходит к следующей итерации — continue;
764     Если (const UPCGNode* OtherNode = Edge->OutputPin ? Edge->OutputPin->Node : nullptr)
766       Объявляет — const bool bNodeInSubgraphBoundary = NodesToCollapse.Contains(OtherNode);
767       Если (!bInSubgraphBoundary && bNodeInSubgraphBoundary)
770         Возвращает false
773       Если (!VisitorRecurse(OtherNode, bNodeInSubgraphBoundary, VisitorRecurse))
775         Возвращает false
781 Возвращает true
```

<a id="sym-569251"></a>

## FPCGSubgraphHelpers::CollapseIntoSubgraph

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 794 · function

```
UPCGGraph * FPCGSubgraphHelpers::CollapseIntoSubgraph(UPCGGraph * InOriginalGraph,const TArray<UPCGNode * > & InNodesToCollapse,const TArray<UObject * > & InExtraNodesToCollapse,UPCGGraph * OptionalPreAllocatedGraph)
```

AST · строки 794–804

```
796 Объявляет — FText OutFailReason;
797 Объявляет — UPCGGraph* OutSubgraph = CollapseIntoSubgraphWithReason(InOriginalGraph, InNodesToCollapse, InExtraNodesToCollapse, OutFailReason, OptionalPreAllocatedGraph);
798 Если (!OutSubgraph)
800   Вызывает UE_LOGF(LogPCG, Warning, "%ls", *OutFailReason.ToString())
803 Возвращает OutSubgraph
```

<a id="sym-569252"></a>

## FPCGSubgraphHelpers::CollapseIntoSubgraphWithReason

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 806 · function

```
UPCGGraph * FPCGSubgraphHelpers::CollapseIntoSubgraphWithReason(UPCGGraph * InOriginalGraph,const TArray<UPCGNode * > & InNodesToCollapse,const TArray<UObject * > & InExtraNodesToCollapse,FText & OutFailReason,UPCGGraph * OptionalPreAllocatedGraph,TSubclassOf<UPCGBaseSubgraphSettings> InSubgraphSettingsClass)
```

AST · строки 806–872

```
809 Если (!InOriginalGraph)
811   Записывает в OutFailReason значение LOCTEXT("InvalidGraph", "Original Graph is invalid.")
812   Возвращает nullptr
815 Если (InNodesToCollapse.Num() < 2)
817   Записывает в OutFailReason значение LOCTEXT("CollapseLessThanTwoNodes", "Try to collapse less than 2 nodes.")
818   Возвращает nullptr
821 Объявляет — const FInstancedPropertyBag* GraphParameters = InOriginalGraph->GetUserParametersStruct();
822 Вызывает check(GraphParameters)
824 Объявляет — PCGSubgraphHelpersExtra::FCollapsingInformation CollapseInfo = PCGSubgraphHelpersExtra::FCollapsingInformation::CreateAndInitialize(InNodesToCollapse, *GraphParameters, InOriginalGraph, InSubgraphSettingsClass);
827 Если (!CollapseInfo.HasEnoughValidNodes())
829   Записывает в OutFailReason значение LOCTEXT("ValidLessThanTwoNodes", "There were less than 2 PCG nodes selected, abort")
830   Возвращает nullptr
833 Если (!CollapseInfo.ValidateCollapseIsNotIntroducingCycle())
835   Записывает в OutFailReason значение LOCTEXT("CycleDetected", "Collapsing would introduce a cycle (A -> B -> C situation when we try to collapse A and C, B would be connected to both ends). Abort.")
836   Возвращает nullptr
840 Объявляет — UPCGGraph* NewPCGGraph = OptionalPreAllocatedGraph;
841 Если (!NewPCGGraph)
843   Записывает в NewPCGGraph значение NewObject<UPCGGraph>()
846 Вызывает CollapseInfo.SetNewGraphAndUpdatePositions(NewPCGGraph)
848 Ветка препроцессора — #if WITH_EDITOR
850   Вызывает InOriginalGraph->DisableNotificationsForEditor()
851   Вызывает NewPCGGraph->DisableNotificationsForEditor()
854 Вызывает CollapseInfo.AddDiscoveredGraphParameters()
855 Вызывает CollapseInfo.CopyNodes(InExtraNodesToCollapse)
856 Вызывает CollapseInfo.CopyAndRemapEmbeddedSubgraphs()
857 Вызывает CollapseInfo.ReconnectAllNodes()
858 Вызывает CollapseInfo.CleanUpOriginalEdges()
859 Вызывает CollapseInfo.DeleteNodes(InExtraNodesToCollapse)
860 Вызывает CollapseInfo.CreateSubgraphNodeAndConnectRemainingPins()
862 Ветка препроцессора — #if WITH_EDITOR
864   Вызывает InOriginalGraph->NotifyGraphChanged(EPCGChangeType::Structural)
865   Вызывает NewPCGGraph->NotifyGraphChanged(EPCGChangeType::Structural)
867   Вызывает NewPCGGraph->EnableNotificationsForEditor()
868   Вызывает InOriginalGraph->EnableNotificationsForEditor()
871 Возвращает NewPCGGraph
```

<a id="sym-569253"></a>

## FPCGSubgraphHelpers::SpawnNodeAndConnect

Plugins/PCG/Source/PCG/Private/Helpers/PCGSubgraphHelpers.cpp, строка 874 · function

```
UPCGNode * FPCGSubgraphHelpers::SpawnNodeAndConnect(UPCGGraph * InGraph,UPCGPin * InUpstreamPin,UPCGPin * InDownstreamPin,TSubclassOf<UPCGSettings> InSettingsClass,const TFunction<bool (UPCGSettings *)> & PostSettingsCreation)
```

AST · строки 874–925

```
876 Вызывает check(InGraph && InUpstreamPin && InDownstreamPin && InSettingsClass)
877 Объявляет — UPCGSettings* Settings;
878 Объявляет — UPCGNode* NewNode = InGraph->AddNodeOfType(InSettingsClass, Settings);
880 Если (NewNode)
882   Если (PostSettingsCreation.IsSet() && PostSettingsCreation(Settings))
884     Вызывает NewNode->UpdateAfterSettingsChangeDuringCreation()
887   Объявляет — UPCGNode* UpstreamNode = InUpstreamPin->Node;
888   Объявляет — UPCGNode* DownstreamNode = InDownstreamPin->Node;
889   Вызывает check(UpstreamNode && DownstreamNode)
891   Ветка препроцессора — #if WITH_EDITOR
893     Записывает в NewNode->PositionX значение (UpstreamNode->PositionX + DownstreamNode->PositionX) / 2
894     Записывает в NewNode->PositionY значение (UpstreamNode->PositionY + DownstreamNode->PositionY) / 2
897     Объявляет — constexpr float MaxDistFromB = 200;
898     Объявляет — const FVector2D OffsetFromB(NewNode->PositionX - DownstreamNode->PositionX, NewNode->PositionY - DownstreamNode->PositionY);
899     Объявляет — const float Dist = OffsetFromB.Length();
900     Если (Dist > MaxDistFromB)
902       Объявляет — const float Scale = MaxDistFromB / Dist;
903       Записывает в NewNode->PositionX значение DownstreamNode->PositionX + Scale * OffsetFromB.X
904       Записывает в NewNode->PositionY значение DownstreamNode->PositionY + Scale * OffsetFromB.Y
909   Если (ensure(!NewNode->GetInputPins().IsEmpty()))
911     Вызывает check(NewNode->GetInputPins()[0])
912     Объявляет — const FName NewNodeInputPinLabel = NewNode->GetInputPins()[0]->Properties.Label;
913     Вызывает UpstreamNode->AddEdgeTo(InUpstreamPin->Properties.Label, NewNode, NewNodeInputPinLabel)
916   Если (ensure(!NewNode->GetOutputPins().IsEmpty()))
918     Вызывает check(NewNode->GetOutputPins()[0])
919     Объявляет — const FName NewNodeOutputPinLabel = NewNode->GetOutputPins()[0]->Properties.Label;
920     Вызывает NewNode->AddEdgeTo(NewNodeOutputPinLabel, DownstreamNode, InDownstreamPin->Properties.Label)
924 Возвращает NewNode
```

<a id="sym-569254"></a>

## PCG::Private::FParseTagResult::FParseTagResult

Plugins/PCG/Source/PCG/Private/Helpers/PCGTagHelpers.cpp, строка 10 · function

```
PCG::Private::FParseTagResult::FParseTagResult(const FString & InTag)
```

AST · строки 10–13

```
12 Записывает в *this значение ParseTag(InTag)
```

<a id="sym-569255"></a>

## PCG::Private::FParseTagResult::FParseTagResult

Plugins/PCG/Source/PCG/Private/Helpers/PCGTagHelpers.cpp, строка 15 · function

```
PCG::Private::FParseTagResult::FParseTagResult(FName InTag)
```

AST · строки 15–18

```
17 Записывает в *this значение ParseTag(InTag)
```

<a id="sym-569256"></a>

## PCG::Private::ParseTag

Plugins/PCG/Source/PCG/Private/Helpers/PCGTagHelpers.cpp, строка 20 · function

```
FParseTagResult PCG::Private::ParseTag(const FString & InTag)
```

AST · строки 20–66

```
22 Объявляет — FParseTagResult Result;
24 Объявляет — int32 DividerPosition = INDEX_NONE;
25 Если (InTag.FindChar(':', DividerPosition))
27   Объявляет — FString LeftSide = InTag.Left(DividerPosition);
28   Объявляет — FString RightSide = InTag.RightChop(DividerPosition + 1);
30   Если (LeftSide.IsEmpty())
34   Иначе
36     Если (RightSide.IsNumeric())
38       Записывает в Result.NumericValue значение FCString::Atod(*RightSide)
40     Иначе
40       Если (RightSide.Equals(TEXT("True"), ESearchCase::IgnoreCase))
42         Записывает в Result.BooleanValue значение true
44       Иначе
44         Если (RightSide.Equals(TEXT("False"), ESearchCase::IgnoreCase))
46           Записывает в Result.BooleanValue значение false
49     Записывает в Result.Attribute значение MoveTemp(LeftSide)
50     Записывает в Result.Value значение MoveTemp(RightSide)
53 Иначе
55   Записывает в Result.Attribute значение InTag
59 Объявляет — FString OriginalAttribute = Result.Attribute;
60 Если (FPCGMetadataAttributeBase::SanitizeName(Result.Attribute))
62   Записывает в Result.OriginalAttribute значение MoveTemp(OriginalAttribute)
65 Возвращает Result
```

<a id="sym-569257"></a>

## PCG::Private::ParseTag

Plugins/PCG/Source/PCG/Private/Helpers/PCGTagHelpers.cpp, строка 68 · function

```
FParseTagResult PCG::Private::ParseTag(FName InTag)
```

AST · строки 68–71

```
70 Возвращает ParseTag(InTag.ToString())
```

<a id="sym-569258"></a>

## PCG::Private::CreateAttributeFromTag

Plugins/PCG/Source/PCG/Private/Helpers/PCGTagHelpers.cpp, строка 73 · function

```
bool PCG::Private::CreateAttributeFromTag(const FString & InTag,UPCGMetadata * InMetadata,FParseTagResult * OutResult)
```

AST · строки 73–84

```
75 Объявляет — FParseTagResult TagData(InTag);
76 Объявляет — const bool bCreateSuccess = CreateAttributeFromTag(TagData, InMetadata);
78 Если (OutResult)
80   Записывает в *OutResult значение MoveTemp(TagData)
83 Возвращает bCreateSuccess
```

<a id="sym-569259"></a>

## PCG::Private::CreateAttributeFromTag

Plugins/PCG/Source/PCG/Private/Helpers/PCGTagHelpers.cpp, строка 86 · function

```
bool PCG::Private::CreateAttributeFromTag(const FParseTagResult & InTagData,UPCGMetadata * InMetadata)
```

Возвращает результат SetAttributeFromTag с аргументами InTagData, InMetadata, PCGInvalidEntryKey, ESetAttributeFromTagFlags::OverwriteAttributeIfDifferentType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает SetAttributeFromTag(InTagData, InMetadata, PCGInvalidEntryKey, ESetAttributeFromTagFlags::OverwriteAttributeIfDifferentType)
```

<a id="sym-569260"></a>

## PCG::Private::SetAttributeFromTag

Plugins/PCG/Source/PCG/Private/Helpers/PCGTagHelpers.cpp, строка 91 · function

```
bool PCG::Private::SetAttributeFromTag(const FString & InTag,UPCGMetadata * InMetadata,PCGMetadataEntryKey InKey,ESetAttributeFromTagFlags Flags,FParseTagResult * OutResult,TOptional<FName> OptionalAttributeName)
```

AST · строки 91–95

```
93 Вызывает check(InMetadata)
94 Возвращает SetAttributeFromTag(InTag, InMetadata->GetDefaultMetadataDomain(), InKey, Flags, OutResult, std::move(OptionalAttributeName))
```

<a id="sym-569261"></a>

## PCG::Private::SetAttributeFromTag

Plugins/PCG/Source/PCG/Private/Helpers/PCGTagHelpers.cpp, строка 97 · function

```
bool PCG::Private::SetAttributeFromTag(const FParseTagResult & InTagData,UPCGMetadata * InMetadata,PCGMetadataEntryKey InKey,ESetAttributeFromTagFlags Flags,TOptional<FName> OptionalAttributeName)
```

AST · строки 97–101

```
99 Вызывает check(InMetadata)
100 Возвращает SetAttributeFromTag(InTagData, InMetadata->GetDefaultMetadataDomain(), InKey, Flags, std::move(OptionalAttributeName))
```

<a id="sym-569262"></a>

## PCG::Private::SetAttributeFromTag

Plugins/PCG/Source/PCG/Private/Helpers/PCGTagHelpers.cpp, строка 103 · function

```
bool PCG::Private::SetAttributeFromTag(const FString & InTag,FPCGMetadataDomain * InMetadata,PCGMetadataEntryKey InEntryKey,ESetAttributeFromTagFlags Flags,FParseTagResult * OutResult,TOptional<FName> OptionalAttributeName)
```

AST · строки 103–114

```
105 Объявляет — FParseTagResult TagData = ParseTag(InTag);
106 Объявляет — const bool bSetSuccess = SetAttributeFromTag(TagData, InMetadata, InEntryKey, Flags, std::move(OptionalAttributeName));
108 Если (OutResult)
110   Записывает в *OutResult значение MoveTemp(TagData)
113 Возвращает bSetSuccess
```

<a id="sym-569263"></a>

## PCG::Private::SetAttributeFromTag

Plugins/PCG/Source/PCG/Private/Helpers/PCGTagHelpers.cpp, строка 116 · function

```
bool PCG::Private::SetAttributeFromTag(const FParseTagResult & TagData,FPCGMetadataDomain * InMetadata,PCGMetadataEntryKey InEntryKey,ESetAttributeFromTagFlags Flags,TOptional<FName> OptionalAttributeName)
```

AST · строки 116–180

```
118 Вызывает check(InMetadata)
120 Если (TagData.IsValid())
122   Объявляет — const FName AttributeName = OptionalAttributeName.Get(/*DefaultValue=*/ *TagData.Attribute);
124   Объявляет — auto SetValue = [InMetadata, &AttributeName, InEntryKey, Flags](auto DefaultValue, auto Value) { using AttributeType = decltype(Value); const bool bCanCreateAttribute = !!((Flags & ESetAttributeFromTagFlags::CreateAttribute) | (Flags & ESetAttributeFromTagFlags::OverwriteAttributeIfDifferentType)); const bool bCanOverwriteAttribute = !!(Flags & ESetAttributeFromTagFlags::OverwriteAttributeIfDifferentType); FPCGMetadataAttribute<AttributeType>* Attribute = nullptr; if (bCanCreateAttribute) { Attribute = InMetadata->FindOrCreateAttribute<AttributeType>(AttributeName, DefaultValue, /*bAllowsInterpolation=*/false, /*bOverrideParent=*/false, /*bOverwriteIfTypeMismatch=*/bCanOverwriteAttribute); } else { Attribute = InMetadata->GetMutableTypedAttribute<AttributeType>(AttributeName); } if (Attribute) { if (InEntryKey != PCGInvalidEntryKey) { Attribute->SetValue(InEntryKey, Value); } else if (!!(Flags & ESetAttributeFromTagFlags::SetDefaultValue)) { Attribute->SetDefaultValue(Value); } return true; } else { return false; } };
161   Если (TagData.HasNumericValue())
163     Возвращает SetValue(0.0, TagData.NumericValue.GetValue())
165   Иначе
165     Если (TagData.HasBooleanValue())
167       Возвращает SetValue(false, TagData.BooleanValue.GetValue())
169     Иначе
169       Если (TagData.HasValue())
171         Возвращает SetValue(FString(), TagData.Value.GetValue())
173       Иначе
175         Возвращает SetValue(false, true)
179 Возвращает false
```

<a id="sym-569264"></a>

## PCG::Private::SetAttributeFromTag::__anon2f522b4e0102

Plugins/PCG/Source/PCG/Private/Helpers/PCGTagHelpers.cpp, строка 125 · function

```
PCG::Private::SetAttributeFromTag::__anon2f522b4e0102(auto DefaultValue, auto Value)
```

Лямбда AST · строки 125–159

```
124 Захват лямбды — [InMetadata, &AttributeName, InEntryKey, Flags]
126 Операция — using AttributeType = decltype(Value);
128 Объявляет — const bool bCanCreateAttribute = !!((Flags & ESetAttributeFromTagFlags::CreateAttribute) | (Flags & ESetAttributeFromTagFlags::OverwriteAttributeIfDifferentType));
129 Объявляет — const bool bCanOverwriteAttribute = !!(Flags & ESetAttributeFromTagFlags::OverwriteAttributeIfDifferentType);
131 Объявляет — FPCGMetadataAttribute<AttributeType>* Attribute = nullptr;
133 Если (bCanCreateAttribute)
135   Записывает в Attribute значение InMetadata->FindOrCreateAttribute<AttributeType>(AttributeName, DefaultValue, /*bAllowsInterpolation=*/false, /*bOverrideParent=*/false, /*bOverwriteIfTypeMismatch=*/bCanOverwriteAttribute)
137 Иначе
139   Записывает в Attribute значение InMetadata->GetMutableTypedAttribute<AttributeType>(AttributeName)
142 Если (Attribute)
144   Если (InEntryKey != PCGInvalidEntryKey)
146     Вызывает Attribute->SetValue(InEntryKey, Value)
148   Иначе
148     Если (!!(Flags & ESetAttributeFromTagFlags::SetDefaultValue))
150       Вызывает Attribute->SetDefaultValue(Value)
153   Возвращает true
155 Иначе
157   Возвращает false
```

<a id="sym-569265"></a>

## PCG::Private::SetAttributeFromTag

Plugins/PCG/Source/PCG/Private/Helpers/PCGTagHelpers.cpp, строка 183 · function

```
bool PCG::Private::SetAttributeFromTag(const FString & InTag,UPCGMetadata * InMetadata,PCGMetadataEntryKey InEntryKey,bool bInCanCreateAttribute,FParseTagResult * OutResult)
```

Возвращает результат SetAttributeFromTag с аргументами InTag, InMetadata, InEntryKey, bInCanCreateAttribute ? ESetAttributeFromTagFlags::OverwriteAttributeIfDifferentType : ESetAttributeFromTagFlags::None, OutResult. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает SetAttributeFromTag(InTag, InMetadata, InEntryKey, bInCanCreateAttribute ? ESetAttributeFromTagFlags::OverwriteAttributeIfDifferentType : ESetAttributeFromTagFlags::None, OutResult)
```

<a id="sym-569266"></a>

## PCG::Private::SetAttributeFromTag

Plugins/PCG/Source/PCG/Private/Helpers/PCGTagHelpers.cpp, строка 189 · function

```
bool PCG::Private::SetAttributeFromTag(const FParseTagResult & TagData,UPCGMetadata * InMetadata,PCGMetadataEntryKey InEntryKey,bool bInCanCreateAttribute)
```

Возвращает результат SetAttributeFromTag с аргументами TagData, InMetadata, InEntryKey, bInCanCreateAttribute ? ESetAttributeFromTagFlags::OverwriteAttributeIfDifferentType : ESetAttributeFromTagFlags::None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает SetAttributeFromTag(TagData, InMetadata, InEntryKey, bInCanCreateAttribute ? ESetAttributeFromTagFlags::OverwriteAttributeIfDifferentType : ESetAttributeFromTagFlags::None)
```

<a id="sym-569267"></a>

## PCGWorldQueryHelpers::GetOrthonormalImpactTransform

Plugins/PCG/Source/PCG/Private/Helpers/PCGWorldQueryHelpers.cpp, строка 32 · function

```
FTransform PCGWorldQueryHelpers::GetOrthonormalImpactTransform(const FHitResult & Hit)
```

AST · строки 32–41

```
35 Вызывает ensure(Hit.ImpactNormal.IsNormalized())
36 Объявляет — const FVector ArbitraryVector = (FMath::Abs(Hit.ImpactNormal.Y) < (1.f - UE_KINDA_SMALL_NUMBER) ? FVector::YAxisVector : FVector::ZAxisVector);
37 Объявляет — const FVector XAxis = (ArbitraryVector ^ Hit.ImpactNormal).GetSafeNormal();
38 Объявляет — const FVector YAxis = (Hit.ImpactNormal ^ XAxis);
40 Возвращает FTransform(XAxis, YAxis, Hit.ImpactNormal, Hit.ImpactPoint)
```

<a id="sym-569268"></a>

## PCGWorldQueryHelpers::FilterRayHitResult

Plugins/PCG/Source/PCG/Private/Helpers/PCGWorldQueryHelpers.cpp, строка 43 · function

```
bool PCGWorldQueryHelpers::FilterRayHitResult(const FPCGFilterHitResultParams & InParams,bool & OutPassesFilter)
```

AST · строки 43–65

```
45 Объявляет — const UPrimitiveComponent* HitComponent = InParams.HitResult.GetComponent();
46 Если (!HitComponent)
49   Возвращает false
52 Записывает в OutPassesFilter значение FilterCommonQueryResults(InParams.QueryParams, HitComponent, InParams.OriginatingSource, InParams.FilteredObjectReferences)
54 Если (OutPassesFilter && InParams.QueryParams.bIgnoreBackfaceHits)
57   Если (InParams.HitResult.bStartPenetrating || (InParams.HitResult.GetActor() && InParams.HitResult.GetActor()->IsA<ALandscapeProxy>() && InParams.HitResult.ImpactNormal.Z < 0) || (InParams.HitResult.TraceEnd - InParams.HitResult.TraceStart).Dot(InParams.HitResult.ImpactNormal) > 0)
59     Записывает в OutPassesFilter значение false
64 Возвращает true
```

<a id="sym-569269"></a>

## PCGWorldQueryHelpers::FilterOverlapResult

Plugins/PCG/Source/PCG/Private/Helpers/PCGWorldQueryHelpers.cpp, строка 67 · function

```
bool PCGWorldQueryHelpers::FilterOverlapResult(const FPCGFilterOverlapResultParams & InParams,bool & OutPassesFilter)
```

AST · строки 67–80

```
69 Объявляет — const UPrimitiveComponent* OverlapComponent = InParams.OverlapResult.GetComponent();
70 Если (!OverlapComponent)
73   Возвращает false
76 Записывает в OutPassesFilter значение FilterCommonQueryResults(InParams.QueryParams, OverlapComponent, InParams.OriginatingSource, InParams.FilteredObjectReferences)
79 Возвращает true
```

<a id="sym-569270"></a>

## PCGWorldQueryHelpers::FilterCommonQueryResults

Plugins/PCG/Source/PCG/Private/Helpers/PCGWorldQueryHelpers.cpp, строка 82 · function

```
bool PCGWorldQueryHelpers::FilterCommonQueryResults(const FPCGWorldCommonQueryParams & QueryParams,const UPrimitiveComponent * TriggeredComponent,const TWeakInterfacePtr<IPCGGraphExecutionSource> OriginatingSource,const TSet<FObjectKey> & FilteredObjectReferences)
```

AST · строки 82–189

```
88 Вызывает check(TriggeredComponent)
91 Если (TriggeredComponent->IsA<UBrushComponent>())
93   Возвращает false
97 Если (!TriggeredComponent->IsQueryCollisionEnabled() || TriggeredComponent->GetCollisionResponseToChannel(QueryParams.CollisionChannel) != ECR_Block)
99   Возвращает false
103 Если (TriggeredComponent->ComponentHasTag(PCGHelpers::MarkedForCleanupPCGTag) || (TriggeredComponent->GetOwner() && TriggeredComponent->GetOwner()->ActorHasTag(PCGHelpers::MarkedForCleanupPCGTag)))
105   Возвращает false
109 Если (QueryParams.bIgnorePCGHits && (TriggeredComponent->ComponentHasTag(PCGHelpers::DefaultPCGTag) || (TriggeredComponent->GetOwner() && TriggeredComponent->GetOwner()->ActorHasTag(PCGHelpers::DefaultPCGActorTag))))
111   Возвращает false
115 Объявляет — const UObject* OriginatingObject = Cast<UObject>(OriginatingSource.Get());
116 Если (QueryParams.bIgnoreSelfHits && OriginatingObject && TriggeredComponent->ComponentTags.Contains(OriginatingObject->GetFName()))
118   Возвращает false
122 Если (QueryParams.ActorTagFilter != EPCGWorldQueryFilter::None || QueryParams.ActorClassFilter != EPCGWorldQueryFilter::None || QueryParams.ActorFilterFromInput != EPCGWorldQueryFilter::None)
126   Объявляет — AActor* Actor = TriggeredComponent->GetOwner();
127   Если (!Actor)
129     Возвращает false
132   Объявляет — bool bSoftInclude = false;
133   Объявляет — bool bHasIncludeFilter = false;
134   Объявляет — bool bHardExclude = false;
139   Объявляет — auto UpdateIncludeExcludeStates = [&bSoftInclude, &bHardExclude, &bHasIncludeFilter](const EPCGWorldQueryFilter Filter, const bool bFoundMatch) { bHardExclude |= ((Filter == EPCGWorldQueryFilter::Exclude && bFoundMatch) || (Filter == EPCGWorldQueryFilter::Require && !bFoundMatch)); const bool bIsIncludeFilter = (Filter == EPCGWorldQueryFilter::Include) || (Filter == EPCGWorldQueryFilter::Require); bSoftInclude |= (bIsIncludeFilter && bFoundMatch); bHasIncludeFilter |= bIsIncludeFilter; };
148   Если (QueryParams.ActorTagFilter != EPCGWorldQueryFilter::None)
150     Объявляет — const bool bFoundMatch = Algo::AnyOf(Actor->Tags, [QueryParams](const FName Tag) { return QueryParams.ParsedActorTagsList.Contains(Tag); });
151     Вызывает UpdateIncludeExcludeStates(QueryParams.ActorTagFilter, bFoundMatch)
155   Если (!bHardExclude && QueryParams.ActorClassFilter != EPCGWorldQueryFilter::None)
157     Объявляет — const bool bFoundMatch = Actor->GetClass() && Actor->GetClass()->IsChildOf(QueryParams.ActorClass);
158     Вызывает UpdateIncludeExcludeStates(QueryParams.ActorClassFilter, bFoundMatch)
161   Если (!bHardExclude && QueryParams.ActorFilterFromInput != EPCGWorldQueryFilter::None)
163     Объявляет — const bool bFoundMatch = FilteredObjectReferences.Contains(FObjectKey(Actor));
164     Вызывает UpdateIncludeExcludeStates(QueryParams.ActorFilterFromInput, bFoundMatch)
167   Если (bHardExclude || (!bSoftInclude && bHasIncludeFilter))
169     Возвращает false
174 Если (QueryParams.SelectLandscapeHits == EPCGWorldQuerySelectLandscapeHits::Include)
176   Возвращает true
179 Объявляет — bool bTriggeredOnLandscape = TriggeredComponent->GetOwner() && TriggeredComponent->GetOwner()->IsA<ALandscapeProxy>();
182 Если ((bTriggeredOnLandscape && QueryParams.SelectLandscapeHits == EPCGWorldQuerySelectLandscapeHits::Exclude) || (!bTriggeredOnLandscape && QueryParams.SelectLandscapeHits == EPCGWorldQuerySelectLandscapeHits::Require))
185   Возвращает false
188 Возвращает true
```

<a id="sym-569271"></a>

## PCGWorldQueryHelpers::FilterCommonQueryResults::__anon67c18c300102

Plugins/PCG/Source/PCG/Private/Helpers/PCGWorldQueryHelpers.cpp, строка 140 · function

```
PCGWorldQueryHelpers::FilterCommonQueryResults::__anon67c18c300102(const EPCGWorldQueryFilter Filter, const bool bFoundMatch)
```

Лямбда AST · строки 140–146

```
139 Захват лямбды — [&bSoftInclude, &bHardExclude, &bHasIncludeFilter]
141 Обновляет bHardExclude операцией |= с ((Filter == EPCGWorldQueryFilter::Exclude && bFoundMatch) || (Filter == EPCGWorldQueryFilter::Require && !bFoundMatch))
143 Объявляет — const bool bIsIncludeFilter = (Filter == EPCGWorldQueryFilter::Include) || (Filter == EPCGWorldQueryFilter::Require);
144 Обновляет bSoftInclude операцией |= с (bIsIncludeFilter && bFoundMatch)
145 Обновляет bHasIncludeFilter операцией |= с bIsIncludeFilter
```

<a id="sym-569272"></a>

## PCGWorldQueryHelpers::FilterCommonQueryResults::__anon67c18c300202

Plugins/PCG/Source/PCG/Private/Helpers/PCGWorldQueryHelpers.cpp, строка 150 · function

```
PCGWorldQueryHelpers::FilterCommonQueryResults::__anon67c18c300202(const FName Tag)
```

Лямбда AST · строки 150–150

```
150 Захват лямбды — [QueryParams]
150 Возвращает QueryParams.ParsedActorTagsList.Contains(Tag)
```

<a id="sym-569273"></a>

## PCGWorldQueryHelpers::FilterRayHitResults

Plugins/PCG/Source/PCG/Private/Helpers/PCGWorldQueryHelpers.cpp, строка 191 · function

```
TOptional<FHitResult> PCGWorldQueryHelpers::FilterRayHitResults(const FPCGWorldRaycastQueryParams & QueryParams,const TWeakInterfacePtr<IPCGGraphExecutionSource> OriginatingSource,const TArray<FHitResult> & HitResults,const TSet<FObjectKey> & FilteredObjectReferences)
```

AST · строки 191–210

```
197 Объявляет — const FPCGPhysicsRegistry& PhysicsRegistry = FPCGModule::GetConstPhysicsRegistry();
199 Перебор — for (const FHitResult& Hit : HitResults)
201   Объявляет — const FPCGFilterHitResultParams FilterHitParams(Hit, QueryParams, OriginatingSource, FilteredObjectReferences);
203   Если (PhysicsRegistry.FilterHitResult(FilterHitParams))
205     Возвращает Hit
209 Возвращает {}
```

<a id="sym-569274"></a>

## PCGWorldQueryHelpers::FilterOverlapResults

Plugins/PCG/Source/PCG/Private/Helpers/PCGWorldQueryHelpers.cpp, строка 212 · function

```
TOptional<FOverlapResult> PCGWorldQueryHelpers::FilterOverlapResults(const FPCGWorldVolumetricQueryParams & QueryParams,const TWeakInterfacePtr<IPCGGraphExecutionSource> OriginatingSource,const TArray<FOverlapResult> & OverlapResults,const TSet<FObjectKey> & FilteredObjectReferences)
```

AST · строки 212–231

```
218 Объявляет — const FPCGPhysicsRegistry& PhysicsRegistry = FPCGModule::GetConstPhysicsRegistry();
220 Перебор — for (const FOverlapResult& Overlap : OverlapResults)
222   Объявляет — const FPCGFilterOverlapResultParams FilterOverlapParams(Overlap, QueryParams, OriginatingSource, FilteredObjectReferences);
224   Если (PhysicsRegistry.FilterOverlapResult(FilterOverlapParams))
226     Возвращает Overlap
230 Возвращает {}
```

<a id="sym-569275"></a>

## PCGWorldQueryHelpers::CreateRayHitAttributes

Plugins/PCG/Source/PCG/Private/Helpers/PCGWorldQueryHelpers.cpp, строка 233 · function

```
bool PCGWorldQueryHelpers::CreateRayHitAttributes(const FPCGWorldRaycastQueryParams & QueryParams,UPCGMetadata * OutMetadata)
```

AST · строки 233–236

```
235 Возвращает CreateRayHitAttributes(QueryParams, OutMetadata ? OutMetadata->GetDefaultMetadataDomain() : nullptr)
```

<a id="sym-569276"></a>

## PCGWorldQueryHelpers::CreateRayHitAttributes

Plugins/PCG/Source/PCG/Private/Helpers/PCGWorldQueryHelpers.cpp, строка 238 · function

```
bool PCGWorldQueryHelpers::CreateRayHitAttributes(const FPCGWorldRaycastQueryParams & QueryParams,FPCGMetadataDomain * OutMetadata)
```

AST · строки 238–269

```
240 Если (!OutMetadata)
242   Возвращает false
245 Объявляет — auto CreateAttribute = [OutMetadata]<typename Type>(FName AttributeName, bool bShouldCreate, const Type& DefaultValue) -> bool { return !bShouldCreate || OutMetadata->FindOrCreateAttribute<Type>(AttributeName, DefaultValue, /*bAllowsInterpolation=*/true, /*bOverrideParent=*/false, /*bOverwriteIfTypeMismatch=*/true); };
250 Объявляет — bool bResult = true;
252 Обновляет bResult операцией &= с CreateAttribute(PCGWorldQueryConstants::ImpactAttribute, QueryParams.bGetImpact, true)
253 Обновляет bResult операцией &= с CreateAttribute(PCGWorldQueryConstants::ImpactPointAttribute, QueryParams.bGetImpactPoint, FVector::ZeroVector)
254 Обновляет bResult операцией &= с CreateAttribute(PCGWorldQueryConstants::ImpactNormalAttribute, QueryParams.bGetImpactNormal, FVector::ZeroVector)
255 Обновляет bResult операцией &= с CreateAttribute(PCGWorldQueryConstants::ImpactReflectionAttribute, QueryParams.bGetReflection, FVector::ZeroVector)
256 Обновляет bResult операцией &= с CreateAttribute(PCGWorldQueryConstants::ImpactDistanceAttribute, QueryParams.bGetDistance, 0.0)
257 Обновляет bResult операцией &= с CreateAttribute(PCGWorldQueryConstants::LocalImpactPointAttribute, QueryParams.bGetLocalImpactPoint, FVector::ZeroVector)
258 Обновляет bResult операцией &= с CreateAttribute(PCGPointDataConstants::ActorReferenceAttribute, QueryParams.bGetReferenceToActorHit, FSoftObjectPath())
259 Обновляет bResult операцией &= с CreateAttribute(PCGWorldQueryConstants::PhysicalMaterialReferenceAttribute, QueryParams.bGetReferenceToPhysicalMaterial, FSoftObjectPath())
260 Обновляет bResult операцией &= с CreateAttribute(PCGWorldQueryConstants::RenderMaterialReferenceAttribute, QueryParams.bGetReferenceToRenderMaterial, FSoftObjectPath())
261 Обновляет bResult операцией &= с CreateAttribute(PCGWorldQueryConstants::RenderMaterialIndexAttribute, QueryParams.bTraceComplex && QueryParams.bGetRenderMaterialIndex, int32{0})
262 Обновляет bResult операцией &= с CreateAttribute(PCGWorldQueryConstants::StaticMeshReferenceAttribute, QueryParams.bGetReferenceToStaticMesh, FSoftObjectPath())
263 Обновляет bResult операцией &= с CreateAttribute(PCGWorldQueryConstants::ElementIndexAttribute, QueryParams.bGetElementIndex, int32{0})
264 Обновляет bResult операцией &= с CreateAttribute(PCGWorldQueryConstants::UVCoordAttribute, QueryParams.bTraceComplex && QueryParams.bGetUVCoords, FVector2D::ZeroVector)
265 Обновляет bResult операцией &= с CreateAttribute(PCGWorldQueryConstants::FaceIndexAttribute, QueryParams.bTraceComplex && QueryParams.bGetFaceIndex, int32{0})
266 Обновляет bResult операцией &= с CreateAttribute(PCGWorldQueryConstants::SectionIndexAttribute, QueryParams.bTraceComplex && QueryParams.bGetSectionIndex, int32{0})
268 Возвращает bResult
```

<a id="sym-569277"></a>

## PCGWorldQueryHelpers::ApplyRayMissMetadata

Plugins/PCG/Source/PCG/Private/Helpers/PCGWorldQueryHelpers.cpp, строка 271 · function

```
bool PCGWorldQueryHelpers::ApplyRayMissMetadata(const FPCGWorldRaycastQueryParams & QueryParams,int64 & OutMetadataEntry,UPCGMetadata * OutMetadata)
```

AST · строки 271–291

```
273 Если (!QueryParams.bGetImpact)
275   Возвращает true
278 Если (!OutMetadata)
280   Возвращает false
283 Если (FPCGMetadataAttribute<bool>* Attribute = OutMetadata->FindOrCreateAttribute<bool>(PCGWorldQueryConstants::ImpactAttribute, true, /*bAllowsInterpolation=*/true, /*bOverrideParent=*/false, /*bOverwriteIfTypeMismatch=*/true))
285   Вызывает OutMetadata->InitializeOnSet(OutMetadataEntry)
286   Вызывает Attribute->SetValue(OutMetadataEntry, false)
287   Возвращает true
290 Возвращает false
```

<a id="sym-569278"></a>

## PCGWorldQueryHelpers::ApplyAttribute

Plugins/PCG/Source/PCG/Private/Helpers/PCGWorldQueryHelpers.cpp, строка 294 · function

```
bool PCGWorldQueryHelpers::ApplyAttribute(const FPCGApplyHitResultAttributesParams & InParams,FName AttributeName,const T & Value,bool bShouldApply=true)
```

AST · строки 294–309

```
296 Если (!bShouldApply)
298   Возвращает true
301 Если (FPCGMetadataAttribute<T>* Attribute = InParams.Metadata.FindOrCreateAttribute<T>(AttributeName))
303   Вызывает InParams.Metadata.InitializeOnSet(InParams.MetadataEntry)
304   Вызывает Attribute->SetValue(InParams.MetadataEntry, Value)
305   Возвращает true
308 Возвращает false
```

<a id="sym-569279"></a>

## PCGWorldQueryHelpers::ApplyHitResultAttributes

Plugins/PCG/Source/PCG/Private/Helpers/PCGWorldQueryHelpers.cpp, строка 311 · function

```
bool PCGWorldQueryHelpers::ApplyHitResultAttributes(const FPCGApplyHitResultAttributesParams & InParams,bool & bOutSuccess)
```

AST · строки 311–441

```
313 Записывает в bOutSuccess значение true
315 Объявляет — AActor* HitActor = InParams.HitResult.GetActor();
316 Объявляет — UPrimitiveComponent* HitComponent = InParams.HitResult.GetComponent();
318 Если (!HitActor && !HitComponent)
321   Возвращает false
324 Обновляет bOutSuccess операцией &= с ApplyAttribute(InParams, PCGPointDataConstants::ActorReferenceAttribute, FSoftObjectPath(HitActor), InParams.QueryParams.bGetReferenceToActorHit)
327 Если (ALandscapeProxy* Landscape = Cast<ALandscapeProxy>(HitActor))
329   Если (const UMaterialInterface* RenderMaterial = Landscape->GetLandscapeMaterial())
331     Обновляет bOutSuccess операцией &= с ApplyAttribute(InParams, PCGWorldQueryConstants::RenderMaterialReferenceAttribute, FSoftObjectPath(RenderMaterial), InParams.QueryParams.bGetReferenceToRenderMaterial)
334   Если (InParams.QueryParams.bApplyMetadataFromLandscape && InParams.World && InParams.World->GetSubsystem<UPCGSubsystem>())
336     Если (UPCGLandscapeCache* LandscapeCache = InParams.World->GetSubsystem<UPCGSubsystem>()->GetLandscapeCache())
338       Объявляет — const TArray<FName> Layers = LandscapeCache->GetLayerNames(Landscape);
339       Перебор — for (const FName& Layer : Layers)
341         Вызывает InParams.Metadata.FindOrCreateAttribute<float>(Layer)
344       Вызывает LandscapeCache->SampleMetadataOnPoint(Landscape, InParams.Transform, InParams.MetadataEntry, &InParams.Metadata)
349 Иначе
349   Если (HitComponent)
351     Если (InParams.QueryParams.bGetLocalImpactPoint)
353       Объявляет — const FVector LocalHitLocation = HitComponent->GetComponentToWorld().InverseTransformPosition(InParams.HitResult.ImpactPoint);
354       Обновляет bOutSuccess операцией &= с ApplyAttribute(InParams, PCGWorldQueryConstants::LocalImpactPointAttribute, LocalHitLocation)
358     Если (const UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(HitComponent))
360       Если (UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh())
362         Обновляет bOutSuccess операцией &= с ApplyAttribute(InParams, PCGWorldQueryConstants::StaticMeshReferenceAttribute, FSoftObjectPath(StaticMesh), InParams.QueryParams.bGetReferenceToStaticMesh)
366       Обновляет bOutSuccess операцией &= с ApplyAttribute(InParams, PCGWorldQueryConstants::FaceIndexAttribute, InParams.HitResult.FaceIndex, InParams.QueryParams.bTraceComplex && InParams.QueryParams.bGetFaceIndex)
368       Если (InParams.QueryParams.bTraceComplex)
370         Объявляет — int32 SectionIndex = INDEX_NONE;
371         Объявляет — int32 MaterialIndex = INDEX_NONE;
372         Объявляет — UMaterialInterface* RenderMaterial = nullptr;
375         Если (InParams.QueryParams.bGetSectionIndex || InParams.QueryParams.bGetRenderMaterialIndex || (InParams.QueryParams.bGetReferenceToRenderMaterial && !InParams.QueryParams.bUseRenderMaterialIndex))
379           Если (InParams.HitResult.FaceIndex != INDEX_NONE && StaticMeshComponent->GetStaticMesh() && StaticMeshComponent->GetStaticMesh()->GetRenderData() && !StaticMeshComponent->GetStaticMesh()->GetRenderData()->LODResources.IsEmpty())
384             Объявляет — const FStaticMeshLODResources& LOD = StaticMeshComponent->GetStaticMesh()->GetRenderData()->LODResources[0];
385             Цикл — for (int32 CurrentIndex = 0; CurrentIndex < LOD.Sections.Num(); ++CurrentIndex)
387               Объявляет — const FStaticMeshSection& Section = LOD.Sections[CurrentIndex];
388               Объявляет — const uint32 HitFaceIndex = static_cast<uint32>(InParams.HitResult.FaceIndex);
391               Объявляет — const uint32 FirstFaceIndex = Section.FirstIndex / 3u;
392               Объявляет — const uint32 LastFaceIndex = FirstFaceIndex + Section.NumTriangles - 1;
395               Если (HitFaceIndex >= FirstFaceIndex && HitFaceIndex <= LastFaceIndex)
397                 Записывает в SectionIndex значение CurrentIndex
398                 Записывает в MaterialIndex значение Section.MaterialIndex
399                 Выходит из ближайшего цикла или switch — break;
405         Если (InParams.QueryParams.bUseRenderMaterialIndex)
407           Записывает в RenderMaterial значение HitComponent->GetMaterial(InParams.QueryParams.RenderMaterialIndex)
408           Обновляет bOutSuccess операцией &= с ApplyAttribute(InParams, PCGWorldQueryConstants::RenderMaterialIndexAttribute, InParams.QueryParams.RenderMaterialIndex, InParams.QueryParams.bGetRenderMaterialIndex)
410         Иначе
412           Записывает в RenderMaterial значение HitComponent->GetMaterialFromCollisionFaceIndex(InParams.HitResult.FaceIndex, SectionIndex)
413           Обновляет bOutSuccess операцией &= с ApplyAttribute(InParams, PCGWorldQueryConstants::RenderMaterialIndexAttribute, MaterialIndex, InParams.QueryParams.bGetRenderMaterialIndex)
416         Обновляет bOutSuccess операцией &= с ApplyAttribute(InParams, PCGWorldQueryConstants::SectionIndexAttribute, SectionIndex, InParams.QueryParams.bGetSectionIndex)
417         Обновляет bOutSuccess операцией &= с ApplyAttribute(InParams, PCGWorldQueryConstants::RenderMaterialReferenceAttribute, FSoftObjectPath(RenderMaterial), InParams.QueryParams.bGetReferenceToRenderMaterial)
419         Если (InParams.QueryParams.bGetUVCoords && UPhysicsSettings::Get()->bSupportUVFromHitResults)
421           Объявляет — FVector2D UVCoords;
422           Если (UGameplayStatics::FindCollisionUV(InParams.HitResult, InParams.QueryParams.UVChannel, UVCoords))
424             Обновляет bOutSuccess операцией &= с ApplyAttribute(InParams, PCGWorldQueryConstants::UVCoordAttribute, UVCoords)
428       Иначе
430         Если (InParams.QueryParams.bGetReferenceToRenderMaterial)
432           Объявляет — const UMaterialInterface* RenderMaterial = HitComponent->GetMaterial(InParams.QueryParams.RenderMaterialIndex);
433           Обновляет bOutSuccess операцией &= с RenderMaterial && ApplyAttribute(InParams, PCGWorldQueryConstants::RenderMaterialReferenceAttribute, FSoftObjectPath(RenderMaterial))
440 Возвращает true
```

<a id="sym-569280"></a>

## PCGWorldQueryHelpers::ApplyRayHitMetadata

Plugins/PCG/Source/PCG/Private/Helpers/PCGWorldQueryHelpers.cpp, строка 444 · function

```
bool PCGWorldQueryHelpers::ApplyRayHitMetadata(const FHitResult & HitResult,const FPCGWorldRaycastQueryParams & QueryParams,const FVector & RayDirection,const FTransform & InTransform,int64 & OutMetadataEntry,UPCGMetadata * OutMetadata,TWeakObjectPtr<UWorld> World)
```

AST · строки 444–481

```
453 Если (!OutMetadata)
455   Возвращает false
458 Объявляет — FVector ReflectionVector = FVector::ZeroVector;
459 Если (QueryParams.bGetReflection)
461   Записывает в ReflectionVector значение RayDirection - 2.0 * (FVector(HitResult.ImpactNormal) | RayDirection) * FVector(HitResult.ImpactNormal)
462   Вызывает ReflectionVector.Normalize()
465 Объявляет — bool bResult = true;
467 Объявляет — FPCGApplyHitResultAttributesParams Params(HitResult, QueryParams, RayDirection, InTransform, World.Get(), OutMetadataEntry, *OutMetadata);
470 Обновляет bResult операцией &= с ApplyAttribute(Params, PCGWorldQueryConstants::ImpactPointAttribute, FVector(HitResult.ImpactPoint), QueryParams.bGetImpactPoint)
471 Обновляет bResult операцией &= с ApplyAttribute(Params, PCGWorldQueryConstants::ImpactNormalAttribute, FVector(HitResult.ImpactNormal), QueryParams.bGetImpactNormal)
472 Обновляет bResult операцией &= с ApplyAttribute(Params, PCGWorldQueryConstants::ImpactReflectionAttribute, ReflectionVector, QueryParams.bGetReflection)
473 Обновляет bResult операцией &= с ApplyAttribute(Params, PCGWorldQueryConstants::ImpactDistanceAttribute, (HitResult.ImpactPoint - HitResult.TraceStart).Length(), QueryParams.bGetDistance)
474 Обновляет bResult операцией &= с ApplyAttribute(Params, PCGWorldQueryConstants::PhysicalMaterialReferenceAttribute, FSoftObjectPath(HitResult.PhysMaterial.Get()), QueryParams.bGetReferenceToPhysicalMaterial)
475 Обновляет bResult операцией &= с ApplyAttribute(Params, PCGWorldQueryConstants::ElementIndexAttribute, static_cast<int32>(HitResult.ElementIndex), QueryParams.bGetElementIndex)
478 Обновляет bResult операцией &= с FPCGModule::GetConstPhysicsRegistry().ApplyHitResultAttributes(Params)
480 Возвращает bResult
```

<a id="sym-569281"></a>

## PCGIndexing::FPCGIndexRange::ContainsIndex

Plugins/PCG/Source/PCG/Private/Helpers/Parsing/PCGIndexing.cpp, строка 9 · function

```
bool PCGIndexing::FPCGIndexRange::ContainsIndex(const int32 Index) const
```

AST · строки 9–12

```
11 Возвращает Index >= StartIndex && Index < EndIndex
```

<a id="sym-569282"></a>

## PCGIndexing::FPCGIndexRange::GetIndexCount

Plugins/PCG/Source/PCG/Private/Helpers/Parsing/PCGIndexing.cpp, строка 14 · function

```
int32 PCGIndexing::FPCGIndexRange::GetIndexCount() const
```

Возвращает результат FMath::Max с аргументами EndIndex - StartIndex, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает FMath::Max(EndIndex - StartIndex, 0)
```

<a id="sym-569283"></a>

## PCGIndexing::FPCGIndexRange::operator <

Plugins/PCG/Source/PCG/Private/Helpers/Parsing/PCGIndexing.cpp, строка 19 · function

```
bool PCGIndexing::FPCGIndexRange::operator <(const FPCGIndexRange & OtherRange) const
```

Результат определяет оператор < для левого операнда StartIndex и правого операнда OtherRange.StartIndex.

AST · строки 19–22

```
21 Возвращает StartIndex < OtherRange.StartIndex
```

<a id="sym-569284"></a>

## PCGIndexing::FPCGIndexRange::operator ==

Plugins/PCG/Source/PCG/Private/Helpers/Parsing/PCGIndexing.cpp, строка 24 · function

```
bool PCGIndexing::FPCGIndexRange::operator ==(const FPCGIndexRange & OtherRange) const
```

AST · строки 24–27

```
26 Возвращает StartIndex == OtherRange.StartIndex && EndIndex == OtherRange.EndIndex
```

<a id="sym-569285"></a>

## PCGIndexing::FPCGIndexRange::operator !=

Plugins/PCG/Source/PCG/Private/Helpers/Parsing/PCGIndexing.cpp, строка 29 · function

```
bool PCGIndexing::FPCGIndexRange::operator !=(const FPCGIndexRange & OtherRange) const
```

AST · строки 29–32

```
31 Возвращает !operator==(OtherRange)
```

<a id="sym-569286"></a>

## PCGIndexing::FPCGIndexCollection::FPCGIndexCollection

Plugins/PCG/Source/PCG/Private/Helpers/Parsing/PCGIndexing.cpp, строка 34 · function

```
PCGIndexing::FPCGIndexCollection::FPCGIndexCollection(const TArrayView<const int32> InArrayView)
```

Передаёт управление AddIndices с аргументами InArrayView, /*bGrowIfNeeded=*/true. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает AddIndices(InArrayView, /*bGrowIfNeeded=*/true)
```

<a id="sym-569287"></a>

## PCGIndexing::FPCGIndexCollection::FPCGIndexCollection

Plugins/PCG/Source/PCG/Private/Helpers/Parsing/PCGIndexing.cpp, строка 39 · function

```
PCGIndexing::FPCGIndexCollection::FPCGIndexCollection(const TArrayView<const int32> InArrayView,const int32 InArraySize)
```

AST · строки 39–43

```
40 Инициализирует — : ArraySize(FMath::Max(InArraySize, 0))
42 Вызывает AddIndices(InArrayView)
```

<a id="sym-569288"></a>

## PCGIndexing::FPCGIndexCollection::AddRange

Plugins/PCG/Source/PCG/Private/Helpers/Parsing/PCGIndexing.cpp, строка 45 · function

```
bool PCGIndexing::FPCGIndexCollection::AddRange(const int32 StartIndex,const int32 EndIndex)
```

AST · строки 45–93

```
47 Если (!ensure(IsValid()))
49   Возвращает false
52 Объявляет — const FPCGIndexRange NewRange = AdjustIndicesAndCreateRange(StartIndex, EndIndex);
54 Если (!RangeIsValid(NewRange))
56   Возвращает false
60 Если (IndexRanges.IsEmpty())
62   Вызывает IndexRanges.Add(NewRange)
63   Возвращает true
67 Объявляет — int32 InsertionIndex = 0;
68 Объявляет — const int32 PreviousSize = IndexRanges.Num();
69 Цикл с условием — while (InsertionIndex < PreviousSize && NewRange.StartIndex > IndexRanges[InsertionIndex].StartIndex)
71   Операция — ++InsertionIndex
74 Вызывает IndexRanges.Insert(NewRange, InsertionIndex)
77 Объявляет — const int32 OverlapIndex = FMath::Max(InsertionIndex - 1, 0);
80 Тело цикла — do
82   Если (!CheckOverlap(IndexRanges[OverlapIndex], IndexRanges[OverlapIndex + 1]))
84     Выходит из ближайшего цикла или switch — break;
87   Записывает в IndexRanges[OverlapIndex] значение MergeRanges(IndexRanges[OverlapIndex], IndexRanges[OverlapIndex + 1])
88   Вызывает IndexRanges.RemoveAt(OverlapIndex + 1)
80 Условие продолжения — (OverlapIndex + 1 < IndexRanges.Num())
92 Возвращает true
```

<a id="sym-569289"></a>

## PCGIndexing::FPCGIndexCollection::AddRange

Plugins/PCG/Source/PCG/Private/Helpers/Parsing/PCGIndexing.cpp, строка 95 · function

```
bool PCGIndexing::FPCGIndexCollection::AddRange(const FPCGIndexRange & NewRange)
```

Возвращает результат AddRange с аргументами NewRange.StartIndex, NewRange.EndIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает AddRange(NewRange.StartIndex, NewRange.EndIndex)
```

<a id="sym-569290"></a>

## PCGIndexing::FPCGIndexCollection::RangeIsValid

Plugins/PCG/Source/PCG/Private/Helpers/Parsing/PCGIndexing.cpp, строка 100 · function

```
bool PCGIndexing::FPCGIndexCollection::RangeIsValid(const FPCGIndexRange & Range) const
```

AST · строки 100–108

```
102 Возвращает IsValid() && Range.StartIndex >= 0 && Range.StartIndex <= ArraySize && Range.EndIndex >= 0 && Range.EndIndex <= ArraySize && Range.StartIndex < Range.EndIndex
```

<a id="sym-569291"></a>

## PCGIndexing::FPCGIndexCollection::ContainsIndex

Plugins/PCG/Source/PCG/Private/Helpers/Parsing/PCGIndexing.cpp, строка 110 · function

```
bool PCGIndexing::FPCGIndexCollection::ContainsIndex(const int32 InIndex) const
```

AST · строки 110–120

```
112 Если (!IsValid())
114   Возвращает false
118 Объявляет — const int32 LowerIndex = Algo::LowerBoundBy(IndexRanges, InIndex, [](const FPCGIndexRange& Range) { return Range.EndIndex; });
119 Возвращает LowerIndex < IndexRanges.Num() && IndexRanges[LowerIndex].ContainsIndex(InIndex)
```

<a id="sym-569292"></a>

## PCGIndexing::FPCGIndexCollection::ContainsIndex::__anon735adc980102

Plugins/PCG/Source/PCG/Private/Helpers/Parsing/PCGIndexing.cpp, строка 118 · function

```
PCGIndexing::FPCGIndexCollection::ContainsIndex::__anon735adc980102(const FPCGIndexRange& Range)
```

Лямбда AST · строки 118–118

```
118 Захват лямбды — []
118 Возвращает Range.EndIndex
```

<a id="sym-569293"></a>

## PCGIndexing::FPCGIndexCollection::GetArraySize

Plugins/PCG/Source/PCG/Private/Helpers/Parsing/PCGIndexing.cpp, строка 122 · function

```
int32 PCGIndexing::FPCGIndexCollection::GetArraySize() const
```

AST · строки 122–125

```
124 Возвращает ArraySize
```

<a id="sym-569294"></a>

## PCGIndexing::FPCGIndexCollection::GetTotalRangeCount

Plugins/PCG/Source/PCG/Private/Helpers/Parsing/PCGIndexing.cpp, строка 127 · function

```
int32 PCGIndexing::FPCGIndexCollection::GetTotalRangeCount() const
```

Возвращает результат IndexRanges.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает IndexRanges.Num()
```

<a id="sym-569295"></a>

## PCGIndexing::FPCGIndexCollection::GetTotalIndexCount

Plugins/PCG/Source/PCG/Private/Helpers/Parsing/PCGIndexing.cpp, строка 132 · function

```
int32 PCGIndexing::FPCGIndexCollection::GetTotalIndexCount() const
```

AST · строки 132–143

```
134 Объявляет — int32 TotalIndexCount = 0;
136 Перебор — for (const FPCGIndexRange& Range : IndexRanges)
138   Вызывает check(Range.GetIndexCount() > 0)
139   Обновляет TotalIndexCount операцией += с Range.GetIndexCount()
142 Возвращает TotalIndexCount
```

<a id="sym-569296"></a>

## PCGIndexing::FPCGIndexCollection::IsValid

Plugins/PCG/Source/PCG/Private/Helpers/Parsing/PCGIndexing.cpp, строка 145 · function

```
bool PCGIndexing::FPCGIndexCollection::IsValid() const
```

Результат определяет оператор > для левого операнда ArraySize и правого операнда 0.

AST · строки 145–148

```
147 Возвращает ArraySize > 0
```

<a id="sym-569297"></a>

## PCGIndexing::FPCGIndexCollection::IsEmpty

Plugins/PCG/Source/PCG/Private/Helpers/Parsing/PCGIndexing.cpp, строка 150 · function

```
bool PCGIndexing::FPCGIndexCollection::IsEmpty() const
```

Возвращает результат IndexRanges.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает IndexRanges.IsEmpty()
```

<a id="sym-569298"></a>

## PCGIndexing::FPCGIndexCollection::ForEach

Plugins/PCG/Source/PCG/Private/Helpers/Parsing/PCGIndexing.cpp, строка 155 · function

```
void PCGIndexing::FPCGIndexCollection::ForEach(const TFunctionRef<bool (FPCGIndexRange)> Action) const
```

AST · строки 155–164

```
157 Перебор — for (const FPCGIndexRange& Range : IndexRanges)
159   Если (Action(Range))
161     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-569299"></a>

## PCGIndexing::FPCGIndexCollection::operator ==

Plugins/PCG/Source/PCG/Private/Helpers/Parsing/PCGIndexing.cpp, строка 166 · function

```
bool PCGIndexing::FPCGIndexCollection::operator ==(const FPCGIndexCollection & Other) const
```

AST · строки 166–169

```
168 Возвращает (ArraySize == Other.ArraySize) && (IndexRanges == Other.IndexRanges)
```

<a id="sym-569300"></a>

## PCGIndexing::FPCGIndexCollection::operator +=

Plugins/PCG/Source/PCG/Private/Helpers/Parsing/PCGIndexing.cpp, строка 171 · function

```
FPCGIndexCollection & PCGIndexing::FPCGIndexCollection::operator +=(const FPCGIndexCollection & Other)
```

Границы Ctags · строки 171–180

```
173 Записывает в ArraySize значение FMath::Max(ArraySize, Other.ArraySize)
174 Перебор — for (const FPCGIndexRange& Range : Other.IndexRanges)
176   Вызывает AddRange(Range)
179 Возвращает *this
```

<a id="sym-569301"></a>

## PCGIndexing::FPCGIndexCollection::operator +=

Plugins/PCG/Source/PCG/Private/Helpers/Parsing/PCGIndexing.cpp, строка 182 · function

```
FPCGIndexCollection & PCGIndexing::FPCGIndexCollection::operator +=(const TArrayView<const int32> & InArrayView)
```

Границы Ctags · строки 182–186

```
184 Вызывает AddIndices(InArrayView, /*bGrowIfNeeded=*/true)
185 Возвращает *this
```

<a id="sym-569302"></a>

## PCGIndexing::FPCGIndexCollection::AdjustIndicesAndCreateRange

Plugins/PCG/Source/PCG/Private/Helpers/Parsing/PCGIndexing.cpp, строка 188 · function

```
FPCGIndexRange PCGIndexing::FPCGIndexCollection::AdjustIndicesAndCreateRange(int32 StartIndex,int32 EndIndex) const
```

AST · строки 188–195

```
191 Записывает в StartIndex значение (StartIndex >= 0) ? FMath::Min(StartIndex, ArraySize) : FMath::Min(ArraySize + StartIndex, ArraySize)
192 Записывает в EndIndex значение (EndIndex >= 0) ? FMath::Min(EndIndex, ArraySize) : FMath::Min(ArraySize + EndIndex, ArraySize)
194 Возвращает FPCGIndexRange(StartIndex, (EndIndex == StartIndex) ? EndIndex + 1 : EndIndex)
```

<a id="sym-569303"></a>

## PCGIndexing::FPCGIndexCollection::CheckOverlap

Plugins/PCG/Source/PCG/Private/Helpers/Parsing/PCGIndexing.cpp, строка 197 · function

```
bool PCGIndexing::FPCGIndexCollection::CheckOverlap(const FPCGIndexRange & FirstRange,const FPCGIndexRange & SecondRange) const
```

AST · строки 197–202

```
199 Вызывает check(RangeIsValid(FirstRange) && RangeIsValid(SecondRange))
201 Возвращает FirstRange.StartIndex <= SecondRange.EndIndex && SecondRange.StartIndex <= FirstRange.EndIndex
```

<a id="sym-569304"></a>

## PCGIndexing::FPCGIndexCollection::MergeRanges

Plugins/PCG/Source/PCG/Private/Helpers/Parsing/PCGIndexing.cpp, строка 204 · function

```
FPCGIndexRange PCGIndexing::FPCGIndexCollection::MergeRanges(const FPCGIndexRange & FirstRange,const FPCGIndexRange & SecondRange) const
```

AST · строки 204–213

```
207 Вызывает check(CheckOverlap(FirstRange, SecondRange))
209 Объявляет — const int32 MergedStart = FMath::Min(FirstRange.StartIndex, SecondRange.StartIndex);
210 Объявляет — const int32 MergedEnd = FMath::Max(FirstRange.EndIndex, SecondRange.EndIndex);
212 Возвращает FPCGIndexRange(MergedStart, MergedEnd)
```

<a id="sym-569305"></a>

## PCGIndexing::FPCGIndexCollection::AddIndices

Plugins/PCG/Source/PCG/Private/Helpers/Parsing/PCGIndexing.cpp, строка 215 · function

```
void PCGIndexing::FPCGIndexCollection::AddIndices(const TArrayView<const int32> InArrayView,const bool bGrowIfNeeded)
```

AST · строки 215–284

```
218 Если (!InArrayView.IsEmpty())
221   Если (bGrowIfNeeded)
223     Если (const int32* InMax = Algo::MaxElement(InArrayView); InMax && *InMax > 0)
225       Записывает в ArraySize значение FMath::Max(*InMax + 1, ArraySize)
229   Если (!IsValid())
232     Завершает вызов без значения
236   Объявляет — TArray<int32, TInlineAllocator<128>> Indices(InArrayView);
237   Цикл — for (int32 i = Indices.Num() - 1; i >= 0; --i)
239     Записывает в Indices[i] значение (Indices[i] >= 0 ? Indices[i] : ArraySize + Indices[i])
241     Если (Indices[i] < 0)
243       Вызывает Indices.RemoveAtSwap(i, EAllowShrinking::No)
247   Если (Indices.IsEmpty())
249     Завершает вызов без значения
253   Вызывает Indices.Sort()
255   Объявляет — int32 RangeStart = Indices[0];
256   Объявляет — int32 RangeEnd = RangeStart;
259   Цикл — for (int32 i = 1; i < Indices.Num(); ++i)
262     Если (Indices[i] <= RangeEnd)
264       Переходит к следующей итерации — continue;
268     Если (Indices[i] == RangeEnd + 1)
270       Записывает в RangeEnd значение Indices[i]
272     Иначе
272       Если (Indices[i] > RangeEnd + 1)
275         Вызывает AddRange(RangeStart, RangeEnd + 1)
276         Записывает в RangeStart значение Indices[i]
277         Записывает в RangeEnd значение Indices[i]
282   Вызывает AddRange(RangeStart, RangeEnd + 1)
```

<a id="sym-569306"></a>

## PCGParser::ParseIndexRanges

Plugins/PCG/Source/PCG/Private/Helpers/Parsing/PCGParsing.cpp, строка 18 · function

```
EPCGParserResult PCGParser::ParseIndexRanges(PCGIndexing::FPCGIndexCollection & OutIndexCollection,const FStringView & InputString)
```

AST · строки 18–81

```
20 Объявляет — FString PurgedInputString(InputString);
21 Вызывает PurgedInputString.RemoveSpacesInline()
23 Объявляет — TArray<FString> ElementSubstrings;
25 Вызывает PurgedInputString.ParseIntoArray(ElementSubstrings, Constants::IndexElementToken, /*InCullEmpty=*/true)
27 Если (ElementSubstrings.IsEmpty())
29   Возвращает EPCGParserResult::EmptyExpression
32 Перебор — for (const FString& ElementSubstring : ElementSubstrings)
35   Если (ElementSubstring.Contains(Constants::IndexRangeToken))
37     Объявляет — FRegexMatcher RangeMatcher(FRegexPattern(Constants::IndexRangePattern), ElementSubstring);
38     Если (RangeMatcher.FindNext())
40       Объявляет — FString StartIndexString = RangeMatcher.GetCaptureGroup(1);
41       Объявляет — FString EndIndexString = RangeMatcher.GetCaptureGroup(2);
43       Если ((!StartIndexString.IsEmpty() && !StartIndexString.IsNumeric()) || (!EndIndexString.IsEmpty() && !EndIndexString.IsNumeric()))
46         Возвращает EPCGParserResult::InvalidCharacter
50       Объявляет — const int32 StartRangeIndex = StartIndexString.IsEmpty() ? 0 : FCString::Atoi(*StartIndexString);
52       Объявляет — const int32 EndRangeIndex = EndIndexString.IsEmpty() ? std::numeric_limits<int32>::max() : FCString::Atoi(*EndIndexString);
54       Если (!OutIndexCollection.AddRange(StartRangeIndex, EndRangeIndex))
56         Возвращает EPCGParserResult::InvalidExpression
59     Иначе
61       Возвращает EPCGParserResult::InvalidExpression
64   Иначе
66     Если (!ElementSubstring.IsNumeric())
68       Возвращает EPCGParserResult::InvalidCharacter
71     Объявляет — const int32 Index = FCString::Atoi(*ElementSubstring);
73     Если (!OutIndexCollection.AddRange(Index, Index))
75       Возвращает EPCGParserResult::InvalidExpression
80 Возвращает EPCGParserResult::Success
```

<a id="sym-569307"></a>

## PCGInstanceDataPackerBase::FPackedDataCommonParams::ValidateOffsets

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGInstanceDataPackerBase.cpp, строка 18 · function

```
bool PCGInstanceDataPackerBase::FPackedDataCommonParams::ValidateOffsets(int32 OffsetIndex,int32 NumOfCustomFloats) const
```

Границы Ctags · строки 18–34

```
20 Если (!OptionalOffsets.IsValidIndex(OffsetIndex))
22   Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("InvalidOffsetIndex", "[PCGInstanceDataPackerBase::ValidateOffsets] Offsets are expected to be at least {0} elements."), OffsetIndex), OptionalContext)
23   Возвращает false
25 Иначе
25   Если (OptionalOffsets[OffsetIndex] < NumOfCustomFloats)
27     Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("InvalidOffset", "[PCGInstanceDataPackerBase::ValidateOffsets] Offset {0} at index {1} is too small for the number of expected floats ({2})"), OptionalOffsets[OffsetIndex], OffsetIndex, NumOfCustomFloats), OptionalContext)
28     Возвращает false
30   Иначе
32     Возвращает true
```

<a id="sym-569308"></a>

## PCGInstanceDataPackerBase::FPackedDataCommonParams::ValidateNumOfFloats

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGInstanceDataPackerBase.cpp, строка 36 · function

```
bool PCGInstanceDataPackerBase::FPackedDataCommonParams::ValidateNumOfFloats(int32 NumOfCustomFloats) const
```

Границы Ctags · строки 36–49

```
38 Вызывает check(OutPackedCustomData)
40 Если (OutPackedCustomData->NumCustomDataFloats != 0 && OutPackedCustomData->NumCustomDataFloats < NumOfCustomFloats)
42   Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("NotEnoughFloats", "[PCGInstanceDataPackerBase::ValidateNumOfFloats] Expected to have at least {0} custom floats, but was explicitly set to {1}, which is not enough."), NumOfCustomFloats, OutPackedCustomData->NumCustomDataFloats), OptionalContext)
43   Возвращает false
45 Иначе
47   Возвращает true
```

<a id="sym-569309"></a>

## PCGInstanceDataPackerBase::FPackedDataCommonParams::ZeroOutCustomData

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGInstanceDataPackerBase.cpp, строка 51 · function

```
void PCGInstanceDataPackerBase::FPackedDataCommonParams::ZeroOutCustomData()
```

Границы Ctags · строки 51–57

```
53 Если (OutPackedCustomData)
55   Вызывает OutPackedCustomData->CustomData.SetNumZeroed(OutPackedCustomData->NumCustomDataFloats * NumInstances)
```

<a id="sym-569310"></a>

## PCGInstanceDataPackerBase::PackCustomDataFromAccessors

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGInstanceDataPackerBase.cpp, строка 59 · function

```
void PCGInstanceDataPackerBase::PackCustomDataFromAccessors(FPackedDataFromAccessorParams & InParams)
```

AST · строки 59–245

```
61 Вызывает check(InParams.CommonParams.OutPackedCustomData)
62 Объявляет — FPCGPackedCustomData& OutPackedCustomData = *InParams.CommonParams.OutPackedCustomData;
64 Объявляет — const int32 NumInstances = InParams.CommonParams.NumInstances;
65 Объявляет — const int32 TotalNumCustomDataFloats = OutPackedCustomData.NumCustomDataFloats * NumInstances;
68 Объявляет — auto ZeroOut = [&InParams]() { InParams.CommonParams.ZeroOutCustomData(); };
73 Если (!ensure(InParams.Accessors.Num() == InParams.AccessorKeys.Num() || (InParams.AccessorKeys.Num() == 1)))
75   Вызывает ZeroOut()
76   Завершает вызов без значения
79 Если (!Algo::AllOf(InParams.Accessors) || !Algo::AllOf(InParams.AccessorKeys))
81   Вызывает ZeroOut()
82   Завершает вызов без значения
85 Объявляет — TConstArrayView<int32> OptionalOffsets = InParams.CommonParams.OptionalOffsets;
88 Если (!ensure(OptionalOffsets.IsEmpty() || (InParams.Accessors.Num() == OptionalOffsets.Num())))
91   Вызывает ZeroOut()
92   Завершает вызов без значения
95 Вызывает OutPackedCustomData.CustomData.SetNumUninitialized(TotalNumCustomDataFloats)
97 Если (TotalNumCustomDataFloats == 0)
99   Завершает вызов без значения
102 Если (!OptionalOffsets.IsEmpty())
104   Вызывает OutPackedCustomData.Mask.Init(false, OutPackedCustomData.NumCustomDataFloats)
109 Объявляет — int AccessorPackedIndex = 0;
110 Объявляет — const EPCGAttributeAccessorFlags Flags = EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible;
112 Цикл — for (int AccessorIndex = 0; AccessorIndex < InParams.Accessors.Num(); ++AccessorIndex)
114   Объявляет — const IPCGAttributeAccessor* Accessor = InParams.Accessors[AccessorIndex].Get();
115   Объявляет — const IPCGAttributeAccessorKeys* Keys = InParams.AccessorKeys.Num() == 1 ? InParams.AccessorKeys[0].Get() : InParams.AccessorKeys[AccessorIndex].Get();
117   Если (!OptionalOffsets.IsEmpty())
120     Объявляет — const int32 Offset = OptionalOffsets[AccessorIndex];
121     Объявляет — const int32 TypePackingSize = GetTypePackingSize(Accessor->GetUnderlyingType());
122     Если (Offset < AccessorPackedIndex || (Offset + TypePackingSize) > OutPackedCustomData.NumCustomDataFloats)
124       Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("InvalidOffsets", "While packing custom data, offsets are overlapping or out of bounds."), InParams.CommonParams.OptionalContext)
125       Вызывает ZeroOut()
126       Завершает вызов без значения
129     Записывает в AccessorPackedIndex значение OptionalOffsets[AccessorIndex]
130     Вызывает OutPackedCustomData.Mask.SetRange(AccessorPackedIndex, TypePackingSize, true)
133   Вызывает check(Accessor && Keys)
135   Выбор ветви — switch (Accessor->GetUnderlyingType())
137     Ветка PCG::Private::MetadataTypes<bool>::Id
138     Ветка PCG::Private::MetadataTypes<float>::Id
139     Ветка PCG::Private::MetadataTypes<double>::Id
140     Ветка PCG::Private::MetadataTypes<int32>::Id
141     Ветка PCG::Private::MetadataTypes<int64>::Id
143       Объявляет — auto PackFloats = [&OutPackedCustomData, AccessorPackedIndex](float Value, int32 Index) { const int PackedIndex = Index * OutPackedCustomData.NumCustomDataFloats + AccessorPackedIndex; OutPackedCustomData.CustomData[PackedIndex] = Value; };
149       Вызывает ensure(PCGMetadataElementCommon::ApplyOnAccessor<float>(*Keys, *Accessor, PackFloats, Flags, PCGMetadataElementCommon::DefaultChunkSize, NumInstances))
151       Обновляет AccessorPackedIndex операцией += с 1
153       Выходит из ближайшего цикла или switch — break;
155     Ветка PCG::Private::MetadataTypes<FRotator>::Id
157       Объявляет — auto PackFloats = [&OutPackedCustomData, AccessorPackedIndex](const FRotator& Value, int32 Index) { const int PackedIndex = Index * OutPackedCustomData.NumCustomDataFloats + AccessorPackedIndex; OutPackedCustomData.CustomData[PackedIndex + 0] = static_cast<float>(Value.Roll); OutPackedCustomData.CustomData[PackedIndex + 1] = static_cast<float>(Value.Pitch); OutPackedCustomData.CustomData[PackedIndex + 2] = static_cast<float>(Value.Yaw); };
166       Вызывает ensure(PCGMetadataElementCommon::ApplyOnAccessor<FRotator>(*Keys, *Accessor, PackFloats, Flags, PCGMetadataElementCommon::DefaultChunkSize, NumInstances))
168       Обновляет AccessorPackedIndex операцией += с 3
170       Выходит из ближайшего цикла или switch — break;
172     Ветка PCG::Private::MetadataTypes<FVector2D>::Id
174       Объявляет — auto PackFloats = [&OutPackedCustomData, AccessorPackedIndex](const FVector2D& Value, int32 Index) { const int PackedIndex = Index * OutPackedCustomData.NumCustomDataFloats + AccessorPackedIndex; OutPackedCustomData.CustomData[PackedIndex + 0] = static_cast<float>(Value.X); OutPackedCustomData.CustomData[PackedIndex + 1] = static_cast<float>(Value.Y); };
182       Вызывает ensure(PCGMetadataElementCommon::ApplyOnAccessor<FVector2D>(*Keys, *Accessor, PackFloats, Flags, PCGMetadataElementCommon::DefaultChunkSize, NumInstances))
184       Обновляет AccessorPackedIndex операцией += с 2
186       Выходит из ближайшего цикла или switch — break;
188     Ветка PCG::Private::MetadataTypes<FVector>::Id
190       Объявляет — auto PackFloats = [&OutPackedCustomData, AccessorPackedIndex](const FVector& Value, int32 Index) { const int PackedIndex = Index * OutPackedCustomData.NumCustomDataFloats + AccessorPackedIndex; OutPackedCustomData.CustomData[PackedIndex + 0] = static_cast<float>(Value.X); OutPackedCustomData.CustomData[PackedIndex + 1] = static_cast<float>(Value.Y); OutPackedCustomData.CustomData[PackedIndex + 2] = static_cast<float>(Value.Z); };
199       Вызывает ensure(PCGMetadataElementCommon::ApplyOnAccessor<FVector>(*Keys, *Accessor, PackFloats, Flags, PCGMetadataElementCommon::DefaultChunkSize, NumInstances))
201       Обновляет AccessorPackedIndex операцией += с 3
203       Выходит из ближайшего цикла или switch — break;
205     Ветка PCG::Private::MetadataTypes<FVector4>::Id
207       Объявляет — auto PackFloats = [&OutPackedCustomData, AccessorPackedIndex](const FVector4& Value, int32 Index) { const int PackedIndex = Index * OutPackedCustomData.NumCustomDataFloats + AccessorPackedIndex; OutPackedCustomData.CustomData[PackedIndex + 0] = static_cast<float>(Value.X); OutPackedCustomData.CustomData[PackedIndex + 1] = static_cast<float>(Value.Y); OutPackedCustomData.CustomData[PackedIndex + 2] = static_cast<float>(Value.Z); OutPackedCustomData.CustomData[PackedIndex + 3] = static_cast<float>(Value.W); };
217       Вызывает ensure(PCGMetadataElementCommon::ApplyOnAccessor<FVector4>(*Keys, *Accessor, PackFloats, Flags, PCGMetadataElementCommon::DefaultChunkSize, NumInstances))
219       Обновляет AccessorPackedIndex операцией += с 4
221       Выходит из ближайшего цикла или switch — break;
223     Ветка PCG::Private::MetadataTypes<FQuat>::Id
225       Объявляет — auto PackFloats = [&OutPackedCustomData, AccessorPackedIndex](const FQuat& Value, int32 Index) { const int PackedIndex = Index * OutPackedCustomData.NumCustomDataFloats + AccessorPackedIndex; OutPackedCustomData.CustomData[PackedIndex + 0] = static_cast<float>(Value.X); OutPackedCustomData.CustomData[PackedIndex + 1] = static_cast<float>(Value.Y); OutPackedCustomData.CustomData[PackedIndex + 2] = static_cast<float>(Value.Z); OutPackedCustomData.CustomData[PackedIndex + 3] = static_cast<float>(Value.W); };
235       Вызывает ensure(PCGMetadataElementCommon::ApplyOnAccessor<FQuat>(*Keys, *Accessor, PackFloats, Flags, PCGMetadataElementCommon::DefaultChunkSize, NumInstances))
237       Обновляет AccessorPackedIndex операцией += с 4
239       Выходит из ближайшего цикла или switch — break;
241     Ветка default
242       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-569311"></a>

## PCGInstanceDataPackerBase::PackCustomDataFromAccessors::__anonf41ab6640102

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGInstanceDataPackerBase.cpp, строка 69 · function

```
PCGInstanceDataPackerBase::PackCustomDataFromAccessors::__anonf41ab6640102()
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [&InParams]
70 Вызывает InParams.CommonParams.ZeroOutCustomData()
```

<a id="sym-569312"></a>

## PCGInstanceDataPackerBase::PackCustomDataFromAccessors::__anonf41ab6640202

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGInstanceDataPackerBase.cpp, строка 144 · function

```
PCGInstanceDataPackerBase::PackCustomDataFromAccessors::__anonf41ab6640202(float Value, int32 Index)
```

Лямбда AST · строки 144–147

```
143 Захват лямбды — [&OutPackedCustomData, AccessorPackedIndex]
145 Объявляет — const int PackedIndex = Index * OutPackedCustomData.NumCustomDataFloats + AccessorPackedIndex;
146 Записывает в OutPackedCustomData.CustomData[PackedIndex] значение Value
```

<a id="sym-569313"></a>

## PCGInstanceDataPackerBase::PackCustomDataFromAccessors::__anonf41ab6640302

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGInstanceDataPackerBase.cpp, строка 158 · function

```
PCGInstanceDataPackerBase::PackCustomDataFromAccessors::__anonf41ab6640302(const FRotator& Value, int32 Index)
```

Лямбда AST · строки 158–164

```
157 Захват лямбды — [&OutPackedCustomData, AccessorPackedIndex]
159 Объявляет — const int PackedIndex = Index * OutPackedCustomData.NumCustomDataFloats + AccessorPackedIndex;
161 Записывает в OutPackedCustomData.CustomData[PackedIndex + 0] значение static_cast<float>(Value.Roll)
162 Записывает в OutPackedCustomData.CustomData[PackedIndex + 1] значение static_cast<float>(Value.Pitch)
163 Записывает в OutPackedCustomData.CustomData[PackedIndex + 2] значение static_cast<float>(Value.Yaw)
```

<a id="sym-569314"></a>

## PCGInstanceDataPackerBase::PackCustomDataFromAccessors::__anonf41ab6640402

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGInstanceDataPackerBase.cpp, строка 175 · function

```
PCGInstanceDataPackerBase::PackCustomDataFromAccessors::__anonf41ab6640402(const FVector2D& Value, int32 Index)
```

Лямбда AST · строки 175–180

```
174 Захват лямбды — [&OutPackedCustomData, AccessorPackedIndex]
176 Объявляет — const int PackedIndex = Index * OutPackedCustomData.NumCustomDataFloats + AccessorPackedIndex;
178 Записывает в OutPackedCustomData.CustomData[PackedIndex + 0] значение static_cast<float>(Value.X)
179 Записывает в OutPackedCustomData.CustomData[PackedIndex + 1] значение static_cast<float>(Value.Y)
```

<a id="sym-569315"></a>

## PCGInstanceDataPackerBase::PackCustomDataFromAccessors::__anonf41ab6640502

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGInstanceDataPackerBase.cpp, строка 191 · function

```
PCGInstanceDataPackerBase::PackCustomDataFromAccessors::__anonf41ab6640502(const FVector& Value, int32 Index)
```

Лямбда AST · строки 191–197

```
190 Захват лямбды — [&OutPackedCustomData, AccessorPackedIndex]
192 Объявляет — const int PackedIndex = Index * OutPackedCustomData.NumCustomDataFloats + AccessorPackedIndex;
194 Записывает в OutPackedCustomData.CustomData[PackedIndex + 0] значение static_cast<float>(Value.X)
195 Записывает в OutPackedCustomData.CustomData[PackedIndex + 1] значение static_cast<float>(Value.Y)
196 Записывает в OutPackedCustomData.CustomData[PackedIndex + 2] значение static_cast<float>(Value.Z)
```

<a id="sym-569316"></a>

## PCGInstanceDataPackerBase::PackCustomDataFromAccessors::__anonf41ab6640602

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGInstanceDataPackerBase.cpp, строка 208 · function

```
PCGInstanceDataPackerBase::PackCustomDataFromAccessors::__anonf41ab6640602(const FVector4& Value, int32 Index)
```

Лямбда AST · строки 208–215

```
207 Захват лямбды — [&OutPackedCustomData, AccessorPackedIndex]
209 Объявляет — const int PackedIndex = Index * OutPackedCustomData.NumCustomDataFloats + AccessorPackedIndex;
211 Записывает в OutPackedCustomData.CustomData[PackedIndex + 0] значение static_cast<float>(Value.X)
212 Записывает в OutPackedCustomData.CustomData[PackedIndex + 1] значение static_cast<float>(Value.Y)
213 Записывает в OutPackedCustomData.CustomData[PackedIndex + 2] значение static_cast<float>(Value.Z)
214 Записывает в OutPackedCustomData.CustomData[PackedIndex + 3] значение static_cast<float>(Value.W)
```

<a id="sym-569317"></a>

## PCGInstanceDataPackerBase::PackCustomDataFromAccessors::__anonf41ab6640702

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGInstanceDataPackerBase.cpp, строка 226 · function

```
PCGInstanceDataPackerBase::PackCustomDataFromAccessors::__anonf41ab6640702(const FQuat& Value, int32 Index)
```

Лямбда AST · строки 226–233

```
225 Захват лямбды — [&OutPackedCustomData, AccessorPackedIndex]
227 Объявляет — const int PackedIndex = Index * OutPackedCustomData.NumCustomDataFloats + AccessorPackedIndex;
229 Записывает в OutPackedCustomData.CustomData[PackedIndex + 0] значение static_cast<float>(Value.X)
230 Записывает в OutPackedCustomData.CustomData[PackedIndex + 1] значение static_cast<float>(Value.Y)
231 Записывает в OutPackedCustomData.CustomData[PackedIndex + 2] значение static_cast<float>(Value.Z)
232 Записывает в OutPackedCustomData.CustomData[PackedIndex + 3] значение static_cast<float>(Value.W)
```

<a id="sym-569318"></a>

## PCGInstanceDataPackerBase::PackCustomDataFromAttributes

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGInstanceDataPackerBase.cpp, строка 247 · function

```
void PCGInstanceDataPackerBase::PackCustomDataFromAttributes(FPackedDataFromAttributesParams & InParams)
```

AST · строки 247–387

```
249 Вызывает check(InParams.CommonParams.OutPackedCustomData)
251 Если (!InParams.InData || InParams.CommonParams.NumInstances <= 0 || !InParams.InData->ConstMetadata())
253   Завершает вызов без значения
256 Если (InParams.Attributes.IsEmpty() && !InParams.AttributeIdentifiers.IsEmpty())
259   Объявляет — TArray<const FPCGMetadataAttributeBase*> Attributes;
260   Вызывает Attributes.Reserve(InParams.AttributeIdentifiers.Num())
261   Перебор — for (const FPCGAttributeIdentifier& AttributeIdentifier : InParams.AttributeIdentifiers)
263     Объявляет — const FPCGMetadataAttributeBase* Attribute = InParams.InData->ConstMetadata()->GetConstAttribute(AttributeIdentifier);
264     Если (Attribute)
266       Вызывает Attributes.Add(Attribute)
270   Если (Attributes.IsEmpty())
273     Вызывает InParams.CommonParams.ZeroOutCustomData()
274     Завершает вызов без значения
277   Записывает в InParams.Attributes значение Attributes
278   Возвращает PackCustomDataFromAttributes(InParams)
281 Если (!Algo::AllOf(InParams.Attributes) || InParams.Attributes.IsEmpty())
283   Вызывает InParams.CommonParams.ZeroOutCustomData()
284   Завершает вызов без значения
287 Если (!InParams.CommonParams.OptionalOffsets.IsEmpty() && (InParams.CommonParams.OptionalOffsets.Num() != InParams.Attributes.Num()))
289   Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("MismatchOffsetSelectors2", "[PCGInstanceDataPackerBase::PackCustomDataFromAttributes] There is a mismatch between the number of attributes ({0}) and offsets ({1})"), InParams.Attributes.Num(), InParams.CommonParams.OptionalOffsets.Num()), InParams.CommonParams.OptionalContext)
292   Вызывает InParams.CommonParams.ZeroOutCustomData()
293   Завершает вызов без значения
297 Объявляет — const bool bHasMultiDomain = Algo::AnyOf(InParams.Attributes, [FirstAttribute = InParams.Attributes[0]](const FPCGMetadataAttributeBase* Attribute) { return Attribute->GetMetadataDomain() != FirstAttribute->GetMetadataDomain(); });
299 Если (bHasMultiDomain && !InParams.OptionalIndices.IsEmpty())
301   Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("MultiDomainWithIndices", "Provided attributes are on multiple domains, while providing custom indices. This is unsupported."), InParams.CommonParams.OptionalContext)
302   Вызывает InParams.CommonParams.ZeroOutCustomData()
303   Завершает вызов без значения
306 Объявляет — TArray<TUniquePtr<const IPCGAttributeAccessor>> Accessors;
307 Объявляет — TArray<TUniquePtr<const IPCGAttributeAccessorKeys>> AccessorKeys;
308 Объявляет — TArray<const PCGMetadataEntryKey> FilteredKeys;
310 Объявляет — int32 NumCustomDataFloats = 0;
313 Если (!InParams.OptionalIndices.IsEmpty())
315   Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys> TempKey = PCGAttributeAccessorHelpers::CreateConstKeys(InParams.Attributes[0]);
316   Вызывает check(TempKey)
318   Объявляет — TArray<const PCGMetadataEntryKey*> AllKeys;
319   Вызывает FilteredKeys.Empty(InParams.OptionalIndices.Num())
321   Если (TempKey->GetKeys<PCGMetadataEntryKey>(0, AllKeys))
323     Вызывает Algo::Transform(InParams.OptionalIndices, FilteredKeys, [&AllKeys](const int32 Index) { return AllKeys.IsValidIndex(Index) ? *AllKeys[Index] : PCGInvalidEntryKey; })
324     Вызывает AccessorKeys.Emplace(MakeUnique<FPCGAttributeAccessorKeysEntries>(FilteredKeys))
326   Иначе
328     Вызывает AccessorKeys.Emplace(MoveTemp(TempKey))
332 Цикл — for (int32 i = 0; i < InParams.Attributes.Num(); ++i)
334   Объявляет — const FPCGMetadataAttributeBase* Attribute = InParams.Attributes[i];
335   Вызывает check(Attribute)
336   Если (!InParams.CommonParams.OptionalOffsets.IsEmpty())
338     Если (!InParams.CommonParams.ValidateOffsets(i, NumCustomDataFloats))
340       Завершает вызов без значения
343     Записывает в NumCustomDataFloats значение InParams.CommonParams.OptionalOffsets[i]
346   Объявляет — const FPCGMetadataDomain* MetadataDomain = Attribute->GetMetadataDomain();
348   Если (Attribute && AddTypeToPacking(Attribute->GetTypeId(), NumCustomDataFloats))
350     Вызывает Accessors.Emplace(PCGAttributeAccessorHelpers::CreateConstAccessor(Attribute, MetadataDomain))
352     Если (bHasMultiDomain)
354       Вызывает AccessorKeys.Emplace(PCGAttributeAccessorHelpers::CreateConstKeys(Attribute))
359 Если (Accessors.IsEmpty())
361   Вызывает InParams.CommonParams.ZeroOutCustomData()
362   Завершает вызов без значения
366 Если (InParams.CommonParams.OutPackedCustomData->NumCustomDataFloats != 0)
368   Если (!InParams.CommonParams.ValidateNumOfFloats(NumCustomDataFloats))
370     Вызывает InParams.CommonParams.ZeroOutCustomData()
371     Завершает вызов без значения
374 Иначе
376   Записывает в InParams.CommonParams.OutPackedCustomData->NumCustomDataFloats значение NumCustomDataFloats
379 Объявляет — FPackedDataFromAccessorParams Params = { .CommonParams = InParams.CommonParams, .Accessors = MakeConstArrayView(Accessors), .AccessorKeys = MakeConstArrayView(AccessorKeys), };
386 Вызывает PackCustomDataFromAccessors(Params)
```

<a id="sym-569319"></a>

## PCGInstanceDataPackerBase::PackCustomDataFromAttributes::__anonf41ab6640802

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGInstanceDataPackerBase.cpp, строка 297 · function

```
PCGInstanceDataPackerBase::PackCustomDataFromAttributes::__anonf41ab6640802(const FPCGMetadataAttributeBase* Attribute)
```

Лямбда AST · строки 297–297

```
297 Захват лямбды — [FirstAttribute = InParams.Attributes[0]]
297 Возвращает Attribute->GetMetadataDomain() != FirstAttribute->GetMetadataDomain()
```

<a id="sym-569320"></a>

## PCGInstanceDataPackerBase::PackCustomDataFromAttributes::__anonf41ab6640902

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGInstanceDataPackerBase.cpp, строка 323 · function

```
PCGInstanceDataPackerBase::PackCustomDataFromAttributes::__anonf41ab6640902(const int32 Index)
```

Лямбда AST · строки 323–323

```
323 Захват лямбды — [&AllKeys]
323 Возвращает AllKeys.IsValidIndex(Index) ? *AllKeys[Index] : PCGInvalidEntryKey
```

<a id="sym-569321"></a>

## PCGInstanceDataPackerBase::PackCustomData

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGInstanceDataPackerBase.cpp, строка 389 · function

```
void PCGInstanceDataPackerBase::PackCustomData(FPackedDataParams & InParams)
```

AST · строки 389–473

```
391 Вызывает check(InParams.CommonParams.OutPackedCustomData)
393 Если (!InParams.InData || InParams.CommonParams.NumInstances <= 0 || !InParams.InData->ConstMetadata())
395   Вызывает InParams.CommonParams.ZeroOutCustomData()
396   Завершает вызов без значения
399 Если (!InParams.CommonParams.OptionalOffsets.IsEmpty() && (InParams.CommonParams.OptionalOffsets.Num() != InParams.Selectors.Num()))
401   Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("MismatchOffsetSelectors", "[PCGInstanceDataPackerBase::PackCustomData] There is a mismatch between the number of selectors ({0}) and offsets ({1})"), InParams.Selectors.Num(), InParams.CommonParams.OptionalOffsets.Num()), InParams.CommonParams.OptionalContext)
403   Вызывает InParams.CommonParams.ZeroOutCustomData()
404   Завершает вызов без значения
407 Объявляет — TArray<TUniquePtr<const IPCGAttributeAccessor>> Accessors;
408 Объявляет — TArray<TUniquePtr<const IPCGAttributeAccessorKeys>> AccessorKeys;
410 Объявляет — int32 NumCustomDataFloats = 0;
412 Цикл — for (int32 i = 0; i < InParams.Selectors.Num(); ++i)
414   Объявляет — const FPCGAttributePropertyInputSelector& Selector = InParams.Selectors[i];
416   Если (!InParams.CommonParams.OptionalOffsets.IsEmpty())
418     Если (!InParams.CommonParams.ValidateOffsets(i, NumCustomDataFloats))
420       Вызывает InParams.CommonParams.ZeroOutCustomData()
421       Завершает вызов без значения
424     Записывает в NumCustomDataFloats значение InParams.CommonParams.OptionalOffsets[i]
427   Объявляет — FPCGAttributePropertyInputSelector FinalSelector = Selector.CopyAndFixLast(InParams.InData);
429   Объявляет — TUniquePtr<const IPCGAttributeAccessor> Accessor = PCGAttributeAccessorHelpers::CreateConstAccessor(InParams.InData, FinalSelector);
430   Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys> Keys = PCGAttributeAccessorHelpers::CreateConstKeys(InParams.InData, FinalSelector);
432   Если (!Accessor || !Keys)
434     Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(FinalSelector, InParams.CommonParams.OptionalContext)
435     Переходит к следующей итерации — continue;
438   Если (AddTypeToPacking(Accessor->GetUnderlyingType(), NumCustomDataFloats))
440     Вызывает Accessors.Emplace(MoveTemp(Accessor))
441     Вызывает AccessorKeys.Emplace(MoveTemp(Keys))
445 Если (Accessors.IsEmpty())
447   Вызывает InParams.CommonParams.ZeroOutCustomData()
448   Завершает вызов без значения
452 Если (InParams.CommonParams.OutPackedCustomData->NumCustomDataFloats != 0)
454   Если (!InParams.CommonParams.ValidateNumOfFloats(NumCustomDataFloats))
456     Вызывает InParams.CommonParams.ZeroOutCustomData()
457     Завершает вызов без значения
460 Иначе
462   Записывает в InParams.CommonParams.OutPackedCustomData->NumCustomDataFloats значение NumCustomDataFloats
465 Объявляет — FPackedDataFromAccessorParams Params = { .CommonParams = InParams.CommonParams, .Accessors = MakeConstArrayView(Accessors), .AccessorKeys = MakeConstArrayView(AccessorKeys) };
472 Вызывает PackCustomDataFromAccessors(Params)
```

<a id="sym-569322"></a>

## PCGInstanceDataPackerBase::AddTypeToPacking

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGInstanceDataPackerBase.cpp, строка 475 · function

```
bool PCGInstanceDataPackerBase::AddTypeToPacking(int TypeId,int32 & OutNumCustomDataFloats)
```

AST · строки 475–487

```
477 Объявляет — const int32 TypePackingSize = GetTypePackingSize(TypeId);
478 Если (TypePackingSize > 0)
480   Обновляет OutNumCustomDataFloats операцией += с TypePackingSize
481   Возвращает true
483 Иначе
485   Возвращает false
```

<a id="sym-569323"></a>

## PCGInstanceDataPackerBase::GetTypePackingSize

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGInstanceDataPackerBase.cpp, строка 489 · function

```
int32 PCGInstanceDataPackerBase::GetTypePackingSize(int TypeId)
```

AST · строки 489–510

```
491 Выбор ветви — switch (TypeId)
493   Ветка PCG::Private::MetadataTypes<bool>::Id
494   Ветка PCG::Private::MetadataTypes<float>::Id
495   Ветка PCG::Private::MetadataTypes<double>::Id
496   Ветка PCG::Private::MetadataTypes<int32>::Id
497   Ветка PCG::Private::MetadataTypes<int64>::Id
498     Возвращает 1
499   Ветка PCG::Private::MetadataTypes<FVector2D>::Id
500     Возвращает 2
501   Ветка PCG::Private::MetadataTypes<FRotator>::Id
502   Ветка PCG::Private::MetadataTypes<FVector>::Id
503     Возвращает 3
504   Ветка PCG::Private::MetadataTypes<FVector4>::Id
505   Ветка PCG::Private::MetadataTypes<FQuat>::Id
506     Возвращает 4
507   Ветка default
508     Возвращает 0
```

<a id="sym-569324"></a>

## FPCGPackedCustomData::GetViewForIndex

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGInstanceDataPackerBase.cpp, строка 512 · function

```
TConstArrayView<float> FPCGPackedCustomData::GetViewForIndex(int32 Index) const
```

AST · строки 512–523

```
515 Если (NumCustomDataFloats == 0 || (Index + 1) * NumCustomDataFloats > CustomData.Num())
517   Возвращает {}
519 Иначе
521   Возвращает MakeConstArrayView(CustomData.GetData() + (Index * NumCustomDataFloats), NumCustomDataFloats)
```

<a id="sym-569325"></a>

## FPCGPackedCustomData::Reset

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGInstanceDataPackerBase.cpp, строка 525 · function

```
void FPCGPackedCustomData::Reset()
```

AST · строки 525–530

```
527 Записывает в NumCustomDataFloats значение 0
528 Вызывает CustomData.Reset()
529 Вызывает Mask.Reset()
```

<a id="sym-569326"></a>

## UPCGInstanceDataPackerBase::PackInstances_Implementation

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGInstanceDataPackerBase.cpp, строка 532 · function

```
void UPCGInstanceDataPackerBase::PackInstances_Implementation(FPCGContext & Context,const UPCGSpatialData * InSpatialData,const FPCGMeshInstanceList & InstanceList,FPCGPackedCustomData & OutPackedCustomData) const
```

AST · строки 532–535

```
534 Вызывает PCGE_LOG_C(Error, GraphAndLog, &Context, LOCTEXT("InstanceDataPackerBaseFailed", "Unable to execute InstanceDataPacker pure virtual base function, override the PackInstances function or use a default implementation."))
```

<a id="sym-569327"></a>

## UPCGInstanceDataPackerBase::PackCustomDataFromAttributes

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGInstanceDataPackerBase.cpp, строка 537 · function

```
void UPCGInstanceDataPackerBase::PackCustomDataFromAttributes(const FPCGMeshInstanceList & InstanceList,const UPCGMetadata * Metadata,const TArray<FName> & AttributeNames,FPCGPackedCustomData & OutPackedCustomData) const
```

AST · строки 537–554

```
539 Объявляет — const TArray<FPCGAttributeIdentifier> AttributeIdentifiers = FPCGAttributeIdentifier::TransformNameArray(AttributeNames);
541 Объявляет — PCGInstanceDataPackerBase::FPackedDataFromAttributesParams Params = { .CommonParams = { .NumInstances = InstanceList.InstancesIndices.Num(), .OutPackedCustomData = &OutPackedCustomData, }, .OptionalIndices = MakeConstArrayView(InstanceList.InstancesIndices), .InData = InstanceList.PointData.Get(), .AttributeIdentifiers = MakeConstArrayView(AttributeIdentifiers) };
553 Возвращает PCGInstanceDataPackerBase::PackCustomDataFromAttributes(Params)
```

<a id="sym-569328"></a>

## UPCGInstanceDataPackerBase::PackCustomDataFromAttributes

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGInstanceDataPackerBase.cpp, строка 556 · function

```
void UPCGInstanceDataPackerBase::PackCustomDataFromAttributes(const FPCGMeshInstanceList & InstanceList,const TArray<const FPCGMetadataAttributeBase * > & Attributes,FPCGPackedCustomData & OutPackedCustomData) const
```

AST · строки 556–571

```
558 Объявляет — PCGInstanceDataPackerBase::FPackedDataFromAttributesParams Params = { .CommonParams = { .NumInstances = InstanceList.InstancesIndices.Num(), .OutPackedCustomData = &OutPackedCustomData, }, .OptionalIndices = MakeConstArrayView(InstanceList.InstancesIndices), .InData = InstanceList.PointData.Get(), .Attributes = Attributes };
570 Возвращает PCGInstanceDataPackerBase::PackCustomDataFromAttributes(Params)
```

<a id="sym-569329"></a>

## UPCGInstanceDataPackerBase::PackCustomDataFromAccessors

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGInstanceDataPackerBase.cpp, строка 573 · function

```
void UPCGInstanceDataPackerBase::PackCustomDataFromAccessors(const FPCGMeshInstanceList & InstanceList,TArray<TUniquePtr<const IPCGAttributeAccessor>> Accessors,TArray<TUniquePtr<const IPCGAttributeAccessorKeys>> AccessorKeys,FPCGPackedCustomData & OutPackedCustomData) const
```

AST · строки 573–590

```
578 Объявляет — PCGInstanceDataPackerBase::FPackedDataFromAccessorParams Params = { .CommonParams = { .NumInstances = InstanceList.InstancesIndices.Num(), .OutPackedCustomData = &OutPackedCustomData, }, .Accessors = MakeConstArrayView(Accessors), .AccessorKeys = MakeConstArrayView(AccessorKeys), };
589 Возвращает PCGInstanceDataPackerBase::PackCustomDataFromAccessors(Params)
```

<a id="sym-569330"></a>

## UPCGInstanceDataPackerByAttribute::PostLoad

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGInstanceDataPackerByAttribute.cpp, строка 17 · function

```
void UPCGInstanceDataPackerByAttribute::PostLoad()
```

AST с фрагментами · строки 17–30

```
19 Вызывает Super::PostLoad()
21 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
28 Вызывает AttributeNames.Reset()
29 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-569331"></a>

## UPCGInstanceDataPackerByAttribute::PackInstances_Implementation

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGInstanceDataPackerByAttribute.cpp, строка 33 · function

```
void UPCGInstanceDataPackerByAttribute::PackInstances_Implementation(FPCGContext & Context,const UPCGSpatialData * InSpatialData,const FPCGMeshInstanceList & InstanceList,FPCGPackedCustomData & OutPackedCustomData) const
```

AST · строки 33–84

```
35 Если (!InSpatialData || !InSpatialData->Metadata)
37   Вызывает PCGLog::InputOutput::LogInvalidInputDataError(&Context)
38   Завершает вызов без значения
41 Объявляет — TArray<TUniquePtr<const IPCGAttributeAccessor>> SelectedAccessors;
42 Объявляет — TArray<TUniquePtr<const IPCGAttributeAccessorKeys>> SelectedKeys;
44 Вызывает SelectedAccessors.Reserve(AttributeSelectors.Num())
45 Вызывает SelectedKeys.Reserve(AttributeSelectors.Num())
48 Перебор — for (const FPCGAttributePropertyInputSelector& Selector : AttributeSelectors)
50   Объявляет — TUniquePtr<const IPCGAttributeAccessor> Accessor = PCGAttributeAccessorHelpers::CreateConstAccessor(InSpatialData, Selector);
51   Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys> Keys;
52   Объявляет — const UPCGBasePointData* PointData = InstanceList.PointData.Get();
53   Объявляет — TArray<const PCGMetadataEntryKey> ExtractedKeys;
55   Если (InSpatialData == PointData)
57     Записывает в Keys значение MakeUnique<const FPCGAttributeAccessorKeysPointsSubset>(PointData, InstanceList.InstancesIndices)
59   Иначе
62     Вызывает ExtractedKeys.Reserve(InstanceList.InstancesIndices.Num())
63     Вызывает Algo::Transform(InstanceList.InstancesIndices, ExtractedKeys, [](const int32 Index) -> PCGMetadataEntryKey{ return Index; })
64     Записывает в Keys значение MakeUnique<const FPCGAttributeAccessorKeysEntries>(ExtractedKeys)
67   Если (!Accessor.IsValid() || !Keys.IsValid())
69     Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(Selector, &Context)
70     Переходит к следующей итерации — continue;
73   Если (!AddTypeToPacking(Accessor->GetUnderlyingType(), OutPackedCustomData))
75     Вызывает PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("AttributeInvalidType", "Attribute/property '{0}' is not a valid type - skipped."), Selector.GetDisplayText()), &Context)
76     Переходит к следующей итерации — continue;
79   Вызывает SelectedAccessors.Add(std::move(Accessor))
80   Вызывает SelectedKeys.Add(std::move(Keys))
83 Вызывает PackCustomDataFromAccessors(InstanceList, std::move(SelectedAccessors), std::move(SelectedKeys), OutPackedCustomData)
```

<a id="sym-569332"></a>

## UPCGInstanceDataPackerByAttribute::PackInstances_Implementation::__anonf2cb3d580102

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGInstanceDataPackerByAttribute.cpp, строка 63 · function

```
PCGMetadataEntryKey UPCGInstanceDataPackerByAttribute::PackInstances_Implementation::__anonf2cb3d580102(const int32 Index)
```

Лямбда AST · строки 63–63

```
63 Захват лямбды — []
63 Возвращает Index
```

<a id="sym-569333"></a>

## UPCGInstanceDataPackerByAttribute::GetAttributeNames

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGInstanceDataPackerByAttribute.cpp, строка 86 · function

```
bool UPCGInstanceDataPackerByAttribute::GetAttributeNames(TArray<FName> * OutNames)
```

AST · строки 86–97

```
88 Если (OutNames)
90   Перебор — for (const FPCGAttributePropertyInputSelector& AttributeSelector : AttributeSelectors)
92     Вызывает OutNames->Add(AttributeSelector.GetAttributeName())
96 Возвращает true
```

<a id="sym-569334"></a>

## UPCGInstanceDataPackerByAttribute::GetAttributeSelectors

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGInstanceDataPackerByAttribute.cpp, строка 99 · function

```
TOptional<TConstArrayView<FPCGAttributePropertyInputSelector>> UPCGInstanceDataPackerByAttribute::GetAttributeSelectors() const
```

Возвращает результат MakeConstArrayView с аргументами AttributeSelectors. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает MakeConstArrayView(AttributeSelectors)
```

<a id="sym-569335"></a>

## UPCGInstanceDataPackerByRegex::PackInstances_Implementation

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGInstanceDataPackerByRegex.cpp, строка 16 · function

```
void UPCGInstanceDataPackerByRegex::PackInstances_Implementation(FPCGContext & Context,const UPCGSpatialData * InSpatialData,const FPCGMeshInstanceList & InstanceList,FPCGPackedCustomData & OutPackedCustomData) const
```

AST · строки 16–68

```
18 Если (!InSpatialData || !InSpatialData->Metadata)
20   Вызывает PCGE_LOG_C(Error, GraphAndLog, &Context, LOCTEXT("InvalidInputData", "Invalid input data"))
21   Завершает вызов без значения
24 Объявляет — TArray<FName> AttributeNames;
25 Объявляет — TArray<EPCGMetadataTypes> AttributeTypes;
26 Вызывает InSpatialData->Metadata->GetAttributes(AttributeNames, AttributeTypes)
28 Объявляет — TArray<const FPCGMetadataAttributeBase*> SelectedAttributes;
29 Объявляет — TSet<PCGMetadataAttributeKey> FoundAttributes;
31 Перебор — for (const FString& Regex : RegexPatterns)
33   Объявляет — const FRegexPattern Pattern(Regex);
36   Цикл — for (int Index = 0; Index < AttributeNames.Num(); ++Index)
38     Объявляет — const FName& AttributeName = AttributeNames[Index];
39     Объявляет — FRegexMatcher RegexMatcher(Pattern, AttributeName.ToString());
41     Если (!RegexMatcher.FindNext())
43       Переходит к следующей итерации — continue;
46     Объявляет — const FPCGMetadataAttributeBase* AttributeBase = InSpatialData->Metadata->GetConstAttribute(AttributeName);
47     Вызывает check(AttributeBase)
50     Если (FoundAttributes.Contains(AttributeBase->AttributeId))
52       Переходит к следующей итерации — continue;
55     Вызывает FoundAttributes.Add(AttributeBase->AttributeId)
57     Если (!AddTypeToPacking(AttributeBase->GetTypeId(), OutPackedCustomData))
59       Вызывает PCGE_LOG_C(Warning, GraphAndLog, &Context, FText::Format(LOCTEXT("InvalidAttributeType", "Attribute name '{0}' is not of a valid type"), FText::FromName(AttributeName)))
60       Переходит к следующей итерации — continue;
63     Вызывает SelectedAttributes.Add(AttributeBase)
67 Вызывает PackCustomDataFromAttributes(InstanceList, SelectedAttributes, OutPackedCustomData)
```

<a id="sym-569336"></a>

## UPCGSkinnedMeshInstanceDataPackerBase::PackInstances_Implementation

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGSkinnedMeshInstanceDataPackerBase.cpp, строка 14 · function

```
void UPCGSkinnedMeshInstanceDataPackerBase::PackInstances_Implementation(FPCGContext & Context,const UPCGSpatialData * InSpatialData,const FPCGSkinnedMeshInstanceList & InstanceList,FPCGSkinnedMeshPackedCustomData & OutPackedCustomData) const
```

AST · строки 14–17

```
16 Вызывает PCGE_LOG_C(Error, GraphAndLog, &Context, NSLOCTEXT("PCGSkinnedMeshInstanceDataPackerBase", "SkinnedMeshInstanceDataPackerBaseFailed", "Unable to execute SkinnedMeshInstanceDataPacker pure virtual base function, override the PackInstances function or use a default implementation."))
```

<a id="sym-569337"></a>

## UPCGSkinnedMeshInstanceDataPackerBase::AddTypeToPacking

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGSkinnedMeshInstanceDataPackerBase.cpp, строка 19 · function

```
bool UPCGSkinnedMeshInstanceDataPackerBase::AddTypeToPacking(int TypeId,FPCGSkinnedMeshPackedCustomData & OutPackedCustomData) const
```

AST · строки 19–46

```
21 Выбор ветви — switch (TypeId)
23   Ветка PCG::Private::MetadataTypes<bool>::Id
24   Ветка PCG::Private::MetadataTypes<float>::Id
25   Ветка PCG::Private::MetadataTypes<double>::Id
26   Ветка PCG::Private::MetadataTypes<int32>::Id
27   Ветка PCG::Private::MetadataTypes<int64>::Id
28     Обновляет OutPackedCustomData.NumCustomDataFloats операцией += с 1
29     Выходит из ближайшего цикла или switch — break;
30   Ветка PCG::Private::MetadataTypes<FVector2D>::Id
31     Обновляет OutPackedCustomData.NumCustomDataFloats операцией += с 2
32     Выходит из ближайшего цикла или switch — break;
33   Ветка PCG::Private::MetadataTypes<FRotator>::Id
34   Ветка PCG::Private::MetadataTypes<FVector>::Id
35     Обновляет OutPackedCustomData.NumCustomDataFloats операцией += с 3
36     Выходит из ближайшего цикла или switch — break;
37   Ветка PCG::Private::MetadataTypes<FVector4>::Id
38   Ветка PCG::Private::MetadataTypes<FQuat>::Id
39     Обновляет OutPackedCustomData.NumCustomDataFloats операцией += с 4
40     Выходит из ближайшего цикла или switch — break;
41   Ветка default
42     Возвращает false
45 Возвращает true
```

<a id="sym-569338"></a>

## UPCGSkinnedMeshInstanceDataPackerBase::PackCustomDataFromAttributes

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGSkinnedMeshInstanceDataPackerBase.cpp, строка 48 · function

```
void UPCGSkinnedMeshInstanceDataPackerBase::PackCustomDataFromAttributes(const FPCGSkinnedMeshInstanceList & InstanceList,const UPCGMetadata * Metadata,const TArray<FName> & AttributeNames,FPCGSkinnedMeshPackedCustomData & OutPackedCustomData) const
```

AST · строки 48–63

```
50 Если (!Metadata)
52   Вызывает UE_LOGF(LogPCG, Error, "Invalid metadata")
53   Завершает вызов без значения
56 Объявляет — TArray<const FPCGMetadataAttributeBase*> Attributes;
57 Перебор — for (const FName& AttributeName : AttributeNames)
59   Вызывает Attributes.Add(Metadata->GetConstAttribute(AttributeName))
62 Вызывает PackCustomDataFromAttributes(InstanceList, Attributes, OutPackedCustomData)
```

<a id="sym-569339"></a>

## UPCGSkinnedMeshInstanceDataPackerBase::PackCustomDataFromAttributes

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGSkinnedMeshInstanceDataPackerBase.cpp, строка 65 · function

```
void UPCGSkinnedMeshInstanceDataPackerBase::PackCustomDataFromAttributes(const FPCGSkinnedMeshInstanceList & InstanceList,const TArray<const FPCGMetadataAttributeBase * > & Attributes,FPCGSkinnedMeshPackedCustomData & OutPackedCustomData) const
```

AST · строки 65–183

```
67 Объявляет — const UPCGPointData* PointData = InstanceList.PointData.Get();
68 Перебор — for (const int32 Index : InstanceList.InstancePointIndices)
70   Объявляет — const PCGMetadataEntryKey EntryKey = PointData ? PointData->GetPoints()[Index].MetadataEntry : Index;
71   Перебор — for (const FPCGMetadataAttributeBase* AttributeBase : Attributes)
73     Вызывает check(AttributeBase)
75     Выбор ветви — switch (AttributeBase->GetTypeId())
77       Ветка PCG::Private::MetadataTypes<bool>::Id
79         Объявляет — const FPCGMetadataAttribute<bool>* Attribute = static_cast<const FPCGMetadataAttribute<bool>*>(AttributeBase);
80         Вызывает check(Attribute)
82         Объявляет — const bool Value = Attribute->GetValueFromItemKey(EntryKey);
83         Вызывает OutPackedCustomData.CustomData.Add(Value)
84         Выходит из ближайшего цикла или switch — break;
86       Ветка PCG::Private::MetadataTypes<float>::Id
88         Объявляет — const FPCGMetadataAttribute<float>* Attribute = static_cast<const FPCGMetadataAttribute<float>*>(AttributeBase);
89         Вызывает check(Attribute)
91         Объявляет — const float Value = Attribute->GetValueFromItemKey(EntryKey);
92         Вызывает OutPackedCustomData.CustomData.Add(Value)
93         Выходит из ближайшего цикла или switch — break;
95       Ветка PCG::Private::MetadataTypes<double>::Id
97         Объявляет — const FPCGMetadataAttribute<double>* Attribute = static_cast<const FPCGMetadataAttribute<double>*>(AttributeBase);
98         Вызывает check(Attribute)
100         Объявляет — const double Value = Attribute->GetValueFromItemKey(EntryKey);
101         Вызывает OutPackedCustomData.CustomData.Add(Value)
102         Выходит из ближайшего цикла или switch — break;
104       Ветка PCG::Private::MetadataTypes<int32>::Id
106         Объявляет — const FPCGMetadataAttribute<int32>* Attribute = static_cast<const FPCGMetadataAttribute<int32>*>(AttributeBase);
107         Вызывает check(Attribute)
109         Объявляет — const float Value = static_cast<float>(Attribute->GetValueFromItemKey(EntryKey));
110         Вызывает OutPackedCustomData.CustomData.Add(Value)
111         Выходит из ближайшего цикла или switch — break;
113       Ветка PCG::Private::MetadataTypes<int64>::Id
115         Объявляет — const FPCGMetadataAttribute<int64>* Attribute = static_cast<const FPCGMetadataAttribute<int64>*>(AttributeBase);
116         Вызывает check(Attribute)
118         Объявляет — const float Value = static_cast<float>(Attribute->GetValueFromItemKey(EntryKey));
119         Вызывает OutPackedCustomData.CustomData.Add(Value)
120         Выходит из ближайшего цикла или switch — break;
122       Ветка PCG::Private::MetadataTypes<FRotator>::Id
124         Объявляет — const FPCGMetadataAttribute<FRotator>* Attribute = static_cast<const FPCGMetadataAttribute<FRotator>*>(AttributeBase);
125         Вызывает check(Attribute)
127         Объявляет — const FRotator Value = Attribute->GetValueFromItemKey(EntryKey);
128         Вызывает OutPackedCustomData.CustomData.Add(Value.Roll)
129         Вызывает OutPackedCustomData.CustomData.Add(Value.Pitch)
130         Вызывает OutPackedCustomData.CustomData.Add(Value.Yaw)
131         Выходит из ближайшего цикла или switch — break;
133       Ветка PCG::Private::MetadataTypes<FVector2D>::Id
135         Объявляет — const FPCGMetadataAttribute<FVector2D>* Attribute = static_cast<const FPCGMetadataAttribute<FVector2D>*>(AttributeBase);
136         Вызывает check(Attribute)
138         Объявляет — const FVector2D Value = Attribute->GetValueFromItemKey(EntryKey);
139         Вызывает OutPackedCustomData.CustomData.Add(Value.X)
140         Вызывает OutPackedCustomData.CustomData.Add(Value.Y)
141         Выходит из ближайшего цикла или switch — break;
143       Ветка PCG::Private::MetadataTypes<FVector>::Id
145         Объявляет — const FPCGMetadataAttribute<FVector>* Attribute = static_cast<const FPCGMetadataAttribute<FVector>*>(AttributeBase);
146         Вызывает check(Attribute)
148         Объявляет — const FVector Value = Attribute->GetValueFromItemKey(EntryKey);
149         Вызывает OutPackedCustomData.CustomData.Add(Value.X)
150         Вызывает OutPackedCustomData.CustomData.Add(Value.Y)
151         Вызывает OutPackedCustomData.CustomData.Add(Value.Z)
152         Выходит из ближайшего цикла или switch — break;
154       Ветка PCG::Private::MetadataTypes<FVector4>::Id
156         Объявляет — const FPCGMetadataAttribute<FVector4>* Attribute = static_cast<const FPCGMetadataAttribute<FVector4>*>(AttributeBase);
157         Вызывает check(Attribute)
159         Объявляет — const FVector4 Value = Attribute->GetValueFromItemKey(EntryKey);
160         Вызывает OutPackedCustomData.CustomData.Add(Value.X)
161         Вызывает OutPackedCustomData.CustomData.Add(Value.Y)
162         Вызывает OutPackedCustomData.CustomData.Add(Value.Z)
163         Вызывает OutPackedCustomData.CustomData.Add(Value.W)
164         Выходит из ближайшего цикла или switch — break;
166       Ветка PCG::Private::MetadataTypes<FQuat>::Id
168         Объявляет — const FPCGMetadataAttribute<FQuat>* Attribute = static_cast<const FPCGMetadataAttribute<FQuat>*>(AttributeBase);
169         Вызывает check(Attribute)
171         Объявляет — const FQuat Value = Attribute->GetValueFromItemKey(EntryKey);
172         Вызывает OutPackedCustomData.CustomData.Add(Value.X)
173         Вызывает OutPackedCustomData.CustomData.Add(Value.Y)
174         Вызывает OutPackedCustomData.CustomData.Add(Value.Z)
175         Вызывает OutPackedCustomData.CustomData.Add(Value.W)
176         Выходит из ближайшего цикла или switch — break;
178       Ветка default
179         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-569340"></a>

## UPCGSkinnedMeshInstanceDataPackerBase::PackCustomDataFromAccessors

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGSkinnedMeshInstanceDataPackerBase.cpp, строка 185 · function

```
void UPCGSkinnedMeshInstanceDataPackerBase::PackCustomDataFromAccessors(const FPCGSkinnedMeshInstanceList & InstanceList,TArray<TUniquePtr<const IPCGAttributeAccessor>> Accessors,TArray<TUniquePtr<const IPCGAttributeAccessorKeys>> AccessorKeys,FPCGSkinnedMeshPackedCustomData & OutPackedCustomData) const
```

AST · строки 185–325

```
187 Объявляет — const int32 TotalNumCustomDataFloats = OutPackedCustomData.NumCustomDataFloats * InstanceList.Instances.Num();
189 Если (!ensure(Accessors.Num() == AccessorKeys.Num()))
192   Вызывает OutPackedCustomData.CustomData.SetNumZeroed(TotalNumCustomDataFloats)
193   Завершает вызов без значения
196 Вызывает OutPackedCustomData.CustomData.SetNumUninitialized(TotalNumCustomDataFloats)
198 Если (TotalNumCustomDataFloats == 0)
200   Завершает вызов без значения
205 Объявляет — int AccessorPackedIndex = 0;
206 Объявляет — const EPCGAttributeAccessorFlags Flags = EPCGAttributeAccessorFlags::AllowBroadcast | EPCGAttributeAccessorFlags::AllowConstructible;
208 Цикл — for (int AccessorIndex = 0; AccessorIndex < Accessors.Num(); ++AccessorIndex)
210   Объявляет — const IPCGAttributeAccessor* Accessor = Accessors[AccessorIndex].Get();
211   Объявляет — const IPCGAttributeAccessorKeys* Keys = AccessorKeys[AccessorIndex].Get();
213   Вызывает check(Accessor && Keys)
215   Выбор ветви — switch (Accessor->GetUnderlyingType())
217     Ветка PCG::Private::MetadataTypes<bool>::Id
218     Ветка PCG::Private::MetadataTypes<float>::Id
219     Ветка PCG::Private::MetadataTypes<double>::Id
220     Ветка PCG::Private::MetadataTypes<int32>::Id
221     Ветка PCG::Private::MetadataTypes<int64>::Id
223       Объявляет — auto PackFloats = [&OutPackedCustomData, AccessorPackedIndex](float Value, int32 Index) { const int PackedIndex = Index * OutPackedCustomData.NumCustomDataFloats + AccessorPackedIndex; OutPackedCustomData.CustomData[PackedIndex] = Value; };
229       Вызывает ensure(PCGMetadataElementCommon::ApplyOnAccessor<float>(*Keys, *Accessor, PackFloats, Flags))
231       Обновляет AccessorPackedIndex операцией += с 1
233       Выходит из ближайшего цикла или switch — break;
235     Ветка PCG::Private::MetadataTypes<FRotator>::Id
237       Объявляет — auto PackFloats = [&OutPackedCustomData, AccessorPackedIndex](const FRotator& Value, int32 Index) { const int PackedIndex = Index * OutPackedCustomData.NumCustomDataFloats + AccessorPackedIndex; OutPackedCustomData.CustomData[PackedIndex + 0] = static_cast<float>(Value.Roll); OutPackedCustomData.CustomData[PackedIndex + 1] = static_cast<float>(Value.Pitch); OutPackedCustomData.CustomData[PackedIndex + 2] = static_cast<float>(Value.Yaw); };
246       Вызывает ensure(PCGMetadataElementCommon::ApplyOnAccessor<FRotator>(*Keys, *Accessor, PackFloats, Flags))
248       Обновляет AccessorPackedIndex операцией += с 3
250       Выходит из ближайшего цикла или switch — break;
252     Ветка PCG::Private::MetadataTypes<FVector2D>::Id
254       Объявляет — auto PackFloats = [&OutPackedCustomData, AccessorPackedIndex](const FVector2D& Value, int32 Index) { const int PackedIndex = Index * OutPackedCustomData.NumCustomDataFloats + AccessorPackedIndex; OutPackedCustomData.CustomData[PackedIndex + 0] = static_cast<float>(Value.X); OutPackedCustomData.CustomData[PackedIndex + 1] = static_cast<float>(Value.Y); };
262       Вызывает ensure(PCGMetadataElementCommon::ApplyOnAccessor<FVector2D>(*Keys, *Accessor, PackFloats, Flags))
264       Обновляет AccessorPackedIndex операцией += с 2
266       Выходит из ближайшего цикла или switch — break;
268     Ветка PCG::Private::MetadataTypes<FVector>::Id
270       Объявляет — auto PackFloats = [&OutPackedCustomData, AccessorPackedIndex](const FVector& Value, int32 Index) { const int PackedIndex = Index * OutPackedCustomData.NumCustomDataFloats + AccessorPackedIndex; OutPackedCustomData.CustomData[PackedIndex + 0] = static_cast<float>(Value.X); OutPackedCustomData.CustomData[PackedIndex + 1] = static_cast<float>(Value.Y); OutPackedCustomData.CustomData[PackedIndex + 2] = static_cast<float>(Value.Z); };
279       Вызывает ensure(PCGMetadataElementCommon::ApplyOnAccessor<FVector>(*Keys, *Accessor, PackFloats, Flags))
281       Обновляет AccessorPackedIndex операцией += с 3
283       Выходит из ближайшего цикла или switch — break;
285     Ветка PCG::Private::MetadataTypes<FVector4>::Id
287       Объявляет — auto PackFloats = [&OutPackedCustomData, AccessorPackedIndex](const FVector4& Value, int32 Index) { const int PackedIndex = Index * OutPackedCustomData.NumCustomDataFloats + AccessorPackedIndex; OutPackedCustomData.CustomData[PackedIndex + 0] = static_cast<float>(Value.X); OutPackedCustomData.CustomData[PackedIndex + 1] = static_cast<float>(Value.Y); OutPackedCustomData.CustomData[PackedIndex + 2] = static_cast<float>(Value.Z); OutPackedCustomData.CustomData[PackedIndex + 3] = static_cast<float>(Value.W); };
297       Вызывает ensure(PCGMetadataElementCommon::ApplyOnAccessor<FVector4>(*Keys, *Accessor, PackFloats, Flags))
299       Обновляет AccessorPackedIndex операцией += с 4
301       Выходит из ближайшего цикла или switch — break;
303     Ветка PCG::Private::MetadataTypes<FQuat>::Id
305       Объявляет — auto PackFloats = [&OutPackedCustomData, AccessorPackedIndex](const FQuat& Value, int32 Index) { const int PackedIndex = Index * OutPackedCustomData.NumCustomDataFloats + AccessorPackedIndex; OutPackedCustomData.CustomData[PackedIndex + 0] = static_cast<float>(Value.X); OutPackedCustomData.CustomData[PackedIndex + 1] = static_cast<float>(Value.Y); OutPackedCustomData.CustomData[PackedIndex + 2] = static_cast<float>(Value.Z); OutPackedCustomData.CustomData[PackedIndex + 3] = static_cast<float>(Value.W); };
315       Вызывает ensure(PCGMetadataElementCommon::ApplyOnAccessor<FQuat>(*Keys, *Accessor, PackFloats, Flags))
317       Обновляет AccessorPackedIndex операцией += с 4
319       Выходит из ближайшего цикла или switch — break;
321     Ветка default
322       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-569341"></a>

## UPCGSkinnedMeshInstanceDataPackerBase::PackCustomDataFromAccessors::__anona88c639d0102

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGSkinnedMeshInstanceDataPackerBase.cpp, строка 224 · function

```
UPCGSkinnedMeshInstanceDataPackerBase::PackCustomDataFromAccessors::__anona88c639d0102(float Value, int32 Index)
```

Лямбда AST · строки 224–227

```
223 Захват лямбды — [&OutPackedCustomData, AccessorPackedIndex]
225 Объявляет — const int PackedIndex = Index * OutPackedCustomData.NumCustomDataFloats + AccessorPackedIndex;
226 Записывает в OutPackedCustomData.CustomData[PackedIndex] значение Value
```

<a id="sym-569342"></a>

## UPCGSkinnedMeshInstanceDataPackerBase::PackCustomDataFromAccessors::__anona88c639d0202

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGSkinnedMeshInstanceDataPackerBase.cpp, строка 238 · function

```
UPCGSkinnedMeshInstanceDataPackerBase::PackCustomDataFromAccessors::__anona88c639d0202(const FRotator& Value, int32 Index)
```

Лямбда AST · строки 238–244

```
237 Захват лямбды — [&OutPackedCustomData, AccessorPackedIndex]
239 Объявляет — const int PackedIndex = Index * OutPackedCustomData.NumCustomDataFloats + AccessorPackedIndex;
241 Записывает в OutPackedCustomData.CustomData[PackedIndex + 0] значение static_cast<float>(Value.Roll)
242 Записывает в OutPackedCustomData.CustomData[PackedIndex + 1] значение static_cast<float>(Value.Pitch)
243 Записывает в OutPackedCustomData.CustomData[PackedIndex + 2] значение static_cast<float>(Value.Yaw)
```

<a id="sym-569343"></a>

## UPCGSkinnedMeshInstanceDataPackerBase::PackCustomDataFromAccessors::__anona88c639d0302

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGSkinnedMeshInstanceDataPackerBase.cpp, строка 255 · function

```
UPCGSkinnedMeshInstanceDataPackerBase::PackCustomDataFromAccessors::__anona88c639d0302(const FVector2D& Value, int32 Index)
```

Лямбда AST · строки 255–260

```
254 Захват лямбды — [&OutPackedCustomData, AccessorPackedIndex]
256 Объявляет — const int PackedIndex = Index * OutPackedCustomData.NumCustomDataFloats + AccessorPackedIndex;
258 Записывает в OutPackedCustomData.CustomData[PackedIndex + 0] значение static_cast<float>(Value.X)
259 Записывает в OutPackedCustomData.CustomData[PackedIndex + 1] значение static_cast<float>(Value.Y)
```

<a id="sym-569344"></a>

## UPCGSkinnedMeshInstanceDataPackerBase::PackCustomDataFromAccessors::__anona88c639d0402

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGSkinnedMeshInstanceDataPackerBase.cpp, строка 271 · function

```
UPCGSkinnedMeshInstanceDataPackerBase::PackCustomDataFromAccessors::__anona88c639d0402(const FVector& Value, int32 Index)
```

Лямбда AST · строки 271–277

```
270 Захват лямбды — [&OutPackedCustomData, AccessorPackedIndex]
272 Объявляет — const int PackedIndex = Index * OutPackedCustomData.NumCustomDataFloats + AccessorPackedIndex;
274 Записывает в OutPackedCustomData.CustomData[PackedIndex + 0] значение static_cast<float>(Value.X)
275 Записывает в OutPackedCustomData.CustomData[PackedIndex + 1] значение static_cast<float>(Value.Y)
276 Записывает в OutPackedCustomData.CustomData[PackedIndex + 2] значение static_cast<float>(Value.Z)
```

<a id="sym-569345"></a>

## UPCGSkinnedMeshInstanceDataPackerBase::PackCustomDataFromAccessors::__anona88c639d0502

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGSkinnedMeshInstanceDataPackerBase.cpp, строка 288 · function

```
UPCGSkinnedMeshInstanceDataPackerBase::PackCustomDataFromAccessors::__anona88c639d0502(const FVector4& Value, int32 Index)
```

Лямбда AST · строки 288–295

```
287 Захват лямбды — [&OutPackedCustomData, AccessorPackedIndex]
289 Объявляет — const int PackedIndex = Index * OutPackedCustomData.NumCustomDataFloats + AccessorPackedIndex;
291 Записывает в OutPackedCustomData.CustomData[PackedIndex + 0] значение static_cast<float>(Value.X)
292 Записывает в OutPackedCustomData.CustomData[PackedIndex + 1] значение static_cast<float>(Value.Y)
293 Записывает в OutPackedCustomData.CustomData[PackedIndex + 2] значение static_cast<float>(Value.Z)
294 Записывает в OutPackedCustomData.CustomData[PackedIndex + 3] значение static_cast<float>(Value.W)
```

<a id="sym-569346"></a>

## UPCGSkinnedMeshInstanceDataPackerBase::PackCustomDataFromAccessors::__anona88c639d0602

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGSkinnedMeshInstanceDataPackerBase.cpp, строка 306 · function

```
UPCGSkinnedMeshInstanceDataPackerBase::PackCustomDataFromAccessors::__anona88c639d0602(const FQuat& Value, int32 Index)
```

Лямбда AST · строки 306–313

```
305 Захват лямбды — [&OutPackedCustomData, AccessorPackedIndex]
307 Объявляет — const int PackedIndex = Index * OutPackedCustomData.NumCustomDataFloats + AccessorPackedIndex;
309 Записывает в OutPackedCustomData.CustomData[PackedIndex + 0] значение static_cast<float>(Value.X)
310 Записывает в OutPackedCustomData.CustomData[PackedIndex + 1] значение static_cast<float>(Value.Y)
311 Записывает в OutPackedCustomData.CustomData[PackedIndex + 2] значение static_cast<float>(Value.Z)
312 Записывает в OutPackedCustomData.CustomData[PackedIndex + 3] значение static_cast<float>(Value.W)
```

<a id="sym-569347"></a>

## UPCGSkinnedMeshInstanceDataPackerByAttribute::PostLoad

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGSkinnedMeshInstanceDataPackerByAttribute.cpp, строка 17 · function

```
void UPCGSkinnedMeshInstanceDataPackerByAttribute::PostLoad()
```

Передаёт управление Super::PostLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает Super::PostLoad()
```

<a id="sym-569348"></a>

## UPCGSkinnedMeshInstanceDataPackerByAttribute::PackInstances_Implementation

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGSkinnedMeshInstanceDataPackerByAttribute.cpp, строка 23 · function

```
void UPCGSkinnedMeshInstanceDataPackerByAttribute::PackInstances_Implementation(FPCGContext & Context,const UPCGSpatialData * InSpatialData,const FPCGSkinnedMeshInstanceList & InstanceList,FPCGSkinnedMeshPackedCustomData & OutPackedCustomData) const
```

AST · строки 23–74

```
25 Если (!InSpatialData || !InSpatialData->Metadata)
27   Вызывает PCGLog::InputOutput::LogInvalidInputDataError(&Context)
28   Завершает вызов без значения
31 Объявляет — TArray<TUniquePtr<const IPCGAttributeAccessor>> SelectedAccessors;
32 Объявляет — TArray<TUniquePtr<const IPCGAttributeAccessorKeys>> SelectedKeys;
34 Вызывает SelectedAccessors.Reserve(AttributeSelectors.Num())
35 Вызывает SelectedKeys.Reserve(AttributeSelectors.Num())
38 Перебор — for (const FPCGAttributePropertyInputSelector& Selector : AttributeSelectors)
40   Объявляет — TUniquePtr<const IPCGAttributeAccessor> Accessor = PCGAttributeAccessorHelpers::CreateConstAccessor(InSpatialData, Selector);
41   Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys> Keys;
42   Объявляет — const UPCGPointData* PointData = InstanceList.PointData.Get();
43   Объявляет — TArray<const PCGMetadataEntryKey> ExtractedKeys;
45   Если (InSpatialData == PointData)
47     Записывает в Keys значение MakeUnique<const FPCGAttributeAccessorKeysPointsSubset>(PointData->GetPoints(), InstanceList.InstancePointIndices)
49   Иначе
52     Вызывает ExtractedKeys.Reserve(InstanceList.InstancePointIndices.Num())
53     Вызывает Algo::Transform(InstanceList.InstancePointIndices, ExtractedKeys, [](const int32 Index) -> PCGMetadataEntryKey{ return Index; })
54     Записывает в Keys значение MakeUnique<const FPCGAttributeAccessorKeysEntries>(ExtractedKeys)
57   Если (!Accessor.IsValid() || !Keys.IsValid())
59     Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(Selector, &Context)
60     Переходит к следующей итерации — continue;
63   Если (!AddTypeToPacking(Accessor->GetUnderlyingType(), OutPackedCustomData))
65     Вызывает PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("AttributeInvalidType", "Attribute/property '{0}' is not a valid type - skipped."), Selector.GetDisplayText()), &Context)
66     Переходит к следующей итерации — continue;
69   Вызывает SelectedAccessors.Add(std::move(Accessor))
70   Вызывает SelectedKeys.Add(std::move(Keys))
73 Вызывает PackCustomDataFromAccessors(InstanceList, std::move(SelectedAccessors), std::move(SelectedKeys), OutPackedCustomData)
```

<a id="sym-569349"></a>

## UPCGSkinnedMeshInstanceDataPackerByAttribute::PackInstances_Implementation::__anon35a0b0710102

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGSkinnedMeshInstanceDataPackerByAttribute.cpp, строка 53 · function

```
PCGMetadataEntryKey UPCGSkinnedMeshInstanceDataPackerByAttribute::PackInstances_Implementation::__anon35a0b0710102(const int32 Index)
```

Лямбда AST · строки 53–53

```
53 Захват лямбды — []
53 Возвращает Index
```

<a id="sym-569350"></a>

## UPCGSkinnedMeshInstanceDataPackerByAttribute::GetAttributeNames

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGSkinnedMeshInstanceDataPackerByAttribute.cpp, строка 76 · function

```
bool UPCGSkinnedMeshInstanceDataPackerByAttribute::GetAttributeNames(TArray<FName> * OutNames)
```

AST · строки 76–87

```
78 Если (OutNames)
80   Перебор — for (const FPCGAttributePropertyInputSelector& AttributeSelector : AttributeSelectors)
82     Вызывает OutNames->Add(AttributeSelector.GetAttributeName())
86 Возвращает true
```

<a id="sym-569351"></a>

## UPCGSkinnedMeshInstanceDataPackerByAttribute::GetAttributeSelectors

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGSkinnedMeshInstanceDataPackerByAttribute.cpp, строка 89 · function

```
TOptional<TConstArrayView<FPCGAttributePropertyInputSelector>> UPCGSkinnedMeshInstanceDataPackerByAttribute::GetAttributeSelectors() const
```

Возвращает результат MakeConstArrayView с аргументами AttributeSelectors. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает MakeConstArrayView(AttributeSelectors)
```

<a id="sym-569352"></a>

## UPCGSkinnedMeshInstanceDataPackerByRegex::PackInstances_Implementation

Plugins/PCG/Source/PCG/Private/InstanceDataPackers/PCGSkinnedMeshInstanceDataPackerByRegex.cpp, строка 16 · function

```
void UPCGSkinnedMeshInstanceDataPackerByRegex::PackInstances_Implementation(FPCGContext & Context,const UPCGSpatialData * InSpatialData,const FPCGSkinnedMeshInstanceList & InstanceList,FPCGSkinnedMeshPackedCustomData & OutPackedCustomData) const
```

AST · строки 16–68

```
18 Если (!InSpatialData || !InSpatialData->Metadata)
20   Вызывает PCGE_LOG_C(Error, GraphAndLog, &Context, LOCTEXT("InvalidInputData", "Invalid input data"))
21   Завершает вызов без значения
24 Объявляет — TArray<FName> AttributeNames;
25 Объявляет — TArray<EPCGMetadataTypes> AttributeTypes;
26 Вызывает InSpatialData->Metadata->GetAttributes(AttributeNames, AttributeTypes)
28 Объявляет — TArray<const FPCGMetadataAttributeBase*> SelectedAttributes;
29 Объявляет — TSet<PCGMetadataAttributeKey> FoundAttributes;
31 Перебор — for (const FString& Regex : RegexPatterns)
33   Объявляет — const FRegexPattern Pattern(Regex);
36   Цикл — for (int Index = 0; Index < AttributeNames.Num(); ++Index)
38     Объявляет — const FName& AttributeName = AttributeNames[Index];
39     Объявляет — FRegexMatcher RegexMatcher(Pattern, AttributeName.ToString());
41     Если (!RegexMatcher.FindNext())
43       Переходит к следующей итерации — continue;
46     Объявляет — const FPCGMetadataAttributeBase* AttributeBase = InSpatialData->Metadata->GetConstAttribute(AttributeName);
47     Вызывает check(AttributeBase)
50     Если (FoundAttributes.Contains(AttributeBase->AttributeId))
52       Переходит к следующей итерации — continue;
55     Вызывает FoundAttributes.Add(AttributeBase->AttributeId)
57     Если (!AddTypeToPacking(AttributeBase->GetTypeId(), OutPackedCustomData))
59       Вызывает PCGE_LOG_C(Warning, GraphAndLog, &Context, FText::Format(LOCTEXT("InvalidAttributeType", "Attribute name '{0}' is not of a valid type"), FText::FromName(AttributeName)))
60       Переходит к следующей итерации — continue;
63     Вызывает SelectedAttributes.Add(AttributeBase)
67 Вызывает PackCustomDataFromAttributes(InstanceList, SelectedAttributes, OutPackedCustomData)
```

<a id="sym-569353"></a>

## UPCGMatchAndSetBase::PostLoad

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetBase.cpp, строка 15 · function

```
void UPCGMatchAndSetBase::PostLoad()
```

AST · строки 15–30

```
17 Вызывает Super::PostLoad()
19 Если (Type == EPCGMetadataTypes::String)
21   Если (StringMode_DEPRECATED == EPCGMetadataTypesConstantStructStringMode::SoftObjectPath)
23     Записывает в Type значение EPCGMetadataTypes::SoftObjectPath
25   Иначе
25     Если (StringMode_DEPRECATED == EPCGMetadataTypesConstantStructStringMode::SoftClassPath)
27       Записывает в Type значение EPCGMetadataTypes::SoftClassPath
```

<a id="sym-569354"></a>

## UPCGMatchAndSetBase::SetType

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetBase.cpp, строка 33 · function

```
void UPCGMatchAndSetBase::SetType(EPCGMetadataTypes InType)
```

Выполняет присваивание Type из InType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–36

```
35 Записывает в Type значение InType
```

<a id="sym-569355"></a>

## UPCGMatchAndSetBase::MatchAndSet_Implementation

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetBase.cpp, строка 38 · function

```
void UPCGMatchAndSetBase::MatchAndSet_Implementation(FPCGContext & Context,const UPCGPointMatchAndSetSettings * InSettings,const UPCGPointData * InPointData,UPCGPointData * OutPointData) const
```

AST · строки 38–45

```
44 Вызывает PCGE_LOG_C(Error, GraphAndLog, &Context, LOCTEXT("MatchAndSetBaseFailed", "Unable to execute MatchAndSet pure virtual base function, override the MatchAndSet function or use a default implementation."))
```

<a id="sym-569356"></a>

## UPCGMatchAndSetBase::CreateAttributeIfNeeded

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetBase.cpp, строка 47 · function

```
bool UPCGMatchAndSetBase::CreateAttributeIfNeeded(FPCGContext & Context,const FPCGAttributePropertySelector & Selector,const FPCGMetadataTypesConstantStruct & ConstantValue,UPCGPointData * OutPointData,const UPCGPointMatchAndSetSettings * InSettings) const
```

AST · строки 47–74

```
49 Вызывает check(OutPointData && OutPointData->Metadata)
51 Вызывает check(OutPointData->Metadata)
52 Если (Selector.GetSelection() == EPCGAttributePropertySelection::Attribute)
54   Объявляет — FName DestinationAttribute = Selector.GetName();
56   Если (!OutPointData->Metadata->HasAttribute(DestinationAttribute) || OutPointData->Metadata->GetConstAttribute(DestinationAttribute)->GetTypeId() != static_cast<uint16>(InSettings->SetTargetType))
59     Объявляет — auto CreateAttribute = [OutPointData, &DestinationAttribute](auto&& Value) { using ConstantType = std::decay_t<decltype(Value)>; return PCGMetadataElementCommon::ClearOrCreateAttribute<ConstantType>(OutPointData->Metadata, DestinationAttribute) != nullptr; };
65     Если (!ConstantValue.Dispatcher(CreateAttribute))
67       Вызывает PCGE_LOG_C(Error, GraphAndLog, &Context, FText::Format(LOCTEXT("AttributeCreationFailed", "Unable to create attribute '{0}' on Point data"), FText::FromName(DestinationAttribute)))
68       Возвращает false
73 Возвращает true
```

<a id="sym-569357"></a>

## UPCGMatchAndSetBase::CreateAttributeIfNeeded::__anon9bd8d37f0102

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetBase.cpp, строка 60 · function

```
UPCGMatchAndSetBase::CreateAttributeIfNeeded::__anon9bd8d37f0102(auto&& Value)
```

Лямбда AST · строки 60–63

```
59 Захват лямбды — [OutPointData, &DestinationAttribute]
61 Операция — using ConstantType = std::decay_t<decltype(Value)>;
62 Возвращает PCGMetadataElementCommon::ClearOrCreateAttribute<ConstantType>(OutPointData->Metadata, DestinationAttribute) != nullptr
```

<a id="sym-569358"></a>

## FPCGMatchAndSetByAttributeEntry::FPCGMatchAndSetByAttributeEntry

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetByAttribute.cpp, строка 16 · function

```
FPCGMatchAndSetByAttributeEntry::FPCGMatchAndSetByAttributeEntry()
```

AST · строки 16–20

```
18 Записывает в ValueToMatch.bAllowsTypeChange значение false
19 Записывает в Value.bAllowsTypeChange значение false
```

<a id="sym-569359"></a>

## FPCGMatchAndSetByAttributeEntry::OnPostLoad

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetByAttribute.cpp, строка 23 · function

```
void FPCGMatchAndSetByAttributeEntry::OnPostLoad()
```

AST · строки 23–27

```
25 Вызывает ValueToMatch.OnPostLoad()
26 Вызывает Value.OnPostLoad()
```

<a id="sym-569360"></a>

## UPCGMatchAndSetByAttribute::SetType

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetByAttribute.cpp, строка 30 · function

```
void UPCGMatchAndSetByAttribute::SetType(EPCGMetadataTypes InType)
```

AST · строки 30–38

```
32 Перебор — for (FPCGMatchAndSetByAttributeEntry& Entry : Entries)
34   Записывает в Entry.Value.Type значение InType
37 Вызывает Super::SetType(InType)
```

<a id="sym-569361"></a>

## UPCGMatchAndSetByAttribute::SetSourceType

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetByAttribute.cpp, строка 40 · function

```
void UPCGMatchAndSetByAttribute::SetSourceType(EPCGMetadataTypes InType)
```

AST · строки 40–46

```
42 Перебор — for (FPCGMatchAndSetByAttributeEntry& Entry : Entries)
44   Записывает в Entry.ValueToMatch.Type значение InType
```

<a id="sym-569362"></a>

## UPCGMatchAndSetByAttribute::PostEditChangeProperty

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetByAttribute.cpp, строка 49 · function

```
void UPCGMatchAndSetByAttribute::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 49–68

```
51 Если (PropertyChangedEvent.Property)
53   Объявляет — const FName& PropertyName = PropertyChangedEvent.Property->GetFName();
55   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPCGMatchAndSetByAttribute, MatchSourceType))
57     Вызывает SetSourceType(MatchSourceType)
59   Иначе
59     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPCGMatchAndSetByAttribute, Entries))
62       Вызывает SetType(Type)
63       Вызывает SetSourceType(MatchSourceType)
67 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-569363"></a>

## UPCGMatchAndSetByAttribute::PostLoad

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetByAttribute.cpp, строка 70 · function

```
void UPCGMatchAndSetByAttribute::PostLoad()
```

AST · строки 70–90

```
72 Вызывает Super::PostLoad()
74 Если (MatchSourceType == EPCGMetadataTypes::String)
76   Если (MatchSourceStringMode_DEPRECATED == EPCGMetadataTypesConstantStructStringMode::SoftObjectPath)
78     Записывает в MatchSourceType значение EPCGMetadataTypes::SoftObjectPath
80   Иначе
80     Если (MatchSourceStringMode_DEPRECATED == EPCGMetadataTypesConstantStructStringMode::SoftClassPath)
82       Записывает в MatchSourceType значение EPCGMetadataTypes::SoftClassPath
86 Перебор — for (FPCGMatchAndSetByAttributeEntry& Entry : Entries)
88   Вызывает Entry.OnPostLoad()
```

<a id="sym-569364"></a>

## UPCGMatchAndSetByAttribute::MatchAndSet_Implementation

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetByAttribute.cpp, строка 93 · function

```
void UPCGMatchAndSetByAttribute::MatchAndSet_Implementation(FPCGContext & Context,const UPCGPointMatchAndSetSettings * InSettings,const UPCGPointData * InPointData,UPCGPointData * OutPointData) const
```

AST · строки 93–231

```
99 Вызывает check(InSettings && InPointData && OutPointData)
100 Вызывает check(OutPointData->Metadata)
101 Вызывает check(InPointData->GetPoints().Num() == OutPointData->GetMutablePoints().Num())
103 Если (Entries.Num() == 0)
105   Завершает вызов без значения
108 Объявляет — FPCGAttributePropertyInputSelector InputSource;
109 Вызывает InputSource.SetAttributeName(MatchSourceAttribute)
110 Записывает в InputSource значение InputSource.CopyAndFixLast(InPointData)
113 Объявляет — FPCGAttributePropertyOutputSelector SetTarget = InSettings->SetTarget.CopyAndFixSource(&InputSource, OutPointData);
116 Если (!CreateAttributeIfNeeded(Context, SetTarget, Entries[0].Value, OutPointData, InSettings))
118   Завершает вызов без значения
121 Объявляет — TArray<TUniquePtr<const IPCGAttributeAccessor>> EntryMatchSourceAccessors;
122 Объявляет — TArray<TUniquePtr<const IPCGAttributeAccessor>> EntrySetValueAccessors;
123 Вызывает EntryMatchSourceAccessors.Reserve(Entries.Num())
124 Вызывает EntrySetValueAccessors.Reserve(Entries.Num())
126 Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys> EntryKeys = MakeUnique<FPCGAttributeAccessorKeysSingleObjectPtr<void>>();
128 Объявляет — auto CreateConstantMatchSourceAccessor = [&EntryMatchSourceAccessors](auto&& Value) { using ConstantType = std::decay_t<decltype(Value)>; EntryMatchSourceAccessors.Emplace(MakeUnique<FPCGConstantValueAccessor<ConstantType>>(std::forward<decltype(Value)>(Value))); };
134 Объявляет — auto CreateConstantSetValueAccessor = [&EntrySetValueAccessors](auto&& Value) { using ConstantType = std::decay_t<decltype(Value)>; EntrySetValueAccessors.Emplace(MakeUnique<FPCGConstantValueAccessor<ConstantType>>(std::forward<decltype(Value)>(Value))); };
140 Перебор — for (const FPCGMatchAndSetByAttributeEntry& Entry : Entries)
142   Вызывает Entry.ValueToMatch.Dispatcher(CreateConstantMatchSourceAccessor)
143   Вызывает Entry.Value.Dispatcher(CreateConstantSetValueAccessor)
147 Объявляет — TUniquePtr<const IPCGAttributeAccessor> InputAccessor = PCGAttributeAccessorHelpers::CreateConstAccessor(InPointData, InputSource);
148 Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys> InputKeys = PCGAttributeAccessorHelpers::CreateConstKeys(InPointData, InputSource);
150 Если (!InputAccessor.IsValid() || !InputKeys.IsValid())
152   Вызывает PCGE_LOG_C(Warning, GraphAndLog, &Context, LOCTEXT("InputAccessorCreationFailed", "Failed to create input accessor or iterator in MatchAndSet"))
153   Завершает вызов без значения
157 Объявляет — TUniquePtr<IPCGAttributeAccessor> SetTargetAccessor = PCGAttributeAccessorHelpers::CreateAccessor(OutPointData, SetTarget);
158 Объявляет — TUniquePtr<IPCGAttributeAccessorKeys> SetTargetKeys = PCGAttributeAccessorHelpers::CreateKeys(OutPointData, SetTarget);
160 Если (!SetTargetAccessor.IsValid() || !SetTargetKeys.IsValid())
162   Вызывает PCGE_LOG_C(Warning, GraphAndLog, &Context, LOCTEXT("FailedToCreateTargetAccessor", "Failed to create output accessor or iterator"))
163   Завершает вызов без значения
166 Если (SetTargetAccessor->IsReadOnly())
168   Вызывает PCGE_LOG_C(Warning, GraphAndLog, &Context, FText::Format(LOCTEXT("SetTargetAccessorIsReadOnly", "Attribute/Property '{0}' is read only."), SetTarget.GetDisplayText()))
169   Завершает вызов без значения
172 Объявляет — auto MatchAndSetOperation = [&InputAccessor, &InputKeys, &EntryMatchSourceAccessors, &EntrySetValueAccessors, &EntryKeys, &SetTargetAccessor, &SetTargetKeys](auto MatchDummy) { using MatchType = decltype(MatchDummy); auto GetValueIndex = [&InputAccessor, &InputKeys, &EntryMatchSourceAccessors, &EntryKeys](int32 Index) -> int32 { MatchType Value{}; EPCGAttributeAccessorFlags Flags = EPCGAttributeAccessorFlags::AllowBroadcast; InputAccessor->Get<MatchType>(Value, Index, *InputKeys, Flags); for (int32 SourceIndex = 0; SourceIndex < EntryMatchSourceAccessors.Num(); ++SourceIndex) { MatchType SourceValue{}; EntryMatchSourceAccessors[SourceIndex]->Get<MatchType>(SourceValue, *EntryKeys, Flags); if (PCG::Private::MetadataTraits<MatchType>::Equal(Value, SourceValue)) { return SourceIndex; } } return -1; }; auto SetValueOperation = [&GetValueIndex, &EntrySetValueAccessors, &EntryKeys, &SetTargetAccessor, &SetTargetKeys](auto SetValueDummy) { using OutputType = decltype(SetValueDummy); EPCGAttributeAccessorFlags Flags = EPCGAttributeAccessorFlags::AllowBroadcast; // Cache values to set TArray<OutputType> Values; Values.Reserve(EntrySetValueAccessors.Num()); for (TUniquePtr<const IPCGAttributeAccessor>& InputAccessor : EntrySetValueAccessors) { InputAccessor->Get<OutputType>(Values.Emplace_GetRef(), *EntryKeys, Flags); } // Set values on points const int32 NumberOfElements = SetTargetKeys->GetNum(); for (int32 ElementIndex = 0; ElementIndex < NumberOfElements; ++ElementIndex) { const int32 ValueIndex = GetValueIndex(ElementIndex); if (ValueIndex >= 0) { SetTargetAccessor->Set<OutputType>(Values[ValueIndex], ElementIndex, *SetTargetKeys, Flags); } } return true; }; return PCGMetadataAttribute::CallbackWithRightType(SetTargetAccessor->GetUnderlyingType(), SetValueOperation); };
227 Если (!PCGMetadataAttribute::CallbackWithRightType(InputAccessor->GetUnderlyingType(), MatchAndSetOperation))
229   Вызывает PCGE_LOG_C(Warning, GraphAndLog, &Context, LOCTEXT("ErrorGettingSettingValues", "Error while getting/setting values in the MatchAndSet"))
```

<a id="sym-569365"></a>

## UPCGMatchAndSetByAttribute::MatchAndSet_Implementation::__anon18d82e130102

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetByAttribute.cpp, строка 129 · function

```
UPCGMatchAndSetByAttribute::MatchAndSet_Implementation::__anon18d82e130102(auto&& Value)
```

Лямбда AST · строки 129–132

```
128 Захват лямбды — [&EntryMatchSourceAccessors]
130 Операция — using ConstantType = std::decay_t<decltype(Value)>;
131 Вызывает EntryMatchSourceAccessors.Emplace(MakeUnique<FPCGConstantValueAccessor<ConstantType>>(std::forward<decltype(Value)>(Value)))
```

<a id="sym-569366"></a>

## UPCGMatchAndSetByAttribute::MatchAndSet_Implementation::__anon18d82e130202

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetByAttribute.cpp, строка 135 · function

```
UPCGMatchAndSetByAttribute::MatchAndSet_Implementation::__anon18d82e130202(auto&& Value)
```

Лямбда AST · строки 135–138

```
134 Захват лямбды — [&EntrySetValueAccessors]
136 Операция — using ConstantType = std::decay_t<decltype(Value)>;
137 Вызывает EntrySetValueAccessors.Emplace(MakeUnique<FPCGConstantValueAccessor<ConstantType>>(std::forward<decltype(Value)>(Value)))
```

<a id="sym-569367"></a>

## UPCGMatchAndSetByAttribute::MatchAndSet_Implementation::__anon18d82e130302

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetByAttribute.cpp, строка 173 · function

```
UPCGMatchAndSetByAttribute::MatchAndSet_Implementation::__anon18d82e130302(auto MatchDummy)
```

Лямбда AST · строки 173–225

```
172 Захват лямбды — [&InputAccessor, &InputKeys, &EntryMatchSourceAccessors, &EntrySetValueAccessors, &EntryKeys, &SetTargetAccessor, &SetTargetKeys]
174 Операция — using MatchType = decltype(MatchDummy);
175 Объявляет — auto GetValueIndex = [&InputAccessor, &InputKeys, &EntryMatchSourceAccessors, &EntryKeys](int32 Index) -> int32 { MatchType Value{}; EPCGAttributeAccessorFlags Flags = EPCGAttributeAccessorFlags::AllowBroadcast; InputAccessor->Get<MatchType>(Value, Index, *InputKeys, Flags); for (int32 SourceIndex = 0; SourceIndex < EntryMatchSourceAccessors.Num(); ++SourceIndex) { MatchType SourceValue{}; EntryMatchSourceAccessors[SourceIndex]->Get<MatchType>(SourceValue, *EntryKeys, Flags); if (PCG::Private::MetadataTraits<MatchType>::Equal(Value, SourceValue)) { return SourceIndex; } } return -1; };
196 Объявляет — auto SetValueOperation = [&GetValueIndex, &EntrySetValueAccessors, &EntryKeys, &SetTargetAccessor, &SetTargetKeys](auto SetValueDummy) { using OutputType = decltype(SetValueDummy); EPCGAttributeAccessorFlags Flags = EPCGAttributeAccessorFlags::AllowBroadcast; // Cache values to set TArray<OutputType> Values; Values.Reserve(EntrySetValueAccessors.Num()); for (TUniquePtr<const IPCGAttributeAccessor>& InputAccessor : EntrySetValueAccessors) { InputAccessor->Get<OutputType>(Values.Emplace_GetRef(), *EntryKeys, Flags); } // Set values on points const int32 NumberOfElements = SetTargetKeys->GetNum(); for (int32 ElementIndex = 0; ElementIndex < NumberOfElements; ++ElementIndex) { const int32 ValueIndex = GetValueIndex(ElementIndex); if (ValueIndex >= 0) { SetTargetAccessor->Set<OutputType>(Values[ValueIndex], ElementIndex, *SetTargetKeys, Flags); } } return true; };
224 Возвращает PCGMetadataAttribute::CallbackWithRightType(SetTargetAccessor->GetUnderlyingType(), SetValueOperation)
```

<a id="sym-569368"></a>

## UPCGMatchAndSetByAttribute::MatchAndSet_Implementation::__anon18d82e130302::__anon18d82e130402

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetByAttribute.cpp, строка 176 · function

```
int32 UPCGMatchAndSetByAttribute::MatchAndSet_Implementation::__anon18d82e130302::__anon18d82e130402(int32 Index)
```

Лямбда AST · строки 176–194

```
175 Захват лямбды — [&InputAccessor, &InputKeys, &EntryMatchSourceAccessors, &EntryKeys]
177 Объявляет — MatchType Value{};
178 Объявляет — EPCGAttributeAccessorFlags Flags = EPCGAttributeAccessorFlags::AllowBroadcast;
180 Вызывает InputAccessor->Get<MatchType>(Value, Index, *InputKeys, Flags)
182 Цикл — for (int32 SourceIndex = 0; SourceIndex < EntryMatchSourceAccessors.Num(); ++SourceIndex)
184   Объявляет — MatchType SourceValue{};
185   Вызывает EntryMatchSourceAccessors[SourceIndex]->Get<MatchType>(SourceValue, *EntryKeys, Flags)
187   Если (PCG::Private::MetadataTraits<MatchType>::Equal(Value, SourceValue))
189     Возвращает SourceIndex
193 Возвращает -1
```

<a id="sym-569369"></a>

## UPCGMatchAndSetByAttribute::MatchAndSet_Implementation::__anon18d82e130302::__anon18d82e130502

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetByAttribute.cpp, строка 197 · function

```
UPCGMatchAndSetByAttribute::MatchAndSet_Implementation::__anon18d82e130302::__anon18d82e130502(auto SetValueDummy)
```

Лямбда AST · строки 197–222

```
196 Захват лямбды — [&GetValueIndex, &EntrySetValueAccessors, &EntryKeys, &SetTargetAccessor, &SetTargetKeys]
198 Операция — using OutputType = decltype(SetValueDummy);
199 Объявляет — EPCGAttributeAccessorFlags Flags = EPCGAttributeAccessorFlags::AllowBroadcast;
202 Объявляет — TArray<OutputType> Values;
203 Вызывает Values.Reserve(EntrySetValueAccessors.Num())
205 Перебор — for (TUniquePtr<const IPCGAttributeAccessor>& InputAccessor : EntrySetValueAccessors)
207   Вызывает InputAccessor->Get<OutputType>(Values.Emplace_GetRef(), *EntryKeys, Flags)
211 Объявляет — const int32 NumberOfElements = SetTargetKeys->GetNum();
212 Цикл — for (int32 ElementIndex = 0; ElementIndex < NumberOfElements; ++ElementIndex)
214   Объявляет — const int32 ValueIndex = GetValueIndex(ElementIndex);
215   Если (ValueIndex >= 0)
217     Вызывает SetTargetAccessor->Set<OutputType>(Values[ValueIndex], ElementIndex, *SetTargetKeys, Flags)
221 Возвращает true
```

<a id="sym-569370"></a>

## UPCGMatchAndSetByAttribute::ValidatePreconditions_Implementation

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetByAttribute.cpp, строка 233 · function

```
bool UPCGMatchAndSetByAttribute::ValidatePreconditions_Implementation(const UPCGPointData * InPointData) const
```

AST · строки 233–251

```
235 Если (!InPointData || !InPointData->Metadata)
237   Возвращает false
241 Объявляет — FName AttributeName = ((MatchSourceAttribute == NAME_None) ? InPointData->Metadata->GetLatestAttributeNameOrNone() : MatchSourceAttribute);
243 Если (!InPointData->Metadata->HasAttribute(AttributeName))
245   Возвращает false
249 Объявляет — const FPCGMetadataAttributeBase* AttributeToMatch = InPointData->Metadata->GetConstAttribute(AttributeName);
250 Возвращает AttributeToMatch && AttributeToMatch->GetTypeId() == static_cast<uint16>(MatchSourceType)
```

<a id="sym-569371"></a>

## FPCGMatchAndSetWeightedEntry::FPCGMatchAndSetWeightedEntry

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetWeighted.cpp, строка 18 · function

```
FPCGMatchAndSetWeightedEntry::FPCGMatchAndSetWeightedEntry()
```

Выполняет присваивание Value.bAllowsTypeChange из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–21

```
20 Записывает в Value.bAllowsTypeChange значение false
```

<a id="sym-569372"></a>

## FPCGMatchAndSetWeightedEntry::OnPostLoad

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetWeighted.cpp, строка 24 · function

```
void FPCGMatchAndSetWeightedEntry::OnPostLoad()
```

Передаёт управление Value.OnPostLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает Value.OnPostLoad()
```

<a id="sym-569373"></a>

## UPCGMatchAndSetWeighted::SetType

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetWeighted.cpp, строка 30 · function

```
void UPCGMatchAndSetWeighted::SetType(EPCGMetadataTypes InType)
```

AST · строки 30–38

```
32 Перебор — for (FPCGMatchAndSetWeightedEntry& Entry : Entries)
34   Записывает в Entry.Value.Type значение InType
37 Вызывает Super::SetType(InType)
```

<a id="sym-569374"></a>

## UPCGMatchAndSetWeighted::PostEditChangeProperty

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetWeighted.cpp, строка 41 · function

```
void UPCGMatchAndSetWeighted::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 41–55

```
43 Если (PropertyChangedEvent.Property)
45   Объявляет — const FName& PropertyName = PropertyChangedEvent.Property->GetFName();
47   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPCGMatchAndSetWeighted, Entries))
50     Вызывает SetType(Type)
54 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-569375"></a>

## UPCGMatchAndSetWeighted::PostLoad

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetWeighted.cpp, строка 57 · function

```
void UPCGMatchAndSetWeighted::PostLoad()
```

AST · строки 57–65

```
59 Вызывает Super::PostLoad()
61 Перебор — for (FPCGMatchAndSetWeightedEntry& Entry : Entries)
63   Вызывает Entry.OnPostLoad()
```

<a id="sym-569376"></a>

## UPCGMatchAndSetWeighted::MatchAndSet_Implementation

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetWeighted.cpp, строка 68 · function

```
void UPCGMatchAndSetWeighted::MatchAndSet_Implementation(FPCGContext & Context,const UPCGPointMatchAndSetSettings * InSettings,const UPCGPointData * InPointData,UPCGPointData * OutPointData) const
```

AST · строки 68–181

```
74 Вызывает check(InSettings && InPointData && OutPointData)
75 Вызывает check(OutPointData->Metadata)
76 Вызывает check(InPointData->GetPoints().Num() == OutPointData->GetMutablePoints().Num())
78 Если (Entries.Num() == 0)
80   Завершает вызов без значения
83 Объявляет — const FPCGAttributePropertySelector& SetTarget = InSettings->SetTarget;
86 Если (!CreateAttributeIfNeeded(Context, SetTarget, Entries[0].Value, OutPointData, InSettings))
88   Завершает вызов без значения
91 Объявляет — TArray<TUniquePtr<const IPCGAttributeAccessor>> EntryValueAccessors;
92 Вызывает EntryValueAccessors.Reserve(Entries.Num())
93 Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys> EntryKeys = MakeUnique<FPCGAttributeAccessorKeysSingleObjectPtr<void>>();
95 Объявляет — auto CreateConstantAccessor = [&EntryValueAccessors](auto&& Value) { using ConstantType = std::decay_t<decltype(Value)>; EntryValueAccessors.Emplace(MakeUnique<FPCGConstantValueAccessor<ConstantType>>(std::forward<decltype(Value)>(Value))); };
101 Объявляет — TArray<int> CumulativeWeights;
103 Объявляет — int TotalWeight = 0;
105 Перебор — for (const FPCGMatchAndSetWeightedEntry& Entry : Entries)
107   Обновляет TotalWeight операцией += с Entry.Weight
108   Вызывает CumulativeWeights.Add(TotalWeight)
109   Вызывает Entry.Value.Dispatcher(CreateConstantAccessor)
112 Если (TotalWeight <= 0)
114   Завершает вызов без значения
118 Объявляет — const IPCGGraphExecutionSource* ExecutionSource = Context.ExecutionSource.Get();
119 Объявляет — const TArray<FPCGPoint>& InPoints = InPointData->GetPoints();
121 Объявляет — TUniquePtr<IPCGAttributeAccessor> SetTargetAccessor = PCGAttributeAccessorHelpers::CreateAccessor(OutPointData, SetTarget);
122 Объявляет — TUniquePtr<IPCGAttributeAccessorKeys> SetTargetKeys = PCGAttributeAccessorHelpers::CreateKeys(OutPointData, SetTarget);
124 Если (!SetTargetAccessor.IsValid() || !SetTargetKeys.IsValid())
126   Вызывает PCGE_LOG_C(Warning, GraphAndLog, &Context, LOCTEXT("FailedToCreateTargetAccessor", "Failed to create output accessor or iterator"))
127   Завершает вызов без значения
130 Если (SetTargetAccessor->IsReadOnly())
132   Вызывает PCGE_LOG_C(Warning, GraphAndLog, &Context, FText::Format(LOCTEXT("SetTargetAccessorIsReadOnly", "Attribute/Property '{0}' is read only."), SetTarget.GetDisplayText()))
133   Завершает вызов без значения
136 Объявляет — auto GetValueIndexFromElementIndex = [&InPoints, InSettings, ExecutionSource, &CumulativeWeights, TotalWeight](int32 Index) -> int32 { const FPCGPoint& Point = InPoints[Index]; FRandomStream RandomSource = PCGHelpers::GetRandomStreamFromSeed(Point.Seed, InSettings, ExecutionSource); int RandomWeightedPick = RandomSource.RandRange(0, TotalWeight - 1); int RandomPick = 0; while (RandomPick < CumulativeWeights.Num() && CumulativeWeights[RandomPick] <= RandomWeightedPick) { ++RandomPick; } return RandomPick; };
152 Объявляет — auto MatchAndSetOperation = [&GetValueIndexFromElementIndex, &EntryKeys, &EntryValueAccessors, &SetTargetAccessor, &SetTargetKeys](auto Dummy) { using OutputType = decltype(Dummy); EPCGAttributeAccessorFlags Flags = EPCGAttributeAccessorFlags::AllowBroadcast; // Cache values to set TArray<OutputType> Values; Values.Reserve(EntryValueAccessors.Num()); for (TUniquePtr<const IPCGAttributeAccessor>& InputAccessor : EntryValueAccessors) { InputAccessor->Get<OutputType>(Values.Emplace_GetRef(), *EntryKeys, Flags); } // Set values on points const int32 NumberOfElements = SetTargetKeys->GetNum(); for (int32 ElementIndex = 0; ElementIndex < NumberOfElements; ++ElementIndex) { const int32 ValueIndex = GetValueIndexFromElementIndex(ElementIndex); SetTargetAccessor->Set<OutputType>(Values[ValueIndex], ElementIndex, *SetTargetKeys, Flags); } return true; };
177 Если (!PCGMetadataAttribute::CallbackWithRightType(SetTargetAccessor->GetUnderlyingType(), MatchAndSetOperation))
179   Вызывает PCGE_LOG_C(Warning, GraphAndLog, &Context, LOCTEXT("ErrorGettingSettingValues", "Error while getting/setting values in the MatchAndSet"))
```

<a id="sym-569377"></a>

## UPCGMatchAndSetWeighted::MatchAndSet_Implementation::__anon1e1e7bf50102

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetWeighted.cpp, строка 96 · function

```
UPCGMatchAndSetWeighted::MatchAndSet_Implementation::__anon1e1e7bf50102(auto&& Value)
```

Лямбда AST · строки 96–99

```
95 Захват лямбды — [&EntryValueAccessors]
97 Операция — using ConstantType = std::decay_t<decltype(Value)>;
98 Вызывает EntryValueAccessors.Emplace(MakeUnique<FPCGConstantValueAccessor<ConstantType>>(std::forward<decltype(Value)>(Value)))
```

<a id="sym-569378"></a>

## UPCGMatchAndSetWeighted::MatchAndSet_Implementation::__anon1e1e7bf50202

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetWeighted.cpp, строка 137 · function

```
int32 UPCGMatchAndSetWeighted::MatchAndSet_Implementation::__anon1e1e7bf50202(int32 Index)
```

Лямбда AST · строки 137–150

```
136 Захват лямбды — [&InPoints, InSettings, ExecutionSource, &CumulativeWeights, TotalWeight]
138 Объявляет — const FPCGPoint& Point = InPoints[Index];
140 Объявляет — FRandomStream RandomSource = PCGHelpers::GetRandomStreamFromSeed(Point.Seed, InSettings, ExecutionSource);
141 Объявляет — int RandomWeightedPick = RandomSource.RandRange(0, TotalWeight - 1);
143 Объявляет — int RandomPick = 0;
144 Цикл с условием — while (RandomPick < CumulativeWeights.Num() && CumulativeWeights[RandomPick] <= RandomWeightedPick)
146   Операция — ++RandomPick
149 Возвращает RandomPick
```

<a id="sym-569379"></a>

## UPCGMatchAndSetWeighted::MatchAndSet_Implementation::__anon1e1e7bf50302

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetWeighted.cpp, строка 153 · function

```
UPCGMatchAndSetWeighted::MatchAndSet_Implementation::__anon1e1e7bf50302(auto Dummy)
```

Лямбда AST · строки 153–175

```
152 Захват лямбды — [&GetValueIndexFromElementIndex, &EntryKeys, &EntryValueAccessors, &SetTargetAccessor, &SetTargetKeys]
154 Операция — using OutputType = decltype(Dummy);
155 Объявляет — EPCGAttributeAccessorFlags Flags = EPCGAttributeAccessorFlags::AllowBroadcast;
158 Объявляет — TArray<OutputType> Values;
159 Вызывает Values.Reserve(EntryValueAccessors.Num())
161 Перебор — for (TUniquePtr<const IPCGAttributeAccessor>& InputAccessor : EntryValueAccessors)
163   Вызывает InputAccessor->Get<OutputType>(Values.Emplace_GetRef(), *EntryKeys, Flags)
167 Объявляет — const int32 NumberOfElements = SetTargetKeys->GetNum();
168 Цикл — for (int32 ElementIndex = 0; ElementIndex < NumberOfElements; ++ElementIndex)
170   Объявляет — const int32 ValueIndex = GetValueIndexFromElementIndex(ElementIndex);
171   Вызывает SetTargetAccessor->Set<OutputType>(Values[ValueIndex], ElementIndex, *SetTargetKeys, Flags)
174 Возвращает true
```

<a id="sym-569380"></a>

## FPCGMatchAndSetWeightedByCategoryEntryList::FPCGMatchAndSetWeightedByCategoryEntryList

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetWeightedByCategory.cpp, строка 19 · function

```
FPCGMatchAndSetWeightedByCategoryEntryList::FPCGMatchAndSetWeightedByCategoryEntryList()
```

Выполняет присваивание CategoryValue.bAllowsTypeChange из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 19–22

```
21 Записывает в CategoryValue.bAllowsTypeChange значение false
```

<a id="sym-569381"></a>

## FPCGMatchAndSetWeightedByCategoryEntryList::OnPostLoad

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetWeightedByCategory.cpp, строка 25 · function

```
void FPCGMatchAndSetWeightedByCategoryEntryList::OnPostLoad()
```

AST · строки 25–33

```
27 Вызывает CategoryValue.OnPostLoad()
29 Перебор — for (FPCGMatchAndSetWeightedEntry& Entry : WeightedEntries)
31   Вызывает Entry.OnPostLoad()
```

<a id="sym-569382"></a>

## FPCGMatchAndSetWeightedByCategoryEntryList::SetType

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetWeightedByCategory.cpp, строка 36 · function

```
void FPCGMatchAndSetWeightedByCategoryEntryList::SetType(EPCGMetadataTypes InType)
```

AST · строки 36–42

```
38 Перебор — for (FPCGMatchAndSetWeightedEntry& Entry : WeightedEntries)
40   Записывает в Entry.Value.Type значение InType
```

<a id="sym-569383"></a>

## FPCGMatchAndSetWeightedByCategoryEntryList::GetTotalWeight

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetWeightedByCategory.cpp, строка 44 · function

```
int FPCGMatchAndSetWeightedByCategoryEntryList::GetTotalWeight() const
```

AST · строки 44–54

```
46 Объявляет — int TotalWeight = 0;
48 Перебор — for (const FPCGMatchAndSetWeightedEntry& Entry : WeightedEntries)
50   Обновляет TotalWeight операцией += с Entry.Weight
53 Возвращает TotalWeight
```

<a id="sym-569384"></a>

## UPCGMatchAndSetWeightedByCategory::SetType

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetWeightedByCategory.cpp, строка 56 · function

```
void UPCGMatchAndSetWeightedByCategory::SetType(EPCGMetadataTypes InType)
```

AST · строки 56–64

```
58 Перебор — for (FPCGMatchAndSetWeightedByCategoryEntryList& Category : Categories)
60   Вызывает Category.SetType(InType)
63 Вызывает Super::SetType(InType)
```

<a id="sym-569385"></a>

## UPCGMatchAndSetWeightedByCategory::SetCategoryType

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetWeightedByCategory.cpp, строка 66 · function

```
void UPCGMatchAndSetWeightedByCategory::SetCategoryType(EPCGMetadataTypes InType)
```

AST · строки 66–72

```
68 Перебор — for (FPCGMatchAndSetWeightedByCategoryEntryList& Category : Categories)
70   Записывает в Category.CategoryValue.Type значение InType
```

<a id="sym-569386"></a>

## UPCGMatchAndSetWeightedByCategory::PostEditChangeProperty

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetWeightedByCategory.cpp, строка 75 · function

```
void UPCGMatchAndSetWeightedByCategory::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 75–98

```
77 Если (PropertyChangedEvent.Property)
79   Объявляет — const FName& PropertyName = PropertyChangedEvent.Property->GetFName();
81   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPCGMatchAndSetWeightedByCategory, CategoryType))
83     Вызывает SetCategoryType(CategoryType)
85   Иначе
85     Если (PropertyName == GET_MEMBER_NAME_CHECKED(FPCGMatchAndSetWeightedByCategoryEntryList, WeightedEntries))
88       Вызывает SetType(Type)
90     Иначе
90       Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPCGMatchAndSetWeightedByCategory, Categories))
92         Вызывает SetCategoryType(CategoryType)
93         Вызывает SetType(Type)
97 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-569387"></a>

## UPCGMatchAndSetWeightedByCategory::PostLoad

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetWeightedByCategory.cpp, строка 100 · function

```
void UPCGMatchAndSetWeightedByCategory::PostLoad()
```

AST · строки 100–120

```
102 Вызывает Super::PostLoad()
104 Если (CategoryType == EPCGMetadataTypes::String)
106   Если (CategoryStringMode_DEPRECATED == EPCGMetadataTypesConstantStructStringMode::SoftObjectPath)
108     Записывает в CategoryType значение EPCGMetadataTypes::SoftObjectPath
110   Иначе
110     Если (CategoryStringMode_DEPRECATED == EPCGMetadataTypesConstantStructStringMode::SoftClassPath)
112       Записывает в CategoryType значение EPCGMetadataTypes::SoftClassPath
116 Перебор — for (FPCGMatchAndSetWeightedByCategoryEntryList& Category : Categories)
118   Вызывает Category.OnPostLoad()
```

<a id="sym-569388"></a>

## UPCGMatchAndSetWeightedByCategory::MatchAndSet_Implementation

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetWeightedByCategory.cpp, строка 123 · function

```
void UPCGMatchAndSetWeightedByCategory::MatchAndSet_Implementation(FPCGContext & Context,const UPCGPointMatchAndSetSettings * InSettings,const UPCGPointData * InPointData,UPCGPointData * OutPointData) const
```

AST · строки 123–323

```
130 Вызывает check(InSettings && InPointData && OutPointData)
131 Вызывает check(OutPointData->Metadata)
132 Вызывает check(InPointData->GetPoints().Num() == OutPointData->GetMutablePoints().Num())
134 Объявляет — bool bHasAtLeastOneNonEmptyEntry = false;
135 Объявляет — int32 DefaultCategoryIndex = INDEX_NONE;
136 Объявляет — const FPCGMetadataTypesConstantStruct* FirstValueForTypeExtraction = nullptr;
138 Цикл — for(int32 CategoryIndex = 0; CategoryIndex < Categories.Num(); ++CategoryIndex)
140   Объявляет — const FPCGMatchAndSetWeightedByCategoryEntryList& Category = Categories[CategoryIndex];
142   Если (Category.bIsDefault && DefaultCategoryIndex == INDEX_NONE)
144     Записывает в DefaultCategoryIndex значение CategoryIndex
147   Если (Category.GetTotalWeight() > 0)
149     Записывает в bHasAtLeastOneNonEmptyEntry значение true
151     Вызывает check(Category.WeightedEntries.Num() > 0)
152     Записывает в FirstValueForTypeExtraction значение &Category.WeightedEntries[0].Value
156 Если (!bHasAtLeastOneNonEmptyEntry)
158   Завершает вызов без значения
161 Объявляет — FPCGAttributePropertyInputSelector InputSource;
162 Вызывает InputSource.SetAttributeName(CategoryAttribute)
163 Записывает в InputSource значение InputSource.CopyAndFixLast(InPointData)
166 Объявляет — FPCGAttributePropertyOutputSelector SetTarget = InSettings->SetTarget.CopyAndFixSource(&InputSource, OutPointData);
169 Если (!CreateAttributeIfNeeded(Context, SetTarget, *FirstValueForTypeExtraction, OutPointData, InSettings))
171   Завершает вызов без значения
174 Объявляет — TArray<TUniquePtr<const IPCGAttributeAccessor>> EntryCategoryAccessors;
175 Объявляет — TArray<TArray<TUniquePtr<const IPCGAttributeAccessor>>> EntryValueAccessors;
176 Вызывает EntryCategoryAccessors.Reserve(Categories.Num())
177 Вызывает EntryValueAccessors.Reserve(Categories.Num())
179 Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys> EntryKeys = MakeUnique<FPCGAttributeAccessorKeysSingleObjectPtr<void>>();
181 Объявляет — auto CreateConstantCategoryAccessor = [&EntryCategoryAccessors](auto&& Value) { using ConstantType = std::decay_t<decltype(Value)>; EntryCategoryAccessors.Emplace(MakeUnique<FPCGConstantValueAccessor<ConstantType>>(std::forward<decltype(Value)>(Value))); };
187 Перебор — for (const FPCGMatchAndSetWeightedByCategoryEntryList& Category : Categories)
189   Вызывает Category.CategoryValue.Dispatcher(CreateConstantCategoryAccessor)
191   Объявляет — TArray<TUniquePtr<const IPCGAttributeAccessor>>& ValuesAccessor = EntryValueAccessors.Emplace_GetRef();
192   Перебор — for (const FPCGMatchAndSetWeightedEntry& WeightedEntry : Category.WeightedEntries)
194     Вызывает WeightedEntry.Value.Dispatcher([&ValuesAccessor](auto&& Value) { using ConstantType = std::decay_t<decltype(Value)>; ValuesAccessor.Emplace(MakeUnique<FPCGConstantValueAccessor<ConstantType>>(std::forward<decltype(Value)>(Value))); })
203 Объявляет — const IPCGGraphExecutionSource* ExecutionSource = Context.ExecutionSource.Get();
204 Объявляет — const TArray<FPCGPoint>& InPoints = InPointData->GetPoints();
206 Объявляет — TUniquePtr<const IPCGAttributeAccessor> InputAccessor = PCGAttributeAccessorHelpers::CreateConstAccessor(InPointData, InputSource);
207 Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys> InputKeys = PCGAttributeAccessorHelpers::CreateConstKeys(InPointData, InputSource);
209 Если (!InputAccessor.IsValid() || !InputKeys.IsValid())
211   Вызывает PCGE_LOG_C(Warning, GraphAndLog, &Context, LOCTEXT("InputAccessorFailed", "Failed to create input accessor or iterator in MatchAndSet"))
212   Завершает вызов без значения
215 Объявляет — TUniquePtr<IPCGAttributeAccessor> SetTargetAccessor = PCGAttributeAccessorHelpers::CreateAccessor(OutPointData, SetTarget);
216 Объявляет — TUniquePtr<IPCGAttributeAccessorKeys> SetTargetKeys = PCGAttributeAccessorHelpers::CreateKeys(OutPointData, SetTarget);
218 Если (!SetTargetAccessor.IsValid() || !SetTargetKeys.IsValid())
220   Вызывает PCGE_LOG_C(Warning, GraphAndLog, &Context, LOCTEXT("FailedToCreateTargetAccessor", "Failed to create output accessor or iterator"))
221   Завершает вызов без значения
224 Если (SetTargetAccessor->IsReadOnly())
226   Вызывает PCGE_LOG_C(Warning, GraphAndLog, &Context, FText::Format(LOCTEXT("SetTargetAccessorIsReadOnly", "Attribute/Property '{0}' is read only."), SetTarget.GetDisplayText()))
227   Завершает вызов без значения
230 Объявляет — auto GetValueIndex = [this, InSettings, ExecutionSource, &InPoints](int32 CategoryIndex, int32 PointIndex) -> int32 { const FPCGMatchAndSetWeightedByCategoryEntryList& Category = Categories[CategoryIndex]; const int32 TotalWeight = Category.GetTotalWeight(); if (TotalWeight == 0) { return INDEX_NONE; } const FPCGPoint& Point = InPoints[PointIndex]; FRandomStream RandomSource = PCGHelpers::GetRandomStreamFromSeed(Point.Seed, InSettings, ExecutionSource); int RandomWeightedPick = RandomSource.RandRange(0, TotalWeight - 1); int RandomPick = 0; while (RandomPick < Category.WeightedEntries.Num() && RandomWeightedPick >= Category.WeightedEntries[RandomPick].Weight) { RandomWeightedPick -= Category.WeightedEntries[RandomPick].Weight; ++RandomPick; } return RandomPick; };
255 Объявляет — auto MatchAndSetOperation = [&GetValueIndex, &InputAccessor, &InputKeys, &EntryCategoryAccessors, &EntryValueAccessors, &EntryKeys, DefaultCategoryIndex, &SetTargetAccessor, &SetTargetKeys](auto MatchDummy) { using MatchType = decltype(MatchDummy); auto GetCategoryIndex = [&InputAccessor, &InputKeys, &EntryCategoryAccessors, &EntryKeys, DefaultCategoryIndex](int32 Index) -> int32 { EPCGAttributeAccessorFlags Flags = EPCGAttributeAccessorFlags::AllowBroadcast; MatchType Value{}; InputAccessor->Get<MatchType>(Value, Index, *InputKeys, Flags); for (int32 CategoryIndex = 0; CategoryIndex < EntryCategoryAccessors.Num(); ++CategoryIndex) { MatchType SourceValue{}; EntryCategoryAccessors[CategoryIndex]->Get<MatchType>(SourceValue, *EntryKeys, Flags); if (PCG::Private::MetadataTraits<MatchType>::Equal(Value, SourceValue)) { return CategoryIndex; } } return DefaultCategoryIndex; }; auto SetValueOperation = [&GetCategoryIndex, &GetValueIndex, &EntryValueAccessors, &EntryKeys, &SetTargetAccessor, &SetTargetKeys](auto SetValueDummy) { using OutputType = decltype(SetValueDummy); EPCGAttributeAccessorFlags Flags = EPCGAttributeAccessorFlags::AllowBroadcast; // Cache values to set TArray<TArray<OutputType>> Values; Values.Reserve(EntryValueAccessors.Num()); for (const TArray<TUniquePtr<const IPCGAttributeAccessor>>& CategoryValueAccessor : EntryValueAccessors) { TArray<OutputType>& CategoryValues = Values.Emplace_GetRef(); CategoryValues.Reserve(CategoryValueAccessor.Num()); for (const TUniquePtr<const IPCGAttributeAccessor>& ValueAccessor : CategoryValueAccessor) { ValueAccessor->Get<OutputType>(CategoryValues.Emplace_GetRef(), *EntryKeys, Flags); } } // Set values on points const int32 NumberOfElements = SetTargetKeys->GetNum(); for (int32 ElementIndex = 0; ElementIndex < NumberOfElements; ++ElementIndex) { const int32 CategoryIndex = GetCategoryIndex(ElementIndex); if (CategoryIndex >= 0) { const int32 ValueIndex = GetValueIndex(CategoryIndex, ElementIndex); if (ValueIndex >= 0) { SetTargetAccessor->Set<OutputType>(Values[CategoryIndex][ValueIndex], ElementIndex, *SetTargetKeys, Flags); } } } return true; }; return PCGMetadataAttribute::CallbackWithRightType(SetTargetAccessor->GetUnderlyingType(), SetValueOperation); };
319 Если (!PCGMetadataAttribute::CallbackWithRightType(InputAccessor->GetUnderlyingType(), MatchAndSetOperation))
321   Вызывает PCGE_LOG_C(Warning, GraphAndLog, &Context, LOCTEXT("ErrorGettingSettingValues", "Error while getting/setting values in the MatchAndSet"))
```

<a id="sym-569389"></a>

## UPCGMatchAndSetWeightedByCategory::MatchAndSet_Implementation::__anon5bdaebae0102

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetWeightedByCategory.cpp, строка 182 · function

```
UPCGMatchAndSetWeightedByCategory::MatchAndSet_Implementation::__anon5bdaebae0102(auto&& Value)
```

Лямбда AST · строки 182–185

```
181 Захват лямбды — [&EntryCategoryAccessors]
183 Операция — using ConstantType = std::decay_t<decltype(Value)>;
184 Вызывает EntryCategoryAccessors.Emplace(MakeUnique<FPCGConstantValueAccessor<ConstantType>>(std::forward<decltype(Value)>(Value)))
```

<a id="sym-569390"></a>

## UPCGMatchAndSetWeightedByCategory::MatchAndSet_Implementation::__anon5bdaebae0202

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetWeightedByCategory.cpp, строка 195 · function

```
UPCGMatchAndSetWeightedByCategory::MatchAndSet_Implementation::__anon5bdaebae0202(auto&& Value)
```

Лямбда AST · строки 195–198

```
194 Захват лямбды — [&ValuesAccessor]
196 Операция — using ConstantType = std::decay_t<decltype(Value)>;
197 Вызывает ValuesAccessor.Emplace(MakeUnique<FPCGConstantValueAccessor<ConstantType>>(std::forward<decltype(Value)>(Value)))
```

<a id="sym-569391"></a>

## UPCGMatchAndSetWeightedByCategory::MatchAndSet_Implementation::__anon5bdaebae0302

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetWeightedByCategory.cpp, строка 231 · function

```
int32 UPCGMatchAndSetWeightedByCategory::MatchAndSet_Implementation::__anon5bdaebae0302(int32 CategoryIndex, int32 PointIndex)
```

Лямбда AST · строки 231–253

```
230 Захват лямбды — [this, InSettings, ExecutionSource, &InPoints]
232 Объявляет — const FPCGMatchAndSetWeightedByCategoryEntryList& Category = Categories[CategoryIndex];
233 Объявляет — const int32 TotalWeight = Category.GetTotalWeight();
235 Если (TotalWeight == 0)
237   Возвращает INDEX_NONE
240 Объявляет — const FPCGPoint& Point = InPoints[PointIndex];
242 Объявляет — FRandomStream RandomSource = PCGHelpers::GetRandomStreamFromSeed(Point.Seed, InSettings, ExecutionSource);
243 Объявляет — int RandomWeightedPick = RandomSource.RandRange(0, TotalWeight - 1);
245 Объявляет — int RandomPick = 0;
246 Цикл с условием — while (RandomPick < Category.WeightedEntries.Num() && RandomWeightedPick >= Category.WeightedEntries[RandomPick].Weight)
248   Обновляет RandomWeightedPick операцией -= с Category.WeightedEntries[RandomPick].Weight
249   Операция — ++RandomPick
252 Возвращает RandomPick
```

<a id="sym-569392"></a>

## UPCGMatchAndSetWeightedByCategory::MatchAndSet_Implementation::__anon5bdaebae0402

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetWeightedByCategory.cpp, строка 256 · function

```
UPCGMatchAndSetWeightedByCategory::MatchAndSet_Implementation::__anon5bdaebae0402(auto MatchDummy)
```

Лямбда AST · строки 256–317

```
255 Захват лямбды — [&GetValueIndex, &InputAccessor, &InputKeys, &EntryCategoryAccessors, &EntryValueAccessors, &EntryKeys, DefaultCategoryIndex, &SetTargetAccessor, &SetTargetKeys]
257 Операция — using MatchType = decltype(MatchDummy);
258 Объявляет — auto GetCategoryIndex = [&InputAccessor, &InputKeys, &EntryCategoryAccessors, &EntryKeys, DefaultCategoryIndex](int32 Index) -> int32 { EPCGAttributeAccessorFlags Flags = EPCGAttributeAccessorFlags::AllowBroadcast; MatchType Value{}; InputAccessor->Get<MatchType>(Value, Index, *InputKeys, Flags); for (int32 CategoryIndex = 0; CategoryIndex < EntryCategoryAccessors.Num(); ++CategoryIndex) { MatchType SourceValue{}; EntryCategoryAccessors[CategoryIndex]->Get<MatchType>(SourceValue, *EntryKeys, Flags); if (PCG::Private::MetadataTraits<MatchType>::Equal(Value, SourceValue)) { return CategoryIndex; } } return DefaultCategoryIndex; };
279 Объявляет — auto SetValueOperation = [&GetCategoryIndex, &GetValueIndex, &EntryValueAccessors, &EntryKeys, &SetTargetAccessor, &SetTargetKeys](auto SetValueDummy) { using OutputType = decltype(SetValueDummy); EPCGAttributeAccessorFlags Flags = EPCGAttributeAccessorFlags::AllowBroadcast; // Cache values to set TArray<TArray<OutputType>> Values; Values.Reserve(EntryValueAccessors.Num()); for (const TArray<TUniquePtr<const IPCGAttributeAccessor>>& CategoryValueAccessor : EntryValueAccessors) { TArray<OutputType>& CategoryValues = Values.Emplace_GetRef(); CategoryValues.Reserve(CategoryValueAccessor.Num()); for (const TUniquePtr<const IPCGAttributeAccessor>& ValueAccessor : CategoryValueAccessor) { ValueAccessor->Get<OutputType>(CategoryValues.Emplace_GetRef(), *EntryKeys, Flags); } } // Set values on points const int32 NumberOfElements = SetTargetKeys->GetNum(); for (int32 ElementIndex = 0; ElementIndex < NumberOfElements; ++ElementIndex) { const int32 CategoryIndex = GetCategoryIndex(ElementIndex); if (CategoryIndex >= 0) { const int32 ValueIndex = GetValueIndex(CategoryIndex, ElementIndex); if (ValueIndex >= 0) { SetTargetAccessor->Set<OutputType>(Values[CategoryIndex][ValueIndex], ElementIndex, *SetTargetKeys, Flags); } } } return true; };
316 Возвращает PCGMetadataAttribute::CallbackWithRightType(SetTargetAccessor->GetUnderlyingType(), SetValueOperation)
```

<a id="sym-569393"></a>

## UPCGMatchAndSetWeightedByCategory::MatchAndSet_Implementation::__anon5bdaebae0402::__anon5bdaebae0502

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetWeightedByCategory.cpp, строка 259 · function

```
int32 UPCGMatchAndSetWeightedByCategory::MatchAndSet_Implementation::__anon5bdaebae0402::__anon5bdaebae0502(int32 Index)
```

Лямбда AST · строки 259–277

```
258 Захват лямбды — [&InputAccessor, &InputKeys, &EntryCategoryAccessors, &EntryKeys, DefaultCategoryIndex]
260 Объявляет — EPCGAttributeAccessorFlags Flags = EPCGAttributeAccessorFlags::AllowBroadcast;
262 Объявляет — MatchType Value{};
263 Вызывает InputAccessor->Get<MatchType>(Value, Index, *InputKeys, Flags)
265 Цикл — for (int32 CategoryIndex = 0; CategoryIndex < EntryCategoryAccessors.Num(); ++CategoryIndex)
267   Объявляет — MatchType SourceValue{};
268   Вызывает EntryCategoryAccessors[CategoryIndex]->Get<MatchType>(SourceValue, *EntryKeys, Flags)
270   Если (PCG::Private::MetadataTraits<MatchType>::Equal(Value, SourceValue))
272     Возвращает CategoryIndex
276 Возвращает DefaultCategoryIndex
```

<a id="sym-569394"></a>

## UPCGMatchAndSetWeightedByCategory::MatchAndSet_Implementation::__anon5bdaebae0402::__anon5bdaebae0602

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetWeightedByCategory.cpp, строка 280 · function

```
UPCGMatchAndSetWeightedByCategory::MatchAndSet_Implementation::__anon5bdaebae0402::__anon5bdaebae0602(auto SetValueDummy)
```

Лямбда AST · строки 280–314

```
279 Захват лямбды — [&GetCategoryIndex, &GetValueIndex, &EntryValueAccessors, &EntryKeys, &SetTargetAccessor, &SetTargetKeys]
281 Операция — using OutputType = decltype(SetValueDummy);
282 Объявляет — EPCGAttributeAccessorFlags Flags = EPCGAttributeAccessorFlags::AllowBroadcast;
285 Объявляет — TArray<TArray<OutputType>> Values;
286 Вызывает Values.Reserve(EntryValueAccessors.Num())
287 Перебор — for (const TArray<TUniquePtr<const IPCGAttributeAccessor>>& CategoryValueAccessor : EntryValueAccessors)
289   Объявляет — TArray<OutputType>& CategoryValues = Values.Emplace_GetRef();
290   Вызывает CategoryValues.Reserve(CategoryValueAccessor.Num())
292   Перебор — for (const TUniquePtr<const IPCGAttributeAccessor>& ValueAccessor : CategoryValueAccessor)
294     Вызывает ValueAccessor->Get<OutputType>(CategoryValues.Emplace_GetRef(), *EntryKeys, Flags)
299 Объявляет — const int32 NumberOfElements = SetTargetKeys->GetNum();
300 Цикл — for (int32 ElementIndex = 0; ElementIndex < NumberOfElements; ++ElementIndex)
302   Объявляет — const int32 CategoryIndex = GetCategoryIndex(ElementIndex);
303   Если (CategoryIndex >= 0)
305     Объявляет — const int32 ValueIndex = GetValueIndex(CategoryIndex, ElementIndex);
306     Если (ValueIndex >= 0)
308       Вызывает SetTargetAccessor->Set<OutputType>(Values[CategoryIndex][ValueIndex], ElementIndex, *SetTargetKeys, Flags)
313 Возвращает true
```

<a id="sym-569395"></a>

## UPCGMatchAndSetWeightedByCategory::ValidatePreconditions_Implementation

Plugins/PCG/Source/PCG/Private/MatchAndSet/PCGMatchAndSetWeightedByCategory.cpp, строка 325 · function

```
bool UPCGMatchAndSetWeightedByCategory::ValidatePreconditions_Implementation(const UPCGPointData * InPointData) const
```

AST · строки 325–342

```
327 Если (!InPointData || !InPointData->Metadata)
329   Возвращает false
332 Объявляет — FName AttributeName = ((CategoryAttribute == NAME_None) ? InPointData->Metadata->GetLatestAttributeNameOrNone() : CategoryAttribute);
334 Если (!InPointData->Metadata->HasAttribute(AttributeName))
336   Возвращает false
340 Объявляет — const FPCGMetadataAttributeBase* AttributeToMatch = InPointData->Metadata->GetConstAttribute(AttributeName);
341 Возвращает AttributeToMatch && AttributeToMatch->GetTypeId() == static_cast<uint16>(CategoryType)
```

<a id="sym-569396"></a>

## FPCGSoftISMComponentDescriptor::FPCGSoftISMComponentDescriptor

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGISMDescriptor.cpp, строка 11 · function

```
FPCGSoftISMComponentDescriptor::FPCGSoftISMComponentDescriptor()
```

AST · строки 11–19

```
12 Инициализирует — : FSoftISMComponentDescriptor()
15 Записывает в ComponentClass значение UInstancedStaticMeshComponent::StaticClass()
16 Записывает в Mobility значение EComponentMobility::Static
17 Записывает в bGenerateOverlapEvents значение 0
18 Вызывает BodyInstance.SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
```

<a id="sym-569397"></a>

## FPCGSoftISMComponentDescriptor::FPCGSoftISMComponentDescriptor

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGISMDescriptor.cpp, строка 21 · function

```
FPCGSoftISMComponentDescriptor::FPCGSoftISMComponentDescriptor(const FISMComponentDescriptor & Other)
```

AST · строки 21–23

```
22 Инициализирует — : Super(Other)
23 Пустое тело функции.
```

<a id="sym-569398"></a>

## FPCGSoftISMComponentDescriptor::InitFrom

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGISMDescriptor.cpp, строка 25 · function

```
void FPCGSoftISMComponentDescriptor::InitFrom(const UStaticMeshComponent * Component,bool bInitBodyInstance)
```

AST · строки 25–29

```
27 Записывает в ComponentTags значение Component->ComponentTags
28 Вызывает Super::InitFrom(Component, bInitBodyInstance)
```

<a id="sym-569399"></a>

## FPCGSoftISMComponentDescriptor::InitComponent

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGISMDescriptor.cpp, строка 31 · function

```
void FPCGSoftISMComponentDescriptor::InitComponent(UInstancedStaticMeshComponent * ISMComponent) const
```

AST · строки 31–42

```
33 Записывает в ISMComponent->ComponentTags значение ComponentTags
35 Объявляет — const TArray<FString> AdditionalTags = PCGHelpers::GetStringArrayFromCommaSeparatedList(AdditionalCommaSeparatedTags);
36 Перебор — for (const FString& AdditionalTag : AdditionalTags)
38   Вызывает ISMComponent->ComponentTags.Emplace(AdditionalTag)
41 Вызывает Super::InitComponent(ISMComponent)
```

<a id="sym-569400"></a>

## FPCGSoftISMComponentDescriptor::SerializeFromMismatchedTag

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGISMDescriptor.cpp, строка 44 · function

```
bool FPCGSoftISMComponentDescriptor::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 44–55

```
46 Если (Tag.GetType().IsStruct(FSoftISMComponentDescriptor::StaticStruct()->GetFName()))
48   Объявляет — FSoftISMComponentDescriptor TempDescriptor;
49   Вызывает FSoftISMComponentDescriptor::StaticStruct()->SerializeItem(Slot, &TempDescriptor, nullptr)
50   Записывает в *static_cast<FSoftISMComponentDescriptor*>(this) значение TempDescriptor
51   Возвращает true
54 Возвращает false
```

<a id="sym-569401"></a>

## UPCGMeshSelectorBase::SelectMeshInstances

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorBase.cpp, строка 13 · function

```
bool UPCGMeshSelectorBase::SelectMeshInstances(FPCGStaticMeshSpawnerContext & Context,const UPCGStaticMeshSpawnerSettings * Settings,const UPCGBasePointData * InPointData,TArray<FPCGMeshInstanceList> & OutMeshInstances,UPCGBasePointData * OutPointData) const
```

AST с фрагментами · строки 13–37

```
21 Объявляет — const UPCGPointData* TypedInPointData = Cast<UPCGPointData>(InPointData);
22 Объявляет — UPCGPointData* TypedOutPointData = Cast<UPCGPointData>(OutPointData);
24 Объявляет — const FText Message = FText::Format(LOCTEXT("SelectMeshInstancesNotImplemented", "MeshSelector class '{0}' needs to implement SelectMeshInstances"), FText::FromString(GetClass()->GetName()));
25 Если (TypedInPointData && TypedOutPointData)
27   Вызывает PCGE_LOG_C(Warning, GraphAndLog, &Context, Message)
28   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return SelectInstances(Context, Settings, TypedInPointData, OutMeshInstances, TypedOutPointData);
30   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
32 Иначе
34   Вызывает PCGE_LOG_C(Error, GraphAndLog, &Context, Message)
35   Возвращает true
```

<a id="sym-569402"></a>

## FPCGMeshMaterialOverrideHelper::Initialize

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorBase.cpp, строка 39 · function

```
void FPCGMeshMaterialOverrideHelper::Initialize(FPCGContext & InContext,bool bInUseMaterialOverrideAttributes,const TArray<TSoftObjectPtr<UMaterialInterface>> & InStaticMaterialOverrides,const TArray<FName> & InMaterialOverrideAttributeNames,const UPCGMetadata * InMetadata)
```

AST · строки 39–57

```
47 Вызывает check(!bIsInitialized)
49 Записывает в bUseMaterialOverrideAttributes значение bInUseMaterialOverrideAttributes
50 Записывает в StaticMaterialOverrides значение InStaticMaterialOverrides
51 Записывает в MaterialOverrideAttributeNames значение InMaterialOverrideAttributeNames
52 Записывает в Metadata значение InMetadata
54 Вызывает Initialize(InContext)
56 Записывает в bIsInitialized значение true
```

<a id="sym-569403"></a>

## FPCGMeshMaterialOverrideHelper::Initialize

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorBase.cpp, строка 59 · function

```
void FPCGMeshMaterialOverrideHelper::Initialize(FPCGContext & InContext,bool bInByAttributeOverride,const TArray<FName> & InMaterialOverrideAttributeNames,const UPCGMetadata * InMetadata)
```

AST · строки 59–75

```
66 Вызывает check(!bIsInitialized)
68 Записывает в bUseMaterialOverrideAttributes значение bInByAttributeOverride
69 Записывает в MaterialOverrideAttributeNames значение InMaterialOverrideAttributeNames
70 Записывает в Metadata значение InMetadata
72 Вызывает Initialize(InContext)
74 Записывает в bIsInitialized значение true
```

<a id="sym-569404"></a>

## FPCGMeshMaterialOverrideHelper::Initialize

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorBase.cpp, строка 77 · function

```
void FPCGMeshMaterialOverrideHelper::Initialize(FPCGContext & InContext)
```

AST · строки 77–113

```
80 Если (bUseMaterialOverrideAttributes)
82   Если (!Metadata)
84     Вызывает PCGE_LOG_C(Error, GraphAndLog, &InContext, LOCTEXT("MetadataMissing", "Data has no metadata"))
85     Завершает вызов без значения
88   Перебор — for (const FName& MaterialOverrideAttributeName : MaterialOverrideAttributeNames)
90     Если (!Metadata->HasAttribute(MaterialOverrideAttributeName))
92       Вызывает PCGE_LOG_C(Warning, GraphAndLog, &InContext, FText::Format(LOCTEXT("AttributeMissing", "Attribute '{0}' for material overrides is not present in the metadata"), FText::FromName(MaterialOverrideAttributeName)))
93       Переходит к следующей итерации — continue;
96     Объявляет — const FPCGMetadataAttributeBase* MaterialAttributeBase = Metadata->GetConstAttribute(MaterialOverrideAttributeName);
97     Вызывает check(MaterialAttributeBase)
99     Если (!PCG::Private::IsOfTypes<FSoftObjectPath, FString>(MaterialAttributeBase->GetTypeId()))
101       Вызывает PCGE_LOG_C(Error, GraphAndLog, &InContext, LOCTEXT("AttributeInvalidType", "Material override attribute is not of valid type (FSoftObjectPath or FString)."))
102       Завершает вызов без значения
105     Вызывает MaterialAttributes.Add(MaterialAttributeBase)
108   Вызывает ValueKeyToOverrideMaterials.SetNum(MaterialOverrideAttributeNames.Num())
109   Вызывает WorkingMaterialOverrides.Reserve(MaterialOverrideAttributeNames.Num())
112 Записывает в bIsValid значение true
```

<a id="sym-569405"></a>

## FPCGMeshMaterialOverrideHelper::Reset

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorBase.cpp, строка 115 · function

```
void FPCGMeshMaterialOverrideHelper::Reset()
```

AST · строки 115–126

```
117 Вызывает MaterialAttributes.Reset()
118 Вызывает ValueKeyToOverrideMaterials.Reset()
119 Вызывает WorkingMaterialOverrides.Reset()
120 Записывает в bIsInitialized значение false
121 Записывает в bIsValid значение false
122 Записывает в bUseMaterialOverrideAttributes значение false
123 Вызывает StaticMaterialOverrides.Reset()
124 Вызывает MaterialOverrideAttributeNames.Reset()
125 Записывает в Metadata значение nullptr
```

<a id="sym-569406"></a>

## FPCGMeshMaterialOverrideHelper::GetMaterialOverrides

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorBase.cpp, строка 128 · function

```
const TArray<TSoftObjectPtr<UMaterialInterface>> & FPCGMeshMaterialOverrideHelper::GetMaterialOverrides(PCGMetadataEntryKey EntryKey)
```

Границы Ctags · строки 128–176

```
130 Вызывает check(bIsValid)
131 Если (bUseMaterialOverrideAttributes)
133   Вызывает WorkingMaterialOverrides.Reset()
135   Цикл — for (int32 MaterialIndex = 0; MaterialIndex < MaterialAttributes.Num(); ++MaterialIndex)
137     Объявляет — const FPCGMetadataAttributeBase* MaterialAttribute = MaterialAttributes[MaterialIndex];
138     Объявляет — PCGMetadataValueKey MaterialValueKey = MaterialAttribute->GetValueKey(EntryKey);
139     Объявляет — TSoftObjectPtr<UMaterialInterface>* NewMaterial = ValueKeyToOverrideMaterials[MaterialIndex].Find(MaterialValueKey);
140     Объявляет — TSoftObjectPtr<UMaterialInterface> Material = nullptr;
142     Если (!NewMaterial)
144       Объявляет — FSoftObjectPath MaterialPath;
145       Если (MaterialAttribute->GetTypeId() == PCG::Private::MetadataTypes<FSoftObjectPath>::Id)
147         Записывает в MaterialPath значение static_cast<const FPCGMetadataAttribute<FSoftObjectPath>*>(MaterialAttribute)->GetValue(MaterialValueKey)
149       Иначе
149         Если (MaterialAttribute->GetTypeId() == PCG::Private::MetadataTypes<FString>::Id)
151           Записывает в MaterialPath значение FSoftObjectPath(static_cast<const FPCGMetadataAttribute<FString>*>(MaterialAttribute)->GetValue(MaterialValueKey))
153         Иначе
155           Вызывает ensure(false)
156           Переходит к следующей итерации — continue;
159       Записывает в Material значение TSoftObjectPtr<UMaterialInterface>(MaterialPath)
160       Вызывает ValueKeyToOverrideMaterials[MaterialIndex].Add(MaterialValueKey, Material)
162     Иначе
164       Записывает в Material значение *NewMaterial
167     Вызывает WorkingMaterialOverrides.Add(Material)
170   Возвращает WorkingMaterialOverrides
172 Иначе
174   Возвращает StaticMaterialOverrides
```

<a id="sym-569407"></a>

## PCGMeshSelectorAttribute::GetInstanceList

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorByAttribute.cpp, строка 25 · function

```
FPCGMeshInstanceList & PCGMeshSelectorAttribute::GetInstanceList(TArray<FPCGMeshInstanceList> & InstanceLists,const FPCGSoftISMComponentDescriptor & TemplateDescriptor,TSoftObjectPtr<UStaticMesh> Mesh,const TArray<TSoftObjectPtr<UMaterialInterface>> & MaterialOverrides,bool bReverseCulling,const UPCGBasePointData * InPointData,const int AttributePartitionIndex=INDEX_NONE)
```

Границы Ctags · строки 25–53

```
34 Перебор — for (FPCGMeshInstanceList& InstanceList : InstanceLists)
36   Если (InstanceList.Descriptor.StaticMesh == Mesh && InstanceList.Descriptor.bReverseCulling == bReverseCulling && InstanceList.Descriptor.OverrideMaterials == MaterialOverrides && InstanceList.AttributePartitionIndex == AttributePartitionIndex)
41     Возвращает InstanceList
45 Объявляет — FPCGMeshInstanceList& NewInstanceList = InstanceLists.Emplace_GetRef(TemplateDescriptor);
46 Записывает в NewInstanceList.Descriptor.StaticMesh значение Mesh
47 Записывает в NewInstanceList.Descriptor.OverrideMaterials значение MaterialOverrides
48 Записывает в NewInstanceList.Descriptor.bReverseCulling значение bReverseCulling
49 Записывает в NewInstanceList.AttributePartitionIndex значение AttributePartitionIndex
50 Записывает в NewInstanceList.PointData значение InPointData
52 Возвращает NewInstanceList
```

<a id="sym-569408"></a>

## UPCGMeshSelectorByAttribute::PostLoad

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorByAttribute.cpp, строка 56 · function

```
void UPCGMeshSelectorByAttribute::PostLoad()
```

AST · строки 56–109

```
58 Вызывает Super::PostLoad()
60 Ветка препроцессора — #if WITH_EDITOR
61   Если (bOverrideMaterials_DEPRECATED)
63     Записывает в MaterialOverrideMode_DEPRECATED значение EPCGMeshSelectorMaterialOverrideMode::StaticOverride
64     Записывает в bOverrideMaterials_DEPRECATED значение false
67   Если (bOverrideCollisionProfile_DEPRECATED || CollisionProfile_DEPRECATED.Name != UCollisionProfile::NoCollision_ProfileName || MaterialOverrides_DEPRECATED.Num() > 0 || MaterialOverrideMode_DEPRECATED != EPCGMeshSelectorMaterialOverrideMode::NoOverride || CullStartDistance_DEPRECATED != 0 || CullEndDistance_DEPRECATED != 0 || WorldPositionOffsetDisableDistance_DEPRECATED != 0)
75     Если (bOverrideCollisionProfile_DEPRECATED)
77       Записывает в TemplateDescriptor.bUseDefaultCollision значение false
78       Вызывает TemplateDescriptor.BodyInstance.SetCollisionProfileName(CollisionProfile_DEPRECATED.Name)
80     Иначе
82       Записывает в TemplateDescriptor.bUseDefaultCollision значение true
85     Если (MaterialOverrideMode_DEPRECATED != EPCGMeshSelectorMaterialOverrideMode::NoOverride)
87       Записывает в TemplateDescriptor.OverrideMaterials значение MaterialOverrides_DEPRECATED
90     Записывает в TemplateDescriptor.InstanceStartCullDistance значение CullStartDistance_DEPRECATED
91     Записывает в TemplateDescriptor.InstanceEndCullDistance значение CullEndDistance_DEPRECATED
92     Записывает в TemplateDescriptor.WorldPositionOffsetDisableDistance значение WorldPositionOffsetDisableDistance_DEPRECATED
94     Записывает в bUseAttributeMaterialOverrides значение (MaterialOverrideMode_DEPRECATED == EPCGMeshSelectorMaterialOverrideMode::ByAttributeOverride)
96     Записывает в bOverrideCollisionProfile_DEPRECATED значение false
97     Записывает в CollisionProfile_DEPRECATED значение UCollisionProfile::NoCollision_ProfileName
98     Записывает в MaterialOverrideMode_DEPRECATED значение EPCGMeshSelectorMaterialOverrideMode::NoOverride
99     Вызывает MaterialOverrides_DEPRECATED.Reset()
100     Записывает в CullStartDistance_DEPRECATED значение 0
101     Записывает в CullEndDistance_DEPRECATED значение 0
102     Записывает в WorldPositionOffsetDisableDistance_DEPRECATED значение 0
108 Вызывает TemplateDescriptor.PostLoadFixup(this)
```

<a id="sym-569409"></a>

## UPCGMeshSelectorByAttribute::SelectMeshInstances

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorByAttribute.cpp, строка 111 · function

```
bool UPCGMeshSelectorByAttribute::SelectMeshInstances(FPCGStaticMeshSpawnerContext & Context,const UPCGStaticMeshSpawnerSettings * Settings,const UPCGBasePointData * InPointData,TArray<FPCGMeshInstanceList> & OutMeshInstances,UPCGBasePointData * OutPointData) const
```

AST · строки 111–365

```
118 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGMeshSelectorByAttribute::SelectInstances)
120 Если (!InPointData)
122   Вызывает PCGE_LOG_C(Error, GraphAndLog, &Context, LOCTEXT("InputMissingData", "Missing input data"))
123   Возвращает true
126 Если (!InPointData->Metadata)
128   Вызывает PCGE_LOG_C(Error, GraphAndLog, &Context, LOCTEXT("InputMissingMetadata", "Unable to get metadata from input"))
129   Возвращает true
132 Если (!InPointData->Metadata->HasAttribute(AttributeName))
134   Вызывает PCGE_LOG_C(Error, GraphAndLog, &Context, FText::Format(LOCTEXT("AttributeNotInMetadata", "Attribute '{0}' is not in the metadata"), FText::FromName(AttributeName)))
135   Возвращает true
138 Объявляет — const FPCGMetadataAttributeBase* AttributeBase = InPointData->Metadata->GetConstAttribute(AttributeName);
139 Вызывает check(AttributeBase)
142 Если (!PCG::Private::IsOfTypes<FSoftObjectPath, FString>(AttributeBase->GetTypeId()))
144   Вызывает PCGE_LOG_C(Error, GraphAndLog, &Context, FText::Format(LOCTEXT("AttributeInvalidType", "Attribute '{0}' is not of valid type (must be FString or FSoftObjectPath)"), FText::FromName(AttributeName)))
145   Возвращает true
148 Объявляет — FPCGMeshMaterialOverrideHelper& MaterialOverrideHelper = Context.MaterialOverrideHelper;
149 Если (!MaterialOverrideHelper.IsInitialized())
151   Вызывает MaterialOverrideHelper.Initialize(Context, bUseAttributeMaterialOverrides, TemplateDescriptor.OverrideMaterials, MaterialOverrideAttributes, InPointData->Metadata)
154 Если (!MaterialOverrideHelper.IsValid())
156   Возвращает true
160 Если (Context.CurrentPointIndex == 0 && OutPointData)
162   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGMeshSelectorByAttribute::SetupOutPointData)
164   Объявляет — const int32 NumPoints = InPointData->GetNumPoints();
165   Вызывает OutPointData->SetNumPoints(NumPoints)
166   Вызывает InPointData->CopyPointsTo(OutPointData, 0, 0, InPointData->GetNumPoints())
168   Вызывает OutPointData->Metadata->DeleteAttribute(Settings->OutAttributeName)
169   Вызывает OutPointData->Metadata->CopyAttribute(InPointData->Metadata, AttributeName, Settings->OutAttributeName)
172 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGMeshSelectorByAttribute::SelectEntries)
174 Если (!Context.bPartitionDone)
176   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGMeshSelectorByAttribute::SelectEntries::BuildingPartition)
178   Объявляет — TArray<FPCGObjectPropertyOverrideDescription> PropertyOverrides = Settings->StaticMeshComponentPropertyOverrides;
179   Объявляет — const FString StaticMeshPropertyString = GET_MEMBER_NAME_CHECKED(FPCGSoftISMComponentDescriptor, StaticMesh).ToString();
182   Если (!Algo::AnyOf(PropertyOverrides, [&StaticMeshPropertyString](const FPCGObjectPropertyOverrideDescription& PropertyOverride) { return PropertyOverride.PropertyTarget == StaticMeshPropertyString; }))
184     Объявляет — FPCGAttributePropertyInputSelector MeshSelector;
185     Вызывает MeshSelector.SetAttributeName(AttributeName)
186     Вызывает PropertyOverrides.Emplace(MeshSelector, StaticMeshPropertyString)
189   Объявляет — static FPCGSoftISMComponentDescriptor DummyDescriptor{};
192   Объявляет — FPCGObjectOverrides Overrides(&DummyDescriptor);
193   Вызывает Overrides.Initialize(PropertyOverrides, &DummyDescriptor, InPointData, &Context)
196   Объявляет — TArray<FPCGAttributePropertySelector> ValidSelectorOverrides = Overrides.GetAllInputSelectors();
200   Цикл — for (int SelectorIndex = ValidSelectorOverrides.Num() - 1; SelectorIndex >= 0; --SelectorIndex)
202     Если (InPointData->GetMetadataDomainIDFromSelector(ValidSelectorOverrides[SelectorIndex]) == PCGMetadataDomainID::Data)
204       Вызывает ValidSelectorOverrides.RemoveAt(SelectorIndex, EAllowShrinking::No)
209   Если (!ValidSelectorOverrides.IsEmpty())
211     Записывает в Context.AttributeOverridePartition значение PCGMetadataPartitionCommon::AttributeGenericPartition(InPointData, ValidSelectorOverrides, &Context, Settings->bSilenceOverrideAttributeNotFoundErrors)
215   Вызывает Context.OverriddenDescriptors.Reserve(Context.AttributeOverridePartition.Num())
216   Цикл — for (int I = 0; I < Context.AttributeOverridePartition.Num(); ++I)
218     Объявляет — FPCGSoftISMComponentDescriptor& Descriptor = Context.OverriddenDescriptors.Add_GetRef(TemplateDescriptor);
221     Если (Context.AttributeOverridePartition[I].IsEmpty())
223       Переходит к следующей итерации — continue;
227     Вызывает Overrides.UpdateTemplateObject(&Descriptor)
230     Вызывает check(!Context.AttributeOverridePartition[I].IsEmpty())
231     Объявляет — int32 AnyPointIndexOnThisPartition = Context.AttributeOverridePartition[I][0];
232     Вызывает Overrides.Apply(AnyPointIndexOnThisPartition)
236   Записывает в Context.bPartitionDone значение true
237   Если (Context.ShouldStop())
239     Возвращает false
244 Объявляет — int32 CurrentPartitionIndex = Context.CurrentPointIndex;
246 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGMeshSelectorByAttribute::SelectEntries::PushingPointsToInstanceLists)
248 Объявляет — const TConstPCGValueRange<FTransform> InTransformRange = InPointData->GetConstTransformValueRange();
249 Объявляет — const TConstPCGValueRange<int64> InMetadataEntryRange = InPointData->GetConstMetadataEntryValueRange();
253 Цикл с условием — while(CurrentPartitionIndex < Context.AttributeOverridePartition.Num())
255   Объявляет — const int32 PartitionIndex = CurrentPartitionIndex++;
256   Объявляет — TArray<int32>& Partition = Context.AttributeOverridePartition[PartitionIndex];
257   Объявляет — const FPCGSoftISMComponentDescriptor& CurrentPartitionDescriptor = Context.OverriddenDescriptors[PartitionIndex];
259   Если (Partition.IsEmpty() || CurrentPartitionDescriptor.StaticMesh.IsNull())
261     Переходит к следующей итерации — continue;
265   Если (OutPointData && Settings->bApplyMeshBoundsToPoints)
267     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGMeshSelectorByAttribute::SelectEntries::PushPointsToApplyMeshBounds)
268     Объявляет — TArray<int32>& PointIndices = Context.MeshToOutPoints.FindOrAdd(CurrentPartitionDescriptor.StaticMesh).FindOrAdd(OutPointData);
269     Вызывает PointIndices.Append(Partition)
273   Объявляет — TArray<int32> ReverseInstances;
275   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGMeshSelectorByAttribute::SelectEntries::BuildReverseInstances)
276   Объявляет — int32 WriteIndex = 0;
277   Цикл — for (int32 ReadIndex = 0; ReadIndex < Partition.Num(); ++ReadIndex)
279     Объявляет — const FTransform& InTransform = InTransformRange[Partition[ReadIndex]];
280     Если (InTransform.GetDeterminant() < 0)
282       Вызывает ReverseInstances.Add(Partition[ReadIndex])
284     Иначе
286       Если (WriteIndex != ReadIndex)
288         Записывает в Partition[WriteIndex] значение Partition[ReadIndex]
290       Операция — ++WriteIndex
294   Вызывает Partition.SetNum(WriteIndex)
297   Объявляет — bool bHasInvalidRotation = false;
299   Объявляет — auto AddPointsToInstanceList = [&OutMeshInstances, &CurrentPartitionDescriptor, &MaterialOverrideHelper, &InTransformRange, &InMetadataEntryRange, &bHasInvalidRotation, PartitionIndex, InPointData](const TArray<int32>& PointIndices, bool bReverseTransform) { if (MaterialOverrideHelper.OverridesMaterials()) { for(int32 PointIndex : PointIndices) { const FTransform& InTransform = InTransformRange[PointIndex]; if (!InTransform.IsRotationNormalized()) { bHasInvalidRotation = true; continue; } const int64& InMetadataEntry = InMetadataEntryRange[PointIndex]; FPCGMeshInstanceList& InstanceList = PCGMeshSelectorAttribute::GetInstanceList(OutMeshInstances, CurrentPartitionDescriptor, CurrentPartitionDescriptor.StaticMesh, MaterialOverrideHelper.GetMaterialOverrides(InMetadataEntry), bReverseTransform, InPointData, PartitionIndex); InstanceList.Instances.Emplace(InTransform); InstanceList.InstancesIndices.Emplace(PointIndex); } } else { FPCGMeshInstanceList& InstanceList = PCGMeshSelectorAttribute::GetInstanceList(OutMeshInstances, CurrentPartitionDescriptor, CurrentPartitionDescriptor.StaticMesh, CurrentPartitionDescriptor.OverrideMaterials, bReverseTransform, InPointData, PartitionIndex); check(InstanceList.Instances.Num() == InstanceList.InstancesIndices.Num()); const int32 InstanceOffset = InstanceList.Instances.Num(); InstanceList.Instances.Reserve(InstanceOffset + PointIndices.Num()); InstanceList.InstancesIndices.Reserve(InstanceOffset + PointIndices.Num()); for (int32 PointIndex : PointIndices) { const FTransform& InTransform = InTransformRange[PointIndex]; if (!InTransform.IsRotationNormalized()) { bHasInvalidRotation = true; continue; } InstanceList.Instances.Emplace(InTransform); InstanceList.InstancesIndices.Emplace(PointIndex); } } };
345   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGMeshSelectorByAttribute::SelectEntries::AddPointsToInstanceList)
346   Вызывает AddPointsToInstanceList(Partition, false)
347   Вызывает AddPointsToInstanceList(ReverseInstances, true)
350   Если (bHasInvalidRotation)
352     Вызывает PCGLog::Validation::LogInvalidRotationsSkipped()
356   Если (Context.ShouldStop())
358     Выходит из ближайшего цикла или switch — break;
363 Записывает в Context.CurrentPointIndex значение CurrentPartitionIndex
364 Возвращает CurrentPartitionIndex == Context.AttributeOverridePartition.Num()
```

<a id="sym-569410"></a>

## UPCGMeshSelectorByAttribute::SelectMeshInstances::__anon66655aca0102

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorByAttribute.cpp, строка 182 · function

```
UPCGMeshSelectorByAttribute::SelectMeshInstances::__anon66655aca0102(const FPCGObjectPropertyOverrideDescription& PropertyOverride)
```

Лямбда AST · строки 182–182

```
182 Захват лямбды — [&StaticMeshPropertyString]
182 Возвращает PropertyOverride.PropertyTarget == StaticMeshPropertyString
```

<a id="sym-569411"></a>

## UPCGMeshSelectorByAttribute::SelectMeshInstances::__anon66655aca0202

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorByAttribute.cpp, строка 300 · function

```
UPCGMeshSelectorByAttribute::SelectMeshInstances::__anon66655aca0202(const TArray<int32>& PointIndices, bool bReverseTransform)
```

Лямбда AST · строки 300–342

```
299 Захват лямбды — [&OutMeshInstances, &CurrentPartitionDescriptor, &MaterialOverrideHelper, &InTransformRange, &InMetadataEntryRange, &bHasInvalidRotation, PartitionIndex, InPointData]
301 Если (MaterialOverrideHelper.OverridesMaterials())
303   Перебор — for(int32 PointIndex : PointIndices)
305     Объявляет — const FTransform& InTransform = InTransformRange[PointIndex];
307     Если (!InTransform.IsRotationNormalized())
309       Записывает в bHasInvalidRotation значение true
310       Переходит к следующей итерации — continue;
313     Объявляет — const int64& InMetadataEntry = InMetadataEntryRange[PointIndex];
314     Объявляет — FPCGMeshInstanceList& InstanceList = PCGMeshSelectorAttribute::GetInstanceList(OutMeshInstances, CurrentPartitionDescriptor, CurrentPartitionDescriptor.StaticMesh, MaterialOverrideHelper.GetMaterialOverrides(InMetadataEntry), bReverseTransform, InPointData, PartitionIndex);
315     Вызывает InstanceList.Instances.Emplace(InTransform)
316     Вызывает InstanceList.InstancesIndices.Emplace(PointIndex)
319 Иначе
321   Объявляет — FPCGMeshInstanceList& InstanceList = PCGMeshSelectorAttribute::GetInstanceList(OutMeshInstances, CurrentPartitionDescriptor, CurrentPartitionDescriptor.StaticMesh, CurrentPartitionDescriptor.OverrideMaterials, bReverseTransform, InPointData, PartitionIndex);
323   Вызывает check(InstanceList.Instances.Num() == InstanceList.InstancesIndices.Num())
324   Объявляет — const int32 InstanceOffset = InstanceList.Instances.Num();
325   Вызывает InstanceList.Instances.Reserve(InstanceOffset + PointIndices.Num())
326   Вызывает InstanceList.InstancesIndices.Reserve(InstanceOffset + PointIndices.Num())
328   Перебор — for (int32 PointIndex : PointIndices)
330     Объявляет — const FTransform& InTransform = InTransformRange[PointIndex];
332     Если (!InTransform.IsRotationNormalized())
334       Записывает в bHasInvalidRotation значение true
335       Переходит к следующей итерации — continue;
338     Вызывает InstanceList.Instances.Emplace(InTransform)
339     Вызывает InstanceList.InstancesIndices.Emplace(PointIndex)
```

<a id="sym-569412"></a>

## PCGMeshSelectorPrimitiveData::GetInstanceList

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorPrimitiveData.cpp, строка 18 · function

```
FPCGMeshInstanceList & PCGMeshSelectorPrimitiveData::GetInstanceList(TArray<FPCGMeshInstanceList> & InstanceLists,const FPCGSoftISMComponentDescriptor & TemplateDescriptor,TSoftObjectPtr<UStaticMesh> Mesh,const TArray<TSoftObjectPtr<UMaterialInterface>> & MaterialOverrides,bool bReverseCulling,const UPCGBasePointData * InPointData,FPCGPackedCustomData InCustomData,const int AttributePartitionIndex)
```

Границы Ctags · строки 18–51

```
28 Объявляет — TConstArrayView<float> PrimitiveCustomData = InCustomData.GetViewForIndex(AttributePartitionIndex);
30 Перебор — for (FPCGMeshInstanceList& InstanceList : InstanceLists)
32   Если (InstanceList.Descriptor.StaticMesh == Mesh && InstanceList.Descriptor.bReverseCulling == bReverseCulling && InstanceList.Descriptor.OverrideMaterials == MaterialOverrides && InstanceList.AttributePartitionIndex == AttributePartitionIndex && Algo::Compare(InstanceList.CustomPrimitiveData, PrimitiveCustomData, [](const float LHS, const float RHS) { return FMath::IsNearlyEqual(LHS, RHS);}))
38     Возвращает InstanceList
42 Объявляет — FPCGMeshInstanceList& NewInstanceList = InstanceLists.Emplace_GetRef(TemplateDescriptor);
43 Записывает в NewInstanceList.Descriptor.StaticMesh значение Mesh
44 Записывает в NewInstanceList.Descriptor.OverrideMaterials значение MaterialOverrides
45 Записывает в NewInstanceList.Descriptor.bReverseCulling значение bReverseCulling
46 Записывает в NewInstanceList.AttributePartitionIndex значение AttributePartitionIndex
47 Записывает в NewInstanceList.PointData значение InPointData
48 Вызывает NewInstanceList.CustomPrimitiveData.Append(PrimitiveCustomData)
50 Возвращает NewInstanceList
```

<a id="sym-569413"></a>

## PCGMeshSelectorPrimitiveData::GetInstanceList::__anon50a2680e0102

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorPrimitiveData.cpp, строка 36 · function

```
PCGMeshSelectorPrimitiveData::GetInstanceList::__anon50a2680e0102(const float LHS, const float RHS)
```

Лямбда AST · строки 36–36

```
36 Захват лямбды — []
36 Возвращает FMath::IsNearlyEqual(LHS, RHS)
```

<a id="sym-569414"></a>

## UPCGMeshSelectorPrimitiveData::SelectMeshInstances

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorPrimitiveData.cpp, строка 54 · function

```
bool UPCGMeshSelectorPrimitiveData::SelectMeshInstances(FPCGStaticMeshSpawnerContext & Context,const UPCGStaticMeshSpawnerSettings * Settings,const UPCGBasePointData * InPointData,TArray<FPCGMeshInstanceList> & OutMeshInstances,UPCGBasePointData * OutPointData) const
```

AST · строки 54–194

```
61 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGMeshSelectorPrimitiveData::SelectInstances)
63 Если (!InPointData || !InPointData->ConstMetadata())
65   Вызывает PCGLog::InputOutput::LogInvalidInputDataError(&Context)
66   Возвращает true
69 Если (!InPointData->Metadata->HasAttribute(PrimitiveIndexAttribute))
71   Вызывает PCGE_LOG_C(Error, GraphAndLog, &Context, FText::Format(LOCTEXT("AttributeNotInMetadata", "Attribute '{0}' is not in the metadata"), FText::FromName(PrimitiveIndexAttribute)))
72   Возвращает true
76 Объявляет — const TArray<FPCGTaggedData> PrimitiveTableInput = Context.InputData.GetInputsByPin(PCGStaticMeshSpawner::PrimitiveTablePinLabel);
77 Если (PrimitiveTableInput.IsEmpty())
79   Возвращает true
82 Если (PrimitiveTableInput.Num() > 1)
84   Вызывает PCGLog::InputOutput::LogFirstInputOnlyWarning(PCGStaticMeshSpawner::PrimitiveTablePinLabel, &Context)
87 Объявляет — const UPCGParamData* PrimitiveTableData = Cast<const UPCGParamData>(PrimitiveTableInput[0].Data);
88 Если (!PrimitiveTableData || !PrimitiveTableData->ConstMetadata())
90   Вызывает PCGLog::InputOutput::LogInvalidInputDataError(&Context)
91   Возвращает true
94 Объявляет — const bool bUseAttributeMaterialOverrides = !MaterialOverrideAttributes.IsEmpty();
96 Объявляет — const FPCGAttributePropertyInputSelector MeshSelector = FPCGAttributePropertyInputSelector::CreateAttributeSelector<FPCGAttributePropertyInputSelector>(MeshAttribute);
97 Объявляет — TArray<FSoftObjectPath> Meshes;
99 Если (!PCGAttributeAccessorHelpers::ExtractAllValues<FSoftObjectPath>(PrimitiveTableData, MeshSelector, Meshes, &Context, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible))
101   Возвращает true
104 Если (Meshes.IsEmpty())
106   Возвращает true
109 Объявляет — TArray<FPCGSoftISMComponentDescriptor> Descriptors;
110 Объявляет — TArray<TArray<float>> CustomPrimitiveData;
111 Вызывает Descriptors.Reserve(Meshes.Num())
112 Цикл — for (int32 i = 0; i < Meshes.Num(); ++i)
114   Объявляет — FPCGSoftISMComponentDescriptor& Descriptor = Descriptors.Emplace_GetRef();
115   Записывает в Descriptor.StaticMesh значение Meshes[i]
117   Объявляет — FPCGMeshMaterialOverrideHelper MaterialOverrideHelper;
118   Вызывает MaterialOverrideHelper.Initialize(Context, bUseAttributeMaterialOverrides, Descriptor.OverrideMaterials, MaterialOverrideAttributes, PrimitiveTableData->ConstMetadata())
119   Если (MaterialOverrideHelper.IsValid())
122     Записывает в Descriptor.OverrideMaterials значение MaterialOverrideHelper.GetMaterialOverrides(PCGMetadataEntryKey{i})
125   Объявляет — FPCGObjectOverrides Overrides(&Descriptor);
126   Вызывает Overrides.Initialize(PrimitiveOverrideAttributes, &Descriptor, PrimitiveTableData, &Context)
127   Если (Overrides.IsValid())
129     Вызывает Overrides.Apply(i)
132   Вызывает Context.MeshToOutPoints.FindOrAdd(Descriptor.StaticMesh).FindOrAdd(OutPointData)
135 Объявляет — FPCGPackedCustomData CustomData;
136 Вызывает PackCustomPrimitiveData(PrimitiveTableData, Meshes.Num(), CustomData, &Context)
139 Объявляет — const FPCGAttributePropertyInputSelector PrimitiveIndexSelector = FPCGAttributePropertyInputSelector::CreateAttributeSelector<FPCGAttributePropertyInputSelector>(PrimitiveIndexAttribute);
140 Объявляет — const TUniquePtr<const IPCGAttributeAccessor> PrimitiveIndexAccessor = PCGAttributeAccessorHelpers::CreateConstAccessor(InPointData, PrimitiveIndexSelector);
141 Объявляет — const TUniquePtr<const IPCGAttributeAccessorKeys> PrimitiveIndexKeys = PCGAttributeAccessorHelpers::CreateConstKeys(InPointData, PrimitiveIndexSelector);
143 Если (!PrimitiveIndexAccessor || !PrimitiveIndexKeys)
145   Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(PrimitiveIndexSelector, &Context)
146   Возвращает true
149 Объявляет — const TConstPCGValueRange<FTransform> InTransformRange = InPointData->GetConstTransformValueRange();
151 Объявляет — TArray<TPair</*MeshInstanceIndex*/int32, /*ReverseMeshInstanceIndex*/int32>> PrimitiveToMeshInstanceMapping;
152 Вызывает PrimitiveToMeshInstanceMapping.Init({INDEX_NONE, INDEX_NONE}, Descriptors.Num())
154 Объявляет — bool bHasInvalidRotations = false;
156 Вызывает PCGMetadataElementCommon::ApplyOnAccessor<int32>(*PrimitiveIndexKeys, *PrimitiveIndexAccessor, [&InTransformRange, &OutMeshInstances, &Descriptors, &PrimitiveToMeshInstanceMapping, &Context, bUseAttributeMaterialOverrides, InPointData, OutPointData, &CustomData, &bHasInvalidRotations](int32 PrimitiveIndex, int32 PointIndex) { if (!Descriptors.IsValidIndex(PrimitiveIndex)) { return; } const FPCGSoftISMComponentDescriptor& Descriptor = Descriptors[PrimitiveIndex]; const FTransform& InTransform = InTransformRange[PointIndex]; if (!InTransform.IsRotationNormalized()) { bHasInvalidRotations = true; return; } const bool bReverseInstance = InTransform.GetDeterminant() < 0; int32& MeshInstanceIndex = bReverseInstance ? PrimitiveToMeshInstanceMapping[PrimitiveIndex].Value : PrimitiveToMeshInstanceMapping[PrimitiveIndex].Key; if (MeshInstanceIndex == INDEX_NONE) { FPCGMeshInstanceList& InstanceList = PCGMeshSelectorPrimitiveData::GetInstanceList(OutMeshInstances, Descriptor, Descriptor.StaticMesh, Descriptor.OverrideMaterials, bReverseInstance, InPointData, CustomData, PrimitiveIndex); MeshInstanceIndex = static_cast<uint32>(&InstanceList - OutMeshInstances.GetData()); } check(MeshInstanceIndex != INDEX_NONE); FPCGMeshInstanceList& InstanceList = OutMeshInstances[MeshInstanceIndex]; Context.MeshToOutPoints[Descriptor.StaticMesh][OutPointData].Add(PointIndex); InstanceList.Instances.Emplace(InTransform); InstanceList.InstancesIndices.Emplace(PointIndex); }, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible)
188 Если (bHasInvalidRotations)
190   Вызывает PCGLog::Validation::LogInvalidRotationsSkipped()
193 Возвращает true
```

<a id="sym-569415"></a>

## UPCGMeshSelectorPrimitiveData::SelectMeshInstances::__anon50a2680e0202

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorPrimitiveData.cpp, строка 157 · function

```
UPCGMeshSelectorPrimitiveData::SelectMeshInstances::__anon50a2680e0202(int32 PrimitiveIndex, int32 PointIndex)
```

Лямбда AST · строки 157–186

```
156 Захват лямбды — [&InTransformRange, &OutMeshInstances, &Descriptors, &PrimitiveToMeshInstanceMapping, &Context, bUseAttributeMaterialOverrides, InPointData, OutPointData, &CustomData, &bHasInvalidRotations]
158 Если (!Descriptors.IsValidIndex(PrimitiveIndex))
160   Завершает вызов без значения
163 Объявляет — const FPCGSoftISMComponentDescriptor& Descriptor = Descriptors[PrimitiveIndex];
164 Объявляет — const FTransform& InTransform = InTransformRange[PointIndex];
166 Если (!InTransform.IsRotationNormalized())
168   Записывает в bHasInvalidRotations значение true
169   Завершает вызов без значения
172 Объявляет — const bool bReverseInstance = InTransform.GetDeterminant() < 0;
173 Объявляет — int32& MeshInstanceIndex = bReverseInstance ? PrimitiveToMeshInstanceMapping[PrimitiveIndex].Value : PrimitiveToMeshInstanceMapping[PrimitiveIndex].Key;
174 Если (MeshInstanceIndex == INDEX_NONE)
176   Объявляет — FPCGMeshInstanceList& InstanceList = PCGMeshSelectorPrimitiveData::GetInstanceList(OutMeshInstances, Descriptor, Descriptor.StaticMesh, Descriptor.OverrideMaterials, bReverseInstance, InPointData, CustomData, PrimitiveIndex);
177   Записывает в MeshInstanceIndex значение static_cast<uint32>(&InstanceList - OutMeshInstances.GetData())
180 Вызывает check(MeshInstanceIndex != INDEX_NONE)
181 Объявляет — FPCGMeshInstanceList& InstanceList = OutMeshInstances[MeshInstanceIndex];
182 Вызывает Context.MeshToOutPoints[Descriptor.StaticMesh][OutPointData].Add(PointIndex)
183 Вызывает InstanceList.Instances.Emplace(InTransform)
184 Вызывает InstanceList.InstancesIndices.Emplace(PointIndex)
```

<a id="sym-569416"></a>

## UPCGMeshSelectorPrimitiveData::PackCustomPrimitiveData

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorPrimitiveData.cpp, строка 196 · function

```
void UPCGMeshSelectorPrimitiveData::PackCustomPrimitiveData(const UPCGData * InputData,int32 NumInstances,FPCGPackedCustomData & OutCustomPrimitiveData,FPCGContext * OptionalContext) const
```

AST · строки 196–214

```
198 Если (!CustomPrimitiveDataAttributes.IsEmpty())
200   Объявляет — PCGInstanceDataPackerBase::FPackedDataParams Params = { .CommonParams = { .NumInstances = NumInstances, .OutPackedCustomData = &OutCustomPrimitiveData, .OptionalContext = OptionalContext }, .InData = InputData, .Selectors = CustomPrimitiveDataAttributes };
212   Вызывает PCGInstanceDataPackerBase::PackCustomData(Params)
```

<a id="sym-569417"></a>

## PCGMeshSelectorWeighted::GetInstanceList

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorWeighted.cpp, строка 21 · function

```
FPCGMeshInstanceList & PCGMeshSelectorWeighted::GetInstanceList(TArray<FPCGMeshInstanceList> & InstanceLists,bool bUseMaterialOverrides,const TArray<TSoftObjectPtr<UMaterialInterface>> & InMaterialOverrides,bool bInReverseCulling,const UPCGBasePointData * InPointData)
```

Границы Ctags · строки 21–54

```
28 Вызывает check(InstanceLists.Num() > 0)
32 Объявляет — const TArray<TSoftObjectPtr<UMaterialInterface>>& MaterialOverrides = (bUseMaterialOverrides ? InMaterialOverrides : InstanceLists[0].Descriptor.OverrideMaterials);
33 Перебор — for (FPCGMeshInstanceList& InstanceList : InstanceLists)
35   Если (InstanceList.Descriptor.bReverseCulling == bInReverseCulling && InstanceList.Descriptor.OverrideMaterials == MaterialOverrides)
38     Возвращает InstanceList
43 Объявляет — FPCGMeshInstanceList& NewInstanceList = InstanceLists.Emplace_GetRef();
44 Записывает в NewInstanceList.Descriptor значение InstanceLists[0].Descriptor
45 Записывает в NewInstanceList.Descriptor.bReverseCulling значение bInReverseCulling
46 Записывает в NewInstanceList.PointData значение InPointData
48 Если (bUseMaterialOverrides)
50   Записывает в NewInstanceList.Descriptor.OverrideMaterials значение InMaterialOverrides
53 Возвращает NewInstanceList
```

<a id="sym-569418"></a>

## FPCGMeshSelectorWeightedEntry::FPCGMeshSelectorWeightedEntry

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorWeighted.cpp, строка 57 · function

```
FPCGMeshSelectorWeightedEntry::FPCGMeshSelectorWeightedEntry(TSoftObjectPtr<UStaticMesh> InMesh,int InWeight)
```

AST · строки 57–64

```
58 Инициализирует — : Weight(InWeight)
60 Записывает в Descriptor.StaticMesh значение InMesh
61 Ветка препроцессора — #if WITH_EDITOR
62   Записывает в DisplayName значение InMesh.ToSoftObjectPath().GetAssetFName()
```

<a id="sym-569419"></a>

## FPCGMeshSelectorWeightedEntry::ApplyDeprecation

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorWeighted.cpp, строка 67 · function

```
void FPCGMeshSelectorWeightedEntry::ApplyDeprecation()
```

AST · строки 67–108

```
69 Если (!Mesh_DEPRECATED.IsNull() || bOverrideCollisionProfile_DEPRECATED || CollisionProfile_DEPRECATED.Name != UCollisionProfile::NoCollision_ProfileName || bOverrideMaterials_DEPRECATED || MaterialOverrides_DEPRECATED.Num() > 0 || CullStartDistance_DEPRECATED != 0 || CullEndDistance_DEPRECATED != 0 || WorldPositionOffsetDisableDistance_DEPRECATED != 0)
78   Записывает в Descriptor.StaticMesh значение Mesh_DEPRECATED
80   Если (bOverrideCollisionProfile_DEPRECATED)
82     Записывает в Descriptor.bUseDefaultCollision значение false
83     Вызывает Descriptor.BodyInstance.SetCollisionProfileName(CollisionProfile_DEPRECATED.Name)
85   Иначе
87     Записывает в Descriptor.bUseDefaultCollision значение true
90   Записывает в Descriptor.InstanceStartCullDistance значение CullStartDistance_DEPRECATED
91   Записывает в Descriptor.InstanceEndCullDistance значение CullEndDistance_DEPRECATED
92   Записывает в Descriptor.WorldPositionOffsetDisableDistance значение WorldPositionOffsetDisableDistance_DEPRECATED
94   Если (bOverrideMaterials_DEPRECATED)
96     Записывает в Descriptor.OverrideMaterials значение MaterialOverrides_DEPRECATED
99   Вызывает Mesh_DEPRECATED.Reset()
100   Записывает в bOverrideCollisionProfile_DEPRECATED значение false
101   Записывает в CollisionProfile_DEPRECATED значение UCollisionProfile::NoCollision_ProfileName
102   Записывает в bOverrideMaterials_DEPRECATED значение false
103   Вызывает MaterialOverrides_DEPRECATED.Reset()
104   Записывает в CullStartDistance_DEPRECATED значение 0
105   Записывает в CullEndDistance_DEPRECATED значение 0
106   Записывает в WorldPositionOffsetDisableDistance_DEPRECATED значение 0
```

<a id="sym-569420"></a>

## UPCGMeshSelectorWeighted::SelectMeshInstances

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorWeighted.cpp, строка 111 · function

```
bool UPCGMeshSelectorWeighted::SelectMeshInstances(FPCGStaticMeshSpawnerContext & Context,const UPCGStaticMeshSpawnerSettings * Settings,const UPCGBasePointData * InPointData,TArray<FPCGMeshInstanceList> & OutMeshInstances,UPCGBasePointData * OutPointData) const
```

AST · строки 111–320

```
118 Если (!InPointData)
120   Вызывает PCGE_LOG_C(Error, GraphAndLog, &Context, LOCTEXT("MissingInputData", "Missing input data"))
121   Возвращает true
124 Объявляет — TArray<TArray<FPCGMeshInstanceList>>& MeshInstances = Context.WeightedMeshInstances;
125 Объявляет — TArray<int>& CumulativeWeights = Context.CumulativeWeights;
128 Если (!Settings->StaticMeshComponentPropertyOverrides.IsEmpty())
130   Вызывает PCGE_LOG_C(Log, LogOnly, &Context, LOCTEXT("AttributeToPropertyOverrideUnavailable", "Attribute to Property Overrides are only currently available with the 'By Attribute' Selector"))
134 Если (Context.CurrentPointIndex == 0)
136   Объявляет — int TotalWeight = 0;
139   Перебор — for (const FPCGMeshSelectorWeightedEntry& Entry : MeshEntries)
141     Если (Entry.Weight <= 0)
143       Вызывает PCGE_LOG_C(Verbose, LogOnly, &Context, LOCTEXT("EntryWithNegativeWeight", "Entry found with weight <= 0"))
144       Переходит к следующей итерации — continue;
147     Объявляет — TArray<FPCGMeshInstanceList>& PickEntry = MeshInstances.Emplace_GetRef();
148     Объявляет — FPCGMeshInstanceList& MeshInstanceList = PickEntry.Emplace_GetRef(Entry.Descriptor);
149     Записывает в MeshInstanceList.PointData значение InPointData
151     Обновляет TotalWeight операцией += с Entry.Weight
152     Вызывает CumulativeWeights.Add(TotalWeight)
155   Если (TotalWeight <= 0)
157     Возвращает true
161 Объявляет — FPCGMeshMaterialOverrideHelper& MaterialOverrideHelper = Context.MaterialOverrideHelper;
162 Если (!MaterialOverrideHelper.IsInitialized())
164   Вызывает MaterialOverrideHelper.Initialize(Context, bUseAttributeMaterialOverrides, MaterialOverrideAttributes, InPointData->Metadata)
167 Если (!MaterialOverrideHelper.IsValid())
169   Возвращает true
172 Объявляет — FPCGMetadataAttribute<FString>* OutAttribute = nullptr;
174 Объявляет — FPCGPointValueRanges OutRanges;
176 Если (OutPointData)
178   Записывает в OutRanges значение FPCGPointValueRanges(OutPointData)
180   Вызывает check(OutPointData->Metadata)
182   Если (!OutPointData->Metadata->HasAttribute(Settings->OutAttributeName))
184     Вызывает PCGE_LOG_C(Error, GraphAndLog, &Context, FText::Format(LOCTEXT("AttributeNotInMetadata", "Out attribute '{0}' is not in the metadata"), FText::FromName(Settings->OutAttributeName)))
187   Объявляет — FPCGMetadataAttributeBase* OutAttributeBase = OutPointData->Metadata->GetMutableAttribute(Settings->OutAttributeName);
189   Если (OutAttributeBase)
191     Если (OutAttributeBase->GetTypeId() == PCG::Private::MetadataTypes<FString>::Id)
193       Записывает в OutAttribute значение static_cast<FPCGMetadataAttribute<FString>*>(OutAttributeBase)
195     Иначе
197       Вызывает PCGE_LOG_C(Error, GraphAndLog, &Context, LOCTEXT("AttributeNotFString", "Out attribute is not of valid type FString"))
204 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGStaticMeshSpawnerElement::Execute::SelectEntries)
206 Объявляет — const FConstPCGPointValueRanges InRanges(InPointData);
208 Объявляет — int32 CurrentPointIndex = Context.CurrentPointIndex;
209 Объявляет — int32 LastCheckpointIndex = CurrentPointIndex;
210 Объявляет — constexpr int32 TimeSlicingCheckFrequency = 1024;
211 Объявляет — TMap<TSoftObjectPtr<UStaticMesh>, PCGMetadataValueKey>& MeshToValueKey = Context.MeshToValueKey;
212 Объявляет — const int32 TotalWeight = CumulativeWeights.Last();
213 Объявляет — bool bHasInvalidRotations = false;
215 Цикл с условием — while (CurrentPointIndex < InPointData->GetNumPoints())
217   Объявляет — const int32 InPointIndex = CurrentPointIndex++;
219   Объявляет — const FTransform& InTransform = InRanges.TransformRange[InPointIndex];
221   Если (!InTransform.IsRotationNormalized())
223     Записывает в bHasInvalidRotations значение true
224     Переходит к следующей итерации — continue;
227   Объявляет — const int64& InMetadataEntry = InRanges.MetadataEntryRange[InPointIndex];
228   Объявляет — const int32& InSeed = InRanges.SeedRange[InPointIndex];
230   Объявляет — FRandomStream RandomSource = PCGHelpers::GetRandomStreamFromSeed(InSeed, Settings, Context.ExecutionSource.Get());
231   Объявляет — const int RandomWeightedPick = RandomSource.RandRange(0, TotalWeight - 1);
233   Объявляет — int RandomPick = 0;
234   Цикл с условием — while(RandomPick < MeshInstances.Num() && CumulativeWeights[RandomPick] <= RandomWeightedPick)
236     Операция — ++RandomPick
239   Если (RandomPick < MeshInstances.Num())
241     Объявляет — const bool bNeedsReverseCulling = (InTransform.GetDeterminant() < 0);
242     Объявляет — FPCGMeshInstanceList& InstanceList = PCGMeshSelectorWeighted::GetInstanceList(MeshInstances[RandomPick], bUseAttributeMaterialOverrides, MaterialOverrideHelper.GetMaterialOverrides(InMetadataEntry), bNeedsReverseCulling, InPointData);
243     Вызывает InstanceList.Instances.Emplace(InTransform)
244     Вызывает InstanceList.InstancesIndices.Emplace(CurrentPointIndex - 1)
246     Объявляет — const TSoftObjectPtr<UStaticMesh>& Mesh = InstanceList.Descriptor.StaticMesh;
248     Если (OutPointData && OutAttribute)
250       Вызывает OutRanges.SetFromValueRanges(Context.CurrentWriteIndex, InRanges, InPointIndex)
252       Объявляет — PCGMetadataValueKey* OutValueKey = MeshToValueKey.Find(Mesh);
253       Если (!OutValueKey)
255         Объявляет — PCGMetadataValueKey ValueKey = OutAttribute->AddValue(Mesh.ToSoftObjectPath().ToString());
256         Записывает в OutValueKey значение &MeshToValueKey.Add(Mesh, ValueKey)
259       Вызывает check(OutValueKey)
261       Вызывает OutPointData->Metadata->InitializeOnSet(OutRanges.MetadataEntryRange[Context.CurrentWriteIndex])
262       Вызывает OutAttribute->SetValueFromValueKey(OutRanges.MetadataEntryRange[Context.CurrentWriteIndex], *OutValueKey)
264       Операция — ++Context.CurrentWriteIndex
266       Если (Settings->bApplyMeshBoundsToPoints)
268         Объявляет — TArray<int32>& PointIndices = Context.MeshToOutPoints.FindOrAdd(Mesh).FindOrAdd(OutPointData);
270         Вызывает PointIndices.Emplace(CurrentPointIndex - 1)
276   Если (CurrentPointIndex - LastCheckpointIndex >= TimeSlicingCheckFrequency)
278     Если (Context.ShouldStop())
280       Выходит из ближайшего цикла или switch — break;
282     Иначе
284       Записывает в LastCheckpointIndex значение CurrentPointIndex
290 Если (bHasInvalidRotations)
292   Вызывает PCGLog::Validation::LogInvalidRotationsSkipped()
295 Записывает в Context.CurrentPointIndex значение CurrentPointIndex
298 Если (Context.CurrentPointIndex == InPointData->GetNumPoints())
300   Если (OutPointData)
302     Вызывает OutPointData->SetNumPoints(Context.CurrentWriteIndex)
306   Перебор — for (TArray<FPCGMeshInstanceList>& PickedMeshInstances : MeshInstances)
308     Перебор — for (FPCGMeshInstanceList& PickedMeshInstanceEntry : PickedMeshInstances)
310       Вызывает OutMeshInstances.Emplace(MoveTemp(PickedMeshInstanceEntry))
314   Возвращает true
316 Иначе
318   Возвращает false
```

<a id="sym-569421"></a>

## UPCGMeshSelectorWeighted::PostLoad

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorWeighted.cpp, строка 322 · function

```
void UPCGMeshSelectorWeighted::PostLoad()
```

AST · строки 322–340

```
324 Вызывает Super::PostLoad()
326 Перебор — for (FPCGMeshSelectorWeightedEntry& Entry : MeshEntries)
328   Ветка препроцессора — #if WITH_EDITOR
329     Вызывает Entry.ApplyDeprecation()
334   Вызывает Entry.Descriptor.PostLoadFixup(this)
337 Ветка препроцессора — #if WITH_EDITOR
338   Вызывает RefreshDisplayNames()
```

<a id="sym-569422"></a>

## UPCGMeshSelectorWeighted::PostDuplicate

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorWeighted.cpp, строка 342 · function

```
void UPCGMeshSelectorWeighted::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 342–349

```
344 Вызывает Super::PostDuplicate(bDuplicateForPIE)
346 Ветка препроцессора — #if WITH_EDITOR
347   Вызывает RefreshDisplayNames()
```

<a id="sym-569423"></a>

## UPCGMeshSelectorWeighted::PostEditImport

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorWeighted.cpp, строка 351 · function

```
void UPCGMeshSelectorWeighted::PostEditImport()
```

AST · строки 351–358

```
353 Вызывает Super::PostEditImport()
355 Ветка препроцессора — #if WITH_EDITOR
356   Вызывает RefreshDisplayNames()
```

<a id="sym-569424"></a>

## UPCGMeshSelectorWeighted::PostEditChangeProperty

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorWeighted.cpp, строка 361 · function

```
void UPCGMeshSelectorWeighted::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 361–369

```
363 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
365 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FPCGSoftISMComponentDescriptor, StaticMesh))
367   Вызывает RefreshDisplayNames()
```

<a id="sym-569425"></a>

## UPCGMeshSelectorWeighted::RefreshDisplayNames

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorWeighted.cpp, строка 371 · function

```
void UPCGMeshSelectorWeighted::RefreshDisplayNames()
```

AST · строки 371–377

```
373 Перебор — for (FPCGMeshSelectorWeightedEntry& Entry : MeshEntries)
375   Записывает в Entry.DisplayName значение Entry.Descriptor.StaticMesh.ToSoftObjectPath().GetAssetFName()
```

<a id="sym-569426"></a>

## FPCGWeightedByCategoryEntryList::ApplyDeprecation

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorWeightedByCategory.cpp, строка 20 · function

```
void FPCGWeightedByCategoryEntryList::ApplyDeprecation()
```

AST · строки 20–26

```
22 Перебор — for (FPCGMeshSelectorWeightedEntry& Entry : WeightedMeshEntries)
24   Вызывает Entry.ApplyDeprecation()
```

<a id="sym-569427"></a>

## UPCGMeshSelectorWeightedByCategory::SelectMeshInstances

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorWeightedByCategory.cpp, строка 29 · function

```
bool UPCGMeshSelectorWeightedByCategory::SelectMeshInstances(FPCGStaticMeshSpawnerContext & Context,const UPCGStaticMeshSpawnerSettings * Settings,const UPCGBasePointData * InPointData,TArray<FPCGMeshInstanceList> & OutMeshInstances,UPCGBasePointData * OutPointData) const
```

AST · строки 29–326

```
36 Если (!InPointData)
38   Вызывает PCGE_LOG_C(Error, GraphAndLog, &Context, LOCTEXT("InputMissingData", "Missing input data"))
39   Возвращает true
42 Если (!InPointData->Metadata)
44   Вызывает PCGE_LOG_C(Error, GraphAndLog, &Context, LOCTEXT("InputMissingMetadata", "Unable to get metadata from input"))
45   Возвращает true
48 Если (!InPointData->Metadata->HasAttribute(CategoryAttribute))
50   Вызывает PCGE_LOG_C(Error, GraphAndLog, &Context, FText::Format(LOCTEXT("InputMissingAttribute", "Attribute '{0}' is not in the metadata"), FText::FromName(CategoryAttribute)))
51   Возвращает true
54 Объявляет — const FPCGMetadataAttributeBase* AttributeBase = InPointData->Metadata->GetConstAttribute(CategoryAttribute);
55 Вызывает check(AttributeBase)
58 Если (AttributeBase->GetTypeId() != PCG::Private::MetadataTypes<FString>::Id)
60   Вызывает PCGE_LOG_C(Error, GraphAndLog, &Context, FText::Format(LOCTEXT("AttributeInvalidType", "Attribute '{0}' is not of valid type FString"), FText::FromName(CategoryAttribute)))
61   Возвращает true
64 Объявляет — const FPCGMetadataAttribute<FString>* Attribute = static_cast<const FPCGMetadataAttribute<FString>*>(AttributeBase);
67 Объявляет — TMap<PCGMetadataValueKey, FPCGInstancesAndWeights>& CategoryEntryToInstancesAndWeights = Context.CategoryEntryToInstancesAndWeights;
70 Объявляет — PCGMetadataValueKey DefaultValueKey = PCGDefaultValueKey;
73 Если (!Settings->StaticMeshComponentPropertyOverrides.IsEmpty())
75   Вызывает PCGE_LOG_C(Log, LogOnly, &Context, LOCTEXT("AttributeToPropertyOverrideUnavailable", "Attribute to Property Overrides are only currently available with the 'By Attribute' Selector"))
79 Если (Context.CurrentPointIndex == 0)
81   Объявляет — const FString AttributeDefaultValue = Attribute->GetValue(PCGDefaultValueKey);
83   Перебор — for (const FPCGWeightedByCategoryEntryList& Entry : Entries)
85     Если (Entry.WeightedMeshEntries.Num() == 0)
87       Вызывает PCGE_LOG_C(Verbose, LogOnly, &Context, FText::Format(LOCTEXT("EmptyEntryInCategory", "Empty entry found in category '{0}'"), FText::FromString(Entry.CategoryEntry)))
88       Переходит к следующей итерации — continue;
91     Объявляет — PCGMetadataValueKey ValueKey = Attribute->FindValue(Entry.CategoryEntry);
93     Если (ValueKey == PCGNotFoundValueKey)
95       Вызывает PCGE_LOG_C(Verbose, LogOnly, &Context, FText::Format(LOCTEXT("UnusedCategory", "Unused category '{0}'. Not a valid value for attribute '{1}'."), FText::FromString(Entry.CategoryEntry), FText::FromName(CategoryAttribute)))
97       Переходит к следующей итерации — continue;
100     Объявляет — FPCGInstancesAndWeights* InstancesAndWeights = CategoryEntryToInstancesAndWeights.Find(ValueKey);
102     Если (InstancesAndWeights)
104       Вызывает PCGE_LOG_C(Warning, GraphAndLog, &Context, FText::Format(LOCTEXT("DuplicateEntry", "Duplicate entry found in category '{0}'. Subsequent entries are ignored."), FText::FromString(Entry.CategoryEntry)))
105       Переходит к следующей итерации — continue;
108     Если (Entry.IsDefault)
110       Если (DefaultValueKey == PCGDefaultValueKey)
112         Записывает в DefaultValueKey значение ValueKey
114       Иначе
116         Вызывает PCGE_LOG_C(Warning, GraphAndLog, &Context, LOCTEXT("DuplicateDefaultEntry", "Duplicate default entry found. Subsequent default entries are ignored."))
120     Записывает в InstancesAndWeights значение &CategoryEntryToInstancesAndWeights.Add(ValueKey, FPCGInstancesAndWeights())
122     Объявляет — int TotalWeight = 0;
123     Перебор — for (const FPCGMeshSelectorWeightedEntry& WeightedEntry : Entry.WeightedMeshEntries)
125       Если (WeightedEntry.Weight <= 0)
127         Вызывает PCGE_LOG_C(Verbose, LogOnly, &Context, FText::Format(LOCTEXT("ZeroOrNegativeWeight", "Entry found with weight <= 0 in category '{0}'"), FText::FromString(Entry.CategoryEntry)))
128         Переходит к следующей итерации — continue;
131       Объявляет — TArray<FPCGMeshInstanceList>& PickEntry = InstancesAndWeights->MeshInstances.Emplace_GetRef();
132       Объявляет — FPCGMeshInstanceList& MeshInstanceList = PickEntry.Emplace_GetRef(WeightedEntry.Descriptor);
133       Записывает в MeshInstanceList.PointData значение InPointData
136       Обновляет TotalWeight операцией += с WeightedEntry.Weight
137       Вызывает InstancesAndWeights->CumulativeWeights.Add(TotalWeight)
141     Если (InstancesAndWeights->CumulativeWeights.Num() == 0)
143       Вызывает CategoryEntryToInstancesAndWeights.Remove(ValueKey)
148 Объявляет — FPCGMeshMaterialOverrideHelper& MaterialOverrideHelper = Context.MaterialOverrideHelper;
149 Если (!MaterialOverrideHelper.IsInitialized())
151   Вызывает MaterialOverrideHelper.Initialize(Context, bUseAttributeMaterialOverrides, MaterialOverrideAttributes, InPointData->Metadata)
154 Если (!MaterialOverrideHelper.IsValid())
156   Возвращает true
159 Объявляет — FPCGMetadataAttribute<FString>* OutAttribute = nullptr;
161 Объявляет — FPCGPointValueRanges OutRanges;
163 Если (OutPointData)
165   Записывает в OutRanges значение FPCGPointValueRanges(OutPointData)
167   Вызывает check(OutPointData->Metadata)
169   Если (!OutPointData->Metadata->HasAttribute(Settings->OutAttributeName))
171     Вызывает PCGE_LOG_C(Error, GraphAndLog, &Context, FText::Format(LOCTEXT("AttributeNotInMetadata", "Out attribute '{0}' is not in the metadata"), FText::FromName(Settings->OutAttributeName)))
174   Объявляет — FPCGMetadataAttributeBase* OutAttributeBase = OutPointData->Metadata->GetMutableAttribute(Settings->OutAttributeName);
176   Если (OutAttributeBase)
178     Если (OutAttributeBase->GetTypeId() == PCG::Private::MetadataTypes<FString>::Id)
180       Записывает в OutAttribute значение static_cast<FPCGMetadataAttribute<FString>*>(OutAttributeBase)
182     Иначе
184       Вызывает PCGE_LOG_C(Error, GraphAndLog, &Context, LOCTEXT("TypeNotFString", "Out attribute is not of valid type FString"))
189 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGStaticMeshSpawnerElement::Execute::SelectEntries)
191 Объявляет — int32 CurrentPointIndex = Context.CurrentPointIndex;
192 Объявляет — int32 LastCheckpointIndex = CurrentPointIndex;
193 Объявляет — constexpr int32 TimeSlicingCheckFrequency = 1024;
194 Объявляет — TMap<TSoftObjectPtr<UStaticMesh>, PCGMetadataValueKey>& MeshToValueKey = Context.MeshToValueKey;
195 Объявляет — bool bHasInvalidRotations = false;
198 Объявляет — const FConstPCGPointValueRanges InRanges(InPointData);
200 Цикл с условием — while (CurrentPointIndex < InPointData->GetNumPoints())
202   Объявляет — const int32 InPointIndex = CurrentPointIndex++;
204   Объявляет — const FTransform& InTransform = InRanges.TransformRange[InPointIndex];
206   Если (!InTransform.IsRotationNormalized())
208     Записывает в bHasInvalidRotations значение true
209     Переходит к следующей итерации — continue;
212   Объявляет — const int64& InMetadataEntry = InRanges.MetadataEntryRange[InPointIndex];
213   Объявляет — const int32& InSeed = InRanges.SeedRange[InPointIndex];
215   Объявляет — const PCGMetadataValueKey ValueKey = Attribute->GetValueKey(InMetadataEntry);
218   Объявляет — FPCGInstancesAndWeights* InstancesAndWeights = CategoryEntryToInstancesAndWeights.Find(ValueKey);
219   Если (!InstancesAndWeights)
221     Если (DefaultValueKey != PCGDefaultValueKey)
223       Записывает в InstancesAndWeights значение CategoryEntryToInstancesAndWeights.Find(DefaultValueKey)
224       Вызывает check(InstancesAndWeights)
226     Иначе
228       Переходит к следующей итерации — continue;
232   Объявляет — const int TotalWeight = InstancesAndWeights->CumulativeWeights.Last();
234   Объявляет — FRandomStream RandomSource = PCGHelpers::GetRandomStreamFromSeed(InSeed, Settings, Context.ExecutionSource.Get());
235   Объявляет — const int RandomWeightedPick = RandomSource.RandRange(0, TotalWeight - 1);
237   Объявляет — int RandomPick = 0;
238   Цикл с условием — while(RandomPick < InstancesAndWeights->MeshInstances.Num() && InstancesAndWeights->CumulativeWeights[RandomPick] <= RandomWeightedPick)
240     Операция — ++RandomPick
243   Если (RandomPick < InstancesAndWeights->MeshInstances.Num())
245     Объявляет — const bool bNeedsReverseCulling = (InTransform.GetDeterminant() < 0);
246     Объявляет — FPCGMeshInstanceList& InstanceList = PCGMeshSelectorWeighted::GetInstanceList(InstancesAndWeights->MeshInstances[RandomPick], bUseAttributeMaterialOverrides, MaterialOverrideHelper.GetMaterialOverrides(InMetadataEntry), bNeedsReverseCulling, InPointData);
247     Вызывает InstanceList.Instances.Emplace(InTransform)
248     Вызывает InstanceList.InstancesIndices.Emplace(CurrentPointIndex - 1)
250     Объявляет — const TSoftObjectPtr<UStaticMesh>& Mesh = InstanceList.Descriptor.StaticMesh;
252     Если (OutPointData && OutAttribute)
254       Вызывает OutRanges.SetFromValueRanges(Context.CurrentWriteIndex, InRanges, InPointIndex)
256       Объявляет — PCGMetadataValueKey* OutValueKey = MeshToValueKey.Find(Mesh);
257       Если (!OutValueKey)
259         Объявляет — PCGMetadataValueKey TempValueKey = OutAttribute->AddValue(Mesh.ToSoftObjectPath().ToString());
260         Записывает в OutValueKey значение &MeshToValueKey.Add(Mesh, TempValueKey)
263       Вызывает check(OutValueKey)
265       Вызывает OutPointData->Metadata->InitializeOnSet(OutRanges.MetadataEntryRange[Context.CurrentWriteIndex])
266       Вызывает OutAttribute->SetValueFromValueKey(OutRanges.MetadataEntryRange[Context.CurrentWriteIndex], *OutValueKey)
268       Операция — ++Context.CurrentWriteIndex
270       Если (Settings->bApplyMeshBoundsToPoints)
272         Объявляет — TArray<int32>& PointIndices = Context.MeshToOutPoints.FindOrAdd(Mesh).FindOrAdd(OutPointData);
274         Вызывает PointIndices.Emplace(CurrentPointIndex - 1)
280   Если (CurrentPointIndex - LastCheckpointIndex >= TimeSlicingCheckFrequency)
282     Если (Context.ShouldStop())
284       Выходит из ближайшего цикла или switch — break;
286     Иначе
288       Записывает в LastCheckpointIndex значение CurrentPointIndex
294 Если (bHasInvalidRotations)
296   Вызывает PCGLog::Validation::LogInvalidRotationsSkipped()
299 Записывает в Context.CurrentPointIndex значение CurrentPointIndex
301 Если (CurrentPointIndex == InPointData->GetNumPoints())
303   Если (OutPointData)
305     Вызывает OutPointData->SetNumPoints(Context.CurrentWriteIndex)
309   Перебор — for (TPair<PCGMetadataValueKey, FPCGInstancesAndWeights>& Entry : CategoryEntryToInstancesAndWeights)
311     Перебор — for (TArray<FPCGMeshInstanceList>& PickedMeshInstances : Entry.Value.MeshInstances)
313       Перебор — for (FPCGMeshInstanceList& PickedMeshInstanceEntry : PickedMeshInstances)
315         Вызывает OutMeshInstances.Emplace(MoveTemp(PickedMeshInstanceEntry))
320   Возвращает true
322 Иначе
324   Возвращает false
```

<a id="sym-569428"></a>

## UPCGMeshSelectorWeightedByCategory::PostLoad

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorWeightedByCategory.cpp, строка 328 · function

```
void UPCGMeshSelectorWeightedByCategory::PostLoad()
```

AST · строки 328–349

```
330 Вызывает Super::PostLoad()
332 Перебор — for (FPCGWeightedByCategoryEntryList& Entry : Entries)
334   Ветка препроцессора — #if WITH_EDITOR
335     Вызывает Entry.ApplyDeprecation()
340   Перебор — for (FPCGMeshSelectorWeightedEntry& WeightedEntry : Entry.WeightedMeshEntries)
342     Вызывает WeightedEntry.Descriptor.PostLoadFixup(this)
346 Ветка препроцессора — #if WITH_EDITOR
347   Вызывает RefreshDisplayNames()
```

<a id="sym-569429"></a>

## UPCGMeshSelectorWeightedByCategory::PostDuplicate

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorWeightedByCategory.cpp, строка 351 · function

```
void UPCGMeshSelectorWeightedByCategory::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 351–358

```
353 Вызывает Super::PostDuplicate(bDuplicateForPIE)
355 Ветка препроцессора — #if WITH_EDITOR
356   Вызывает RefreshDisplayNames()
```

<a id="sym-569430"></a>

## UPCGMeshSelectorWeightedByCategory::PostEditImport

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorWeightedByCategory.cpp, строка 360 · function

```
void UPCGMeshSelectorWeightedByCategory::PostEditImport()
```

AST · строки 360–367

```
362 Вызывает Super::PostEditImport()
364 Ветка препроцессора — #if WITH_EDITOR
365   Вызывает RefreshDisplayNames()
```

<a id="sym-569431"></a>

## UPCGMeshSelectorWeightedByCategory::PostEditChangeProperty

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorWeightedByCategory.cpp, строка 370 · function

```
void UPCGMeshSelectorWeightedByCategory::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 370–378

```
372 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
374 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FPCGSoftISMComponentDescriptor, StaticMesh))
376   Вызывает RefreshDisplayNames()
```

<a id="sym-569432"></a>

## UPCGMeshSelectorWeightedByCategory::RefreshDisplayNames

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGMeshSelectorWeightedByCategory.cpp, строка 380 · function

```
void UPCGMeshSelectorWeightedByCategory::RefreshDisplayNames()
```

AST · строки 380–389

```
382 Перебор — for (FPCGWeightedByCategoryEntryList& Entry : Entries)
384   Перебор — for (FPCGMeshSelectorWeightedEntry& WeightedEntry : Entry.WeightedMeshEntries)
386     Записывает в WeightedEntry.DisplayName значение WeightedEntry.Descriptor.StaticMesh.ToSoftObjectPath().GetAssetFName()
```

<a id="sym-569433"></a>

## FPCGSoftSkinnedMeshComponentDescriptor::FPCGSoftSkinnedMeshComponentDescriptor

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGSkinnedMeshDescriptor.cpp, строка 11 · function

```
FPCGSoftSkinnedMeshComponentDescriptor::FPCGSoftSkinnedMeshComponentDescriptor()
```

AST · строки 11–19

```
12 Инициализирует — : FSoftSkinnedMeshComponentDescriptor()
15 Записывает в ComponentClass значение UInstancedSkinnedMeshComponent::StaticClass()
16 Записывает в Mobility значение EComponentMobility::Static
17 Вызывает BodyInstance.SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
```

<a id="sym-569434"></a>

## FPCGSoftSkinnedMeshComponentDescriptor::FPCGSoftSkinnedMeshComponentDescriptor

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGSkinnedMeshDescriptor.cpp, строка 21 · function

```
FPCGSoftSkinnedMeshComponentDescriptor::FPCGSoftSkinnedMeshComponentDescriptor(const FSkinnedMeshComponentDescriptor & Other)
```

AST · строки 21–23

```
22 Инициализирует — : Super(Other)
23 Пустое тело функции.
```

<a id="sym-569435"></a>

## FPCGSoftSkinnedMeshComponentDescriptor::InitFrom

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGSkinnedMeshDescriptor.cpp, строка 25 · function

```
void FPCGSoftSkinnedMeshComponentDescriptor::InitFrom(const UInstancedSkinnedMeshComponent * Component,bool bInitBodyInstance)
```

AST · строки 25–29

```
27 Записывает в ComponentTags значение Component->ComponentTags
28 Вызывает Super::InitFrom(Component, bInitBodyInstance)
```

<a id="sym-569436"></a>

## FPCGSoftSkinnedMeshComponentDescriptor::InitComponent

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGSkinnedMeshDescriptor.cpp, строка 31 · function

```
void FPCGSoftSkinnedMeshComponentDescriptor::InitComponent(UInstancedSkinnedMeshComponent * ABMComponent) const
```

AST · строки 31–42

```
33 Записывает в ABMComponent->ComponentTags значение ComponentTags
35 Объявляет — const TArray<FString> AdditionalTags = PCGHelpers::GetStringArrayFromCommaSeparatedList(AdditionalCommaSeparatedTags);
36 Перебор — for (const FString& AdditionalTag : AdditionalTags)
38   Вызывает ABMComponent->ComponentTags.Emplace(AdditionalTag)
41 Вызывает Super::InitComponent(ABMComponent)
```

<a id="sym-569437"></a>

## FPCGSoftSkinnedMeshComponentDescriptor::GetOrAddAnimationIndex

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGSkinnedMeshDescriptor.cpp, строка 44 · function

```
int32 FPCGSoftSkinnedMeshComponentDescriptor::GetOrAddAnimationIndex(const FSoftAnimBankItem & BankItem)
```

AST · строки 44–67

```
46 Объявляет — int32 BankIndex = INDEX_NONE;
49 Ветка препроцессора — #if 0
50   Цикл — for (int32 ExistingBankIndex = 0; ExistingBankIndex < BankItems.Num(); ++ExistingBankIndex)
52     Если (BankItems[ExistingBankIndex] == BankItem)
54       Записывает в BankIndex значение ExistingBankIndex
55       Выходит из ближайшего цикла или switch — break;
59   Если (BankIndex == INDEX_NONE)
61     Записывает в BankIndex значение BankItems.Num()
62     Вызывает BankItems.Emplace(BankItem)
66 Возвращает BankIndex
```

<a id="sym-569438"></a>

## PCGSkinnedMeshSelector::GetInstanceList

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGSkinnedMeshSelector.cpp, строка 25 · function

```
FPCGSkinnedMeshInstanceList & PCGSkinnedMeshSelector::GetInstanceList(TArray<FPCGSkinnedMeshInstanceList> & InstanceLists,const FPCGSoftSkinnedMeshComponentDescriptor & TemplateDescriptor,TSoftObjectPtr<USkinnedAsset> Asset,const TArray<TSoftObjectPtr<UMaterialInterface>> & MaterialOverrides,bool bReverseCulling,const UPCGPointData * InPointData,const int AttributePartitionIndex=INDEX_NONE)
```

Границы Ctags · строки 25–53

```
34 Перебор — for (FPCGSkinnedMeshInstanceList& InstanceList : InstanceLists)
36   Если (InstanceList.Descriptor.SkinnedAsset == Asset && // TODO: InstanceList.Descriptor.bReverseCulling == bReverseCulling && // TODO: InstanceList.Descriptor.OverrideMaterials == MaterialOverrides && InstanceList.AttributePartitionIndex == AttributePartitionIndex)
41     Возвращает InstanceList
45 Объявляет — FPCGSkinnedMeshInstanceList& NewInstanceList = InstanceLists.Emplace_GetRef(TemplateDescriptor);
46 Записывает в NewInstanceList.Descriptor.SkinnedAsset значение Asset
49 Записывает в NewInstanceList.AttributePartitionIndex значение AttributePartitionIndex
50 Записывает в NewInstanceList.PointData значение InPointData
52 Возвращает NewInstanceList
```

<a id="sym-569439"></a>

## UPCGSkinnedMeshSelector::PostLoad

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGSkinnedMeshSelector.cpp, строка 56 · function

```
void UPCGSkinnedMeshSelector::PostLoad()
```

AST · строки 56–63

```
58 Вызывает Super::PostLoad()
62 Вызывает TemplateDescriptor.PostLoadFixup(this)
```

<a id="sym-569440"></a>

## UPCGSkinnedMeshSelector::SelectInstances

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGSkinnedMeshSelector.cpp, строка 65 · function

```
bool UPCGSkinnedMeshSelector::SelectInstances(FPCGSkinnedMeshSpawnerContext & Context,const UPCGSkinnedMeshSpawnerSettings * Settings,const UPCGPointData * InPointData,TArray<FPCGSkinnedMeshInstanceList> & OutMeshInstances,UPCGPointData * OutPointData) const
```

AST · строки 65–352

```
72 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGMeshSelector::SelectInstances)
74 Если (!InPointData)
76   Вызывает PCGLog::InputOutput::LogInvalidInputDataError(&Context)
77   Возвращает true
80 Если (!InPointData->Metadata)
82   Вызывает PCGLog::Metadata::LogInvalidMetadata(&Context)
83   Возвращает true
86 Объявляет — const FPCGAttributePropertyInputSelector MeshAttributeSelector = MeshAttribute.CopyAndFixLast(InPointData);
87 Объявляет — const FName MeshAttributeName = MeshAttributeSelector.GetAttributeName();
89 Если (!InPointData->Metadata->HasAttribute(MeshAttributeName))
91   Вызывает PCGE_LOG_C(Error, GraphAndLog, &Context, FText::Format(LOCTEXT("MeshAttributeNotInMetadata", "Mesh Attribute '{0}' is not in the metadata."), FText::FromName(MeshAttributeName)))
92   Возвращает true
95 Объявляет — const FPCGMetadataAttributeBase* MeshAttributeBase = InPointData->Metadata->GetConstAttribute(MeshAttributeName);
96 Вызывает check(MeshAttributeBase)
99 Если (!PCG::Private::IsOfTypes<FSoftObjectPath, FString>(MeshAttributeBase->GetTypeId()))
101   Вызывает PCGE_LOG_C(Error, GraphAndLog, &Context, FText::Format(LOCTEXT("MeshAttributeInvalidType", "Mesh Attribute '{0}' is not of valid type (must be FString or FSoftObjectPath)."), FText::FromName(MeshAttributeName)))
102   Возвращает true
105 Объявляет — FPCGMeshMaterialOverrideHelper& MaterialOverrideHelper = Context.MaterialOverrideHelper;
106 Если (!MaterialOverrideHelper.IsInitialized())
108   Вызывает MaterialOverrideHelper.Initialize(Context, bUseAttributeMaterialOverrides, {} /*TemplateDescriptor.OverrideMaterials*/, MaterialOverrideAttributes, InPointData->Metadata)
111 Если (!MaterialOverrideHelper.IsValid())
113   Возвращает true
117 Если (Context.CurrentPointIndex == 0 && OutPointData)
119   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGMeshSelector::SetupOutPointData)
120   Вызывает OutPointData->SetPoints(InPointData->GetPoints())
123 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGSkinnedMeshSelector::SelectEntries)
125 Если (!Context.bPartitionDone)
127   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGSkinnedMeshSelector::SelectEntries::BuildingPartition)
129   Объявляет — TArray<FPCGObjectPropertyOverrideDescription> PropertyOverrides = Settings->SkinnedMeshComponentPropertyOverrides;
130   Объявляет — const FString SkinnedAssetPropertyString = GET_MEMBER_NAME_CHECKED(FPCGSoftSkinnedMeshComponentDescriptor, SkinnedAsset).ToString();
133   Если (!Algo::AnyOf(PropertyOverrides, [&SkinnedAssetPropertyString](const FPCGObjectPropertyOverrideDescription& PropertyOverride) { return PropertyOverride.PropertyTarget == SkinnedAssetPropertyString; }))
135     Вызывает PropertyOverrides.Emplace(MeshAttribute, SkinnedAssetPropertyString)
138   Объявляет — static FPCGSoftSkinnedMeshComponentDescriptor DummyDescriptor{};
141   Объявляет — FPCGObjectOverrides Overrides(&DummyDescriptor);
142   Вызывает Overrides.Initialize(PropertyOverrides, &DummyDescriptor, InPointData, &Context)
145   Объявляет — TArray<FPCGAttributePropertySelector> ValidSelectorOverrides = Overrides.GetAllInputSelectors();
148   Если (!ValidSelectorOverrides.IsEmpty())
150     Записывает в Context.AttributeOverridePartition значение PCGMetadataPartitionCommon::AttributeGenericPartition(InPointData, ValidSelectorOverrides, &Context, Settings->bSilenceOverrideAttributeNotFoundErrors)
154   Вызывает Context.OverriddenDescriptors.Reserve(Context.AttributeOverridePartition.Num())
155   Цикл — for (int I = 0; I < Context.AttributeOverridePartition.Num(); ++I)
157     Объявляет — FPCGSoftSkinnedMeshComponentDescriptor& Descriptor = Context.OverriddenDescriptors.Add_GetRef(TemplateDescriptor);
160     Если (Context.AttributeOverridePartition[I].IsEmpty())
162       Переходит к следующей итерации — continue;
166     Вызывает Overrides.UpdateTemplateObject(&Descriptor)
169     Вызывает check(!Context.AttributeOverridePartition[I].IsEmpty())
170     Объявляет — int32 AnyPointIndexOnThisPartition = Context.AttributeOverridePartition[I][0];
171     Вызывает Overrides.Apply(AnyPointIndexOnThisPartition)
174   Вызывает Context.PointProviderValues.Reset()
175   Вызывает Context.PointAnimationValues.Reset()
178   Записывает в Context.bPartitionDone значение true
179   Если (Context.ShouldStop())
181     Возвращает false
186 Объявляет — int32 CurrentPartitionIndex = Context.CurrentPointIndex;
187 Объявляет — const TArray<FPCGPoint>& Points = InPointData->GetPoints();
190 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGSkinnedMeshSelector::SelectEntries::PushingPointsToInstanceLists)
192 Если (Context.PointProviderValues.IsEmpty() || Context.PointAnimationValues.IsEmpty())
201 Цикл с условием — while (CurrentPartitionIndex < Context.AttributeOverridePartition.Num())
203   Объявляет — const int32 PartitionIndex = CurrentPartitionIndex++;
204   Объявляет — TArray<int32>& Partition = Context.AttributeOverridePartition[PartitionIndex];
205   Объявляет — const FPCGSoftSkinnedMeshComponentDescriptor& CurrentPartitionDescriptor = Context.OverriddenDescriptors[PartitionIndex];
207   Если (Partition.IsEmpty() || CurrentPartitionDescriptor.SkinnedAsset.IsNull())
209     Переходит к следующей итерации — continue;
213   Если (OutPointData && Settings->bApplyMeshBoundsToPoints)
215     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGSkinnedMeshSelector::SelectEntries::PushPointsToApplyMeshBounds)
216     Объявляет — TArray<int32>& PointIndices = Context.MeshToOutPoints.FindOrAdd(CurrentPartitionDescriptor.SkinnedAsset).FindOrAdd(OutPointData);
217     Вызывает PointIndices.Append(Partition)
221   Объявляет — TArray<int32> ReverseInstances;
223   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGSkinnedMeshSelector::SelectEntries::BuildReverseInstances)
224   Объявляет — int32 WriteIndex = 0;
225   Цикл — for (int32 ReadIndex = 0; ReadIndex < Partition.Num(); ++ReadIndex)
227     Объявляет — const FPCGPoint& Point = Points[Partition[ReadIndex]];
228     Если (Point.Transform.GetDeterminant() < 0)
230       Вызывает ReverseInstances.Add(Partition[ReadIndex])
232     Иначе
234       Если (WriteIndex != ReadIndex)
236         Записывает в Partition[WriteIndex] значение Partition[ReadIndex]
238       Операция — ++WriteIndex
242   Вызывает Partition.SetNum(WriteIndex)
245   Объявляет — bool bHasInvalidRotations = false;
247   Объявляет — auto AddPointsToInstanceList = [&OutMeshInstances, &CurrentPartitionDescriptor, &Context, &MaterialOverrideHelper, &Points, &bHasInvalidRotations, PartitionIndex, InPointData](const TArray<int32>& PointIndices, bool bReverseTransform) { if (MaterialOverrideHelper.OverridesMaterials()) { for (int32 PointIndex : PointIndices) { const FPCGPoint& Point = Points[PointIndex]; if (!Point.Transform.IsRotationNormalized()) { bHasInvalidRotations = true; continue; } FPCGSkinnedMeshInstanceList& InstanceList = PCGSkinnedMeshSelector::GetInstanceList( OutMeshInstances, CurrentPartitionDescriptor, CurrentPartitionDescriptor.SkinnedAsset, MaterialOverrideHelper.GetMaterialOverrides(Point.MetadataEntry), bReverseTransform, InPointData, PartitionIndex ); // GW-TODO: //FSoftAnimBankItem BankItem; //{ // BankItem.BankAsset = Context.PointBankValues[PointIndex]; // BankItem.SequenceIndex = Context.PointSequenceIndexValues[PointIndex]; //} FPCGSkinnedMeshInstance Instance; Instance.AnimationIndex = INDEX_NONE;// InstanceList.Descriptor.GetOrAddAnimationIndex(BankItem); Instance.Transform = Point.Transform; InstanceList.Instances.Emplace(Instance); InstanceList.InstancePointIndices.Emplace(PointIndex); } } else { TArray<TSoftObjectPtr<UMaterialInterface>> DummyMaterialList; FPCGSkinnedMeshInstanceList& InstanceList = PCGSkinnedMeshSelector::GetInstanceList( OutMeshInstances, CurrentPartitionDescriptor, CurrentPartitionDescriptor.SkinnedAsset, DummyMaterialList, bReverseTransform, InPointData, PartitionIndex ); check(InstanceList.Instances.Num() == InstanceList.InstancePointIndices.Num()); const int32 InstanceOffset = InstanceList.Instances.Num(); InstanceList.Instances.Reserve(InstanceOffset + PointIndices.Num()); InstanceList.InstancePointIndices.Reserve(InstanceOffset + PointIndices.Num()); for (int32 PointIndex : PointIndices) { const FPCGPoint& Point = Points[PointIndex]; if (!Point.Transform.IsRotationNormalized()) { bHasInvalidRotations = true; continue; } FSoftAnimBankItem BankItem; // GW-TODO: //{ //BankItem.BankAsset = Context.PointProviderValues[PointIndex]; //BankItem.SequenceIndex = Context.PointAnimationValues[PointIndex]; //} FPCGSkinnedMeshInstance Instance; Instance.AnimationIndex = InstanceList.Descriptor.GetOrAddAnimationIndex(BankItem); Instance.Transform = Point.Transform; InstanceList.Instances.Emplace(Instance); InstanceList.InstancePointIndices.Emplace(PointIndex); } } };
332   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGSkinnedMeshSelector::SelectEntries::AddPointsToInstanceList)
333   Вызывает AddPointsToInstanceList(Partition, false)
334   Вызывает AddPointsToInstanceList(ReverseInstances, true)
337   Если (bHasInvalidRotations)
339     Вызывает PCGLog::Validation::LogInvalidRotationsSkipped()
343   Если (Context.ShouldStop())
345     Выходит из ближайшего цикла или switch — break;
350 Записывает в Context.CurrentPointIndex значение CurrentPartitionIndex
351 Возвращает CurrentPartitionIndex == Context.AttributeOverridePartition.Num()
```

<a id="sym-569441"></a>

## UPCGSkinnedMeshSelector::SelectInstances::__anon6e5a67070102

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGSkinnedMeshSelector.cpp, строка 133 · function

```
UPCGSkinnedMeshSelector::SelectInstances::__anon6e5a67070102(const FPCGObjectPropertyOverrideDescription& PropertyOverride)
```

Лямбда AST · строки 133–133

```
133 Захват лямбды — [&SkinnedAssetPropertyString]
133 Возвращает PropertyOverride.PropertyTarget == SkinnedAssetPropertyString
```

<a id="sym-569442"></a>

## UPCGSkinnedMeshSelector::SelectInstances::__anon6e5a67070202

Plugins/PCG/Source/PCG/Private/MeshSelectors/PCGSkinnedMeshSelector.cpp, строка 248 · function

```
UPCGSkinnedMeshSelector::SelectInstances::__anon6e5a67070202(const TArray<int32>& PointIndices, bool bReverseTransform)
```

Лямбда AST · строки 248–329

```
247 Захват лямбды — [&OutMeshInstances, &CurrentPartitionDescriptor, &Context, &MaterialOverrideHelper, &Points, &bHasInvalidRotations, PartitionIndex, InPointData]
249 Если (MaterialOverrideHelper.OverridesMaterials())
251   Перебор — for (int32 PointIndex : PointIndices)
253     Объявляет — const FPCGPoint& Point = Points[PointIndex];
255     Если (!Point.Transform.IsRotationNormalized())
257       Записывает в bHasInvalidRotations значение true
258       Переходит к следующей итерации — continue;
261     Объявляет — FPCGSkinnedMeshInstanceList& InstanceList = PCGSkinnedMeshSelector::GetInstanceList( OutMeshInstances, CurrentPartitionDescriptor, CurrentPartitionDescriptor.SkinnedAsset, MaterialOverrideHelper.GetMaterialOverrides(Point.MetadataEntry), bReverseTransform, InPointData, PartitionIndex );
278     Объявляет — FPCGSkinnedMeshInstance Instance;
279     Записывает в Instance.AnimationIndex значение INDEX_NONE
280     Записывает в Instance.Transform значение Point.Transform
282     Вызывает InstanceList.Instances.Emplace(Instance)
283     Вызывает InstanceList.InstancePointIndices.Emplace(PointIndex)
286 Иначе
288   Объявляет — TArray<TSoftObjectPtr<UMaterialInterface>> DummyMaterialList;
289   Объявляет — FPCGSkinnedMeshInstanceList& InstanceList = PCGSkinnedMeshSelector::GetInstanceList( OutMeshInstances, CurrentPartitionDescriptor, CurrentPartitionDescriptor.SkinnedAsset, DummyMaterialList, bReverseTransform, InPointData, PartitionIndex );
299   Вызывает check(InstanceList.Instances.Num() == InstanceList.InstancePointIndices.Num())
300   Объявляет — const int32 InstanceOffset = InstanceList.Instances.Num();
301   Вызывает InstanceList.Instances.Reserve(InstanceOffset + PointIndices.Num())
302   Вызывает InstanceList.InstancePointIndices.Reserve(InstanceOffset + PointIndices.Num())
304   Перебор — for (int32 PointIndex : PointIndices)
306     Объявляет — const FPCGPoint& Point = Points[PointIndex];
308     Если (!Point.Transform.IsRotationNormalized())
310       Записывает в bHasInvalidRotations значение true
311       Переходит к следующей итерации — continue;
314     Объявляет — FSoftAnimBankItem BankItem;
321     Объявляет — FPCGSkinnedMeshInstance Instance;
322     Записывает в Instance.AnimationIndex значение InstanceList.Descriptor.GetOrAddAnimationIndex(BankItem)
323     Записывает в Instance.Transform значение Point.Transform
325     Вызывает InstanceList.Instances.Emplace(Instance)
326     Вызывает InstanceList.InstancePointIndices.Emplace(PointIndex)
```

<a id="sym-569443"></a>

## PCGAttributeAccessorPrivate::GetTransformFunc

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/IPCGAttributeAccessor.cpp, строка 11 · function

```
PCG::Private::FTransformFunc PCGAttributeAccessorPrivate::GetTransformFunc(const FPCGMetadataAttributeDesc & ReadDesc,const FPCGMetadataAttributeDesc & WriteDesc,PCG::Private::EPCGAttributeAccessorOperation OpType)
```

AST · строки 11–20

```
13 Объявляет — const uint16 ReadValueType = static_cast<uint16>(ReadDesc.ValueType);
14 Объявляет — const uint16 WriteValueType = static_cast<uint16>(WriteDesc.ValueType);
16 Вызывает check(OpType == PCG::Private::EPCGAttributeAccessorOperation::Broadcast || OpType == PCG::Private::EPCGAttributeAccessorOperation::Construct)
17 Возвращает OpType == PCG::Private::EPCGAttributeAccessorOperation::Broadcast ? PCG::Private::GetBroadcastTransformFunc(ReadValueType, WriteValueType) : PCG::Private::GetConstructibleTransformFunc(WriteValueType, ReadValueType)
```

<a id="sym-569444"></a>

## IPCGAttributeAccessor::CopyTo

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/IPCGAttributeAccessor.cpp, строка 23 · function

```
bool IPCGAttributeAccessor::CopyTo(const IPCGAttributeAccessorKeys & SrcKeys,IPCGAttributeAccessor & DestAccessor,IPCGAttributeAccessorKeys & DestKeys,int32 InputIndex,int32 OutputIndex,int32 Count,EPCGAttributeAccessorFlags Flags) const
```

AST · строки 23–195

```
25 Если (Count <= 0)
28   Возвращает true
32 Если (DestAccessor.IsReadOnly())
34   Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("ReadOnlyDest", "[PCGAttributeAccessor::CopyTo] Destination accessor is read only."))
35   Возвращает false
39 Если (OutputIndex >= DestKeys.GetNum())
41   Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("OutsideRange", "[PCGAttributeAccessor::CopyTo] Try to write outside of destination accessor range. (Index = {0}, MaxIndex = {1})."), OutputIndex, DestKeys.GetNum() - 1))
42   Возвращает false
46 Объявляет — const FPCGMetadataAttributeDesc& OriginalReadDesc = GetUnderlyingDesc();
47 Объявляет — FPCGMetadataAttributeDesc ReadDesc = OriginalReadDesc;
48 Объявляет — const FPCGMetadataAttributeDesc& WriteDesc = DestAccessor.GetUnderlyingDesc();
49 Объявляет — PCG::Private::EPCGAttributeAccessorOperation OpType = PCG::Private::GetOpType(ReadDesc, WriteDesc, Flags);
50 Объявляет — bool bSingleValueToArray = false;
54 Если (OpType == PCG::Private::EPCGAttributeAccessorOperation::Invalid && !!(Flags & EPCGAttributeAccessorFlags::AllowRangeOfValuesIntoSingleContainer) && OutputIndex == 0 && DestKeys.GetNum() == 1 && ReadDesc.IsSingleValue() && (WriteDesc.IsArray()))
56   Записывает в ReadDesc.ContainerTypes значение {EPCGMetadataAttributeContainerTypes::Array}
57   Записывает в OpType значение PCG::Private::GetOpType(ReadDesc, WriteDesc, Flags)
58   Записывает в bSingleValueToArray значение true
61 Если (ReadDesc.ContainerTypes != WriteDesc.ContainerTypes)
63   Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("MismatchContainer", "[PCGAttributeAccessor::CopyTo] Mismatch between containers {0} vs {1}"), FText::FromString(OriginalReadDesc.GetTypeString()), FText::FromString(WriteDesc.GetTypeString())))
64   Возвращает false
67 Объявляет — const bool bIsSingleValue = ReadDesc.IsSingleValue();
68 Объявляет — const bool bIsArray = ReadDesc.IsArray();
69 Если (OpType == PCG::Private::EPCGAttributeAccessorOperation::Invalid || (!bIsSingleValue && !bIsArray && OpType != PCG::Private::EPCGAttributeAccessorOperation::SameType))
71   Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("ImpossibleConversion", "[PCGAttributeAccessor::CopyTo] Can't convert {0} to {1}"), FText::FromString(OriginalReadDesc.GetTypeString()), FText::FromString(WriteDesc.GetTypeString())))
72   Возвращает false
75 Если (bIsSingleValue)
78   Объявляет — const bool bIsComplexType = ReadDesc.ContainsObject() || ReadDesc.ValueType == EPCGMetadataTypes::Struct || ReadDesc.ValueType == EPCGMetadataTypes::String || ReadDesc.ValueType == EPCGMetadataTypes::SoftObjectPath || ReadDesc.ValueType == EPCGMetadataTypes::SoftClassPath;
82   Если (bIsComplexType && OpType == PCG::Private::EPCGAttributeAccessorOperation::SameType)
84     Объявляет — TArray<const void*> TempValues;
85     Вызывает TempValues.SetNumUninitialized(Count)
87     Объявляет — PCG::Private::FOutValues OutValues{TInPlaceType<PCG::Private::FOutValuesByPtr>{}, TempValues, nullptr, &ReadDesc};
88     Объявляет — PCG::Private::FInValues InValues{TInPlaceType<PCG::Private::FInValuesByPtr>{}, TempValues, &WriteDesc};
91     Если (SupportsGet(OutValues) && DestAccessor.SupportsSet(InValues))
93       Возвращает GetRangeVirtual(MoveTemp(OutValues), Count, InputIndex, SrcKeys) && DestAccessor.SetRangeVirtual(MoveTemp(InValues), Count, OutputIndex, DestKeys, Flags)
99   Объявляет — PCG::FPCGAccessorBuffer ReadBuffer;
100   Вызывает ReadBuffer.SetupAndAllocate(Count, ReadDesc)
101   Если (!ensure(ReadBuffer.Num() == Count))
103     Возвращает false
106   Если (!GetRangeVirtual(PCG::Private::FOutValues{TInPlaceType<PCG::Private::FOutValuesByValue>{}, ReadBuffer.GetOwnedMemoryPtr(), Count, &ReadDesc}, Count, InputIndex, SrcKeys))
108     Возвращает false
112   Объявляет — PCG::FPCGAccessorBuffer WriteBuffer;
113   Объявляет — PCG::FPCGAccessorBuffer* BufferToWrite = &ReadBuffer;
114   Если (OpType != PCG::Private::EPCGAttributeAccessorOperation::SameType)
116     Вызывает WriteBuffer.SetupAndAllocate(Count, WriteDesc)
117     Если (!ensure(WriteBuffer.Num() == Count))
119       Возвращает false
122     Объявляет — PCG::Private::FTransformFunc TransformFunc = PCGAttributeAccessorPrivate::GetTransformFunc(ReadDesc, WriteDesc, OpType);
123     Вызывает check(TransformFunc)
124     Вызывает (*TransformFunc)(WriteBuffer.GetOwnedMemoryPtr(), ReadBuffer.GetOwnedMemoryPtr(), Count)
126     Записывает в BufferToWrite значение &WriteBuffer
129   Вызывает check(BufferToWrite)
130   Возвращает DestAccessor.SetRangeVirtual(PCG::Private::FInValues{TInPlaceType<PCG::Private::FInValuesByValue>{}, BufferToWrite->GetOwnedMemoryPtr(), Count, &WriteDesc}, Count, OutputIndex, DestKeys, Flags)
132 Иначе
132   Если (bIsArray)
134     Вызывает check(WriteDesc.IsArray())
136     Объявляет — TArray<TTuple<const void*, int32>, TInlineAllocator<256>> Temp;
137     Вызывает Temp.SetNumUninitialized(bSingleValueToArray ? 1 : Count)
139     Объявляет — PCG::FPCGAccessorBuffer SingleValuesBuffer{};
141     Объявляет — bool bSuccess = false;
142     Если (bSingleValueToArray)
144       Вызывает ReadDesc.ContainerTypes.Empty()
145       Вызывает SingleValuesBuffer.SetupAndAllocate(Count, ReadDesc)
146       Записывает в bSuccess значение GetRangeVirtual(PCG::Private::FOutValues{TInPlaceType<PCG::Private::FOutValuesByValue>{}, SingleValuesBuffer.GetOwnedMemoryPtr(), Count}, Count, InputIndex, SrcKeys)
147       Записывает в Temp[0] значение MakeTuple(SingleValuesBuffer.GetOwnedMemoryPtr(), Count)
149     Иначе
151       Записывает в bSuccess значение GetRangeVirtual(PCG::Private::FOutValues{TInPlaceType<PCG::Private::FOutValuesAsArray>{}, Temp}, Count, InputIndex, SrcKeys)
154     Если (!bSuccess)
156       Возвращает false
159     Если (OpType == PCG::Private::EPCGAttributeAccessorOperation::SameType)
161       Возвращает DestAccessor.SetRangeVirtual(PCG::Private::FInValues{TInPlaceType<PCG::Private::FInValuesAsArray>{}, Temp}, Temp.Num(), OutputIndex, DestKeys, Flags)
163     Иначе
165       Объявляет — const int32 WriteCount = Temp.Num();
168       Объявляет — TArray<PCG::FPCGAccessorBuffer> Buffers;
169       Вызывает Buffers.SetNum(WriteCount)
171       Объявляет — FPCGMetadataAttributeDesc SingleWriteDesc{};
172       Записывает в SingleWriteDesc.ValueType значение WriteDesc.ValueType
173       Записывает в SingleWriteDesc.ValueTypeObject значение WriteDesc.ValueTypeObject
175       Объявляет — PCG::Private::FTransformFunc TransformFunc = PCGAttributeAccessorPrivate::GetTransformFunc(ReadDesc, WriteDesc, OpType);
176       Вызывает check(TransformFunc)
178       Перебор — for (auto [Buffer, TempValue] : UE::Zip(Buffers, Temp))
180         Объявляет — auto& [DataPtr, ArrayNum] = TempValue;
182         Вызывает Buffer.SetupAndAllocate(ArrayNum, SingleWriteDesc)
184         Вызывает TransformFunc(Buffer.GetOwnedMemoryPtr(), DataPtr, ArrayNum)
185         Записывает в DataPtr значение Buffer.GetOwnedMemoryPtr()
188       Возвращает DestAccessor.SetRangeVirtual(PCG::Private::FInValues{TInPlaceType<PCG::Private::FInValuesAsArray>{}, Temp}, WriteCount, OutputIndex, DestKeys, Flags)
194 Возвращает false
```

<a id="sym-569445"></a>

## IPCGAttributeAccessor::GetRange

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/IPCGAttributeAccessor.cpp, строка 197 · function

```
bool IPCGAttributeAccessor::GetRange(PCG::Private::FOutValues OutValues,const FPCGMetadataAttributeDesc & WriteDesc,int32 Count,int32 Index,const IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags) const
```

AST · строки 197–288

```
199 Объявляет — using namespace PCG::Private;
201 Если (Count <= 0)
204   Возвращает true
207 Объявляет — EPCGAttributeAccessorOperation OpType = PCG::Private::GetOpType(UnderlyingDesc, WriteDesc, Flags);
209 Если (OpType == EPCGAttributeAccessorOperation::Invalid)
211   Возвращает false
214 Если (OpType == EPCGAttributeAccessorOperation::SameType)
216   Возвращает GetRangeVirtual(MoveTemp(OutValues), Count, Index, Keys)
219 Объявляет — PCG::Private::FTransformFunc TransformFunc = PCGAttributeAccessorPrivate::GetTransformFunc(UnderlyingDesc, WriteDesc, OpType);
220 Вызывает check(TransformFunc)
223 Возвращает Visit([this, Count, Index, &Keys, &WriteDesc, OpType, TransformFunc](auto&& OutValue) -> bool { using T = std::decay_t<decltype(OutValue)>; if constexpr (std::is_same_v<T, FOutValuesByValue>) { if (!WriteDesc.IsSingleValue()) { return false; } check(IsPCGType(static_cast<uint16>(UnderlyingDesc.ValueType))); PCG::FPCGAccessorBuffer ReadBuffer; ReadBuffer.SetupAndAllocate(Count, UnderlyingDesc); if (!ensure(ReadBuffer.Num() == Count)) { return false; } if (!GetRangeVirtual(FOutValues{TInPlaceType<FOutValuesByValue>{}, ReadBuffer.GetOwnedMemoryPtr(), Count, &UnderlyingDesc}, Count, Index, Keys)) { return false; } (*TransformFunc)(OutValue.OutValues, ReadBuffer.GetOwnedMemoryPtr(), Count); return true; } else if constexpr (std::is_same_v<T, FOutValuesAsArray>) { // Buffers MUST be present. if (!WriteDesc.IsArray() || OutValue.Buffers.Num() != OutValue.OutValues.Num()) { return false; } if (!GetRangeVirtual(FOutValues{TInPlaceType<FOutValuesAsArray>{}, OutValue.OutValues}, Count, Index, Keys)) { return false; } const FPCGMetadataAttributeDesc SingleWriteDesc = WriteDesc.ConvertToSingleValue(); for (auto [PullValues, Buffer] : UE::Zip(OutValue.OutValues, OutValue.Buffers)) { auto& [DataPtr, ArrayNum] = PullValues; Buffer.SetupAndAllocate(ArrayNum, SingleWriteDesc); check(Buffer.IsOwningMemory() && Buffer.Num() == ArrayNum); (*TransformFunc)(Buffer.GetOwnedMemoryPtr(), DataPtr, ArrayNum); DataPtr = Buffer.GetOwnedMemoryPtr(); } return true; } else if constexpr (std::is_same_v<T, FOutValuesAsSet> || std::is_same_v<T, FOutValuesAsMap> || std::is_same_v<T, FOutValuesByPtr>) { // Not supported return false; } else { static_assert(!std::is_same_v<T, T>, "Missing case in Visit"); return false; } }, MoveTemp(OutValues))
```

<a id="sym-569446"></a>

## IPCGAttributeAccessor::GetRange::__anon6be399320102

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/IPCGAttributeAccessor.cpp, строка 224 · function

```
bool IPCGAttributeAccessor::GetRange::__anon6be399320102(auto&& OutValue)
```

Лямбда AST · строки 224–287

```
223 Захват лямбды — [this, Count, Index, &Keys, &WriteDesc, OpType, TransformFunc]
225 Операция — using T = std::decay_t<decltype(OutValue)>;
226 Если (std::is_same_v<T, FOutValuesByValue>)
228   Если (!WriteDesc.IsSingleValue())
230     Возвращает false
233   Вызывает check(IsPCGType(static_cast<uint16>(UnderlyingDesc.ValueType)))
235   Объявляет — PCG::FPCGAccessorBuffer ReadBuffer;
236   Вызывает ReadBuffer.SetupAndAllocate(Count, UnderlyingDesc)
237   Если (!ensure(ReadBuffer.Num() == Count))
239     Возвращает false
242   Если (!GetRangeVirtual(FOutValues{TInPlaceType<FOutValuesByValue>{}, ReadBuffer.GetOwnedMemoryPtr(), Count, &UnderlyingDesc}, Count, Index, Keys))
244     Возвращает false
247   Вызывает (*TransformFunc)(OutValue.OutValues, ReadBuffer.GetOwnedMemoryPtr(), Count)
248   Возвращает true
250 Иначе
250   Если (std::is_same_v<T, FOutValuesAsArray>)
253     Если (!WriteDesc.IsArray() || OutValue.Buffers.Num() != OutValue.OutValues.Num())
255       Возвращает false
258     Если (!GetRangeVirtual(FOutValues{TInPlaceType<FOutValuesAsArray>{}, OutValue.OutValues}, Count, Index, Keys))
260       Возвращает false
263     Объявляет — const FPCGMetadataAttributeDesc SingleWriteDesc = WriteDesc.ConvertToSingleValue();
265     Перебор — for (auto [PullValues, Buffer] : UE::Zip(OutValue.OutValues, OutValue.Buffers))
267       Объявляет — auto& [DataPtr, ArrayNum] = PullValues;
268       Вызывает Buffer.SetupAndAllocate(ArrayNum, SingleWriteDesc)
269       Вызывает check(Buffer.IsOwningMemory() && Buffer.Num() == ArrayNum)
271       Вызывает (*TransformFunc)(Buffer.GetOwnedMemoryPtr(), DataPtr, ArrayNum)
272       Записывает в DataPtr значение Buffer.GetOwnedMemoryPtr()
275     Возвращает true
277   Иначе
277     Если (std::is_same_v<T, FOutValuesAsSet> || std::is_same_v<T, FOutValuesAsMap> || std::is_same_v<T, FOutValuesByPtr>)
280       Возвращает false
282     Иначе
284       Операция — static_assert(!std::is_same_v<T, T>, "Missing case in Visit");
285       Возвращает false
```

<a id="sym-569447"></a>

## IPCGAttributeAccessor::SetRange

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/IPCGAttributeAccessor.cpp, строка 290 · function

```
bool IPCGAttributeAccessor::SetRange(PCG::Private::FInValues InValues,const FPCGMetadataAttributeDesc & ReadDesc,int32 Count,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags)
```

AST · строки 290–398

```
292 Объявляет — using namespace PCG::Private;
294 Если (Count <= 0)
297   Возвращает true
300 Объявляет — const bool bSupportsConversion = InValues.IsType<FInValuesByValue>() || InValues.IsType<FInValuesAsArray>();
301 Объявляет — EPCGAttributeAccessorOperation OpType = GetOpType(ReadDesc, UnderlyingDesc, Flags);
303 Если (OpType == PCG::Private::EPCGAttributeAccessorOperation::Invalid)
306   Если (!!(Flags & EPCGAttributeAccessorFlags::AllowRangeOfValuesIntoSingleContainer) && Index == 0 && Keys.GetNum() == 1 && ReadDesc.IsSingleValue() && (UnderlyingDesc.IsArray() || UnderlyingDesc.IsSet()) && (InValues.IsType<FInValuesByValue>() || InValues.IsType<FInValuesByPtr>()))
308     Объявляет — FPCGMetadataAttributeDesc ReadDescAsContainer = ReadDesc;
309     Записывает в ReadDescAsContainer.ContainerTypes значение UnderlyingDesc.ContainerTypes
310     Записывает в OpType значение PCG::Private::GetOpType(ReadDescAsContainer, UnderlyingDesc, Flags)
314     Если (OpType != PCG::Private::EPCGAttributeAccessorOperation::Invalid && UnderlyingDesc.IsArray())
316       Объявляет — PCG::FPCGAccessorBuffer ReadBuffer;
317       Объявляет — TTuple<const void*, int32> InValuesAsArray;
319       Если (const FInValuesByPtr* InValuesByPtr = InValues.TryGet<FInValuesByPtr>())
321         Если (!ReadBuffer.CopyFromPointers(InValuesByPtr->InValues, ReadDesc))
323           Возвращает false
326         Записывает в InValuesAsArray значение {ReadBuffer.GetOwnedMemoryPtr(), Count}
328       Иначе
330         Объявляет — const FInValuesByValue& InValuesByValue = InValues.Get<FInValuesByValue>();
331         Записывает в InValuesAsArray значение {InValuesByValue.InValues, InValuesByValue.Count}
334       Возвращает SetRange_Internal( PCG::Private::FInValues{TInPlaceType<PCG::Private::FInValuesAsArray>{}, MakeArrayView(&InValuesAsArray, 1), &ReadDescAsContainer}, ReadDescAsContainer, 1, Index, Keys, Flags, OpType )
345     Иначе
345       Если (OpType == PCG::Private::EPCGAttributeAccessorOperation::SameType && UnderlyingDesc.IsSet())
347         Объявляет — TArray<const void*> SetValues;
349         Если (const FInValuesByPtr* InValuesByPtr = InValues.TryGet<FInValuesByPtr>())
351           Записывает в SetValues значение InValuesByPtr->InValues
353         Иначе
355           Объявляет — const FInValuesByValue& InValuesByValue = InValues.Get<FInValuesByValue>();
356           Вызывает SetValues.Reserve(InValuesByValue.Count)
359           Объявляет — int32 ElementSize = GetElementSize(static_cast<uint16>(ReadDesc.ValueType));
360           Если (ElementSize <= 0)
362             Объявляет — FPCGAttributeProperty AttributeProperty(ReadDesc);
363             Записывает в ElementSize значение AttributeProperty.IsValid() ? AttributeProperty.GetProperty()->Inner->GetElementSize() : -1
366           Если (ElementSize <= 0)
368             Возвращает false
371           Цикл — for (int32 i = 0; i < InValuesByValue.Count; i++)
373             Вызывает SetValues.Add(static_cast<const uint8*>(InValuesByValue.InValues) + i * ElementSize)
377         Возвращает SetRange_Internal( PCG::Private::FInValues{TInPlaceType<PCG::Private::FInValuesAsSet>{}, MakeArrayView(&SetValues, 1), &ReadDescAsContainer}, ReadDescAsContainer, 1, Index, Keys, Flags, OpType )
388     Возвращает false
392 Если (OpType == EPCGAttributeAccessorOperation::Invalid || (!bSupportsConversion && OpType != EPCGAttributeAccessorOperation::SameType))
394   Возвращает false
397 Возвращает SetRange_Internal(MoveTemp(InValues), ReadDesc, Count, Index, Keys, Flags, OpType)
```

<a id="sym-569448"></a>

## IPCGAttributeAccessor::SupportsGet

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/IPCGAttributeAccessor.cpp, строка 400 · function

```
bool IPCGAttributeAccessor::SupportsGet(const PCG::Private::FOutValues & OutValues) const
```

AST · строки 400–437

```
402 Объявляет — using namespace PCG::Private;
404 Если (!UnderlyingDesc.IsValid())
406   Возвращает false
409 Возвращает Visit([this]<typename T>(const T&) -> bool { if constexpr (std::is_same_v<T, FOutValuesByPtr>) { return false; } else if constexpr (std::is_same_v<T, FOutValuesByValue>) { return UnderlyingDesc.IsSingleValue(); } else if constexpr (std::is_same_v<T, FOutValuesAsArray>) { return UnderlyingDesc.IsArray(); } else if constexpr (std::is_same_v<T, FOutValuesAsSet>) { return UnderlyingDesc.IsSet(); } else if constexpr (std::is_same_v<T, FOutValuesAsMap>) { return UnderlyingDesc.IsMap(); } else { static_assert(!std::is_same_v<T, T>, "Missing variant case"); return false; } }, OutValues)
```

<a id="sym-569449"></a>

## IPCGAttributeAccessor::SupportsSet

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/IPCGAttributeAccessor.cpp, строка 439 · function

```
bool IPCGAttributeAccessor::SupportsSet(const PCG::Private::FInValues & InValues) const
```

AST · строки 439–476

```
441 Объявляет — using namespace PCG::Private;
443 Если (!UnderlyingDesc.IsValid())
445   Возвращает false
448 Возвращает Visit([this]<typename T>(const T&) -> bool { if constexpr (std::is_same_v<T, FInValuesByPtr> || std::is_same_v<T, FInValuesSubset>) { return false; } else if constexpr (std::is_same_v<T, FInValuesByValue>) { return UnderlyingDesc.IsSingleValue(); } else if constexpr (std::is_same_v<T, FInValuesAsArray>) { return UnderlyingDesc.IsArray(); } else if constexpr (std::is_same_v<T, FInValuesAsSet>) { return UnderlyingDesc.IsSet(); } else if constexpr (std::is_same_v<T, FInValuesAsMap>) { return UnderlyingDesc.IsMap(); } else { static_assert(!std::is_same_v<T, T>, "Missing variant case"); return false; } }, InValues)
```

<a id="sym-569450"></a>

## IPCGAttributeAccessor::GetRange_Internal

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/IPCGAttributeAccessor.cpp, строка 478 · function

```
bool IPCGAttributeAccessor::GetRange_Internal(PCG::Private::FOutValues OutValues,const FPCGMetadataAttributeDesc & WriteDesc,int32 Count,int32 Index,const IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags,PCG::Private::EPCGAttributeAccessorOperation OpType) const
```

AST · строки 478–515

```
480 Объявляет — using namespace PCG::Private;
482 Выбор ветви — switch (OpType)
484   Ветка EPCGAttributeAccessorOperation::SameType
486     Возвращает GetRangeVirtual(MoveTemp(OutValues), Count, Index, Keys)
488   Ветка EPCGAttributeAccessorOperation::Construct
489   Ветка EPCGAttributeAccessorOperation::Broadcast
491     Вызывает check(OutValues.IsType<FOutValuesByValue>() && IsPCGType(static_cast<uint16>(UnderlyingDesc.ValueType)))
493     Объявляет — PCG::Private::FTransformFunc TransformFunc = PCGAttributeAccessorPrivate::GetTransformFunc(UnderlyingDesc, WriteDesc, OpType);
494     Вызывает check(TransformFunc)
496     Объявляет — PCG::FPCGAccessorBuffer ReadBuffer;
497     Вызывает ReadBuffer.SetupAndAllocate(Count, UnderlyingDesc)
498     Если (!ensure(ReadBuffer.Num() == Count))
500       Возвращает false
503     Если (!GetRangeVirtual(FOutValues{TInPlaceType<FOutValuesByValue>{}, ReadBuffer.GetOwnedMemoryPtr(), Count, &UnderlyingDesc}, Count, Index, Keys))
505       Возвращает false
508     Вызывает (*TransformFunc)(OutValues.Get<FOutValuesByValue>().OutValues, ReadBuffer.GetOwnedMemoryPtr(), Count)
509     Возвращает true
511   Ветка default
512     Вызывает checkNoEntry()
513     Возвращает false
```

<a id="sym-569451"></a>

## IPCGAttributeAccessor::SetRange_Internal

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/IPCGAttributeAccessor.cpp, строка 517 · function

```
bool IPCGAttributeAccessor::SetRange_Internal(PCG::Private::FInValues InValues,const FPCGMetadataAttributeDesc & ReadDesc,int32 Count,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags,PCG::Private::EPCGAttributeAccessorOperation OpType)
```

AST · строки 517–584

```
519 Объявляет — using namespace PCG::Private;
521 Выбор ветви — switch (OpType)
523   Ветка EPCGAttributeAccessorOperation::SameType
525     Возвращает SetRangeVirtual(MoveTemp(InValues), Count, Index, Keys, Flags)
527   Ветка EPCGAttributeAccessorOperation::Construct
528   Ветка EPCGAttributeAccessorOperation::Broadcast
530     Вызывает check((InValues.IsType<FInValuesByValue>() || InValues.IsType<FInValuesAsArray>()) && IsPCGType(static_cast<uint16>(UnderlyingDesc.ValueType)))
532     Если (InValues.IsType<FInValuesByValue>())
534       Объявляет — PCG::FPCGAccessorBuffer WriteBuffer;
535       Вызывает WriteBuffer.SetupAndAllocate(Count, UnderlyingDesc)
536       Если (!ensure(WriteBuffer.Num() == Count))
538         Возвращает false
541       Объявляет — PCG::Private::FTransformFunc TransformFunc = PCGAttributeAccessorPrivate::GetTransformFunc(ReadDesc, UnderlyingDesc, OpType);
542       Вызывает check(TransformFunc)
543       Вызывает (*TransformFunc)(WriteBuffer.GetOwnedMemoryPtr(), InValues.Get<FInValuesByValue>().InValues, Count)
545       Возвращает SetRangeVirtual(PCG::Private::FInValues{TInPlaceType<PCG::Private::FInValuesByValue>{}, WriteBuffer.GetOwnedMemoryPtr(), Count, &UnderlyingDesc}, Count, Index, Keys, Flags)
547     Иначе
549       Объявляет — FPCGMetadataAttributeDesc SingleWriteDesc{};
550       Записывает в SingleWriteDesc.ValueType значение UnderlyingDesc.ValueType
551       Записывает в SingleWriteDesc.ValueTypeObject значение UnderlyingDesc.ValueTypeObject
553       Объявляет — FTransformFunc TransformFunc = PCGAttributeAccessorPrivate::GetTransformFunc(ReadDesc, UnderlyingDesc, OpType);
555       Вызывает check(TransformFunc)
557       Объявляет — FInValuesAsArray& InValuesAsArray = InValues.Get<FInValuesAsArray>();
558       Вызывает check(InValuesAsArray.InValues.Num() == Count)
559       Объявляет — TArray<PCG::FPCGAccessorBuffer> Buffers;
560       Вызывает Buffers.Reserve(Count)
562       Перебор — for (auto& [DataPtr, ArrayNum] : InValuesAsArray.InValues)
564         Если (ArrayNum == 0)
566           Переходит к следующей итерации — continue;
569         Объявляет — PCG::FPCGAccessorBuffer& Buffer = Buffers.Emplace_GetRef();
570         Вызывает Buffer.SetupAndAllocate(ArrayNum, SingleWriteDesc)
571         Вызывает check(Buffer.GetOwnedMemoryPtr() != nullptr)
572         Вызывает TransformFunc(Buffer.GetOwnedMemoryPtr(), DataPtr, ArrayNum)
574         Записывает в DataPtr значение Buffer.GetOwnedMemoryPtr()
577       Возвращает SetRangeVirtual(MoveTemp(InValues), Count, Index, Keys, Flags)
580   Ветка default
581     Вызывает checkNoEntry()
582     Возвращает false
```

<a id="sym-569452"></a>

## PCGAttributeAccessorFactory::CreateDefaultAccessor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorFactory.cpp, строка 16 · function

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeAccessorFactory::CreateDefaultAccessor(UPCGData * InData,const FPCGAttributePropertySelector & InSelector,const bool bQuiet)
```

AST · строки 16–58

```
18 Вызывает check(InData)
19 Объявляет — TUniquePtr<IPCGAttributeAccessor> Accessor;
21 Если (InSelector.GetSelection() == EPCGAttributePropertySelection::ExtraProperty)
23   Записывает в Accessor значение PCGAttributeAccessorHelpers::CreateExtraAccessor(InSelector.GetExtraProperty())
25   Если (!Accessor.IsValid())
27     Если (!bQuiet)
29       Вызывает UE_LOGF(LogPCG, Error, "[FPCGAttributeAccessorFactory::DefaultAccessor] Expected to select an extra property '%ls' but the data doesn't support it or is only constant.", *InSelector.GetName().ToString())
32     Возвращает nullptr
35 Иначе
35   Если (InSelector.GetSelection() == EPCGAttributePropertySelection::Attribute)
37     Объявляет — UPCGMetadata* Metadata = InData->MutableMetadata();
38     Если (!Metadata)
40       Вызывает PCGLog::Metadata::LogInvalidMetadata()
41       Возвращает nullptr
44     Объявляет — const FPCGMetadataDomainID DomainID = InData->GetMetadataDomainIDFromSelector(InSelector);
45     Если (!DomainID.IsValid())
47       Вызывает PCGLog::Metadata::LogInvalidMetadataDomain(InSelector)
48       Возвращает nullptr
51     Объявляет — FPCGMetadataDomain* MetadataDomain = Metadata->GetMetadataDomain(DomainID);
52     Объявляет — FPCGMetadataAttributeBase* Attribute = MetadataDomain ? MetadataDomain->GetMutableAttribute(InSelector.GetAttributeName()) : nullptr;
54     Записывает в Accessor значение PCGAttributeAccessorHelpers::CreateAccessor(Attribute, MetadataDomain, bQuiet)
57 Возвращает Accessor
```

<a id="sym-569453"></a>

## PCGAttributeAccessorFactory::CreateDefaultConstAccessor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorFactory.cpp, строка 60 · function

```
TUniquePtr<const IPCGAttributeAccessor> PCGAttributeAccessorFactory::CreateDefaultConstAccessor(const UPCGData * InData,const FPCGAttributePropertySelector & InSelector,const bool bQuiet)
```

AST · строки 60–117

```
62 Вызывает check(InData)
63 Объявляет — TUniquePtr<const IPCGAttributeAccessor> Accessor;
65 Если (InSelector.GetSelection() == EPCGAttributePropertySelection::ExtraProperty)
67   Если (InSelector.GetExtraProperty() == EPCGExtraProperties::NumElements)
69     Если (InSelector.GetDomainName() != PCGDataConstants::DataDomainName || !InData->IsSupportedMetadataDomainID(PCGMetadataDomainID::Elements))
71       Если (!bQuiet)
73         Вызывает UE_LOGF(LogPCG, Error, "[FPCGAttributeAccessorFactory::DefaultConstAccessor] Num elements is only supported on @Data domain and for data that have elements.")
76       Возвращает nullptr
79     Возвращает MakeUnique<FPCGConstantValueAccessor<int32>>(PCGHelpers::GetNumberOfElements(InData))
82   Записывает в Accessor значение PCGAttributeAccessorHelpers::CreateExtraAccessor(InSelector.GetExtraProperty())
84   Если (!Accessor.IsValid())
86     Если (!bQuiet)
88       Вызывает UE_LOGF(LogPCG, Error, "[FPCGAttributeAccessorFactory::DefaultAccessor] Expected to select an extra property '%ls' but the data doesn't support it.", *InSelector.GetName().ToString())
91     Возвращает nullptr
94 Иначе
94   Если (InSelector.GetSelection() == EPCGAttributePropertySelection::Attribute)
96     Объявляет — const UPCGMetadata* Metadata = InData->ConstMetadata();
97     Если (!Metadata)
99       Вызывает PCGLog::Metadata::LogInvalidMetadata()
100       Возвращает nullptr
103     Объявляет — const FPCGMetadataDomainID DomainID = InData->GetMetadataDomainIDFromSelector(InSelector);
104     Если (!DomainID.IsValid())
106       Вызывает PCGLog::Metadata::LogInvalidMetadataDomain(InSelector)
107       Возвращает nullptr
110     Объявляет — const FPCGMetadataDomain* MetadataDomain = Metadata->GetConstMetadataDomain(DomainID);
111     Объявляет — const FPCGMetadataAttributeBase* Attribute = MetadataDomain ? MetadataDomain->GetConstAttribute(InSelector.GetAttributeName()) : nullptr;
113     Записывает в Accessor значение PCGAttributeAccessorHelpers::CreateConstAccessor(Attribute, MetadataDomain, bQuiet)
116 Возвращает Accessor
```

<a id="sym-569454"></a>

## PCGAttributeAccessorFactory::CreateDefaultAccessorKeys

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorFactory.cpp, строка 119 · function

```
TUniquePtr<IPCGAttributeAccessorKeys> PCGAttributeAccessorFactory::CreateDefaultAccessorKeys(UPCGData * InData,const FPCGAttributePropertySelector & InSelector,const bool bQuiet)
```

AST · строки 119–137

```
121 Объявляет — UPCGMetadata* Metadata = InData->MutableMetadata();
122 Если (!Metadata)
124   Вызывает PCGLog::Metadata::LogInvalidMetadata()
125   Возвращает nullptr
128 Объявляет — const FPCGMetadataDomainID DomainID = InData->GetMetadataDomainIDFromSelector(InSelector);
129 Если (!DomainID.IsValid())
131   Вызывает PCGLog::Metadata::LogInvalidMetadataDomain(InSelector)
132   Возвращает nullptr
135 Объявляет — FPCGMetadataDomain* MetadataDomain = Metadata->GetMetadataDomain(DomainID);
136 Возвращает MetadataDomain ? MakeUnique<FPCGAttributeAccessorKeysEntries>(MetadataDomain) : nullptr
```

<a id="sym-569455"></a>

## PCGAttributeAccessorFactory::CreateDefaultConstAccessorKeys

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorFactory.cpp, строка 139 · function

```
TUniquePtr<const IPCGAttributeAccessorKeys> PCGAttributeAccessorFactory::CreateDefaultConstAccessorKeys(const UPCGData * InData,const FPCGAttributePropertySelector & InSelector,const bool bQuiet)
```

AST · строки 139–171

```
141 Если (InSelector.GetSelection() == EPCGAttributePropertySelection::ExtraProperty && InSelector.GetExtraProperty() == EPCGExtraProperties::NumElements)
143   Если (InSelector.GetDomainName() == PCGDataConstants::DataDomainName && InData->IsSupportedMetadataDomainID(PCGMetadataDomainID::Elements))
146     Возвращает MakeUnique<const FPCGAttributeAccessorKeysEntries>(PCGInvalidEntryKey)
148   Иначе
150     Возвращает nullptr
154 Объявляет — const UPCGMetadata* Metadata = InData->ConstMetadata();
155 Если (!Metadata)
157   Вызывает PCGLog::Metadata::LogInvalidMetadata()
158   Возвращает nullptr
161 Объявляет — const FPCGMetadataDomainID DomainID = InData->GetMetadataDomainIDFromSelector(InSelector);
162 Если (!DomainID.IsValid())
164   Вызывает PCGLog::Metadata::LogInvalidMetadataDomain(InSelector)
165   Возвращает nullptr
168 Объявляет — const FPCGMetadataDomain* MetadataDomain = Metadata->GetConstMetadataDomain(DomainID);
169 Объявляет — const bool bAddDefaultValueIfEmpty = MetadataDomain ? (MetadataDomain->GetDomainID() == PCGMetadataDomainID::Data) : false;
170 Возвращает MetadataDomain ? MakeUnique<const FPCGAttributeAccessorKeysEntries>(MetadataDomain, /*bAddDefaultValueIfEmpty=*/bAddDefaultValueIfEmpty) : nullptr
```

<a id="sym-569456"></a>

## FPCGAttributeAccessorFactory::CallOnMethod

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorFactory.cpp, строка 175 · function

```
decltype(auto) FPCGAttributeAccessorFactory::CallOnMethod(PCGData * InData,Func Callback) const
```

AST · строки 175–203

```
177 Операция — using AccessorType = decltype(Callback(FPCGAttributeAccessorMethods{}));
179 Если (!InData)
181   Возвращает AccessorType()
184 Объявляет — TSubclassOf<UPCGData> CurrentClass = InData->GetClass();
185 Вызывает check(CurrentClass)
188 Цикл с условием — while (*CurrentClass)
190   Если (const FPCGAttributeAccessorMethods* Methods = AccessorMethods.Find(CurrentClass))
192     Объявляет — AccessorType Accessor = Callback(*Methods);
193     Если (Accessor.IsValid())
195       Возвращает Accessor
199   Записывает в CurrentClass значение CurrentClass->GetSuperClass()
202 Возвращает AccessorType()
```

<a id="sym-569457"></a>

## FPCGAttributeAccessorMethods::FillSelectorMenuEntryFromEnum

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorFactory.cpp, строка 206 · function

```
void FPCGAttributeAccessorMethods::FillSelectorMenuEntryFromEnum(const UEnum * EnumType,const TArrayView<const FText> InMenuHierarchy)
```

AST · строки 206–255

```
208 Если (!EnumType)
210   Завершает вызов без значения
213 Объявляет — FPCGAttributeSelectorMenu* CurrentMenu = &AttributeSelectorMenu;
214 Перебор — for (const FText& MenuLabel : InMenuHierarchy)
216   Объявляет — FPCGAttributeSelectorMenu* It = CurrentMenu->SubMenus.FindByPredicate([&MenuLabel](const FPCGAttributeSelectorMenu& Menu) { return Menu.Label.EqualTo(MenuLabel); });
217   Если (!It)
219     Записывает в It значение &CurrentMenu->SubMenus.Emplace_GetRef()
220     Записывает в It->Label значение MenuLabel
223   Вызывает check(It)
224   Записывает в CurrentMenu значение It
227 Вызывает check(CurrentMenu)
229 Объявляет — static const FString EnumMetadataDomain_MetadataFlag = PCGObjectMetadata::EnumMetadataDomain.ToString();
231 Объявляет — const int32 NumEnums = EnumType->ContainsExistingMax() ? EnumType->NumEnums() - 1 : EnumType->NumEnums();
232 Цикл — for (int32 i = 0; i < NumEnums; ++i)
234   Если (EnumType->HasMetaData(TEXT("Hidden"), i))
236     Переходит к следующей итерации — continue;
240   Объявляет — FText EnumName = EnumType->GetDisplayNameTextByIndex(i);
241   Объявляет — FText Tooltip = EnumType->GetToolTipTextByIndex(i);
242   Объявляет — const FString InvariantName = EnumType->GetNameStringByIndex(i);
243   Объявляет — FPCGAttributePropertySelector Selector = FPCGAttributePropertySelector::CreatePropertySelector(*InvariantName);
245   Если (EnumType->HasMetaData(*EnumMetadataDomain_MetadataFlag, i))
247     Объявляет — const FString MetadataDomain = EnumType->GetMetaData(*EnumMetadataDomain_MetadataFlag, i);
248     Вызывает Selector.SetDomainName(*MetadataDomain)
251   Объявляет — const bool bReadOnly = EnumType->HasMetaData(*PCGObjectMetadata::PropertyReadOnly.ToString(), i);
253   Вызывает CurrentMenu->Entries.Emplace(std::move(EnumName), std::move(Tooltip), std::move(Selector), bReadOnly)
```

<a id="sym-569458"></a>

## FPCGAttributeAccessorMethods::FillSelectorMenuEntryFromEnum::__anonb01d17010102

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorFactory.cpp, строка 216 · function

```
FPCGAttributeAccessorMethods::FillSelectorMenuEntryFromEnum::__anonb01d17010102(const FPCGAttributeSelectorMenu& Menu)
```

Лямбда AST · строки 216–216

```
216 Захват лямбды — [&MenuLabel]
216 Возвращает Menu.Label.EqualTo(MenuLabel)
```

<a id="sym-569459"></a>

## FPCGAttributeAccessorFactory::GetMutableInstance

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorFactory.cpp, строка 258 · function

```
FPCGAttributeAccessorFactory & FPCGAttributeAccessorFactory::GetMutableInstance()
```

Возвращает результат FPCGModule::GetMutableAttributeAccessorFactory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 258–261

```
260 Возвращает FPCGModule::GetMutableAttributeAccessorFactory()
```

<a id="sym-569460"></a>

## FPCGAttributeAccessorFactory::GetInstance

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorFactory.cpp, строка 263 · function

```
const FPCGAttributeAccessorFactory & FPCGAttributeAccessorFactory::GetInstance()
```

Возвращает результат FPCGModule::GetConstAttributeAccessorFactory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 263–266

```
265 Возвращает FPCGModule::GetConstAttributeAccessorFactory()
```

<a id="sym-569461"></a>

## FPCGAttributeAccessorFactory::CreateSimpleAccessor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorFactory.cpp, строка 268 · function

```
TUniquePtr<IPCGAttributeAccessor> FPCGAttributeAccessorFactory::CreateSimpleAccessor(UPCGData * InData,const FPCGAttributePropertySelector & InSelector,const bool bQuiet) const
```

AST · строки 268–275

```
271 Возвращает CallOnMethod(InData, [&InData, &InSelector, bQuiet](const FPCGAttributeAccessorMethods& Methods) { return Methods.CreateAccessorFunc ? Methods.CreateAccessorFunc(InData, InSelector, bQuiet) : TUniquePtr<IPCGAttributeAccessor>(); })
```

<a id="sym-569462"></a>

## FPCGAttributeAccessorFactory::CreateSimpleAccessor::__anonb01d17010202

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorFactory.cpp, строка 272 · function

```
FPCGAttributeAccessorFactory::CreateSimpleAccessor::__anonb01d17010202(const FPCGAttributeAccessorMethods& Methods)
```

Лямбда AST · строки 272–274

```
271 Захват лямбды — [&InData, &InSelector, bQuiet]
273 Возвращает Methods.CreateAccessorFunc ? Methods.CreateAccessorFunc(InData, InSelector, bQuiet) : TUniquePtr<IPCGAttributeAccessor>()
```

<a id="sym-569463"></a>

## FPCGAttributeAccessorFactory::CreateSimpleConstAccessor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorFactory.cpp, строка 277 · function

```
TUniquePtr<const IPCGAttributeAccessor> FPCGAttributeAccessorFactory::CreateSimpleConstAccessor(const UPCGData * InData,const FPCGAttributePropertySelector & InSelector,const bool bQuiet) const
```

AST · строки 277–284

```
280 Возвращает CallOnMethod(InData, [&InData, &InSelector, bQuiet](const FPCGAttributeAccessorMethods& Methods) { return Methods.CreateConstAccessorFunc ? Methods.CreateConstAccessorFunc(InData, InSelector, bQuiet) : TUniquePtr<const IPCGAttributeAccessor>(); })
```

<a id="sym-569464"></a>

## FPCGAttributeAccessorFactory::CreateSimpleConstAccessor::__anonb01d17010302

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorFactory.cpp, строка 281 · function

```
FPCGAttributeAccessorFactory::CreateSimpleConstAccessor::__anonb01d17010302(const FPCGAttributeAccessorMethods& Methods)
```

Лямбда AST · строки 281–283

```
280 Захват лямбды — [&InData, &InSelector, bQuiet]
282 Возвращает Methods.CreateConstAccessorFunc ? Methods.CreateConstAccessorFunc(InData, InSelector, bQuiet) : TUniquePtr<const IPCGAttributeAccessor>()
```

<a id="sym-569465"></a>

## FPCGAttributeAccessorFactory::CreateSimpleKeys

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorFactory.cpp, строка 286 · function

```
TUniquePtr<IPCGAttributeAccessorKeys> FPCGAttributeAccessorFactory::CreateSimpleKeys(UPCGData * InData,const FPCGAttributePropertySelector & InSelector,const bool bQuiet) const
```

AST · строки 286–303

```
289 Если (!InData)
291   Если (!bQuiet)
293     Вызывает UE_LOGF(LogPCG, Error, "[FPCGAttributeAccessorFactory::CreateSimpleKeys] Can't create keys with no input data.")
296   Возвращает {}
299 Возвращает CallOnMethod(InData, [&InData, &InSelector, bQuiet](const FPCGAttributeAccessorMethods& Methods) { return Methods.CreateAccessorKeysFunc ? Methods.CreateAccessorKeysFunc(InData, InSelector, bQuiet) : TUniquePtr<IPCGAttributeAccessorKeys>(); })
```

<a id="sym-569466"></a>

## FPCGAttributeAccessorFactory::CreateSimpleKeys::__anonb01d17010402

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorFactory.cpp, строка 300 · function

```
FPCGAttributeAccessorFactory::CreateSimpleKeys::__anonb01d17010402(const FPCGAttributeAccessorMethods& Methods)
```

Лямбда AST · строки 300–302

```
299 Захват лямбды — [&InData, &InSelector, bQuiet]
301 Возвращает Methods.CreateAccessorKeysFunc ? Methods.CreateAccessorKeysFunc(InData, InSelector, bQuiet) : TUniquePtr<IPCGAttributeAccessorKeys>()
```

<a id="sym-569467"></a>

## FPCGAttributeAccessorFactory::CreateSimpleConstKeys

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorFactory.cpp, строка 305 · function

```
TUniquePtr<const IPCGAttributeAccessorKeys> FPCGAttributeAccessorFactory::CreateSimpleConstKeys(const UPCGData * InData,const FPCGAttributePropertySelector & InSelector,const bool bQuiet) const
```

AST · строки 305–322

```
308 Если (!InData)
310   Если (!bQuiet)
312     Вызывает UE_LOGF(LogPCG, Error, "[FPCGAttributeAccessorFactory::CreateSimpleConstKeys] Can't create keys with no input data.")
315   Возвращает {}
318 Возвращает CallOnMethod(InData, [&InData, &InSelector, bQuiet](const FPCGAttributeAccessorMethods& Methods) { return Methods.CreateConstAccessorKeysFunc ? Methods.CreateConstAccessorKeysFunc(InData, InSelector, bQuiet) : TUniquePtr<const IPCGAttributeAccessorKeys>(); })
```

<a id="sym-569468"></a>

## FPCGAttributeAccessorFactory::CreateSimpleConstKeys::__anonb01d17010502

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorFactory.cpp, строка 319 · function

```
FPCGAttributeAccessorFactory::CreateSimpleConstKeys::__anonb01d17010502(const FPCGAttributeAccessorMethods& Methods)
```

Лямбда AST · строки 319–321

```
318 Захват лямбды — [&InData, &InSelector, bQuiet]
320 Возвращает Methods.CreateConstAccessorKeysFunc ? Methods.CreateConstAccessorKeysFunc(InData, InSelector, bQuiet) : TUniquePtr<const IPCGAttributeAccessorKeys>()
```

<a id="sym-569469"></a>

## FPCGAttributeAccessorFactory::ForEachSelectorMenu

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorFactory.cpp, строка 325 · function

```
void FPCGAttributeAccessorFactory::ForEachSelectorMenu(TFunctionRef<void (const FPCGAttributeSelectorMenu &)> Callback) const
```

AST · строки 325–331

```
327 Перебор — for (const auto& [Class, Methods] : AccessorMethods)
329   Вызывает Callback(Methods.AttributeSelectorMenu)
```

<a id="sym-569470"></a>

## FPCGAttributeAccessorFactory::RegisterMethods

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorFactory.cpp, строка 334 · function

```
void FPCGAttributeAccessorFactory::RegisterMethods(TSubclassOf<UPCGData> PCGDataClass,FPCGAttributeAccessorMethods && InAccessorMethods)
```

AST · строки 334–345

```
336 Вызывает check(*PCGDataClass)
338 Если (!ensure(!AccessorMethods.Contains(PCGDataClass)))
340   Вызывает UE_LOGF(LogPCG, Error, "Trying to register %ls accessor methods multiple times, will be ignored.", *PCGDataClass->GetName())
341   Завершает вызов без значения
344 Вызывает AccessorMethods.Add(PCGDataClass, std::move(InAccessorMethods))
```

<a id="sym-569471"></a>

## FPCGAttributeAccessorFactory::UnregisterMethods

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorFactory.cpp, строка 347 · function

```
void FPCGAttributeAccessorFactory::UnregisterMethods(TSubclassOf<UPCGData> PCGDataClass)
```

Передаёт управление AccessorMethods.Remove с аргументами PCGDataClass. Сам вызов записан как отдельная инструкция.

AST · строки 347–350

```
349 Вызывает AccessorMethods.Remove(PCGDataClass)
```

<a id="sym-569472"></a>

## FPCGAttributeAccessorFactory::RegisterDefaultMethods

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorFactory.cpp, строка 352 · function

```
void FPCGAttributeAccessorFactory::RegisterDefaultMethods()
```

AST · строки 352–363

```
354 Объявляет — FPCGAttributeAccessorMethods DefaultMethods { .CreateAccessorFunc = PCGAttributeAccessorFactory::CreateDefaultAccessor, .CreateConstAccessorFunc = PCGAttributeAccessorFactory::CreateDefaultConstAccessor, .CreateAccessorKeysFunc = PCGAttributeAccessorFactory::CreateDefaultAccessorKeys, .CreateConstAccessorKeysFunc = PCGAttributeAccessorFactory::CreateDefaultConstAccessorKeys, };
362 Вызывает RegisterMethods<UPCGData>(std::move(DefaultMethods))
```

<a id="sym-569473"></a>

## FPCGAttributeAccessorFactory::UnregisterDefaultMethods

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorFactory.cpp, строка 365 · function

```
void FPCGAttributeAccessorFactory::UnregisterDefaultMethods()
```

AST · строки 365–368

```
367 Вызывает UnregisterMethods<UPCGData>()
```

<a id="sym-569474"></a>

## PCGAttributeAccessorHelpers::CreateChainAccessor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 26 · function

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreateChainAccessor(TUniquePtr<IPCGAttributeAccessor> InAccessor,FName Name,bool & bOutSuccess)
```

AST · строки 26–68

```
28 Если (!InAccessor.IsValid())
30   Записывает в bOutSuccess значение false
31   Возвращает TUniquePtr<IPCGAttributeAccessor>()
34 Записывает в bOutSuccess значение true
36 Объявляет — auto Chain = [&Accessor = InAccessor, Name, &bOutSuccess](auto Dummy) -> TUniquePtr<IPCGAttributeAccessor> { using AccessorType = decltype(Dummy); if constexpr (PCG::Private::IsOfTypes<AccessorType, FVector2D, FVector, FVector4>()) { return PCGAttributeExtractor::CreateVectorExtractor<AccessorType>(MoveTemp(Accessor), Name, bOutSuccess); } else if constexpr (PCG::Private::IsOfTypes<AccessorType, FTransform>()) { return PCGAttributeExtractor::CreateTransformExtractor(MoveTemp(Accessor), Name, bOutSuccess); } else if constexpr (PCG::Private::IsOfTypes<AccessorType, FQuat>()) { return PCGAttributeExtractor::CreateQuatExtractor(MoveTemp(Accessor), Name, bOutSuccess); } else if constexpr (PCG::Private::IsOfTypes<AccessorType, FRotator>()) { return PCGAttributeExtractor::CreateRotatorExtractor(MoveTemp(Accessor), Name, bOutSuccess); } else if constexpr (PCG::Private::IsOfTypes<AccessorType, FString, FName, FSoftObjectPath, FSoftClassPath>()) { return PCGAttributeExtractor::CreateStringExtractor<AccessorType>(MoveTemp(Accessor), Name, bOutSuccess); } else { bOutSuccess = false; return std::move(Accessor); } };
67 Возвращает PCGMetadataAttribute::CallbackWithRightType(InAccessor->GetUnderlyingType(), Chain)
```

<a id="sym-569475"></a>

## PCGAttributeAccessorHelpers::CreateChainAccessor::__anon302678fc0102

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 37 · function

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreateChainAccessor::__anon302678fc0102(auto Dummy)
```

Лямбда AST · строки 37–65

```
36 Захват лямбды — [&Accessor = InAccessor, Name, &bOutSuccess]
38 Операция — using AccessorType = decltype(Dummy);
40 Если (PCG::Private::IsOfTypes<AccessorType, FVector2D, FVector, FVector4>())
42   Возвращает PCGAttributeExtractor::CreateVectorExtractor<AccessorType>(MoveTemp(Accessor), Name, bOutSuccess)
44 Иначе
44   Если (PCG::Private::IsOfTypes<AccessorType, FTransform>())
46     Возвращает PCGAttributeExtractor::CreateTransformExtractor(MoveTemp(Accessor), Name, bOutSuccess)
48   Иначе
48     Если (PCG::Private::IsOfTypes<AccessorType, FQuat>())
50       Возвращает PCGAttributeExtractor::CreateQuatExtractor(MoveTemp(Accessor), Name, bOutSuccess)
52     Иначе
52       Если (PCG::Private::IsOfTypes<AccessorType, FRotator>())
54         Возвращает PCGAttributeExtractor::CreateRotatorExtractor(MoveTemp(Accessor), Name, bOutSuccess)
56       Иначе
56         Если (PCG::Private::IsOfTypes<AccessorType, FString, FName, FSoftObjectPath, FSoftClassPath>())
58           Возвращает PCGAttributeExtractor::CreateStringExtractor<AccessorType>(MoveTemp(Accessor), Name, bOutSuccess)
60         Иначе
62           Записывает в bOutSuccess значение false
63           Возвращает std::move(Accessor)
```

<a id="sym-569476"></a>

## PCGAttributeAccessorHelpers::CreateChainAccessor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 70 · function

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreateChainAccessor(TUniquePtr<IPCGAttributeAccessor> InAccessor,const FPCGAttributePropertySelector & InSelector,bool & bOutSuccess,bool bQuiet)
```

AST · строки 70–94

```
72 Если (!InAccessor.IsValid())
74   Записывает в bOutSuccess значение false
75   Возвращает {}
78 Записывает в bOutSuccess значение true
79 Перебор — for (const FString& ExtraName : InSelector.GetExtraNames())
81   Записывает в InAccessor значение CreateChainAccessor(std::move(InAccessor), FName(ExtraName), bOutSuccess)
82   Если (!bOutSuccess)
84     Если (!bQuiet)
86       Вызывает UE_LOGF(LogPCG, Error, "[PCGAttributeAccessorHelpers::CreateChainAccessor] Extra selectors don't match existing properties.")
89     Возвращает {}
93 Возвращает InAccessor
```

<a id="sym-569477"></a>

## PCGAttributeAccessorHelpers::GetPropertyChain

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 96 · function

```
bool PCGAttributeAccessorHelpers::GetPropertyChain(const TArray<FName> & InPropertyNames,const UStruct * InStruct,TArray<const FProperty * > & OutProperties)
```

AST · строки 96–145

```
98 Вызывает check(InStruct)
100 Объявляет — const UStruct* CurrentStruct = InStruct;
101 Вызывает OutProperties.Reserve(InPropertyNames.Num())
103 Цикл — for (int32 i = 0; i < InPropertyNames.Num(); ++i)
105   Объявляет — const FProperty* Property = nullptr;
106   Объявляет — const FName PropertyName = InPropertyNames[i];
108   Записывает в Property значение PCGPropertyHelpers::FindPropertyByName(CurrentStruct, PropertyName)
110   Если (!Property)
112     Вызывает UE_LOGF(LogPCG, Error, "Property '%ls' does not exist in %ls.", *PropertyName.ToString(), *CurrentStruct->GetName())
113     Возвращает false
116   Вызывает OutProperties.Add(Property)
119   Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
121     Записывает в Property значение ArrayProperty->Inner
122     Вызывает OutProperties.Add(Property)
126   Если (i < InPropertyNames.Num() - 1)
128     Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
130       Записывает в CurrentStruct значение StructProperty->Struct
132     Иначе
132       Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
134         Записывает в CurrentStruct значение ObjectProperty->PropertyClass
136       Иначе
138         Вызывает UE_LOGF(LogPCG, Error, "Property '%ls' does exist in % ls, but is not extractable.", *PropertyName.ToString(), *CurrentStruct->GetName())
139         Возвращает false
144 Возвращает true
```

<a id="sym-569478"></a>

## PCGAttributeAccessorHelpers::CreatePropertyAccessor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 148 · function

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreatePropertyAccessor(const FProperty * InProperty,bool bUseGenericAccessor)
```

AST · строки 148–169

```
150 Если (bUseGenericAccessor)
152   Если (FPCGMetadataAttributeDesc::CreateFromProperty(InProperty).IsValid())
154     Возвращает MakeUnique<FPCGPropertyGenericAccessor>(InProperty)
156   Иначе
158     Возвращает nullptr
161 Иначе
163   Возвращает PCGAttributeAccessorHelpers::Internal::DispatchPropertyTypes(InProperty, [](auto SignatureDummy, const auto* TypedProperty) -> TUniquePtr<IPCGAttributeAccessor> { using TypedAccessor = typename decltype(SignatureDummy)::Type; return MakeUnique<TypedAccessor>(TypedProperty); })
```

<a id="sym-569479"></a>

## PCGAttributeAccessorHelpers::CreatePropertyAccessor::__anon302678fc0202

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 164 · function

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreatePropertyAccessor::__anon302678fc0202(auto SignatureDummy, const auto* TypedProperty)
```

Лямбда AST · строки 164–167

```
163 Захват лямбды — []
165 Операция — using TypedAccessor = typename decltype(SignatureDummy)::Type;
166 Возвращает MakeUnique<TypedAccessor>(TypedProperty)
```

<a id="sym-569480"></a>

## PCGAttributeAccessorHelpers::CreatePropertyAccessor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 171 · function

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreatePropertyAccessor(const FName InPropertyName,const UStruct * InStruct,bool bUseGenericAccessor)
```

AST · строки 171–192

```
173 Если (bUseGenericAccessor)
175   Если (const FProperty* Property = PCGPropertyHelpers::FindPropertyByName(InStruct, InPropertyName); Property && FPCGMetadataAttributeDesc::CreateFromProperty(Property).IsValid())
177     Возвращает MakeUnique<FPCGPropertyGenericAccessor>(Property)
179   Иначе
181     Возвращает nullptr
184 Иначе
186   Возвращает PCGAttributeAccessorHelpers::Internal::DispatchPropertyTypes(InPropertyName, InStruct, [](auto SignatureDummy, const auto* TypedProperty) -> TUniquePtr<IPCGAttributeAccessor> { using TypedAccessor = typename decltype(SignatureDummy)::Type; return MakeUnique<TypedAccessor>(TypedProperty); })
```

<a id="sym-569481"></a>

## PCGAttributeAccessorHelpers::CreatePropertyAccessor::__anon302678fc0302

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 187 · function

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreatePropertyAccessor::__anon302678fc0302(auto SignatureDummy, const auto* TypedProperty)
```

Лямбда AST · строки 187–190

```
186 Захват лямбды — []
188 Операция — using TypedAccessor = typename decltype(SignatureDummy)::Type;
189 Возвращает MakeUnique<TypedAccessor>(TypedProperty)
```

<a id="sym-569482"></a>

## PCGAttributeAccessorHelpers::CreatePropertyChainAccessor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 194 · function

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreatePropertyChainAccessor(TArray<const FProperty * > && InProperties,bool bUseGenericAccessor)
```

AST · строки 194–219

```
196 Если (InProperties.IsEmpty())
198   Возвращает TUniquePtr<IPCGAttributeAccessor>{}
200 Если (bUseGenericAccessor)
202   Если (FPCGMetadataAttributeDesc::CreateFromProperty(InProperties.Last()).IsValid())
204     Возвращает MakeUnique<FPCGPropertyGenericAccessor>(InProperties.Last(), MoveTemp(InProperties))
206   Иначе
208     Возвращает nullptr
211 Иначе
213   Возвращает PCGAttributeAccessorHelpers::Internal::DispatchPropertyTypes(InProperties.Last(), [&InProperties](auto SignatureDummy, const auto* TypedProperty) -> TUniquePtr<IPCGAttributeAccessor> { using TypedAccessor = typename decltype(SignatureDummy)::Type; return MakeUnique<TypedAccessor>(TypedProperty, MoveTemp(InProperties)); })
```

<a id="sym-569483"></a>

## PCGAttributeAccessorHelpers::CreatePropertyChainAccessor::__anon302678fc0402

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 214 · function

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreatePropertyChainAccessor::__anon302678fc0402(auto SignatureDummy, const auto* TypedProperty)
```

Лямбда AST · строки 214–217

```
213 Захват лямбды — [&InProperties]
215 Операция — using TypedAccessor = typename decltype(SignatureDummy)::Type;
216 Возвращает MakeUnique<TypedAccessor>(TypedProperty, MoveTemp(InProperties))
```

<a id="sym-569484"></a>

## PCGAttributeAccessorHelpers::CreatePropertyChainAccessor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 221 · function

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreatePropertyChainAccessor(const TArray<FName> & InPropertyNames,const UStruct * InStruct,bool bUseGenericAccessor)
```

AST · строки 221–232

```
223 Объявляет — TArray<const FProperty*> PropertyChain;
224 Если (!PCGAttributeAccessorHelpers::GetPropertyChain(InPropertyNames, InStruct, PropertyChain))
226   Возвращает TUniquePtr<IPCGAttributeAccessor>{}
228 Иначе
230   Возвращает PCGAttributeAccessorHelpers::CreatePropertyChainAccessor(std::move(PropertyChain), bUseGenericAccessor)
```

<a id="sym-569485"></a>

## PCGAttributeAccessorHelpers::IsPropertyAccessorSupported

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 234 · function

```
bool PCGAttributeAccessorHelpers::IsPropertyAccessorSupported(const FProperty * InProperty,bool bUseGenericAccessor)
```

AST · строки 234–247

```
236 Если (bUseGenericAccessor)
238   Возвращает FPCGMetadataAttributeDesc::CreateFromProperty(InProperty).IsValid()
240 Иначе
242   Возвращает PCGAttributeAccessorHelpers::Internal::DispatchPropertyTypes(InProperty, [](auto, const auto*) -> bool { return true; })
```

<a id="sym-569486"></a>

## PCGAttributeAccessorHelpers::IsPropertyAccessorSupported::__anon302678fc0502

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 243 · function

```
bool PCGAttributeAccessorHelpers::IsPropertyAccessorSupported::__anon302678fc0502(auto, const auto*)
```

Лямбда AST · строки 243–245

```
242 Захват лямбды — []
244 Возвращает true
```

<a id="sym-569487"></a>

## PCGAttributeAccessorHelpers::IsPropertyAccessorSupported

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 249 · function

```
bool PCGAttributeAccessorHelpers::IsPropertyAccessorSupported(const FName InPropertyName,const UStruct * InStruct,bool bUseGenericAccessor)
```

AST · строки 249–269

```
251 Если (bUseGenericAccessor)
253   Если (const FProperty* Property = PCGPropertyHelpers::FindPropertyByName(InStruct, InPropertyName))
255     Возвращает FPCGMetadataAttributeDesc::CreateFromProperty(Property).IsValid()
257   Иначе
259     Возвращает false
262 Иначе
264   Возвращает PCGAttributeAccessorHelpers::Internal::DispatchPropertyTypes(InPropertyName, InStruct, [](auto, const auto*) -> bool { return true; })
```

<a id="sym-569488"></a>

## PCGAttributeAccessorHelpers::IsPropertyAccessorSupported::__anon302678fc0602

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 265 · function

```
bool PCGAttributeAccessorHelpers::IsPropertyAccessorSupported::__anon302678fc0602(auto, const auto*)
```

Лямбда AST · строки 265–267

```
264 Захват лямбды — []
266 Возвращает true
```

<a id="sym-569489"></a>

## PCGAttributeAccessorHelpers::IsPropertyAccessorChainSupported

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 271 · function

```
bool PCGAttributeAccessorHelpers::IsPropertyAccessorChainSupported(const TArray<FName> & InPropertyNames,const UStruct * InStruct,bool bUseGenericAccessor)
```

AST · строки 271–277

```
273 Объявляет — TArray<const FProperty*> PropertyChain;
274 Возвращает PCGAttributeAccessorHelpers::GetPropertyChain(InPropertyNames, InStruct, PropertyChain) && !PropertyChain.IsEmpty() && PCGAttributeAccessorHelpers::IsPropertyAccessorSupported(PropertyChain.Last(), bUseGenericAccessor)
```

<a id="sym-569490"></a>

## PCGAttributeAccessorHelpers::GetMetadataTypeForProperty

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 279 · function

```
EPCGMetadataTypes PCGAttributeAccessorHelpers::GetMetadataTypeForProperty(const FProperty * InProperty,bool bUseGenericAccessor)
```

AST · строки 279–297

```
281 Если (bUseGenericAccessor)
283   Возвращает FPCGMetadataAttributeDesc::CreateFromProperty(InProperty).ValueType
285 Иначе
287   Объявляет — bool bFound = false;
288   Объявляет — const EPCGMetadataTypes Result = PCGAttributeAccessorHelpers::Internal::DispatchPropertyTypes(InProperty, [&bFound, InProperty](auto SignatureDummy, const auto* TypedProperty) -> EPCGMetadataTypes { bFound = true; using TypedAccessor = decltype(SignatureDummy)::Type; return static_cast<EPCGMetadataTypes>(PCG::Private::MetadataTypes<typename TypedAccessor::Type>::Id); });
295   Возвращает bFound ? Result : EPCGMetadataTypes::Unknown
```

<a id="sym-569491"></a>

## PCGAttributeAccessorHelpers::GetMetadataTypeForProperty::__anon302678fc0702

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 289 · function

```
EPCGMetadataTypes PCGAttributeAccessorHelpers::GetMetadataTypeForProperty::__anon302678fc0702(auto SignatureDummy, const auto* TypedProperty)
```

Лямбда AST · строки 289–293

```
288 Захват лямбды — [&bFound, InProperty]
290 Записывает в bFound значение true
291 Операция — using TypedAccessor = decltype(SignatureDummy)::Type;
292 Возвращает static_cast<EPCGMetadataTypes>(PCG::Private::MetadataTypes<typename TypedAccessor::Type>::Id)
```

<a id="sym-569492"></a>

## PCGAttributeAccessorHelpers::CreateExtraAccessor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 299 · function

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreateExtraAccessor(EPCGExtraProperties InExtraProperties)
```

AST · строки 299–308

```
301 Выбор ветви — switch (InExtraProperties)
303   Ветка EPCGExtraProperties::Index
304     Возвращает MakeUnique<FPCGIndexAccessor>()
305   Ветка default
306     Возвращает TUniquePtr<IPCGAttributeAccessor>()
```

<a id="sym-569493"></a>

## PCGAttributeAccessorHelpers::CreateConstAccessorForOverrideParamWithResult

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 310 · function

```
TUniquePtr<const IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreateConstAccessorForOverrideParamWithResult(const FPCGDataCollection & InInputData,const FPCGSettingsOverridableParam & InParam,AccessorParamResult * OutResult)
```

AST · строки 310–384

```
312 Объявляет — bool bFromGlobalParamsPin = false;
313 Объявляет — TArray<FPCGTaggedData> InputParamData = InInputData.GetParamsByPin(InParam.Label);
314 Если (InputParamData.IsEmpty())
317   Записывает в bFromGlobalParamsPin значение true
318   Записывает в InputParamData значение InInputData.GetParamsByPin(PCGPinConstants::DefaultParamsLabel)
321 Если (OutResult)
323   Записывает в OutResult->bHasMultipleAttributeSetsOnOverridePin значение InputParamData.Num() > 1
326 Объявляет — const UPCGParamData* ParamData = !InputParamData.IsEmpty() ? Cast<UPCGParamData>(InputParamData[0].Data) : nullptr;
328 Если (OutResult && ParamData && !bFromGlobalParamsPin)
330   Записывает в OutResult->bPinConnected значение true
333 Если (ParamData && ParamData->Metadata && ParamData->Metadata->GetAttributeCount() > 0)
336   Объявляет — const FName AttributeName = (ParamData->Metadata->GetAttributeCount() == 1 && !bFromGlobalParamsPin) ? ParamData->Metadata->GetLatestAttributeNameOrNone() : (!InParam.bHasNameClash ? InParam.PropertiesNames.Last() : FName(InParam.GetPropertyPath()));
340   Если (OutResult)
342     Записывает в OutResult->AttributeName значение AttributeName
345   Объявляет — FPCGAttributePropertyInputSelector InputSelector{};
346   Вызывает InputSelector.SetAttributeName(AttributeName)
347   Объявляет — TUniquePtr<const IPCGAttributeAccessor> Result = PCGAttributeAccessorHelpers::CreateConstAccessor(ParamData, InputSelector);
349   Если (!Result)
352     Перебор — for (const FName& Alias : InParam.GenerateAllPossibleAliases())
354       Вызывает InputSelector.SetAttributeName(Alias)
355       Записывает в Result значение PCGAttributeAccessorHelpers::CreateConstAccessor(ParamData, InputSelector)
356       Если (Result)
358         Если (OutResult)
360           Записывает в OutResult->bUsedAliases значение true
361           Записывает в OutResult->AliasUsed значение Alias
364         Выходит из ближайшего цикла или switch — break;
369   Если (Result && OutResult && ParamData && ParamData->Metadata)
371     Записывает в OutResult->bHasMultipleDataInAttributeSet значение ParamData->Metadata->GetLocalItemCount() > 1
372     Записывает в OutResult->bHasNoEntry значение ParamData->Metadata->GetLocalItemCount() == 0
374     Если (InParam.NumContainers > 0)
376       Записывает в OutResult->Keys значение PCGAttributeAccessorHelpers::CreateConstKeys(ParamData, InputSelector)
380   Возвращает Result
383 Возвращает TUniquePtr<const IPCGAttributeAccessor>{}
```

<a id="sym-569494"></a>

## PCGAttributeAccessorHelpers::CreateConstAccessor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 386 · function

```
TUniquePtr<const IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreateConstAccessor(const UPCGData * InData,const FPCGAttributePropertySelector & InSelector,bool bQuiet)
```

AST · строки 386–414

```
388 Объявляет — TUniquePtr<IPCGAttributeAccessor> Accessor;
390 Если (InData)
393   Вызывает Accessor.Reset(const_cast<IPCGAttributeAccessor*>(FPCGAttributeAccessorFactory::GetInstance().CreateSimpleConstAccessor(InData, InSelector, bQuiet).Release()))
395 Иначе
398   Если (InSelector.GetSelection() == EPCGAttributePropertySelection::ExtraProperty)
400     Записывает в Accessor значение CreateExtraAccessor(InSelector.GetExtraProperty())
402   Иначе
404     Записывает в Accessor значение UPCGPointData::CreateStaticAccessor(InSelector, bQuiet)
408 Если (!Accessor.IsValid())
410   Возвращает {}
413 Возвращает CreateChainAccessor(std::move(Accessor), InSelector, bQuiet)
```

<a id="sym-569495"></a>

## PCGAttributeAccessorHelpers::CreateConstAccessor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 416 · function

```
TUniquePtr<const IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreateConstAccessor(const FPCGMetadataAttributeBase * InAttribute,const UPCGMetadata * InMetadata,bool bQuiet)
```

AST · строки 416–426

```
418 Если (!InMetadata || !InAttribute)
420   Возвращает {}
422 Иначе
424   Возвращает CreateConstAccessor(InAttribute, InMetadata->GetConstDefaultMetadataDomain(), bQuiet)
```

<a id="sym-569496"></a>

## PCGAttributeAccessorHelpers::CreateConstAccessor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 428 · function

```
TUniquePtr<const IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreateConstAccessor(const FPCGMetadataAttributeBase * InAttribute,const FPCGMetadataDomain * InMetadata,bool bQuiet)
```

AST · строки 428–438

```
430 Если (!InMetadata || !InAttribute)
432   Возвращает {}
434 Иначе
436   Возвращает MakeUnique<const FPCGAttributeGenericAccessor>(InAttribute, InMetadata)
```

<a id="sym-569497"></a>

## PCGAttributeAccessorHelpers::CreateAccessor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 440 · function

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreateAccessor(UPCGData * InData,const FPCGAttributePropertySelector & InSelector,bool bQuiet)
```

AST · строки 440–486

```
442 Объявляет — TUniquePtr<IPCGAttributeAccessor> Accessor;
444 Если (InData)
447   Записывает в Accessor значение FPCGAttributeAccessorFactory::GetInstance().CreateSimpleAccessor(InData, InSelector, bQuiet)
449 Иначе
452   Если (InSelector.GetSelection() == EPCGAttributePropertySelection::ExtraProperty)
454     Записывает в Accessor значение CreateExtraAccessor(InSelector.GetExtraProperty())
456   Иначе
458     Записывает в Accessor значение UPCGPointData::CreateStaticAccessor(InSelector, bQuiet)
462 Если (!Accessor.IsValid())
464   Возвращает {}
467 Записывает в Accessor значение CreateChainAccessor(std::move(Accessor), InSelector, bQuiet)
469 Если (Accessor && Accessor->IsReadOnly())
471   Если (!bQuiet)
473     Вызывает UE_LOGF(LogPCG, Error, "[PCGAttributeAccessorHelpers::CreateAccessor] Attribute can not be written into, since it is read-only.")
476   Возвращает {}
480 Если (InData)
482   Вызывает InData->SetLastSelector(InSelector)
485 Возвращает Accessor
```

<a id="sym-569498"></a>

## PCGAttributeAccessorHelpers::CreateAccessor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 488 · function

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreateAccessor(FPCGMetadataAttributeBase * InAttribute,UPCGMetadata * InMetadata,bool bQuiet)
```

AST · строки 488–498

```
490 Если (!InMetadata || !InAttribute)
492   Возвращает {}
494 Иначе
496   Возвращает CreateAccessor(InAttribute, InMetadata->GetDefaultMetadataDomain())
```

<a id="sym-569499"></a>

## PCGAttributeAccessorHelpers::CreateAccessor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 500 · function

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreateAccessor(FPCGMetadataAttributeBase * InAttribute,FPCGMetadataDomain * InMetadata,bool bQuiet)
```

AST · строки 500–510

```
502 Если (!InMetadata || !InAttribute)
504   Возвращает {}
506 Иначе
508   Возвращает MakeUnique<FPCGAttributeGenericAccessor>(InAttribute, InMetadata)
```

<a id="sym-569500"></a>

## PCGAttributeAccessorHelpers::CreateAccessorWithAttributeCreation

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 512 · function

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreateAccessorWithAttributeCreation(UPCGData * InData,const FPCGAttributePropertySelector & InSelector,const IPCGAttributeAccessor * InMatchingAccessor,EPCGAttributeAccessorFlags InTypeMatching,bool bQuiet)
```

AST · строки 512–524

```
514 Объявляет — FPCGCreateAccessorWithAttributeCreationParams Params = { .InData = InData, .InSelector = &InSelector, .InMatchingAccessor = InMatchingAccessor, .InTypeMatching = InTypeMatching, .bQuiet = bQuiet };
523 Возвращает CreateAccessorWithAttributeCreation(Params)
```

<a id="sym-569501"></a>

## PCGAttributeAccessorHelpers::CreateAccessorWithAttributeCreation

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 526 · function

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeAccessorHelpers::CreateAccessorWithAttributeCreation(const FPCGCreateAccessorWithAttributeCreationParams & InParams)
```

AST · строки 526–614

```
528 Если (!InParams.InData || !InParams.InSelector)
530   Возвращает nullptr
533 Объявляет — TUniquePtr<IPCGAttributeAccessor> Result = CreateAccessor(InParams.InData, *InParams.InSelector, InParams.bQuiet);
535 Если (!InParams.InSelector->IsBasicAttribute())
537   Возвращает Result
540 Объявляет — bool bValid = !!Result;
541 Объявляет — FPCGMetadataAttributeDesc MatchingDesc{};
542 Если (InParams.InMatchingAccessor)
544   Записывает в MatchingDesc значение InParams.InMatchingAccessor->GetUnderlyingDesc()
546 Иначе
548   Записывает в MatchingDesc значение InParams.InExpectedDesc
552 Если (!MatchingDesc.IsValid())
554   Возвращает Result
558 Вызывает MatchingDesc.ConvertObjectsToSoftPath()
560 Если (bValid && !!(InParams.InTypeMatching & EPCGAttributeAccessorFlags::StrictType))
562   Обновляет bValid операцией &= с MatchingDesc.IsSameType(Result->GetUnderlyingDesc())
565 Если (bValid && !!(InParams.InTypeMatching & EPCGAttributeAccessorFlags::AllowBroadcast))
567   Обновляет bValid операцией &= с PCG::Private::IsBroadcastable(MatchingDesc, Result->GetUnderlyingDesc())
570 Если (bValid && !!(InParams.InTypeMatching & EPCGAttributeAccessorFlags::AllowConstructible))
572   Обновляет bValid операцией &= с PCG::Private::IsConstructible(MatchingDesc, Result->GetUnderlyingDesc())
575 Если (!bValid)
577   Вызывает Result.Reset()
582   Объявляет — UPCGMetadata* Metadata = InParams.InData->MutableMetadata();
583   Объявляет — const FPCGMetadataDomainID DomainID = InParams.InData->GetMetadataDomainIDFromSelector(*InParams.InSelector);
584   Объявляет — FPCGMetadataDomain* MetadataDomain = Metadata ? Metadata->GetMetadataDomain(DomainID) : nullptr;
585   Если (!MetadataDomain)
587     Возвращает Result
590   Объявляет — const FName AttributeName = InParams.InSelector->GetName();
591   Если (MetadataDomain->HasAttribute(AttributeName))
593     Вызывает MetadataDomain->DeleteAttribute(AttributeName)
596   Записывает в MatchingDesc.Name значение AttributeName
598   Объявляет — FPCGMetadataAttributeBase* Attribute = MetadataDomain->CreateAttribute(MatchingDesc, /*bAllowInterpolation=*/true, /*bOverrideParent=*/false);
599   Если (!Attribute)
601     Возвращает nullptr
604   Записывает в Result значение MakeUnique<FPCGAttributeGenericAccessor>(Attribute, MetadataDomain)
606   Если (InParams.InMatchingAccessor)
608     Объявляет — FPCGAttributeAccessorKeysEntries InvalidKey(PCGInvalidEntryKey);
609     Вызывает InParams.InMatchingAccessor->CopyTo(InParams.InMatchingKeysForDefaultValue ? *InParams.InMatchingKeysForDefaultValue : InvalidKey, *Result, InvalidKey, /*Index=*/0, /*Count=*/1, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible | EPCGAttributeAccessorFlags::AllowSetDefaultValue)
613 Возвращает Result
```

<a id="sym-569502"></a>

## PCGAttributeAccessorHelpers::CreateConstKeys

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 616 · function

```
TUniquePtr<const IPCGAttributeAccessorKeys> PCGAttributeAccessorHelpers::CreateConstKeys(const UPCGData * InData,const FPCGAttributePropertySelector & InSelector)
```

AST · строки 616–619

```
618 Возвращает FPCGAttributeAccessorFactory::GetInstance().CreateSimpleConstKeys(InData, InSelector, /*bQuiet=*/ false)
```

<a id="sym-569503"></a>

## PCGAttributeAccessorHelpers::CreateKeys

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 621 · function

```
TUniquePtr<IPCGAttributeAccessorKeys> PCGAttributeAccessorHelpers::CreateKeys(UPCGData * InData,const FPCGAttributePropertySelector & InSelector)
```

AST · строки 621–624

```
623 Возвращает FPCGAttributeAccessorFactory::GetInstance().CreateSimpleKeys(InData, InSelector, /*bQuiet=*/ false)
```

<a id="sym-569504"></a>

## PCGAttributeAccessorHelpers::CreateConstKeys

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 626 · function

```
TUniquePtr<const IPCGAttributeAccessorKeys> PCGAttributeAccessorHelpers::CreateConstKeys(const FPCGMetadataAttributeBase * InAttribute)
```

AST · строки 626–639

```
628 Объявляет — const UPCGData* Data = InAttribute && InAttribute->GetMetadata() ? Cast<const UPCGData>(InAttribute->GetMetadata()->GetOuter()) : nullptr;
630 Если (!Data || !InAttribute->GetMetadataDomain())
632   Возвращает nullptr
635 Объявляет — FPCGAttributePropertySelector Selector = FPCGAttributePropertySelector::CreateAttributeSelector(InAttribute->Name);
636 Вызывает Data->SetDomainFromDomainID(InAttribute->GetMetadataDomain()->GetDomainID(), Selector)
638 Возвращает PCGAttributeAccessorHelpers::CreateConstKeys(Data, Selector)
```

<a id="sym-569505"></a>

## PCGAttributeAccessorHelpers::CreateKeys

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorHelpers.cpp, строка 641 · function

```
TUniquePtr<IPCGAttributeAccessorKeys> PCGAttributeAccessorHelpers::CreateKeys(FPCGMetadataAttributeBase * InAttribute)
```

AST · строки 641–654

```
643 Объявляет — UPCGData* Data = InAttribute && InAttribute->GetMetadata() ? Cast<UPCGData>(InAttribute->GetMetadata()->GetOuter()) : nullptr;
645 Если (!Data || !InAttribute->GetMetadataDomain())
647   Возвращает nullptr
650 Объявляет — FPCGAttributePropertySelector Selector = FPCGAttributePropertySelector::CreateAttributeSelector(InAttribute->Name);
651 Вызывает Data->SetDomainFromDomainID(InAttribute->GetMetadataDomain()->GetDomainID(), Selector)
653 Возвращает PCGAttributeAccessorHelpers::CreateKeys(Data, Selector)
```

<a id="sym-569506"></a>

## FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 14 · function

```
FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries(const FPCGMetadataAttributeBase * Attribute)
```

AST · строки 14–18

```
15 Инициализирует — : FPCGAttributeAccessorKeysEntries(Attribute->GetMetadata())
16 Пустое тело функции.
```

<a id="sym-569507"></a>

## FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 20 · function

```
FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries(PCGMetadataEntryKey EntryKey)
```

AST · строки 20–25

```
21 Инициализирует — : IPCGAttributeAccessorKeys(/*bInReadOnly=*/ false)
23 Вызывает ExtractedEntries.Add(EntryKey)
24 Записывает в Entries значение TArrayView<PCGMetadataEntryKey>(ExtractedEntries)
```

<a id="sym-569508"></a>

## FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 27 · function

```
FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries(const UPCGMetadata * Metadata,bool bAddDefaultValueIfEmpty)
```

AST · строки 27–29

```
28 Инициализирует — : FPCGAttributeAccessorKeysEntries(Metadata ? Metadata->GetConstDefaultMetadataDomain() : nullptr, bAddDefaultValueIfEmpty)
29 Пустое тело функции.
```

<a id="sym-569509"></a>

## FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 31 · function

```
FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries(UPCGMetadata * Metadata,bool bAddDefaultValueIfEmpty)
```

AST · строки 31–33

```
32 Инициализирует — : FPCGAttributeAccessorKeysEntries(Metadata ? Metadata->GetDefaultMetadataDomain() : nullptr, bAddDefaultValueIfEmpty)
33 Пустое тело функции.
```

<a id="sym-569510"></a>

## FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 35 · function

```
FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries(const FPCGMetadataDomain * Metadata,bool bAddDefaultValueIfEmpty)
```

AST · строки 35–40

```
36 Инициализирует — : IPCGAttributeAccessorKeys(/*bInReadOnly=*/ true)
38 Вызывает InitializeFromMetadata(Metadata, bAddDefaultValueIfEmpty)
39 Записывает в Entries значение TArrayView<PCGMetadataEntryKey>(ExtractedEntries)
```

<a id="sym-569511"></a>

## FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 42 · function

```
FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries(FPCGMetadataDomain * Metadata,bool bAddDefaultValueIfEmpty)
```

AST · строки 42–47

```
43 Инициализирует — : IPCGAttributeAccessorKeys(/*bInReadOnly=*/ false)
45 Вызывает InitializeFromMetadata(Metadata, bAddDefaultValueIfEmpty)
46 Записывает в Entries значение TArrayView<PCGMetadataEntryKey>(ExtractedEntries)
```

<a id="sym-569512"></a>

## FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 49 · function

```
FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries(const TArrayView<PCGMetadataEntryKey> & InEntries)
```

AST · строки 49–54

```
50 Инициализирует — : IPCGAttributeAccessorKeys(/*bInReadOnly=*/false) , Entries(InEntries)
52 Пустое тело функции.
```

<a id="sym-569513"></a>

## FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 56 · function

```
FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries(const TArrayView<const PCGMetadataEntryKey> & InEntries)
```

AST · строки 56–61

```
57 Инициализирует — : IPCGAttributeAccessorKeys(/*bInReadOnly=*/true) , Entries(const_cast<PCGMetadataEntryKey*>(InEntries.GetData()), InEntries.Num())
59 Пустое тело функции.
```

<a id="sym-569514"></a>

## FPCGAttributeAccessorKeysEntries::InitializeFromMetadata

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 63 · function

```
void FPCGAttributeAccessorKeysEntries::InitializeFromMetadata(const FPCGMetadataDomain * Metadata,bool bAddDefaultValueIfEmpty)
```

AST · строки 63–87

```
65 Если (!Metadata)
67   Завершает вызов без значения
70 Вызывает check(ExtractedEntries.IsEmpty())
71 Объявляет — const PCGMetadataEntryKey ItemKeyUpperBound = Metadata->GetItemCountForChild();
73 Если (ItemKeyUpperBound > 0)
75   Вызывает ExtractedEntries.Reserve(ItemKeyUpperBound)
77   Цикл — for (PCGMetadataEntryKey Entry = 0; Entry < ItemKeyUpperBound; ++Entry)
79     Вызывает ExtractedEntries.Add(Entry)
83 Если (ExtractedEntries.IsEmpty() && bAddDefaultValueIfEmpty)
85   Вызывает ExtractedEntries.Add(PCGInvalidEntryKey)
```

<a id="sym-569515"></a>

## FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 89 · function

```
FPCGAttributeAccessorKeysEntries::FPCGAttributeAccessorKeysEntries()
```

AST · строки 89–92

```
90 Инициализирует — : IPCGAttributeAccessorKeys(/*bReadOnly=*/true)
91 Пустое тело функции.
```

<a id="sym-569516"></a>

## FPCGAttributeAccessorKeysEntries::GetMetadataEntryKeys

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 94 · function

```
bool FPCGAttributeAccessorKeysEntries::GetMetadataEntryKeys(int32 InStart,TArrayView<PCGMetadataEntryKey * > OutEntryKeys)
```

AST · строки 94–97

```
96 Возвращает PCGAttributeAccessorKeys::GetKeys(Entries, InStart, OutEntryKeys, [](PCGMetadataEntryKey& Key) -> PCGMetadataEntryKey* { return &Key; })
```

<a id="sym-569517"></a>

## FPCGAttributeAccessorKeysEntries::GetMetadataEntryKeys::__anon6e95af250102

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 96 · function

```
PCGMetadataEntryKey * FPCGAttributeAccessorKeysEntries::GetMetadataEntryKeys::__anon6e95af250102(PCGMetadataEntryKey& Key)
```

Лямбда AST · строки 96–96

```
96 Захват лямбды — []
96 Возвращает &Key
```

<a id="sym-569518"></a>

## FPCGAttributeAccessorKeysEntries::GetMetadataEntryKeys

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 99 · function

```
bool FPCGAttributeAccessorKeysEntries::GetMetadataEntryKeys(int32 InStart,TArrayView<const PCGMetadataEntryKey * > OutEntryKeys) const
```

AST · строки 99–102

```
101 Возвращает PCGAttributeAccessorKeys::GetKeys(Entries, InStart, OutEntryKeys, [](const PCGMetadataEntryKey& Key) -> const PCGMetadataEntryKey* { return &Key; })
```

<a id="sym-569519"></a>

## FPCGAttributeAccessorKeysEntries::GetMetadataEntryKeys::__anon6e95af250202

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 101 · function

```
const PCGMetadataEntryKey * FPCGAttributeAccessorKeysEntries::GetMetadataEntryKeys::__anon6e95af250202(const PCGMetadataEntryKey& Key)
```

Лямбда AST · строки 101–101

```
101 Захват лямбды — []
101 Возвращает &Key
```

<a id="sym-569520"></a>

## FPCGAttributeAccessorKeysPoints::FPCGAttributeAccessorKeysPoints

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 106 · function

```
FPCGAttributeAccessorKeysPoints::FPCGAttributeAccessorKeysPoints(const TArrayView<FPCGPoint> & InPoints)
```

AST · строки 106–109

```
107 Инициализирует — : IPCGAttributeAccessorKeys(/*bInReadOnly=*/ false) , Points(InPoints)
109 Пустое тело функции.
```

<a id="sym-569521"></a>

## FPCGAttributeAccessorKeysPoints::FPCGAttributeAccessorKeysPoints

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 111 · function

```
FPCGAttributeAccessorKeysPoints::FPCGAttributeAccessorKeysPoints(const TArrayView<const FPCGPoint> & InPoints)
```

AST · строки 111–114

```
112 Инициализирует — : IPCGAttributeAccessorKeys(/*bInReadOnly=*/ true) , Points(const_cast<FPCGPoint*>(InPoints.GetData()), InPoints.Num())
114 Пустое тело функции.
```

<a id="sym-569522"></a>

## FPCGAttributeAccessorKeysPoints::FPCGAttributeAccessorKeysPoints

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 116 · function

```
FPCGAttributeAccessorKeysPoints::FPCGAttributeAccessorKeysPoints(FPCGPoint & InPoint)
```

AST · строки 116–118

```
117 Инициализирует — : FPCGAttributeAccessorKeysPoints(TArrayView<FPCGPoint>(&InPoint, 1))
118 Пустое тело функции.
```

<a id="sym-569523"></a>

## FPCGAttributeAccessorKeysPoints::FPCGAttributeAccessorKeysPoints

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 120 · function

```
FPCGAttributeAccessorKeysPoints::FPCGAttributeAccessorKeysPoints(const FPCGPoint & InPoint)
```

AST · строки 120–122

```
121 Инициализирует — : FPCGAttributeAccessorKeysPoints(TArrayView<const FPCGPoint>(&InPoint, 1))
122 Пустое тело функции.
```

<a id="sym-569524"></a>

## FPCGAttributeAccessorKeysPoints::IsClassSupported

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 124 · function

```
bool FPCGAttributeAccessorKeysPoints::IsClassSupported(const UStruct * InClass) const
```

AST · строки 124–127

```
126 Возвращает PCGAttributeAccessorKeys::IsClassSupported<FPCGPoint>(InClass)
```

<a id="sym-569525"></a>

## FPCGAttributeAccessorKeysPoints::GetKeyIndices

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 129 · function

```
bool FPCGAttributeAccessorKeysPoints::GetKeyIndices(int32 InStart,int32 InCount,TArray<int32> & OutKeyIndices,bool & bOutContiguous) const
```

AST · строки 129–150

```
131 Если (Points.IsEmpty())
133   Возвращает false
137 Если (InStart + InCount <= Points.Num())
139   Записывает в bOutContiguous значение true
140   Возвращает true
143 Вызывает OutKeyIndices.SetNumUninitialized(InCount)
144 Цикл — for (int32 Index = 0; Index < InCount; ++Index)
146   Записывает в OutKeyIndices[Index] значение (InStart + Index) % Points.Num()
149 Возвращает true
```

<a id="sym-569526"></a>

## FPCGAttributeAccessorKeysPoints::GetPointKeys

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 152 · function

```
bool FPCGAttributeAccessorKeysPoints::GetPointKeys(int32 InStart,TArrayView<FPCGPoint * > OutPoints)
```

AST · строки 152–155

```
154 Возвращает PCGAttributeAccessorKeys::GetKeys(Points, InStart, OutPoints, [](FPCGPoint& Point) -> FPCGPoint* { return &Point; })
```

<a id="sym-569527"></a>

## FPCGAttributeAccessorKeysPoints::GetPointKeys::__anon6e95af250302

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 154 · function

```
FPCGPoint * FPCGAttributeAccessorKeysPoints::GetPointKeys::__anon6e95af250302(FPCGPoint& Point)
```

Лямбда AST · строки 154–154

```
154 Захват лямбды — []
154 Возвращает &Point
```

<a id="sym-569528"></a>

## FPCGAttributeAccessorKeysPoints::GetPointKeys

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 157 · function

```
bool FPCGAttributeAccessorKeysPoints::GetPointKeys(int32 InStart,TArrayView<const FPCGPoint * > OutPoints) const
```

AST · строки 157–160

```
159 Возвращает PCGAttributeAccessorKeys::GetKeys(Points, InStart, OutPoints, [](const FPCGPoint& Point) -> const FPCGPoint* { return &Point; })
```

<a id="sym-569529"></a>

## FPCGAttributeAccessorKeysPoints::GetPointKeys::__anon6e95af250402

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 159 · function

```
const FPCGPoint * FPCGAttributeAccessorKeysPoints::GetPointKeys::__anon6e95af250402(const FPCGPoint& Point)
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — []
159 Возвращает &Point
```

<a id="sym-569530"></a>

## FPCGAttributeAccessorKeysPoints::GetGenericObjectKeys

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 162 · function

```
bool FPCGAttributeAccessorKeysPoints::GetGenericObjectKeys(int32 InStart,TArrayView<void * > OutObjects)
```

AST · строки 162–165

```
164 Возвращает PCGAttributeAccessorKeys::GetKeys(Points, InStart, OutObjects, [](FPCGPoint& Point) -> void* { return &Point; })
```

<a id="sym-569531"></a>

## FPCGAttributeAccessorKeysPoints::GetGenericObjectKeys::__anon6e95af250502

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 164 · function

```
void * FPCGAttributeAccessorKeysPoints::GetGenericObjectKeys::__anon6e95af250502(FPCGPoint& Point)
```

Лямбда AST · строки 164–164

```
164 Захват лямбды — []
164 Возвращает &Point
```

<a id="sym-569532"></a>

## FPCGAttributeAccessorKeysPoints::GetGenericObjectKeys

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 167 · function

```
bool FPCGAttributeAccessorKeysPoints::GetGenericObjectKeys(int32 InStart,TArrayView<const void * > OutObjects) const
```

AST · строки 167–170

```
169 Возвращает PCGAttributeAccessorKeys::GetKeys(Points, InStart, OutObjects, [](const FPCGPoint& Point) -> const void* { return &Point; })
```

<a id="sym-569533"></a>

## FPCGAttributeAccessorKeysPoints::GetGenericObjectKeys::__anon6e95af250602

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 169 · function

```
const void * FPCGAttributeAccessorKeysPoints::GetGenericObjectKeys::__anon6e95af250602(const FPCGPoint& Point)
```

Лямбда AST · строки 169–169

```
169 Захват лямбды — []
169 Возвращает &Point
```

<a id="sym-569534"></a>

## FPCGAttributeAccessorKeysPoints::GetMetadataEntryKeys

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 172 · function

```
bool FPCGAttributeAccessorKeysPoints::GetMetadataEntryKeys(int32 InStart,TArrayView<PCGMetadataEntryKey * > OutEntryKeys)
```

AST · строки 172–175

```
174 Возвращает PCGAttributeAccessorKeys::GetKeys(Points, InStart, OutEntryKeys, [](FPCGPoint& Point) -> PCGMetadataEntryKey* { return &(Point.MetadataEntry); })
```

<a id="sym-569535"></a>

## FPCGAttributeAccessorKeysPoints::GetMetadataEntryKeys::__anon6e95af250702

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 174 · function

```
PCGMetadataEntryKey * FPCGAttributeAccessorKeysPoints::GetMetadataEntryKeys::__anon6e95af250702(FPCGPoint& Point)
```

Лямбда AST · строки 174–174

```
174 Захват лямбды — []
174 Возвращает &(Point.MetadataEntry)
```

<a id="sym-569536"></a>

## FPCGAttributeAccessorKeysPoints::GetMetadataEntryKeys

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 177 · function

```
bool FPCGAttributeAccessorKeysPoints::GetMetadataEntryKeys(int32 InStart,TArrayView<const PCGMetadataEntryKey * > OutEntryKeys) const
```

AST · строки 177–180

```
179 Возвращает PCGAttributeAccessorKeys::GetKeys(Points, InStart, OutEntryKeys, [](const FPCGPoint& Point) -> const PCGMetadataEntryKey* { return &(Point.MetadataEntry); })
```

<a id="sym-569537"></a>

## FPCGAttributeAccessorKeysPoints::GetMetadataEntryKeys::__anon6e95af250802

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 179 · function

```
const PCGMetadataEntryKey * FPCGAttributeAccessorKeysPoints::GetMetadataEntryKeys::__anon6e95af250802(const FPCGPoint& Point)
```

Лямбда AST · строки 179–179

```
179 Захват лямбды — []
179 Возвращает &(Point.MetadataEntry)
```

<a id="sym-569538"></a>

## FPCGAttributeAccessorKeysPointsSubset::FPCGAttributeAccessorKeysPointsSubset

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 184 · function

```
FPCGAttributeAccessorKeysPointsSubset::FPCGAttributeAccessorKeysPointsSubset(const TArrayView<FPCGPoint> & InPoints,const TArrayView<const int32> & InPointIndices)
```

AST · строки 184–190

```
185 Инициализирует — : IPCGAttributeAccessorKeys(/*bInReadOnly=*/ false)
187 Вызывает check(InPoints.Num() == InPointIndices.Num())
188 Вызывает Points.Reserve(InPointIndices.Num())
189 Вызывает Algo::Transform(InPointIndices, Points, [&InPoints](const int32 Index) -> FPCGPoint* { return &InPoints[Index]; })
```

<a id="sym-569539"></a>

## FPCGAttributeAccessorKeysPointsSubset::FPCGAttributeAccessorKeysPointsSubset::__anon6e95af250902

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 189 · function

```
FPCGPoint * FPCGAttributeAccessorKeysPointsSubset::FPCGAttributeAccessorKeysPointsSubset::__anon6e95af250902(const int32 Index)
```

Лямбда AST · строки 189–189

```
189 Захват лямбды — [&InPoints]
189 Возвращает &InPoints[Index]
```

<a id="sym-569540"></a>

## FPCGAttributeAccessorKeysPointsSubset::FPCGAttributeAccessorKeysPointsSubset

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 192 · function

```
FPCGAttributeAccessorKeysPointsSubset::FPCGAttributeAccessorKeysPointsSubset(const TArrayView<const FPCGPoint> & InPoints,const TArrayView<const int32> & InPointIndices)
```

AST · строки 192–197

```
193 Инициализирует — : IPCGAttributeAccessorKeys(/*bInReadOnly=*/ true)
195 Вызывает Points.Reserve(InPointIndices.Num())
196 Вызывает Algo::Transform(InPointIndices, Points, [&InPoints](const int32 Index) -> FPCGPoint* { return const_cast<FPCGPoint*>(&InPoints[Index]); })
```

<a id="sym-569541"></a>

## FPCGAttributeAccessorKeysPointsSubset::FPCGAttributeAccessorKeysPointsSubset::__anon6e95af250a02

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 196 · function

```
FPCGPoint * FPCGAttributeAccessorKeysPointsSubset::FPCGAttributeAccessorKeysPointsSubset::__anon6e95af250a02(const int32 Index)
```

Лямбда AST · строки 196–196

```
196 Захват лямбды — [&InPoints]
196 Возвращает const_cast<FPCGPoint*>(&InPoints[Index])
```

<a id="sym-569542"></a>

## FPCGAttributeAccessorKeysPointsSubset::FPCGAttributeAccessorKeysPointsSubset

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 199 · function

```
FPCGAttributeAccessorKeysPointsSubset::FPCGAttributeAccessorKeysPointsSubset(TArray<FPCGPoint * > InPointPtrs)
```

AST · строки 199–202

```
200 Инициализирует — : IPCGAttributeAccessorKeys(/*bInReadOnly=*/ false) , Points(std::move(InPointPtrs))
202 Пустое тело функции.
```

<a id="sym-569543"></a>

## FPCGAttributeAccessorKeysPointsSubset::FPCGAttributeAccessorKeysPointsSubset

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 204 · function

```
FPCGAttributeAccessorKeysPointsSubset::FPCGAttributeAccessorKeysPointsSubset(TArray<const FPCGPoint * > InPointPtrs)
```

AST · строки 204–207

```
205 Инициализирует — : IPCGAttributeAccessorKeys(/*bInReadOnly=*/ true) , Points(std::move(*reinterpret_cast<TArray<FPCGPoint*>*>(&InPointPtrs)))
207 Пустое тело функции.
```

<a id="sym-569544"></a>

## FPCGAttributeAccessorKeysPointsSubset::FPCGAttributeAccessorKeysPointsSubset

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 209 · function

```
FPCGAttributeAccessorKeysPointsSubset::FPCGAttributeAccessorKeysPointsSubset(const UPCGBasePointData * InPointData,const TArrayView<const int32> & InPointIndices)
```

AST · строки 209–213

```
210 Инициализирует — : IPCGAttributeAccessorKeys(/*bInReadOnly=*/ true) , PointData(const_cast<UPCGBasePointData*>(InPointData)) , PointIndices(InPointIndices)
213 Пустое тело функции.
```

<a id="sym-569545"></a>

## FPCGAttributeAccessorKeysPointsSubset::FPCGAttributeAccessorKeysPointsSubset

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 215 · function

```
FPCGAttributeAccessorKeysPointsSubset::FPCGAttributeAccessorKeysPointsSubset(UPCGBasePointData * InPointData,const TArrayView<const int32> & InPointIndices)
```

AST · строки 215–219

```
216 Инициализирует — : IPCGAttributeAccessorKeys(/*bInReadOnly=*/ false) , PointData(InPointData) , PointIndices(InPointIndices)
219 Пустое тело функции.
```

<a id="sym-569546"></a>

## FPCGAttributeAccessorKeysPointsSubset::IsClassSupported

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 221 · function

```
bool FPCGAttributeAccessorKeysPointsSubset::IsClassSupported(const UStruct * InClass) const
```

AST · строки 221–224

```
223 Возвращает PCGAttributeAccessorKeys::IsClassSupported<FPCGPoint>(InClass)
```

<a id="sym-569547"></a>

## FPCGAttributeAccessorKeysPointsSubset::GetKeyIndices

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 225 · function

```
bool FPCGAttributeAccessorKeysPointsSubset::GetKeyIndices(int32 InStart,int32 InCount,TArray<int32> & OutKeyIndices,bool & bOutContiguous) const
```

AST · строки 225–243

```
227 Записывает в bOutContiguous значение false
229 Если (PointIndices.Num())
231   Вызывает OutKeyIndices.SetNumUninitialized(InCount)
233   Цикл — for (int32 Index = 0; Index < InCount; ++Index)
235     Объявляет — const int32 KeyIndex = (InStart + Index) % PointIndices.Num();
236     Записывает в OutKeyIndices[Index] значение PointIndices[KeyIndex]
239   Возвращает true
242 Возвращает false
```

<a id="sym-569548"></a>

## FPCGAttributeAccessorKeysPointsSubset::GetPointKeys

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 245 · function

```
bool FPCGAttributeAccessorKeysPointsSubset::GetPointKeys(int32 InStart,TArrayView<FPCGPoint * > OutPoints)
```

AST · строки 245–260

```
247 Если (Points.Num() > 0)
249   Возвращает PCGAttributeAccessorKeys::GetKeys(Points, InStart, OutPoints, [](FPCGPoint* Point) -> FPCGPoint* { return Point; })
251 Иначе
251   Если (UPCGPointData* LocalPointData = Cast<UPCGPointData>(PointData))
253     Объявляет — TArray<FPCGPoint>& LocalPoints = LocalPointData->GetMutablePoints();
254     Возвращает PCGAttributeAccessorKeys::GetKeys(PointIndices, InStart, OutPoints, [&LocalPoints](int32 Index) -> FPCGPoint* { return &LocalPoints[Index]; })
256   Иначе
258     Возвращает false
```

<a id="sym-569549"></a>

## FPCGAttributeAccessorKeysPointsSubset::GetPointKeys::__anon6e95af250b02

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 249 · function

```
FPCGPoint * FPCGAttributeAccessorKeysPointsSubset::GetPointKeys::__anon6e95af250b02(FPCGPoint* Point)
```

Лямбда AST · строки 249–249

```
249 Захват лямбды — []
249 Возвращает Point
```

<a id="sym-569550"></a>

## FPCGAttributeAccessorKeysPointsSubset::GetPointKeys::__anon6e95af250c02

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 254 · function

```
FPCGPoint * FPCGAttributeAccessorKeysPointsSubset::GetPointKeys::__anon6e95af250c02(int32 Index)
```

Лямбда AST · строки 254–254

```
254 Захват лямбды — [&LocalPoints]
254 Возвращает &LocalPoints[Index]
```

<a id="sym-569551"></a>

## FPCGAttributeAccessorKeysPointsSubset::GetPointKeys

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 262 · function

```
bool FPCGAttributeAccessorKeysPointsSubset::GetPointKeys(int32 InStart,TArrayView<const FPCGPoint * > OutPoints) const
```

AST · строки 262–277

```
264 Если (Points.Num() > 0)
266   Возвращает PCGAttributeAccessorKeys::GetKeys(Points, InStart, OutPoints, [](const FPCGPoint* Point) -> const FPCGPoint* { return Point; })
268 Иначе
268   Если (UPCGPointData* LocalPointData = Cast<UPCGPointData>(PointData))
270     Объявляет — const TArray<FPCGPoint>& LocalPoints = LocalPointData->GetPoints();
271     Возвращает PCGAttributeAccessorKeys::GetKeys(PointIndices, InStart, OutPoints, [&LocalPoints](int32 Index) -> const FPCGPoint* { return &LocalPoints[Index]; })
273   Иначе
275     Возвращает false
```

<a id="sym-569552"></a>

## FPCGAttributeAccessorKeysPointsSubset::GetPointKeys::__anon6e95af250d02

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 266 · function

```
const FPCGPoint * FPCGAttributeAccessorKeysPointsSubset::GetPointKeys::__anon6e95af250d02(const FPCGPoint* Point)
```

Лямбда AST · строки 266–266

```
266 Захват лямбды — []
266 Возвращает Point
```

<a id="sym-569553"></a>

## FPCGAttributeAccessorKeysPointsSubset::GetPointKeys::__anon6e95af250e02

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 271 · function

```
const FPCGPoint * FPCGAttributeAccessorKeysPointsSubset::GetPointKeys::__anon6e95af250e02(int32 Index)
```

Лямбда AST · строки 271–271

```
271 Захват лямбды — [&LocalPoints]
271 Возвращает &LocalPoints[Index]
```

<a id="sym-569554"></a>

## FPCGAttributeAccessorKeysPointsSubset::GetGenericObjectKeys

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 279 · function

```
bool FPCGAttributeAccessorKeysPointsSubset::GetGenericObjectKeys(int32 InStart,TArrayView<void * > OutObjects)
```

AST · строки 279–294

```
281 Если (Points.Num() > 0)
283   Возвращает PCGAttributeAccessorKeys::GetKeys(Points, InStart, OutObjects, [](FPCGPoint* Point) -> void* { return Point; })
285 Иначе
285   Если (UPCGPointData* LocalPointData = Cast<UPCGPointData>(PointData))
287     Объявляет — TArray<FPCGPoint>& LocalPoints = LocalPointData->GetMutablePoints();
288     Возвращает PCGAttributeAccessorKeys::GetKeys(PointIndices, InStart, OutObjects, [&LocalPoints](int32 Index) -> void* { return &LocalPoints[Index]; })
290   Иначе
292     Возвращает false
```

<a id="sym-569555"></a>

## FPCGAttributeAccessorKeysPointsSubset::GetGenericObjectKeys::__anon6e95af250f02

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 283 · function

```
void * FPCGAttributeAccessorKeysPointsSubset::GetGenericObjectKeys::__anon6e95af250f02(FPCGPoint* Point)
```

Лямбда AST · строки 283–283

```
283 Захват лямбды — []
283 Возвращает Point
```

<a id="sym-569556"></a>

## FPCGAttributeAccessorKeysPointsSubset::GetGenericObjectKeys::__anon6e95af251002

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 288 · function

```
void * FPCGAttributeAccessorKeysPointsSubset::GetGenericObjectKeys::__anon6e95af251002(int32 Index)
```

Лямбда AST · строки 288–288

```
288 Захват лямбды — [&LocalPoints]
288 Возвращает &LocalPoints[Index]
```

<a id="sym-569557"></a>

## FPCGAttributeAccessorKeysPointsSubset::GetGenericObjectKeys

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 296 · function

```
bool FPCGAttributeAccessorKeysPointsSubset::GetGenericObjectKeys(int32 InStart,TArrayView<const void * > OutObjects) const
```

AST · строки 296–311

```
298 Если (Points.Num() > 0)
300   Возвращает PCGAttributeAccessorKeys::GetKeys(Points, InStart, OutObjects, [](const FPCGPoint* Point) -> const void* { return Point; })
302 Иначе
302   Если (UPCGPointData* LocalPointData = Cast<UPCGPointData>(PointData))
304     Объявляет — const TArray<FPCGPoint>& LocalPoints = LocalPointData->GetPoints();
305     Возвращает PCGAttributeAccessorKeys::GetKeys(PointIndices, InStart, OutObjects, [&LocalPoints](int32 Index) -> const void* { return &LocalPoints[Index]; })
307   Иначе
309     Возвращает false
```

<a id="sym-569558"></a>

## FPCGAttributeAccessorKeysPointsSubset::GetGenericObjectKeys::__anon6e95af251102

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 300 · function

```
const void * FPCGAttributeAccessorKeysPointsSubset::GetGenericObjectKeys::__anon6e95af251102(const FPCGPoint* Point)
```

Лямбда AST · строки 300–300

```
300 Захват лямбды — []
300 Возвращает Point
```

<a id="sym-569559"></a>

## FPCGAttributeAccessorKeysPointsSubset::GetGenericObjectKeys::__anon6e95af251202

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 305 · function

```
const void * FPCGAttributeAccessorKeysPointsSubset::GetGenericObjectKeys::__anon6e95af251202(int32 Index)
```

Лямбда AST · строки 305–305

```
305 Захват лямбды — [&LocalPoints]
305 Возвращает &LocalPoints[Index]
```

<a id="sym-569560"></a>

## FPCGAttributeAccessorKeysPointsSubset::GetMetadataEntryKeys

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 313 · function

```
bool FPCGAttributeAccessorKeysPointsSubset::GetMetadataEntryKeys(int32 InStart,TArrayView<PCGMetadataEntryKey * > OutEntryKeys)
```

AST · строки 313–333

```
315 Если (Points.Num() > 0)
317   Возвращает PCGAttributeAccessorKeys::GetKeys(Points, InStart, OutEntryKeys, [](FPCGPoint* Point) -> PCGMetadataEntryKey* { return &(Point->MetadataEntry); })
319 Иначе
319   Если (PointIndices.Num() && PointData)
321     Объявляет — TPCGValueRange<int64> MetadataEntryKeys = PointData->GetMetadataEntryValueRange();
323     Цикл — for (int32 Index = 0; Index < OutEntryKeys.Num(); ++Index)
325       Объявляет — const int32 PointIndex = (InStart + Index) % PointIndices.Num();
326       Записывает в OutEntryKeys[Index] значение &MetadataEntryKeys[PointIndices[PointIndex]]
329     Возвращает true
332 Возвращает false
```

<a id="sym-569561"></a>

## FPCGAttributeAccessorKeysPointsSubset::GetMetadataEntryKeys::__anon6e95af251302

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 317 · function

```
PCGMetadataEntryKey * FPCGAttributeAccessorKeysPointsSubset::GetMetadataEntryKeys::__anon6e95af251302(FPCGPoint* Point)
```

Лямбда AST · строки 317–317

```
317 Захват лямбды — []
317 Возвращает &(Point->MetadataEntry)
```

<a id="sym-569562"></a>

## FPCGAttributeAccessorKeysPointsSubset::GetMetadataEntryKeys

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 335 · function

```
bool FPCGAttributeAccessorKeysPointsSubset::GetMetadataEntryKeys(int32 InStart,TArrayView<const PCGMetadataEntryKey * > OutEntryKeys) const
```

AST · строки 335–355

```
337 Если (Points.Num() > 0)
339   Возвращает PCGAttributeAccessorKeys::GetKeys(Points, InStart, OutEntryKeys, [](const FPCGPoint* Point) -> const PCGMetadataEntryKey* { return &(Point->MetadataEntry); })
341 Иначе
341   Если (PointIndices.Num() > 0 && PointData)
343     Объявляет — const TConstPCGValueRange<int64> MetadataEntryKeys = PointData->GetConstMetadataEntryValueRange();
345     Цикл — for (int32 Index = 0; Index < OutEntryKeys.Num(); ++Index)
347       Объявляет — const int32 PointIndex = (InStart + Index) % PointIndices.Num();
348       Записывает в OutEntryKeys[Index] значение &MetadataEntryKeys[PointIndices[PointIndex]]
351     Возвращает true
354 Возвращает false
```

<a id="sym-569563"></a>

## FPCGAttributeAccessorKeysPointsSubset::GetMetadataEntryKeys::__anon6e95af251402

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 339 · function

```
const PCGMetadataEntryKey * FPCGAttributeAccessorKeysPointsSubset::GetMetadataEntryKeys::__anon6e95af251402(const FPCGPoint* Point)
```

Лямбда AST · строки 339–339

```
339 Захват лямбды — []
339 Возвращает &(Point->MetadataEntry)
```

<a id="sym-569564"></a>

## FPCGAttributeAccessorKeysPolyLineData::FPCGAttributeAccessorKeysPolyLineData

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 359 · function

```
FPCGAttributeAccessorKeysPolyLineData::FPCGAttributeAccessorKeysPolyLineData()
```

AST · строки 359–361

```
360 Инициализирует — : FPCGAttributeAccessorKeysSingleObjectPtr<PolyLineType>()
361 Пустое тело функции.
```

<a id="sym-569565"></a>

## FPCGAttributeAccessorKeysPolyLineData::FPCGAttributeAccessorKeysPolyLineData

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 364 · function

```
FPCGAttributeAccessorKeysPolyLineData::FPCGAttributeAccessorKeysPolyLineData(PolyLineType * InPtr,bool bInGlobalData)
```

AST · строки 364–367

```
365 Инициализирует — : FPCGAttributeAccessorKeysSingleObjectPtr<PolyLineType>(InPtr) , bGlobalData(bInGlobalData)
367 Пустое тело функции.
```

<a id="sym-569566"></a>

## FPCGAttributeAccessorKeysPolyLineData::FPCGAttributeAccessorKeysPolyLineData

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 370 · function

```
FPCGAttributeAccessorKeysPolyLineData::FPCGAttributeAccessorKeysPolyLineData(const PolyLineType * InPtr,bool bInGlobalData)
```

AST · строки 370–373

```
371 Инициализирует — : FPCGAttributeAccessorKeysSingleObjectPtr<PolyLineType>(InPtr) , bGlobalData(bInGlobalData)
373 Пустое тело функции.
```

<a id="sym-569567"></a>

## FPCGAttributeAccessorKeysPolyLineData::GetNum

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 376 · function

```
int32 FPCGAttributeAccessorKeysPolyLineData::GetNum() const
```

AST · строки 376–390

```
378 Если (!this->Ptr)
380   Возвращает 0
382 Иначе
382   Если (bGlobalData)
384     Возвращает 1
386   Иначе
388     Возвращает this->Ptr->GetNumVertices()
```

<a id="sym-569568"></a>

## FPCGAttributeAccessorKeysPolyLineDataEntries::FPCGAttributeAccessorKeysPolyLineDataEntries

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 398 · function

```
FPCGAttributeAccessorKeysPolyLineDataEntries::FPCGAttributeAccessorKeysPolyLineDataEntries(const PolyLineType * InPolyLineData)
```

AST · строки 398–413

```
399 Инициализирует — : Ptr(InPolyLineData)
401 Вызывает check(InPolyLineData)
403 Записывает в bIsReadOnly значение true
405 Объявляет — TConstArrayView<PCGMetadataEntryKey> ConstEntries = InPolyLineData->GetConstVerticesEntryKeys();
406 Записывает в Entries значение MakeArrayView(const_cast<PCGMetadataEntryKey*>(ConstEntries.GetData()), ConstEntries.Num())
408 Если (Entries.IsEmpty())
410   Записывает в ExtractedEntries значение { PCGInvalidEntryKey }
411   Записывает в Entries значение MakeArrayView(ExtractedEntries)
```

<a id="sym-569569"></a>

## FPCGAttributeAccessorKeysPolyLineDataEntries::FPCGAttributeAccessorKeysPolyLineDataEntries

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 416 · function

```
FPCGAttributeAccessorKeysPolyLineDataEntries::FPCGAttributeAccessorKeysPolyLineDataEntries(PolyLineType * InPolyLineData)
```

AST · строки 416–424

```
417 Инициализирует — : Ptr(InPolyLineData)
419 Вызывает check(InPolyLineData)
421 Записывает в bIsReadOnly значение false
422 Вызывает InPolyLineData->AllocateMetadataEntries()
423 Записывает в Entries значение InPolyLineData->GetMutableVerticesEntryKeys()
```

<a id="sym-569570"></a>

## FPCGAttributeAccessorKeysPolyLineDataEntries::GetNum

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeAccessorKeys.cpp, строка 427 · function

```
int32 FPCGAttributeAccessorKeysPolyLineDataEntries::GetNum() const
```

AST · строки 427–430

```
429 Возвращает Ptr ? Ptr->GetNumVertices() : 0
```

<a id="sym-569571"></a>

## PCGAttributeExtractor::GetAt

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 12 · function

```
double PCGAttributeExtractor::GetAt(const VectorType & Value,int32 Index)
```

AST · строки 12–16

```
14 Вызывает check(Index >= 0 && Index < 4)
15 Возвращает Value[Index]
```

<a id="sym-569572"></a>

## PCGAttributeExtractor::GetAt

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 19 · function

```
double PCGAttributeExtractor::GetAt(const FQuat & Value,int32 Index)
```

AST · строки 19–33

```
21 Вызывает check(Index >= 0 && Index < 4)
22 Выбор ветви — switch (Index)
24   Ветка 0
25     Возвращает Value.X
26   Ветка 1
27     Возвращает Value.Y
28   Ветка 2
29     Возвращает Value.Z
30   Ветка default
31     Возвращает Value.W
```

<a id="sym-569573"></a>

## PCGAttributeExtractor::SetAt

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 36 · function

```
void PCGAttributeExtractor::SetAt(VectorType & Value,double In,int32 Index)
```

AST · строки 36–40

```
38 Вызывает check(Index >= 0 && Index < 4)
39 Записывает в Value[Index] значение In
```

<a id="sym-569574"></a>

## PCGAttributeExtractor::SetAt

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 43 · function

```
void PCGAttributeExtractor::SetAt(FQuat & Value,double In,int32 Index)
```

AST · строки 43–61

```
45 Вызывает check(Index >= 0 && Index < 4)
46 Выбор ветви — switch (Index)
48   Ветка 0
49     Записывает в Value.X значение In
50     Выходит из ближайшего цикла или switch — break;
51   Ветка 1
52     Записывает в Value.Y значение In
53     Выходит из ближайшего цикла или switch — break;
54   Ветка 2
55     Записывает в Value.Z значение In
56     Выходит из ближайшего цикла или switch — break;
57   Ветка default
58     Записывает в Value.W значение In
59     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-569575"></a>

## PCGAttributeExtractor::CreateVectorExtractor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 65 · function

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeExtractor::CreateVectorExtractor(TUniquePtr<IPCGAttributeAccessor> InAccessor,FName Name,bool & bOutSuccess)
```

AST · строки 65–195

```
67 Если ((Name == PCGAttributeExtractorConstants::VectorLength) || (Name == PCGAttributeExtractorConstants::VectorSize))
69   Записывает в bOutSuccess значение true
70   Возвращает MakeUnique<FPCGChainAccessor<double, VectorType>>(std::move(InAccessor), [](const VectorType& Value) -> double { return Value.Size(); })
73 Иначе
73   Если (Name == PCGAttributeExtractorConstants::VectorSquaredLength)
75     Записывает в bOutSuccess значение true
76     Возвращает MakeUnique<FPCGChainAccessor<double, VectorType>>(std::move(InAccessor), [](const VectorType& Value) -> double { return Value.SizeSquared(); })
79   Иначе
79     Если (Name == PCGAttributeExtractorConstants::VectorNormalized)
81       Если (std::is_same_v<FQuat, VectorType>)
83         Записывает в bOutSuccess значение true
84         Возвращает MakeUnique<FPCGChainAccessor<VectorType, VectorType>>(std::move(InAccessor), [](const VectorType& Value) -> VectorType { return Value.GetNormalized(); })
87       Иначе
89         Записывает в bOutSuccess значение true
90         Возвращает MakeUnique<FPCGChainAccessor<VectorType, VectorType>>(std::move(InAccessor), [](const VectorType& Value) -> VectorType { return Value.GetSafeNormal(); })
95 Объявляет — const FString NameStr = Name.ToString();
96 Объявляет — const int32 NameLen = NameStr.Len();
99 Если (NameLen <= 0 || NameLen > 4)
102   Записывает в bOutSuccess значение false
103   Возвращает InAccessor
108 Объявляет — FString MatchStringXYZW;
109 Объявляет — FString MatchStringRGBA;
110 Если (std::is_same_v<FVector2D, VectorType>)
112   Записывает в MatchStringXYZW значение FString::Printf(TEXT("[XY]{%d}"), NameLen)
113   Записывает в MatchStringRGBA значение FString::Printf(TEXT("[RG]{%d}"), NameLen)
115 Иначе
115   Если (std::is_same_v<FVector, VectorType>)
117     Записывает в MatchStringXYZW значение FString::Printf(TEXT("[XYZ]{%d}"), NameLen)
118     Записывает в MatchStringRGBA значение FString::Printf(TEXT("[RGB]{%d}"), NameLen)
120   Иначе
122     Записывает в MatchStringXYZW значение FString::Printf(TEXT("[XYZW]{%d}"), NameLen)
123     Записывает в MatchStringRGBA значение FString::Printf(TEXT("[RGBA]{%d}"), NameLen)
126 Объявляет — const FRegexPattern RegexPatternXYZW(MatchStringXYZW, ERegexPatternFlags::CaseInsensitive);
127 Объявляет — const FRegexPattern RegexPatternRGBA(MatchStringRGBA, ERegexPatternFlags::CaseInsensitive);
129 Объявляет — TArray<int32, TInlineAllocator<4>> Indexes;
131 Объявляет — FRegexMatcher RegexMatcherXYZW(RegexPatternXYZW, *NameStr);
132 Объявляет — FRegexMatcher RegexMatcherRGBA(RegexPatternRGBA, *NameStr);
134 Если (RegexMatcherXYZW.FindNext() || RegexMatcherRGBA.FindNext())
136   Перебор — for (const TCHAR Char : NameStr)
138     Если (Char == 'R' || Char == 'r' || Char == 'X' || Char == 'x')
140       Вызывает Indexes.Add(0)
142     Иначе
142       Если (Char == 'G' || Char == 'g' || Char == 'Y' || Char == 'y')
144         Вызывает Indexes.Add(1)
146       Иначе
146         Если (Char == 'B' || Char == 'b' || Char == 'Z' || Char == 'z')
148           Вызывает Indexes.Add(2)
150         Иначе
150           Если (Char == 'A' || Char == 'a' || Char == 'W' || Char == 'w')
152             Вызывает Indexes.Add(3)
154           Иначе
156             Вызывает ensure(false)
157             Записывает в bOutSuccess значение false
158             Возвращает InAccessor
162 Иначе
165   Записывает в bOutSuccess значение false
166   Возвращает InAccessor
169 Записывает в bOutSuccess значение true
171 Если (Indexes.Num() == 1)
173   Возвращает MakeUnique<FPCGChainAccessor<double, VectorType>>(std::move(InAccessor), [Indexes](const VectorType& Value) -> double { return GetAt(Value, Indexes[0]); }, [Indexes](VectorType& Value, const double& In) -> void { SetAt(Value, In, Indexes[0]); })
177 Иначе
177   Если (Indexes.Num() == 2)
179     Возвращает MakeUnique<FPCGChainAccessor<FVector2D, VectorType>>(std::move(InAccessor), [Indexes](const VectorType& Value) -> FVector2D { return FVector2D(GetAt(Value, Indexes[0]), GetAt(Value, Indexes[1])); }, [Indexes](VectorType& Value, const FVector2D& In) -> void { SetAt(Value, In.X, Indexes[0]); SetAt(Value, In.Y, Indexes[1]);})
183   Иначе
183     Если (Indexes.Num() == 3)
185       Возвращает MakeUnique<FPCGChainAccessor<FVector, VectorType>>(std::move(InAccessor), [Indexes](const VectorType& Value) -> FVector { return FVector(GetAt(Value, Indexes[0]), GetAt(Value, Indexes[1]), GetAt(Value, Indexes[2])); }, [Indexes](VectorType& Value, const FVector& In) -> void { SetAt(Value, In.X, Indexes[0]); SetAt(Value, In.Y, Indexes[1]); SetAt(Value, In.Z, Indexes[2]); })
189     Иначе
191       Возвращает MakeUnique<FPCGChainAccessor<FVector4, VectorType>>(std::move(InAccessor), [Indexes](const VectorType& Value) -> FVector4 { return FVector4(GetAt(Value, Indexes[0]), GetAt(Value, Indexes[1]), GetAt(Value, Indexes[2]), GetAt(Value, Indexes[3])); }, [Indexes](VectorType& Value, const FVector4& In) -> void { SetAt(Value, In.X, Indexes[0]); SetAt(Value, In.Y, Indexes[1]); SetAt(Value, In.Z, Indexes[2]); SetAt(Value, In.W, Indexes[3]); })
```

<a id="sym-569576"></a>

## PCGAttributeExtractor::CreateVectorExtractor::__anona3a4e0320102

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 71 · function

```
double PCGAttributeExtractor::CreateVectorExtractor::__anona3a4e0320102(const VectorType& Value)
```

Лямбда AST · строки 71–71

```
71 Захват лямбды — []
71 Возвращает Value.Size()
```

<a id="sym-569577"></a>

## PCGAttributeExtractor::CreateVectorExtractor::__anona3a4e0320202

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 77 · function

```
double PCGAttributeExtractor::CreateVectorExtractor::__anona3a4e0320202(const VectorType& Value)
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — []
77 Возвращает Value.SizeSquared()
```

<a id="sym-569578"></a>

## PCGAttributeExtractor::CreateVectorExtractor::__anona3a4e0320302

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 85 · function

```
VectorType PCGAttributeExtractor::CreateVectorExtractor::__anona3a4e0320302(const VectorType& Value)
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — []
85 Возвращает Value.GetNormalized()
```

<a id="sym-569579"></a>

## PCGAttributeExtractor::CreateVectorExtractor::__anona3a4e0320402

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 91 · function

```
VectorType PCGAttributeExtractor::CreateVectorExtractor::__anona3a4e0320402(const VectorType& Value)
```

Лямбда AST · строки 91–91

```
91 Захват лямбды — []
91 Возвращает Value.GetSafeNormal()
```

<a id="sym-569580"></a>

## PCGAttributeExtractor::CreateVectorExtractor::__anona3a4e0320502

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 174 · function

```
double PCGAttributeExtractor::CreateVectorExtractor::__anona3a4e0320502(const VectorType& Value)
```

Лямбда AST · строки 174–174

```
174 Захват лямбды — [Indexes]
174 Возвращает GetAt(Value, Indexes[0])
```

<a id="sym-569581"></a>

## PCGAttributeExtractor::CreateVectorExtractor::__anona3a4e0320602

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 175 · function

```
void PCGAttributeExtractor::CreateVectorExtractor::__anona3a4e0320602(VectorType& Value, const double& In)
```

Лямбда AST · строки 175–175

```
175 Захват лямбды — [Indexes]
175 Вызывает SetAt(Value, In, Indexes[0])
```

<a id="sym-569582"></a>

## PCGAttributeExtractor::CreateVectorExtractor::__anona3a4e0320702

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 180 · function

```
FVector2D PCGAttributeExtractor::CreateVectorExtractor::__anona3a4e0320702(const VectorType& Value)
```

Лямбда AST · строки 180–180

```
180 Захват лямбды — [Indexes]
180 Возвращает FVector2D(GetAt(Value, Indexes[0]), GetAt(Value, Indexes[1]))
```

<a id="sym-569583"></a>

## PCGAttributeExtractor::CreateVectorExtractor::__anona3a4e0320802

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 181 · function

```
void PCGAttributeExtractor::CreateVectorExtractor::__anona3a4e0320802(VectorType& Value, const FVector2D& In)
```

Лямбда AST · строки 181–181

```
181 Захват лямбды — [Indexes]
181 Вызывает SetAt(Value, In.X, Indexes[0])
181 Вызывает SetAt(Value, In.Y, Indexes[1])
```

<a id="sym-569584"></a>

## PCGAttributeExtractor::CreateVectorExtractor::__anona3a4e0320902

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 186 · function

```
FVector PCGAttributeExtractor::CreateVectorExtractor::__anona3a4e0320902(const VectorType& Value)
```

Лямбда AST · строки 186–186

```
186 Захват лямбды — [Indexes]
186 Возвращает FVector(GetAt(Value, Indexes[0]), GetAt(Value, Indexes[1]), GetAt(Value, Indexes[2]))
```

<a id="sym-569585"></a>

## PCGAttributeExtractor::CreateVectorExtractor::__anona3a4e0320a02

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 187 · function

```
void PCGAttributeExtractor::CreateVectorExtractor::__anona3a4e0320a02(VectorType& Value, const FVector& In)
```

Лямбда AST · строки 187–187

```
187 Захват лямбды — [Indexes]
187 Вызывает SetAt(Value, In.X, Indexes[0])
187 Вызывает SetAt(Value, In.Y, Indexes[1])
187 Вызывает SetAt(Value, In.Z, Indexes[2])
```

<a id="sym-569586"></a>

## PCGAttributeExtractor::CreateVectorExtractor::__anona3a4e0320b02

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 192 · function

```
FVector4 PCGAttributeExtractor::CreateVectorExtractor::__anona3a4e0320b02(const VectorType& Value)
```

Лямбда AST · строки 192–192

```
192 Захват лямбды — [Indexes]
192 Возвращает FVector4(GetAt(Value, Indexes[0]), GetAt(Value, Indexes[1]), GetAt(Value, Indexes[2]), GetAt(Value, Indexes[3]))
```

<a id="sym-569587"></a>

## PCGAttributeExtractor::CreateVectorExtractor::__anona3a4e0320c02

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 193 · function

```
void PCGAttributeExtractor::CreateVectorExtractor::__anona3a4e0320c02(VectorType& Value, const FVector4& In)
```

Лямбда AST · строки 193–193

```
193 Захват лямбды — [Indexes]
193 Вызывает SetAt(Value, In.X, Indexes[0])
193 Вызывает SetAt(Value, In.Y, Indexes[1])
193 Вызывает SetAt(Value, In.Z, Indexes[2])
193 Вызывает SetAt(Value, In.W, Indexes[3])
```

<a id="sym-569588"></a>

## PCGAttributeExtractor::CreateRotatorExtractor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 197 · function

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeExtractor::CreateRotatorExtractor(TUniquePtr<IPCGAttributeAccessor> InAccessor,FName Name,bool & bOutSuccess)
```

AST · строки 197–250

```
199 Записывает в bOutSuccess значение true
201 Если (Name == PCGAttributeExtractorConstants::RotatorPitch)
203   Возвращает MakeUnique<FPCGChainAccessor<double, FRotator>>(std::move(InAccessor), [](const FRotator& Value) -> double { return Value.Pitch; }, [](FRotator& Value, const double& In) -> void { Value.Pitch = In; })
208 Если (Name == PCGAttributeExtractorConstants::RotatorRoll)
210   Возвращает MakeUnique<FPCGChainAccessor<double, FRotator>>(std::move(InAccessor), [](const FRotator& Value) -> double { return Value.Roll; }, [](FRotator& Value, const double& In) -> void { Value.Roll = In; })
215 Если (Name == PCGAttributeExtractorConstants::RotatorYaw)
217   Возвращает MakeUnique<FPCGChainAccessor<double, FRotator>>(std::move(InAccessor), [](const FRotator& Value) -> double { return Value.Yaw; }, [](FRotator& Value, const double& In) -> void { Value.Yaw = In; })
222 Если (Name == PCGAttributeExtractorConstants::RotatorEulerAngles)
224   Возвращает MakeUnique<FPCGChainAccessor<FVector, FRotator>>(std::move(InAccessor), [](const FRotator& Value) -> FVector { return Value.Euler(); }, [](FRotator& Value, const FVector& In) -> void { Value = FRotator::MakeFromEuler(In); })
230 Если (Name == PCGAttributeExtractorConstants::RotatorForward)
232   Возвращает MakeUnique<FPCGChainAccessor<FVector, FRotator>>(std::move(InAccessor), [](const FRotator& Value) -> FVector { return Value.Quaternion().GetForwardVector(); })
236 Если (Name == PCGAttributeExtractorConstants::RotatorRight)
238   Возвращает MakeUnique<FPCGChainAccessor<FVector, FRotator>>(std::move(InAccessor), [](const FRotator& Value) -> FVector { return Value.Quaternion().GetRightVector(); })
242 Если (Name == PCGAttributeExtractorConstants::RotatorUp)
244   Возвращает MakeUnique<FPCGChainAccessor<FVector, FRotator>>(std::move(InAccessor), [](const FRotator& Value) -> FVector { return Value.Quaternion().GetUpVector(); })
248 Записывает в bOutSuccess значение false
249 Возвращает InAccessor
```

<a id="sym-569589"></a>

## PCGAttributeExtractor::CreateRotatorExtractor::__anona3a4e0320d02

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 204 · function

```
double PCGAttributeExtractor::CreateRotatorExtractor::__anona3a4e0320d02(const FRotator& Value)
```

Лямбда AST · строки 204–204

```
204 Захват лямбды — []
204 Возвращает Value.Pitch
```

<a id="sym-569590"></a>

## PCGAttributeExtractor::CreateRotatorExtractor::__anona3a4e0320e02

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 205 · function

```
void PCGAttributeExtractor::CreateRotatorExtractor::__anona3a4e0320e02(FRotator& Value, const double& In)
```

Лямбда AST · строки 205–205

```
205 Захват лямбды — []
205 Записывает в Value.Pitch значение In
```

<a id="sym-569591"></a>

## PCGAttributeExtractor::CreateRotatorExtractor::__anona3a4e0320f02

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 211 · function

```
double PCGAttributeExtractor::CreateRotatorExtractor::__anona3a4e0320f02(const FRotator& Value)
```

Лямбда AST · строки 211–211

```
211 Захват лямбды — []
211 Возвращает Value.Roll
```

<a id="sym-569592"></a>

## PCGAttributeExtractor::CreateRotatorExtractor::__anona3a4e0321002

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 212 · function

```
void PCGAttributeExtractor::CreateRotatorExtractor::__anona3a4e0321002(FRotator& Value, const double& In)
```

Лямбда AST · строки 212–212

```
212 Захват лямбды — []
212 Записывает в Value.Roll значение In
```

<a id="sym-569593"></a>

## PCGAttributeExtractor::CreateRotatorExtractor::__anona3a4e0321102

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 218 · function

```
double PCGAttributeExtractor::CreateRotatorExtractor::__anona3a4e0321102(const FRotator& Value)
```

Лямбда AST · строки 218–218

```
218 Захват лямбды — []
218 Возвращает Value.Yaw
```

<a id="sym-569594"></a>

## PCGAttributeExtractor::CreateRotatorExtractor::__anona3a4e0321202

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 219 · function

```
void PCGAttributeExtractor::CreateRotatorExtractor::__anona3a4e0321202(FRotator& Value, const double& In)
```

Лямбда AST · строки 219–219

```
219 Захват лямбды — []
219 Записывает в Value.Yaw значение In
```

<a id="sym-569595"></a>

## PCGAttributeExtractor::CreateRotatorExtractor::__anona3a4e0321302

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 225 · function

```
FVector PCGAttributeExtractor::CreateRotatorExtractor::__anona3a4e0321302(const FRotator& Value)
```

Лямбда AST · строки 225–225

```
225 Захват лямбды — []
225 Возвращает Value.Euler()
```

<a id="sym-569596"></a>

## PCGAttributeExtractor::CreateRotatorExtractor::__anona3a4e0321402

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 226 · function

```
void PCGAttributeExtractor::CreateRotatorExtractor::__anona3a4e0321402(FRotator& Value, const FVector& In)
```

Лямбда AST · строки 226–226

```
226 Захват лямбды — []
226 Записывает в Value значение FRotator::MakeFromEuler(In)
```

<a id="sym-569597"></a>

## PCGAttributeExtractor::CreateRotatorExtractor::__anona3a4e0321502

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 233 · function

```
FVector PCGAttributeExtractor::CreateRotatorExtractor::__anona3a4e0321502(const FRotator& Value)
```

Лямбда AST · строки 233–233

```
233 Захват лямбды — []
233 Возвращает Value.Quaternion().GetForwardVector()
```

<a id="sym-569598"></a>

## PCGAttributeExtractor::CreateRotatorExtractor::__anona3a4e0321602

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 239 · function

```
FVector PCGAttributeExtractor::CreateRotatorExtractor::__anona3a4e0321602(const FRotator& Value)
```

Лямбда AST · строки 239–239

```
239 Захват лямбды — []
239 Возвращает Value.Quaternion().GetRightVector()
```

<a id="sym-569599"></a>

## PCGAttributeExtractor::CreateRotatorExtractor::__anona3a4e0321702

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 245 · function

```
FVector PCGAttributeExtractor::CreateRotatorExtractor::__anona3a4e0321702(const FRotator& Value)
```

Лямбда AST · строки 245–245

```
245 Захват лямбды — []
245 Возвращает Value.Quaternion().GetUpVector()
```

<a id="sym-569600"></a>

## PCGAttributeExtractor::CreateQuatExtractor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 252 · function

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeExtractor::CreateQuatExtractor(TUniquePtr<IPCGAttributeAccessor> InAccessor,FName Name,bool & bOutSuccess)
```

AST · строки 252–305

```
254 Записывает в bOutSuccess значение true
256 Если (Name == PCGAttributeExtractorConstants::RotatorPitch)
258   Возвращает MakeUnique<FPCGChainAccessor<double, FQuat>>(std::move(InAccessor), [](const FQuat& Value) -> double { return Value.Rotator().Pitch; }, [](FQuat& Value, const double& In) -> void { FRotator Temp = Value.Rotator(); Temp.Pitch = In; Value = Temp.Quaternion(); })
263 Если (Name == PCGAttributeExtractorConstants::RotatorRoll)
265   Возвращает MakeUnique<FPCGChainAccessor<double, FQuat>>(std::move(InAccessor), [](const FQuat& Value) -> double { return Value.Rotator().Roll; }, [](FQuat& Value, const double& In) -> void { FRotator Temp = Value.Rotator(); Temp.Roll = In; Value = Temp.Quaternion(); })
270 Если (Name == PCGAttributeExtractorConstants::RotatorYaw)
272   Возвращает MakeUnique<FPCGChainAccessor<double, FQuat>>(std::move(InAccessor), [](const FQuat& Value) -> double { return Value.Rotator().Yaw; }, [](FQuat& Value, const double& In) -> void { FRotator Temp = Value.Rotator(); Temp.Yaw = In; Value = Temp.Quaternion(); })
277 Если (Name == PCGAttributeExtractorConstants::RotatorEulerAngles)
279   Возвращает MakeUnique<FPCGChainAccessor<FVector, FQuat>>(std::move(InAccessor), [](const FQuat& Value) -> FVector { return Value.Euler(); }, [](FQuat& Value, const FVector& In) -> void { Value = FQuat::MakeFromEuler(In); })
285 Если (Name == PCGAttributeExtractorConstants::RotatorForward)
287   Возвращает MakeUnique<FPCGChainAccessor<FVector, FQuat>>(std::move(InAccessor), [](const FQuat& Value) -> FVector { return Value.GetForwardVector(); })
291 Если (Name == PCGAttributeExtractorConstants::RotatorRight)
293   Возвращает MakeUnique<FPCGChainAccessor<FVector, FQuat>>(std::move(InAccessor), [](const FQuat& Value) -> FVector { return Value.GetRightVector(); })
297 Если (Name == PCGAttributeExtractorConstants::RotatorUp)
299   Возвращает MakeUnique<FPCGChainAccessor<FVector, FQuat>>(std::move(InAccessor), [](const FQuat& Value) -> FVector { return Value.GetUpVector(); })
304 Возвращает CreateVectorExtractor<FQuat>(std::move(InAccessor), Name, bOutSuccess)
```

<a id="sym-569601"></a>

## PCGAttributeExtractor::CreateQuatExtractor::__anona3a4e0321802

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 259 · function

```
double PCGAttributeExtractor::CreateQuatExtractor::__anona3a4e0321802(const FQuat& Value)
```

Лямбда AST · строки 259–259

```
259 Захват лямбды — []
259 Возвращает Value.Rotator().Pitch
```

<a id="sym-569602"></a>

## PCGAttributeExtractor::CreateQuatExtractor::__anona3a4e0321902

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 260 · function

```
void PCGAttributeExtractor::CreateQuatExtractor::__anona3a4e0321902(FQuat& Value, const double& In)
```

Лямбда AST · строки 260–260

```
260 Захват лямбды — []
260 Объявляет — FRotator Temp = Value.Rotator();
260 Записывает в Temp.Pitch значение In
260 Записывает в Value значение Temp.Quaternion()
```

<a id="sym-569603"></a>

## PCGAttributeExtractor::CreateQuatExtractor::__anona3a4e0321a02

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 266 · function

```
double PCGAttributeExtractor::CreateQuatExtractor::__anona3a4e0321a02(const FQuat& Value)
```

Лямбда AST · строки 266–266

```
266 Захват лямбды — []
266 Возвращает Value.Rotator().Roll
```

<a id="sym-569604"></a>

## PCGAttributeExtractor::CreateQuatExtractor::__anona3a4e0321b02

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 267 · function

```
void PCGAttributeExtractor::CreateQuatExtractor::__anona3a4e0321b02(FQuat& Value, const double& In)
```

Лямбда AST · строки 267–267

```
267 Захват лямбды — []
267 Объявляет — FRotator Temp = Value.Rotator();
267 Записывает в Temp.Roll значение In
267 Записывает в Value значение Temp.Quaternion()
```

<a id="sym-569605"></a>

## PCGAttributeExtractor::CreateQuatExtractor::__anona3a4e0321c02

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 273 · function

```
double PCGAttributeExtractor::CreateQuatExtractor::__anona3a4e0321c02(const FQuat& Value)
```

Лямбда AST · строки 273–273

```
273 Захват лямбды — []
273 Возвращает Value.Rotator().Yaw
```

<a id="sym-569606"></a>

## PCGAttributeExtractor::CreateQuatExtractor::__anona3a4e0321d02

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 274 · function

```
void PCGAttributeExtractor::CreateQuatExtractor::__anona3a4e0321d02(FQuat& Value, const double& In)
```

Лямбда AST · строки 274–274

```
274 Захват лямбды — []
274 Объявляет — FRotator Temp = Value.Rotator();
274 Записывает в Temp.Yaw значение In
274 Записывает в Value значение Temp.Quaternion()
```

<a id="sym-569607"></a>

## PCGAttributeExtractor::CreateQuatExtractor::__anona3a4e0321e02

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 280 · function

```
FVector PCGAttributeExtractor::CreateQuatExtractor::__anona3a4e0321e02(const FQuat& Value)
```

Лямбда AST · строки 280–280

```
280 Захват лямбды — []
280 Возвращает Value.Euler()
```

<a id="sym-569608"></a>

## PCGAttributeExtractor::CreateQuatExtractor::__anona3a4e0321f02

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 281 · function

```
void PCGAttributeExtractor::CreateQuatExtractor::__anona3a4e0321f02(FQuat& Value, const FVector& In)
```

Лямбда AST · строки 281–281

```
281 Захват лямбды — []
281 Записывает в Value значение FQuat::MakeFromEuler(In)
```

<a id="sym-569609"></a>

## PCGAttributeExtractor::CreateQuatExtractor::__anona3a4e0322002

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 288 · function

```
FVector PCGAttributeExtractor::CreateQuatExtractor::__anona3a4e0322002(const FQuat& Value)
```

Лямбда AST · строки 288–288

```
288 Захват лямбды — []
288 Возвращает Value.GetForwardVector()
```

<a id="sym-569610"></a>

## PCGAttributeExtractor::CreateQuatExtractor::__anona3a4e0322102

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 294 · function

```
FVector PCGAttributeExtractor::CreateQuatExtractor::__anona3a4e0322102(const FQuat& Value)
```

Лямбда AST · строки 294–294

```
294 Захват лямбды — []
294 Возвращает Value.GetRightVector()
```

<a id="sym-569611"></a>

## PCGAttributeExtractor::CreateQuatExtractor::__anona3a4e0322202

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 300 · function

```
FVector PCGAttributeExtractor::CreateQuatExtractor::__anona3a4e0322202(const FQuat& Value)
```

Лямбда AST · строки 300–300

```
300 Захват лямбды — []
300 Возвращает Value.GetUpVector()
```

<a id="sym-569612"></a>

## PCGAttributeExtractor::CreateTransformExtractor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 307 · function

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeExtractor::CreateTransformExtractor(TUniquePtr<IPCGAttributeAccessor> InAccessor,FName Name,bool & bOutSuccess)
```

AST · строки 307–334

```
309 Записывает в bOutSuccess значение true
311 Если ((Name == PCGAttributeExtractorConstants::TransformLocation) || (Name == TEXT("Position")))
313   Возвращает MakeUnique<FPCGChainAccessor<FVector, FTransform>>(std::move(InAccessor), [](const FTransform& Value) -> FVector { return Value.GetLocation(); }, [](FTransform& Value, const FVector& In) -> void { Value.SetLocation(In); })
318 Если ((Name == PCGAttributeExtractorConstants::TransformScale) || (Name == TEXT("Scale3D")))
320   Возвращает MakeUnique<FPCGChainAccessor<FVector, FTransform>>(std::move(InAccessor), [](const FTransform& Value) -> FVector { return Value.GetScale3D(); }, [](FTransform& Value, const FVector& In) -> void { Value.SetScale3D(In); })
325 Если (Name == PCGAttributeExtractorConstants::TransformRotation)
327   Возвращает MakeUnique<FPCGChainAccessor<FQuat, FTransform>>(std::move(InAccessor), [](const FTransform& Value) -> FQuat { return Value.GetRotation(); }, [](FTransform& Value, const FQuat& In) -> void { Value.SetRotation(In); })
332 Записывает в bOutSuccess значение false
333 Возвращает InAccessor
```

<a id="sym-569613"></a>

## PCGAttributeExtractor::CreateTransformExtractor::__anona3a4e0322302

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 314 · function

```
FVector PCGAttributeExtractor::CreateTransformExtractor::__anona3a4e0322302(const FTransform& Value)
```

Лямбда AST · строки 314–314

```
314 Захват лямбды — []
314 Возвращает Value.GetLocation()
```

<a id="sym-569614"></a>

## PCGAttributeExtractor::CreateTransformExtractor::__anona3a4e0322402

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 315 · function

```
void PCGAttributeExtractor::CreateTransformExtractor::__anona3a4e0322402(FTransform& Value, const FVector& In)
```

Лямбда AST · строки 315–315

```
315 Захват лямбды — []
315 Вызывает Value.SetLocation(In)
```

<a id="sym-569615"></a>

## PCGAttributeExtractor::CreateTransformExtractor::__anona3a4e0322502

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 321 · function

```
FVector PCGAttributeExtractor::CreateTransformExtractor::__anona3a4e0322502(const FTransform& Value)
```

Лямбда AST · строки 321–321

```
321 Захват лямбды — []
321 Возвращает Value.GetScale3D()
```

<a id="sym-569616"></a>

## PCGAttributeExtractor::CreateTransformExtractor::__anona3a4e0322602

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 322 · function

```
void PCGAttributeExtractor::CreateTransformExtractor::__anona3a4e0322602(FTransform& Value, const FVector& In)
```

Лямбда AST · строки 322–322

```
322 Захват лямбды — []
322 Вызывает Value.SetScale3D(In)
```

<a id="sym-569617"></a>

## PCGAttributeExtractor::CreateTransformExtractor::__anona3a4e0322702

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 328 · function

```
FQuat PCGAttributeExtractor::CreateTransformExtractor::__anona3a4e0322702(const FTransform& Value)
```

Лямбда AST · строки 328–328

```
328 Захват лямбды — []
328 Возвращает Value.GetRotation()
```

<a id="sym-569618"></a>

## PCGAttributeExtractor::CreateTransformExtractor::__anona3a4e0322802

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 329 · function

```
void PCGAttributeExtractor::CreateTransformExtractor::__anona3a4e0322802(FTransform& Value, const FQuat& In)
```

Лямбда AST · строки 329–329

```
329 Захват лямбды — []
329 Вызывает Value.SetRotation(In)
```

<a id="sym-569619"></a>

## PCGAttributeExtractor::CreateStringExtractor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 337 · function

```
TUniquePtr<IPCGAttributeAccessor> PCGAttributeExtractor::CreateStringExtractor(TUniquePtr<IPCGAttributeAccessor> InAccessor,const FName Name,bool & bOutSuccess)
```

AST · строки 337–357

```
339 Записывает в bOutSuccess значение true
341 Если (Name == PCGAttributeExtractorConstants::StringLength)
343   Если (std::is_same_v<StringType, FString>)
345     Возвращает MakeUnique<FPCGChainAccessor<int32, FString>>(MoveTemp(InAccessor), [](const FString& Value) -> int32 { return Value.Len(); })
348   Иначе
350     Возвращает MakeUnique<FPCGChainAccessor<int32, StringType>>(MoveTemp(InAccessor), [](const StringType& Value) -> int32 { return Value.ToString().Len(); })
355 Записывает в bOutSuccess значение false
356 Возвращает InAccessor
```

<a id="sym-569620"></a>

## PCGAttributeExtractor::CreateStringExtractor::__anona3a4e0322902

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 346 · function

```
int32 PCGAttributeExtractor::CreateStringExtractor::__anona3a4e0322902(const FString& Value)
```

Лямбда AST · строки 346–346

```
346 Захват лямбды — []
346 Возвращает Value.Len()
```

<a id="sym-569621"></a>

## PCGAttributeExtractor::CreateStringExtractor::__anona3a4e0322a02

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 351 · function

```
int32 PCGAttributeExtractor::CreateStringExtractor::__anona3a4e0322a02(const StringType& Value)
```

Лямбда AST · строки 351–351

```
351 Захват лямбды — []
351 Возвращает Value.ToString().Len()
```

<a id="sym-569622"></a>

## PCGAttributeExtractor::CreateVectorExtractor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 360 · prototype

```
TUniquePtr PCGAttributeExtractor::CreateVectorExtractor(TUniquePtr<IPCGAttributeAccessor> InAccessor,FName Name,bool & bOutSuccess)
```

Комментарий исходника

```
Template instantiation for all vectors types + quat
```

<a id="sym-569623"></a>

## PCGAttributeExtractor::CreateVectorExtractor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 361 · prototype

```
TUniquePtr PCGAttributeExtractor::CreateVectorExtractor(TUniquePtr<IPCGAttributeAccessor> InAccessor,FName Name,bool & bOutSuccess)
```

Реализация для этой записи пока не установлена.

<a id="sym-569624"></a>

## PCGAttributeExtractor::CreateVectorExtractor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 362 · prototype

```
TUniquePtr PCGAttributeExtractor::CreateVectorExtractor(TUniquePtr<IPCGAttributeAccessor> InAccessor,FName Name,bool & bOutSuccess)
```

Реализация для этой записи пока не установлена.

<a id="sym-569625"></a>

## PCGAttributeExtractor::CreateVectorExtractor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 363 · prototype

```
TUniquePtr PCGAttributeExtractor::CreateVectorExtractor(TUniquePtr<IPCGAttributeAccessor> InAccessor,FName Name,bool & bOutSuccess)
```

Реализация для этой записи пока не установлена.

<a id="sym-569626"></a>

## PCGAttributeExtractor::CreateStringExtractor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 364 · prototype

```
TUniquePtr PCGAttributeExtractor::CreateStringExtractor(TUniquePtr<IPCGAttributeAccessor> InAccessor,FName Name,bool & bOutSuccess)
```

Реализация для этой записи пока не установлена.

<a id="sym-569627"></a>

## PCGAttributeExtractor::CreateStringExtractor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 365 · prototype

```
TUniquePtr PCGAttributeExtractor::CreateStringExtractor(TUniquePtr<IPCGAttributeAccessor> InAccessor,FName Name,bool & bOutSuccess)
```

Реализация для этой записи пока не установлена.

<a id="sym-569628"></a>

## PCGAttributeExtractor::CreateStringExtractor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 366 · prototype

```
TUniquePtr PCGAttributeExtractor::CreateStringExtractor(TUniquePtr<IPCGAttributeAccessor> InAccessor,FName Name,bool & bOutSuccess)
```

Реализация для этой записи пока не установлена.

<a id="sym-569629"></a>

## PCGAttributeExtractor::CreateStringExtractor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGAttributeExtractor.cpp, строка 367 · prototype

```
TUniquePtr PCGAttributeExtractor::CreateStringExtractor(TUniquePtr<IPCGAttributeAccessor> InAccessor,FName Name,bool & bOutSuccess)
```

Реализация для этой записи пока не установлена.

<a id="sym-569630"></a>

## PCGPropertyAccessor::LogErrorForInvalidObjectWrite

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGPropertyAccessor.cpp, строка 15 · function

```
void PCGPropertyAccessor::LogErrorForInvalidObjectWrite(const UClass * PropertyClass,const UClass * ObjectClass,const FSoftObjectPath & Value)
```

AST · строки 15–24

```
17 Ветка препроцессора — #if !NO_LOGGING
18   Вызывает PCGLog::LogErrorOnGraph(FText::Format( LOCTEXT("ObjectSetRangeError", "[FPCGPropertyObjectPtrAccessor::SetRange] Tried to write into an Object property of class \"{0}\" with an object of class \"{1}\" ({2}). This is invalid."), FText::FromString(PropertyClass ? PropertyClass->GetName() : NullStr), FText::FromString(ObjectClass ? ObjectClass->GetName() : NullStr), FText::FromString(Value.ToString())))
```

<a id="sym-569631"></a>

## PCGPropertyAccessor::LogErrorForInvalidClassWrite

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGPropertyAccessor.cpp, строка 26 · function

```
void PCGPropertyAccessor::LogErrorForInvalidClassWrite(const UClass * MetaClass,const UClass * ObjectMetaClass,const FSoftClassPath & Value)
```

AST · строки 26–35

```
28 Ветка препроцессора — #if !NO_LOGGING
29   Вызывает PCGLog::LogErrorOnGraph(FText::Format( LOCTEXT("ClassSetRangeError", "[FPCGPropertyObjectPtrAccessor::SetRange] Tried to write into an Class property of metaclass \"{0}\" with a class of metaclass \"{1}\" ({2}). This is invalid."), FText::FromString(MetaClass ? MetaClass->GetName() : NullStr), FText::FromString(ObjectMetaClass ? ObjectMetaClass->GetName() : NullStr), FText::FromString(Value.ToString())))
```

<a id="sym-569632"></a>

## PCGPropertyAccessor::LogErrorForInvalidEnumWrite

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGPropertyAccessor.cpp, строка 37 · function

```
void PCGPropertyAccessor::LogErrorForInvalidEnumWrite(const UEnum * Enum,const int64 Value)
```

AST · строки 37–45

```
39 Ветка препроцессора — #if !NO_LOGGING
40   Вызывает PCGLog::LogErrorOnGraph(FText::Format( LOCTEXT("EnumSetRangeError", "[FPCGEnumPropertyAccessor::SetRange] Tried to write into an Enum \"{0}\" a value \"{1}\" that is not a valid value for this enum."), FText::FromString(Enum->GetName()), Value))
```

<a id="sym-569633"></a>

## IPCGPropertyChain::IPCGPropertyChain

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGPropertyAccessor.cpp, строка 48 · function

```
IPCGPropertyChain::IPCGPropertyChain(const FProperty * Property,TArray<const FProperty * > && ExtraProperties)
```

AST · строки 48–56

```
49 Инициализирует — : PropertyChain(std::move(ExtraProperties))
52 Если (PropertyChain.IsEmpty() || PropertyChain.Last() != Property)
54   Вызывает PropertyChain.Add(Property)
```

<a id="sym-569634"></a>

## IPCGPropertyChain::GetTopPropertyStruct

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGPropertyAccessor.cpp, строка 58 · function

```
const UStruct * IPCGPropertyChain::GetTopPropertyStruct() const
```

AST · строки 58–68

```
60 Если (!PropertyChain.IsEmpty() && PropertyChain[0])
62   Возвращает PropertyChain[0]->GetOwnerStruct()
64 Иначе
66   Возвращает nullptr
```

<a id="sym-569635"></a>

## FPCGEnumPropertyAccessor::FPCGEnumPropertyAccessor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGPropertyAccessor.cpp, строка 70 · function

```
FPCGEnumPropertyAccessor::FPCGEnumPropertyAccessor(const FEnumProperty * InProperty,TArray<const FProperty * > && ExtraProperties)
```

AST · строки 70–80

```
71 Инициализирует — : Super(/*bInReadOnly=*/ false) , IPCGPropertyChain(InProperty, std::move(ExtraProperties)) , Property(InProperty)
75 Вызывает check(Property)
77 Объявляет — const UEnum* Enum = Property->GetEnum();
78 Записывает в bHasMaxValue значение Enum && Enum->ContainsExistingMax()
79 Записывает в EnumMaxValue значение bHasMaxValue ? Enum->GetMaxEnumValue() : -1
```

<a id="sym-569636"></a>

## FPCGEnumPropertyAccessor::GetRangeImpl

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGPropertyAccessor.cpp, строка 83 · function

```
bool FPCGEnumPropertyAccessor::GetRangeImpl(TArrayView<int64> OutValues,int32 Index,const IPCGAttributeAccessorKeys & Keys) const
```

AST · строки 83–89

```
85 Возвращает PCGPropertyAccessor::IterateGet(GetPropertyChain(), OutValues, Index, Keys, [this](const void* PropertyAddressData) -> Type { return Property->GetUnderlyingProperty()->GetSignedIntPropertyValue(PropertyAddressData); })
```

<a id="sym-569637"></a>

## FPCGEnumPropertyAccessor::GetRangeImpl::__anon08f9961a0102

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGPropertyAccessor.cpp, строка 86 · function

```
Type FPCGEnumPropertyAccessor::GetRangeImpl::__anon08f9961a0102(const void* PropertyAddressData)
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — [this]
87 Возвращает Property->GetUnderlyingProperty()->GetSignedIntPropertyValue(PropertyAddressData)
```

<a id="sym-569638"></a>

## FPCGEnumPropertyAccessor::SetRangeImpl

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGPropertyAccessor.cpp, строка 91 · function

```
bool FPCGEnumPropertyAccessor::SetRangeImpl(TArrayView<const int64> InValues,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags)
```

AST · строки 91–109

```
93 Объявляет — bool bWriteOK = true;
94 Объявляет — const UEnum* Enum = Property->GetEnum();
96 Объявляет — const bool bIterateOK = PCGPropertyAccessor::IterateSet(GetPropertyChain(), InValues, Index, Keys, [this, &bWriteOK, Enum](void* PropertyAddressData, const int64& Value) -> void { if (Enum && (!Enum->IsValidEnumValue(Value) || (bHasMaxValue && Value == EnumMaxValue))) { PCGPropertyAccessor::LogErrorForInvalidEnumWrite(Enum, Value); bWriteOK = false; return; } Property->GetUnderlyingProperty()->SetIntPropertyValue(PropertyAddressData, Value); });
108 Возвращает bIterateOK && bWriteOK
```

<a id="sym-569639"></a>

## FPCGEnumPropertyAccessor::SetRangeImpl::__anon08f9961a0202

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGPropertyAccessor.cpp, строка 97 · function

```
void FPCGEnumPropertyAccessor::SetRangeImpl::__anon08f9961a0202(void* PropertyAddressData, const int64& Value)
```

Лямбда AST · строки 97–106

```
96 Захват лямбды — [this, &bWriteOK, Enum]
98 Если (Enum && (!Enum->IsValidEnumValue(Value) || (bHasMaxValue && Value == EnumMaxValue)))
100   Вызывает PCGPropertyAccessor::LogErrorForInvalidEnumWrite(Enum, Value)
101   Записывает в bWriteOK значение false
102   Завершает вызов без значения
105 Вызывает Property->GetUnderlyingProperty()->SetIntPropertyValue(PropertyAddressData, Value)
```

<a id="sym-569640"></a>

## FPCGPropertyGenericAccessor::FPCGPropertyGenericAccessor

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGPropertyAccessor.cpp, строка 111 · function

```
FPCGPropertyGenericAccessor::FPCGPropertyGenericAccessor(const FProperty * InProperty,TArray<const FProperty * > && ExtraProperties)
```

AST · строки 111–145

```
112 Инициализирует — : Super(/*bInReadOnly=*/ false, static_cast<int16>(EPCGMetadataTypes::Unknown)) , IPCGPropertyChain(InProperty, std::move(ExtraProperties)) , Property(InProperty)
116 Вызывает check(Property)
117 Записывает в UnderlyingDesc значение FPCGMetadataAttributeDesc::CreateFromProperty(InProperty)
118 Записывает в UnderlyingType значение static_cast<int16>(UnderlyingDesc.ValueType)
121 Вызывает check(UnderlyingDesc.IsValid())
123 Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
125   Записывает в ObjectProperty значение CastField<FObjectProperty>(ArrayProperty->Inner)
127 Иначе
127   Если (const FSetProperty* SetProperty = CastField<FSetProperty>(Property))
129     Записывает в ObjectProperty значение CastField<FObjectProperty>(SetProperty->ElementProp)
131   Иначе
131     Если (const FMapProperty* MapProperty = CastField<FMapProperty>(Property))
133       Записывает в KeyObjectProperty значение CastField<FObjectProperty>(MapProperty->KeyProp)
134       Записывает в ObjectProperty значение CastField<FObjectProperty>(MapProperty->ValueProp)
136     Иначе
138       Записывает в ObjectProperty значение CastField<FObjectProperty>(Property)
141 Записывает в ClassProperty значение CastField<FClassProperty>(ObjectProperty)
142 Записывает в KeyClassProperty значение CastField<FClassProperty>(KeyObjectProperty)
144 Записывает в bNeedSlowPath значение ObjectProperty || KeyObjectProperty
```

<a id="sym-569641"></a>

## FPCGPropertyGenericAccessor::SupportsGet

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGPropertyAccessor.cpp, строка 147 · function

```
bool FPCGPropertyGenericAccessor::SupportsGet(const PCG::Private::FOutValues & OutValues) const
```

AST · строки 147–158

```
149 Объявляет — using namespace PCG::Private;
150 Если (OutValues.IsType<FOutValuesByPtr>())
152   Возвращает UnderlyingDesc.IsValid() && UnderlyingDesc.IsSingleValue()
154 Иначе
156   Возвращает Super::SupportsGet(OutValues)
```

<a id="sym-569642"></a>

## FPCGPropertyGenericAccessor::SupportsSet

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGPropertyAccessor.cpp, строка 160 · function

```
bool FPCGPropertyGenericAccessor::SupportsSet(const PCG::Private::FInValues & InValues) const
```

AST · строки 160–171

```
162 Объявляет — using namespace PCG::Private;
163 Если (InValues.IsType<FInValuesByPtr>())
165   Возвращает UnderlyingDesc.IsValid() && UnderlyingDesc.IsSingleValue()
167 Иначе
169   Возвращает Super::SupportsSet(InValues)
```

<a id="sym-569643"></a>

## FPCGPropertyGenericAccessor::GetRangeVirtual

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGPropertyAccessor.cpp, строка 173 · function

```
bool FPCGPropertyGenericAccessor::GetRangeVirtual(PCG::Private::FOutValues OutValues,int32 Count,int32 Index,const IPCGAttributeAccessorKeys & Keys) const
```

AST · строки 173–281

```
175 Объявляет — TArray<const void*, TInlineAllocator<256>> ContainerKeys;
176 Вызывает PCGPropertyAccessor::GetContainerKeys(Index, Count, Keys, ContainerKeys)
177 Если (ContainerKeys.IsEmpty())
179   Возвращает false
183 Объявляет — const bool bDataCanBeMemcpy = Property->HasAnyPropertyFlags(CPF_IsPlainOldData) && !Property->HasGetter();
184 Объявляет — const bool bShouldOperateOnContainer = OutValues.IsType<PCG::Private::FOutValuesByValue>() && !bDataCanBeMemcpy;
185 Вызывает PCGPropertyAccessor::AddressOffset<const void*>(GetPropertyChain(), ContainerKeys, /*bIgnoreLastProperty=*/bShouldOperateOnContainer)
188 Если (Algo::AnyOf(ContainerKeys, [](const void* Addr) { return Addr == nullptr;}))
190   Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("NullPtrContainerGet", "Some resolved objects were not assigned (null pointers), some results are discarded"))
191   Возвращает false
194 Возвращает Visit([this, Count, &ContainerKeys, bDataCanBeMemcpy](auto&& OutValues) -> bool { using T = std::decay_t<decltype(OutValues)>; if constexpr (std::is_same_v<T, PCG::Private::FOutValuesByValue> || std::is_same_v<T, PCG::Private::FOutValuesByPtr>) { if (!UnderlyingDesc.IsSingleValue()) { return false; } if constexpr(std::is_same_v<T, PCG::Private::FOutValuesByValue>) { uint8* RawOutValues = static_cast<uint8*>(OutValues.OutValues); const int32 StructSize = Property->GetElementSize(); if (bDataCanBeMemcpy) { for (int32 i = 0; i < Count; ++i) { FMemory::Memcpy(RawOutValues + i * StructSize, ContainerKeys[i], StructSize); } } else { for (int32 i = 0; i < Count; ++i) { Property->GetValue_InContainer(ContainerKeys[i], RawOutValues + i * StructSize); } } } else // if constexpr (std::is_same_v<T, PCG::Private::FOutValuesByPtr>) { FMemory::Memcpy(OutValues.OutValues.GetData(), ContainerKeys.GetData(), sizeof(const void*) * Count); } return true; } else if constexpr (std::is_same_v<T, PCG::Private::FOutValuesAsArray>) { if (!UnderlyingDesc.IsArray()) { return false; } const FArrayProperty* ArrayProperty = CastFieldChecked<const FArrayProperty>(Property); for (int32 i = 0; i < Count; ++i) { FScriptArrayHelper Helper(ArrayProperty, ContainerKeys[i]); OutValues.OutValues[i] = {Helper.GetRawPtr(), Helper.Num()}; } return true; } else if constexpr (std::is_same_v<T, PCG::Private::FOutValuesAsSet>) { if (!UnderlyingDesc.IsSet()) { return false; } for (int32 i = 0; i < Count; ++i) { new (OutValues.OutValues[i]) FScriptSetHelper(CastFieldChecked<const FSetProperty>(Property), ContainerKeys[i]); } return true; } else if constexpr (std::is_same_v<T, PCG::Private::FOutValuesAsMap>) { if (!UnderlyingDesc.IsMap()) { return false; } for (int32 i = 0; i < Count; ++i) { new (OutValues.OutValues[i]) FScriptMapHelper(CastFieldChecked<const FMapProperty>(Property), ContainerKeys[i]); } return true; } else { static_assert(!std::is_same_v<T, T>, "Missing case in the visit"); return false; } }, OutValues)
```

<a id="sym-569644"></a>

## FPCGPropertyGenericAccessor::GetRangeVirtual::__anon08f9961a0302

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGPropertyAccessor.cpp, строка 188 · function

```
FPCGPropertyGenericAccessor::GetRangeVirtual::__anon08f9961a0302(const void* Addr)
```

Лямбда AST · строки 188–188

```
188 Захват лямбды — []
188 Возвращает Addr == nullptr
```

<a id="sym-569645"></a>

## FPCGPropertyGenericAccessor::GetRangeVirtual::__anon08f9961a0402

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGPropertyAccessor.cpp, строка 195 · function

```
bool FPCGPropertyGenericAccessor::GetRangeVirtual::__anon08f9961a0402(auto&& OutValues)
```

Лямбда AST · строки 195–280

```
194 Захват лямбды — [this, Count, &ContainerKeys, bDataCanBeMemcpy]
196 Операция — using T = std::decay_t<decltype(OutValues)>;
197 Если (std::is_same_v<T, PCG::Private::FOutValuesByValue> || std::is_same_v<T, PCG::Private::FOutValuesByPtr>)
199   Если (!UnderlyingDesc.IsSingleValue())
201     Возвращает false
204   Если (std::is_same_v<T, PCG::Private::FOutValuesByValue>)
206     Объявляет — uint8* RawOutValues = static_cast<uint8*>(OutValues.OutValues);
207     Объявляет — const int32 StructSize = Property->GetElementSize();
209     Если (bDataCanBeMemcpy)
211       Цикл — for (int32 i = 0; i < Count; ++i)
213         Вызывает FMemory::Memcpy(RawOutValues + i * StructSize, ContainerKeys[i], StructSize)
216     Иначе
218       Цикл — for (int32 i = 0; i < Count; ++i)
220         Вызывает Property->GetValue_InContainer(ContainerKeys[i], RawOutValues + i * StructSize)
224   Иначе
226     Вызывает FMemory::Memcpy(OutValues.OutValues.GetData(), ContainerKeys.GetData(), sizeof(const void*) * Count)
229   Возвращает true
231 Иначе
231   Если (std::is_same_v<T, PCG::Private::FOutValuesAsArray>)
233     Если (!UnderlyingDesc.IsArray())
235       Возвращает false
238     Объявляет — const FArrayProperty* ArrayProperty = CastFieldChecked<const FArrayProperty>(Property);
239     Цикл — for (int32 i = 0; i < Count; ++i)
241       Объявляет — FScriptArrayHelper Helper(ArrayProperty, ContainerKeys[i]);
242       Записывает в OutValues.OutValues[i] значение {Helper.GetRawPtr(), Helper.Num()}
245     Возвращает true
247   Иначе
247     Если (std::is_same_v<T, PCG::Private::FOutValuesAsSet>)
249       Если (!UnderlyingDesc.IsSet())
251         Возвращает false
254       Цикл — for (int32 i = 0; i < Count; ++i)
256         Операция — new (OutValues.OutValues[i]) FScriptSetHelper(CastFieldChecked<const FSetProperty>(Property), ContainerKeys[i])
259       Возвращает true
261     Иначе
261       Если (std::is_same_v<T, PCG::Private::FOutValuesAsMap>)
263         Если (!UnderlyingDesc.IsMap())
265           Возвращает false
268         Цикл — for (int32 i = 0; i < Count; ++i)
270           Операция — new (OutValues.OutValues[i]) FScriptMapHelper(CastFieldChecked<const FMapProperty>(Property), ContainerKeys[i])
273         Возвращает true
275       Иначе
277         Операция — static_assert(!std::is_same_v<T, T>, "Missing case in the visit");
278         Возвращает false
```

<a id="sym-569646"></a>

## FPCGPropertyGenericAccessor::SetRangeVirtual

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGPropertyAccessor.cpp, строка 283 · function

```
bool FPCGPropertyGenericAccessor::SetRangeVirtual(PCG::Private::FInValues InValues,int32 Count,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags)
```

AST · строки 283–475

```
285 Объявляет — TArray<void*, TInlineAllocator<256>> ContainerKeys;
286 Вызывает PCGPropertyAccessor::GetContainerKeys(Index, Count, Keys, ContainerKeys)
287 Если (ContainerKeys.IsEmpty())
289   Возвращает false
293 Объявляет — const bool bDataCanBeMemcpy = Property->HasAnyPropertyFlags(CPF_IsPlainOldData) && !Property->HasSetter();
294 Объявляет — const bool bShouldOperateOnContainer = InValues.IsType<PCG::Private::FInValuesByValue>() && !bDataCanBeMemcpy;
295 Вызывает PCGPropertyAccessor::AddressOffset<void*>(GetPropertyChain(), ContainerKeys, /*bIgnoreLastProperty=*/bShouldOperateOnContainer)
298 Если (Algo::AnyOf(ContainerKeys, [](const void* Addr) { return Addr == nullptr;}))
300   Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("NullPtrContainerSet", "Some resolved objects were not assigned (null pointers), some results are discarded"))
301   Возвращает false
304 Возвращает Visit([this, Count, &ContainerKeys, bDataCanBeMemcpy](auto&& InValues) -> bool { using T = std::decay_t<decltype(InValues)>; if constexpr (std::is_same_v<T, PCG::Private::FInValuesByValue>) { if (!UnderlyingDesc.IsSingleValue()) { return false; } check(InValues.Count == Count); // Forced to go the slow path for objects if (bNeedSlowPath) { return SetRange_Objects_Values(InValues, ContainerKeys); } const uint8* RawInValues = static_cast<const uint8*>(InValues.InValues); const int32 StructSize = Property->GetElementSize(); if (bDataCanBeMemcpy) { for (int32 i = 0; i < Count; ++i) { FMemory::Memcpy(ContainerKeys[i], RawInValues + i * StructSize, StructSize); } } else { for (int32 i = 0; i < Count; ++i) { Property->SetValue_InContainer(ContainerKeys[i], RawInValues + i * StructSize); } } return true; } else if constexpr (std::is_same_v<T, PCG::Private::FInValuesByPtr>) { if (!UnderlyingDesc.IsSingleValue()) { return false; } check(InValues.InValues.Num() == Count); // Forced to go the slow path for objects if (bNeedSlowPath) { return SetRange_Objects_Ptr(InValues, ContainerKeys); } for (int32 i = 0; i < Count; ++i) { if (InValues.InValues[i]) { Property->CopyCompleteValue(ContainerKeys[i], InValues.InValues[i]); } } return true; } else if constexpr (std::is_same_v<T, PCG::Private::FInValuesAsArray>) { if (!UnderlyingDesc.IsArray()) { return false; } bool bSuccess = true; const FArrayProperty* ArrayProperty = CastFieldChecked<const FArrayProperty>(Property); for (int32 i = 0; i < Count; ++i) { FScriptArrayHelper Helper(ArrayProperty, ContainerKeys[i]); const int32 Num = InValues.InValues[i].template Get<1>(); if (ArrayProperty->Inner->HasAnyPropertyFlags(CPF_IsPlainOldData)) { Helper.EmptyAndAddUninitializedValues(Num); } else { Helper.EmptyAndAddValues(Num); } // Forced to go the slow path for objects if (bNeedSlowPath) { bSuccess &= SetRange_Objects_Arrays(Helper, InValues, i); } else { PCG::Private::CopyArray(ArrayProperty, Helper.GetRawPtr(), InValues.InValues[i].template Get<0>(), Num); } } return bSuccess; } else if constexpr (std::is_same_v<T, PCG::Private::FInValuesAsSet>) { if (!UnderlyingDesc.IsSet()) { return false; } bool bSuccess = true; const FSetProperty* SetProperty = CastFieldChecked<const FSetProperty>(Property); for (int32 i = 0; i < Count; ++i) { FScriptSetHelper Helper(SetProperty, ContainerKeys[i]); const int32 Num = InValues.InValues[i].Num(); Helper.EmptyElements(Num); // Forced to go the slow path for objects if (bNeedSlowPath) { bSuccess &= SetRange_Objects_Sets(Helper, InValues, i); } else { for (int j = 0; j < Num; ++j) { Helper.AddElement(InValues.InValues[i][j]); } } } return bSuccess; } else if constexpr (std::is_same_v<T, PCG::Private::FInValuesAsMap>) { if (!UnderlyingDesc.IsMap()) { return false; } bool bSuccess = true; const FMapProperty* MapProperty = CastFieldChecked<const FMapProperty>(Property); for (int32 i = 0; i < Count; ++i) { FScriptMapHelper Helper(MapProperty, ContainerKeys[i]); const int32 Num = InValues.InValues[i].Num(); Helper.EmptyValues(Num); // Forced to go the slow path for objects if (bNeedSlowPath) { bSuccess &= SetRange_Objects_Maps(Helper, InValues, i); } else { for (int j = 0; j < Num; ++j) { Helper.AddPair(InValues.InValues[i][j].Key, InValues.InValues[i][j].Value); } } } return bSuccess; } else if constexpr (std::is_same_v<T, PCG::Private::FInValuesSubset>) { // Subset is unsupported. return false; } else { static_assert(!std::is_same_v<T, T>, "Missing case in the visit"); return false; } }, InValues)
```

<a id="sym-569647"></a>

## FPCGPropertyGenericAccessor::SetRangeVirtual::__anon08f9961a0502

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGPropertyAccessor.cpp, строка 298 · function

```
FPCGPropertyGenericAccessor::SetRangeVirtual::__anon08f9961a0502(const void* Addr)
```

Лямбда AST · строки 298–298

```
298 Захват лямбды — []
298 Возвращает Addr == nullptr
```

<a id="sym-569648"></a>

## FPCGPropertyGenericAccessor::SetRangeVirtual::__anon08f9961a0602

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGPropertyAccessor.cpp, строка 305 · function

```
bool FPCGPropertyGenericAccessor::SetRangeVirtual::__anon08f9961a0602(auto&& InValues)
```

Лямбда AST · строки 305–474

```
304 Захват лямбды — [this, Count, &ContainerKeys, bDataCanBeMemcpy]
306 Операция — using T = std::decay_t<decltype(InValues)>;
307 Если (std::is_same_v<T, PCG::Private::FInValuesByValue>)
309   Если (!UnderlyingDesc.IsSingleValue())
311     Возвращает false
314   Вызывает check(InValues.Count == Count)
317   Если (bNeedSlowPath)
319     Возвращает SetRange_Objects_Values(InValues, ContainerKeys)
322   Объявляет — const uint8* RawInValues = static_cast<const uint8*>(InValues.InValues);
323   Объявляет — const int32 StructSize = Property->GetElementSize();
325   Если (bDataCanBeMemcpy)
327     Цикл — for (int32 i = 0; i < Count; ++i)
329       Вызывает FMemory::Memcpy(ContainerKeys[i], RawInValues + i * StructSize, StructSize)
332   Иначе
334     Цикл — for (int32 i = 0; i < Count; ++i)
336       Вызывает Property->SetValue_InContainer(ContainerKeys[i], RawInValues + i * StructSize)
340   Возвращает true
342 Иначе
342   Если (std::is_same_v<T, PCG::Private::FInValuesByPtr>)
344     Если (!UnderlyingDesc.IsSingleValue())
346       Возвращает false
349     Вызывает check(InValues.InValues.Num() == Count)
352     Если (bNeedSlowPath)
354       Возвращает SetRange_Objects_Ptr(InValues, ContainerKeys)
357     Цикл — for (int32 i = 0; i < Count; ++i)
359       Если (InValues.InValues[i])
361         Вызывает Property->CopyCompleteValue(ContainerKeys[i], InValues.InValues[i])
365     Возвращает true
367   Иначе
367     Если (std::is_same_v<T, PCG::Private::FInValuesAsArray>)
369       Если (!UnderlyingDesc.IsArray())
371         Возвращает false
374       Объявляет — bool bSuccess = true;
375       Объявляет — const FArrayProperty* ArrayProperty = CastFieldChecked<const FArrayProperty>(Property);
376       Цикл — for (int32 i = 0; i < Count; ++i)
378         Объявляет — FScriptArrayHelper Helper(ArrayProperty, ContainerKeys[i]);
379         Объявляет — const int32 Num = InValues.InValues[i].template Get<1>();
380         Если (ArrayProperty->Inner->HasAnyPropertyFlags(CPF_IsPlainOldData))
382           Вызывает Helper.EmptyAndAddUninitializedValues(Num)
384         Иначе
386           Вызывает Helper.EmptyAndAddValues(Num)
390         Если (bNeedSlowPath)
392           Обновляет bSuccess операцией &= с SetRange_Objects_Arrays(Helper, InValues, i)
394         Иначе
396           Вызывает PCG::Private::CopyArray(ArrayProperty, Helper.GetRawPtr(), InValues.InValues[i].template Get<0>(), Num)
400       Возвращает bSuccess
402     Иначе
402       Если (std::is_same_v<T, PCG::Private::FInValuesAsSet>)
404         Если (!UnderlyingDesc.IsSet())
406           Возвращает false
409         Объявляет — bool bSuccess = true;
410         Объявляет — const FSetProperty* SetProperty = CastFieldChecked<const FSetProperty>(Property);
411         Цикл — for (int32 i = 0; i < Count; ++i)
413           Объявляет — FScriptSetHelper Helper(SetProperty, ContainerKeys[i]);
414           Объявляет — const int32 Num = InValues.InValues[i].Num();
415           Вызывает Helper.EmptyElements(Num)
418           Если (bNeedSlowPath)
420             Обновляет bSuccess операцией &= с SetRange_Objects_Sets(Helper, InValues, i)
422           Иначе
424             Цикл — for (int j = 0; j < Num; ++j)
426               Вызывает Helper.AddElement(InValues.InValues[i][j])
431         Возвращает bSuccess
433       Иначе
433         Если (std::is_same_v<T, PCG::Private::FInValuesAsMap>)
435           Если (!UnderlyingDesc.IsMap())
437             Возвращает false
440           Объявляет — bool bSuccess = true;
441           Объявляет — const FMapProperty* MapProperty = CastFieldChecked<const FMapProperty>(Property);
442           Цикл — for (int32 i = 0; i < Count; ++i)
444             Объявляет — FScriptMapHelper Helper(MapProperty, ContainerKeys[i]);
445             Объявляет — const int32 Num = InValues.InValues[i].Num();
446             Вызывает Helper.EmptyValues(Num)
449             Если (bNeedSlowPath)
451               Обновляет bSuccess операцией &= с SetRange_Objects_Maps(Helper, InValues, i)
453             Иначе
455               Цикл — for (int j = 0; j < Num; ++j)
457                 Вызывает Helper.AddPair(InValues.InValues[i][j].Key, InValues.InValues[i][j].Value)
462           Возвращает bSuccess
464         Иначе
464           Если (std::is_same_v<T, PCG::Private::FInValuesSubset>)
467             Возвращает false
469           Иначе
471             Операция — static_assert(!std::is_same_v<T, T>, "Missing case in the visit");
472             Возвращает false
```

<a id="sym-569649"></a>

## FPCGPropertyGenericAccessor::SetRange_Objects_Values

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGPropertyAccessor.cpp, строка 477 · function

```
bool FPCGPropertyGenericAccessor::SetRange_Objects_Values(const PCG::Private::FInValuesByValue & InValues,TArrayView<void * > ContainerKeys) const
```

AST · строки 477–499

```
479 Вызывает check(ObjectProperty)
481 Объявляет — bool bSuccess = true;
483 Объявляет — TConstArrayView<TObjectPtr<UObject>> ObjectValues = MakeConstArrayView(static_cast<const TObjectPtr<UObject>*>(InValues.InValues), InValues.Count);
484 Цикл — for (int32 i = 0; i < InValues.Count; ++i)
486   Если (!ValidateValue(ObjectValues[i], /*bUseKeyProperty=*/false))
489     Вызывает ObjectProperty->SetValue_InContainer(ContainerKeys[i], TObjectPtr<UObject>{})
490     Записывает в bSuccess значение false
492   Иначе
494     Вызывает ObjectProperty->SetValue_InContainer(ContainerKeys[i], ObjectValues[i])
498 Возвращает bSuccess
```

<a id="sym-569650"></a>

## FPCGPropertyGenericAccessor::SetRange_Objects_Ptr

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGPropertyAccessor.cpp, строка 501 · function

```
bool FPCGPropertyGenericAccessor::SetRange_Objects_Ptr(const PCG::Private::FInValuesByPtr & InValues,TArrayView<void * > ContainerKeys) const
```

AST · строки 501–523

```
503 Вызывает check(ObjectProperty)
505 Объявляет — bool bSuccess = true;
507 Цикл — for (int32 i = 0; i < InValues.InValues.Num(); ++i)
509   Объявляет — const TObjectPtr<UObject>* ObjectValue = static_cast<const TObjectPtr<UObject>*>(InValues.InValues[i]);
510   Если (!ObjectValue || !ValidateValue(*ObjectValue, /*bUseKeyProperty=*/false))
513     Вызывает ObjectProperty->SetValue_InContainer(ContainerKeys[i], TObjectPtr<UObject>{})
514     Записывает в bSuccess значение false
516   Иначе
518     Вызывает ObjectProperty->SetValue_InContainer(ContainerKeys[i], *ObjectValue)
522 Возвращает bSuccess
```

<a id="sym-569651"></a>

## FPCGPropertyGenericAccessor::SetRange_Objects_Arrays

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGPropertyAccessor.cpp, строка 525 · function

```
bool FPCGPropertyGenericAccessor::SetRange_Objects_Arrays(FScriptArrayHelper & Helper,const PCG::Private::FInValuesAsArray & InValues,int32 Index) const
```

AST · строки 525–547

```
527 Вызывает check(ObjectProperty)
529 Объявляет — bool bSuccess = true;
531 Объявляет — auto [DataPtr, ArrayNum] = InValues.InValues[Index];
532 Объявляет — TConstArrayView<TObjectPtr<UObject>> ObjectValues = MakeConstArrayView(static_cast<const TObjectPtr<UObject>*>(DataPtr), ArrayNum);
533 Цикл — for (int32 i = 0; i < ArrayNum; ++i)
535   Если (!ValidateValue(ObjectValues[i], /*bUseKeyProperty=*/false))
537     Вызывает ObjectProperty->SetValue_InContainer(Helper.GetElementPtr(i), TObjectPtr<UObject>{})
538     Записывает в bSuccess значение false
540   Иначе
542     Вызывает ObjectProperty->SetValue_InContainer(Helper.GetElementPtr(i), ObjectValues[i])
546 Возвращает bSuccess
```

<a id="sym-569652"></a>

## FPCGPropertyGenericAccessor::SetRange_Objects_Sets

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGPropertyAccessor.cpp, строка 549 · function

```
bool FPCGPropertyGenericAccessor::SetRange_Objects_Sets(FScriptSetHelper & Helper,const PCG::Private::FInValuesAsSet & InValues,int32 Index) const
```

AST · строки 549–578

```
551 Объявляет — TObjectPtr<UObject> EmptyObject{};
553 Вызывает check(ObjectProperty)
555 Объявляет — bool bSuccess = true;
557 Объявляет — TArrayView<const void*> Values = InValues.InValues[Index];
558 Цикл — for (int32 i = 0; i < Values.Num(); ++i)
560   Объявляет — const TObjectPtr<UObject>* ObjectValue = static_cast<const TObjectPtr<UObject>*>(Values[i]);
561   Если (!ValidateValue(*ObjectValue, /*bUseKeyProperty=*/false))
564     Если (bSuccess)
566       Вызывает Helper.AddElement(&EmptyObject)
569     Записывает в bSuccess значение false
571   Иначе
573     Вызывает Helper.AddElement(ObjectValue)
577 Возвращает bSuccess
```

<a id="sym-569653"></a>

## FPCGPropertyGenericAccessor::SetRange_Objects_Maps

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGPropertyAccessor.cpp, строка 580 · function

```
bool FPCGPropertyGenericAccessor::SetRange_Objects_Maps(FScriptMapHelper & Helper,const PCG::Private::FInValuesAsMap & InValues,int32 Index) const
```

AST · строки 580–609

```
582 Объявляет — TObjectPtr<UObject> EmptyObject{};
584 Вызывает check(ObjectProperty || KeyObjectProperty)
586 Объявляет — bool bSuccess = true;
588 Объявляет — TArrayView<TPair<const void*, const void*>> Values = InValues.InValues[Index];
589 Цикл — for (int32 i = 0; i < Values.Num(); ++i)
591   Объявляет — auto [Key, Value] = Values[i];
593   Если ((ObjectProperty || ClassProperty) && !ValidateValue(*static_cast<const TObjectPtr<UObject>*>(Value), /*bUseKeyProperty=*/false))
595     Записывает в Value значение &EmptyObject
596     Записывает в bSuccess значение false
599   Если ((KeyObjectProperty || KeyClassProperty) && !ValidateValue(*static_cast<const TObjectPtr<UObject>*>(Key), /*bUseKeyProperty=*/true))
601     Записывает в Key значение &EmptyObject
602     Записывает в bSuccess значение false
605   Вызывает Helper.AddPair(Key, Value)
608 Возвращает bSuccess
```

<a id="sym-569654"></a>

## FPCGPropertyGenericAccessor::ValidateValue

Plugins/PCG/Source/PCG/Private/Metadata/Accessors/PCGPropertyAccessor.cpp, строка 611 · function

```
bool FPCGPropertyGenericAccessor::ValidateValue(const TObjectPtr<UObject> & InValue,const bool bUseKeyProperty) const
```

AST · строки 611–631

```
613 Объявляет — const FObjectProperty* WorkingObjectProperty = bUseKeyProperty ? KeyObjectProperty : ObjectProperty;
614 Объявляет — const FClassProperty* WorkingClassProperty = bUseKeyProperty ? KeyClassProperty : ClassProperty;
616 Если (InValue && WorkingClassProperty)
618   Если (const UClass* Class = Cast<const UClass>(InValue.Get()); !Class || !Class->IsChildOf(WorkingClassProperty->MetaClass))
620     Вызывает PCGPropertyAccessor::LogErrorForInvalidClassWrite(WorkingClassProperty->MetaClass, Class, InValue.GetPath())
621     Возвращает false
624 Иначе
624   Если (InValue && !InValue->GetClass()->IsChildOf(WorkingObjectProperty->PropertyClass))
626     Вызывает PCGPropertyAccessor::LogErrorForInvalidObjectWrite(WorkingObjectProperty->PropertyClass, InValue->GetClass(), InValue.GetPath())
627     Возвращает false
630 Возвращает true
```

<a id="sym-569655"></a>

## PCGAttributePropertySelector::IsReservedAttributeName

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 31 · function

```
bool PCGAttributePropertySelector::IsReservedAttributeName(const FName & InName)
```

AST · строки 31–37

```
33 Возвращает InName == PCGMetadataAttributeConstants::LastAttributeName || InName == PCGMetadataAttributeConstants::LastCreatedAttributeName || InName == PCGMetadataAttributeConstants::SourceAttributeName || InName == PCGMetadataAttributeConstants::SourceNameAttributeName
```

<a id="sym-569656"></a>

## FPCGAttributePropertySelector::Serialize

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 40 · function

```
bool FPCGAttributePropertySelector::Serialize(FArchive & Ar)
```

AST · строки 40–46

```
42 Вызывает Ar.UsingCustomVersion(FPCGCustomVersion::GUID)
45 Возвращает false
```

<a id="sym-569657"></a>

## FPCGAttributePropertySelector::PostSerialize

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 48 · function

```
void FPCGAttributePropertySelector::PostSerialize(const FArchive & Ar)
```

AST с фрагментами · строки 48–62

```
50 Ветка препроцессора — #if WITH_EDITOR
51   Если (Ar.IsLoading() && Ar.IsPersistent() && !Ar.HasAnyPortFlags(PPF_Duplicate | PPF_DuplicateForPIE))
53     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Ar.CustomVer(FPCGCustomVersion::GUID) < FPCGCustomVersion::AttributePropertySelectorDeprecatePointProperties && (Selection == EPCGAttributePropertySelection::PointProperty || Selection == EPCGAttributePropertySelection::Property))
57     Вызывает SetPointProperty(PointProperty_DEPRECATED, /*bResetExtraNames=*/false)
59     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-569658"></a>

## FPCGAttributePropertySelector::ExportTextItem

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 64 · function

```
bool FPCGAttributePropertySelector::ExportTextItem(FString & ValueStr,FPCGAttributePropertySelector const & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 64–74

```
67 Объявляет — TStringBuilder<256> StringBuilder;
68 Вызывает StringBuilder.Append(PCGAttributePropertySelectorConstants::ExportTextLeftSentinel)
69 Вызывает StringBuilder.Append(ToString())
70 Вызывает StringBuilder.Append(PCGAttributePropertySelectorConstants::ExportTextRightSentinel)
72 Обновляет ValueStr операцией += с StringBuilder.ToString()
73 Возвращает true
```

<a id="sym-569659"></a>

## FPCGAttributePropertySelector::ImportTextItem

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 76 · function

```
bool FPCGAttributePropertySelector::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

AST · строки 76–101

```
78 Объявляет — const FStringView BufferView(Buffer);
80 Объявляет — using PCGAttributePropertySelectorConstants::ExportTextLeftSentinel;
81 Объявляет — using PCGAttributePropertySelectorConstants::ExportTextRightSentinel;
84 Объявляет — int32 Start = BufferView.Find(ExportTextLeftSentinel);
85 Объявляет — const int32 End = BufferView.Find(ExportTextRightSentinel);
87 Если (Start == INDEX_NONE || End == INDEX_NONE)
90   Возвращает false
94 Обновляет Start операцией += с ExportTextLeftSentinel.Len()
96 Вызывает Update(FString(BufferView.SubStr(Start, End - Start)))
99 Обновляет Buffer операцией += с (End + ExportTextRightSentinel.Len())
100 Возвращает true
```

<a id="sym-569660"></a>

## FPCGAttributePropertySelector::GetName

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 103 · function

```
FName FPCGAttributePropertySelector::GetName() const
```

AST · строки 103–129

```
105 Выбор ветви — switch (GetSelection())
107   Ветка EPCGAttributePropertySelection::ExtraProperty
109     Если (const UEnum* EnumPtr = StaticEnum<EPCGExtraProperties>())
111       Возвращает FName(EnumPtr->GetNameStringByValue((int64)ExtraProperty))
113     Иначе
115       Возвращает NAME_None
118   Ветка EPCGAttributePropertySelection::Attribute
120     Возвращает GetAttributeName()
122   Ветка EPCGAttributePropertySelection::Property
124     Возвращает GetPropertyName()
126   Ветка default
127     Возвращает NAME_None
```

<a id="sym-569661"></a>

## FPCGAttributePropertySelector::SetAttributeName

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 131 · function

```
bool FPCGAttributePropertySelector::SetAttributeName(FName InAttributeName,bool bResetExtraNames)
```

AST · строки 131–147

```
133 Объявляет — bool bHasChanged = false;
134 Если (bResetExtraNames)
136   Обновляет bHasChanged операцией |= с ResetExtraNames()
139 Если (Selection != EPCGAttributePropertySelection::Attribute || GetAttributeName() != InAttributeName)
141   Записывает в Selection значение EPCGAttributePropertySelection::Attribute
142   Записывает в AttributeName значение InAttributeName
143   Записывает в bHasChanged значение true
146 Возвращает bHasChanged
```

<a id="sym-569662"></a>

## FPCGAttributePropertySelector::SetDomainName

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 149 · function

```
bool FPCGAttributePropertySelector::SetDomainName(FName InDomainName,bool bResetExtraNames)
```

AST · строки 149–164

```
151 Объявляет — bool bHasChanged = false;
152 Если (bResetExtraNames)
154   Обновляет bHasChanged операцией |= с ResetExtraNames()
157 Если (GetDomainName() != InDomainName)
159   Записывает в DomainName значение InDomainName
160   Записывает в bHasChanged значение true
163 Возвращает bHasChanged
```

<a id="sym-569663"></a>

## FPCGAttributePropertySelector::SetPropertyName

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 166 · function

```
bool FPCGAttributePropertySelector::SetPropertyName(FName InPropertyName,bool bResetExtraNames)
```

AST · строки 166–182

```
168 Объявляет — bool bHasChanged = false;
169 Если (bResetExtraNames)
171   Обновляет bHasChanged операцией |= с ResetExtraNames()
174 Если (Selection != EPCGAttributePropertySelection::Property || GetPropertyName() != InPropertyName)
176   Записывает в Selection значение EPCGAttributePropertySelection::Property
177   Записывает в PropertyName значение InPropertyName
178   Записывает в bHasChanged значение true
181 Возвращает bHasChanged
```

<a id="sym-569664"></a>

## FPCGAttributePropertySelector::SetPointProperty

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 184 · function

```
bool FPCGAttributePropertySelector::SetPointProperty(EPCGPointProperties InPointProperty,bool bResetExtraNames)
```

AST с фрагментами · строки 184–199

```
186 Объявляет — UEnum* EnumPtr = StaticEnum<EPCGPointProperties>();
187 Вызывает check(EnumPtr)
189 Объявляет — const bool bHasChanged = SetPropertyName(*EnumPtr->GetNameStringByValue(static_cast<int64>(InPointProperty)), bResetExtraNames);
191 Ветка препроцессора — #if WITH_EDITOR
192   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Not doing this will break the CDO for all nodes that set this explicitly in their constructor. PointProperty_DEPRECATED = InPointProperty;
195   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
198 Возвращает bHasChanged
```

<a id="sym-569665"></a>

## FPCGAttributePropertySelector::SetExtraProperty

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 201 · function

```
bool FPCGAttributePropertySelector::SetExtraProperty(EPCGExtraProperties InExtraProperty,bool bResetExtraNames)
```

AST · строки 201–217

```
203 Объявляет — bool bHasChanged = false;
204 Если (bResetExtraNames)
206   Обновляет bHasChanged операцией |= с ResetExtraNames()
209 Если (Selection != EPCGAttributePropertySelection::ExtraProperty || InExtraProperty != ExtraProperty)
211   Записывает в Selection значение EPCGAttributePropertySelection::ExtraProperty
212   Записывает в ExtraProperty значение InExtraProperty
213   Записывает в bHasChanged значение true
216 Возвращает bHasChanged
```

<a id="sym-569666"></a>

## FPCGAttributePropertySelector::GetDomainString

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 219 · function

```
FString FPCGAttributePropertySelector::GetDomainString(bool bAddLeadingQualifier) const
```

AST · строки 219–235

```
221 Объявляет — const FName Domain = GetDomainName();
222 Если (Domain == NAME_None)
224   Возвращает FString{}
227 Если (bAddLeadingQualifier)
229   Возвращает FString(PCGAttributePropertySelectorConstants::DomainPrefix) + Domain.ToString()
231 Иначе
233   Возвращает Domain.ToString()
```

<a id="sym-569667"></a>

## FPCGAttributePropertySelector::GetAttributePropertyString

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 237 · function

```
FString FPCGAttributePropertySelector::GetAttributePropertyString(bool bAddPropertyQualifier) const
```

AST · строки 237–249

```
239 Объявляет — const FName Name = GetName();
241 Если (bAddPropertyQualifier && Selection != EPCGAttributePropertySelection::Attribute && Name != NAME_None)
243   Возвращает FString(PCGAttributePropertySelectorConstants::PropertyPrefix) + Name.ToString()
245 Иначе
247   Возвращает Name.ToString()
```

<a id="sym-569668"></a>

## FPCGAttributePropertySelector::GetAttributePropertyAccessorsString

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 251 · function

```
FString FPCGAttributePropertySelector::GetAttributePropertyAccessorsString(bool bAddLeadingSeparator) const
```

AST · строки 251–267

```
253 Если (!ExtraNames.IsEmpty())
255   Объявляет — FString LeadingSeparatorString;
256   Если (bAddLeadingSeparator)
258     Записывает в LeadingSeparatorString значение FString(PCGAttributePropertySelectorConstants::ExtraSeparator)
261   Возвращает LeadingSeparatorString + FString::Join(ExtraNames, PCGAttributePropertySelectorConstants::ExtraSeparator)
263 Иначе
265   Возвращает FString()
```

<a id="sym-569669"></a>

## FPCGAttributePropertySelector::ToString

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 269 · function

```
FString FPCGAttributePropertySelector::ToString(bool bSkipDomain) const
```

AST · строки 269–283

```
271 Объявляет — const FString Domain = !bSkipDomain ? GetDomainString(/*bAddLeadingQualifier=*/true) : FString{};
272 Объявляет — const FString Attribute = GetAttributePropertyString(/*bAddPropertyQualifier=*/true);
273 Объявляет — const FString Accessors = GetAttributePropertyAccessorsString(/*bAddLeadingSeparator*/true);
275 Если (Domain.IsEmpty())
277   Возвращает Attribute + Accessors
279 Иначе
281   Возвращает Domain + PCGAttributePropertySelectorConstants::ExtraSeparator + Attribute + Accessors
```

<a id="sym-569670"></a>

## FPCGAttributePropertySelector::operator ==

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 285 · function

```
bool FPCGAttributePropertySelector::operator ==(const FPCGAttributePropertySelector & Other) const
```

Возвращает результат IsSame с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–288

```
287 Возвращает IsSame(Other)
```

<a id="sym-569671"></a>

## FPCGAttributePropertySelector::IsSame

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 290 · function

```
bool FPCGAttributePropertySelector::IsSame(const FPCGAttributePropertySelector & Other,bool bIncludeExtraNames) const
```

AST · строки 290–308

```
292 Если (GetSelection() != Other.GetSelection() || DomainName != Other.DomainName || (bIncludeExtraNames && ExtraNames != Other.ExtraNames))
294   Возвращает false
297 Выбор ветви — switch (GetSelection())
299   Ветка EPCGAttributePropertySelection::Attribute
300     Возвращает GetAttributeName() == Other.GetAttributeName()
301   Ветка EPCGAttributePropertySelection::Property
302     Возвращает GetPropertyName() == Other.GetPropertyName()
303   Ветка EPCGAttributePropertySelection::ExtraProperty
304     Возвращает ExtraProperty == Other.ExtraProperty
305   Ветка default
306     Возвращает false
```

<a id="sym-569672"></a>

## FPCGAttributePropertySelector::ImportFromOtherSelector

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 310 · function

```
void FPCGAttributePropertySelector::ImportFromOtherSelector(const FPCGAttributePropertySelector & InOther)
```

AST · строки 310–331

```
312 Записывает в Selection значение InOther.GetSelection()
313 Записывает в DomainName значение InOther.GetDomainName()
315 Выбор ветви — switch (GetSelection())
317   Ветка EPCGAttributePropertySelection::Attribute
318     Вызывает SetAttributeName(InOther.GetAttributeName())
319     Выходит из ближайшего цикла или switch — break;
320   Ветка EPCGAttributePropertySelection::Property
321     Вызывает SetPropertyName(InOther.GetPropertyName())
322     Выходит из ближайшего цикла или switch — break;
323   Ветка EPCGAttributePropertySelection::ExtraProperty
324     Вызывает SetExtraProperty(InOther.GetExtraProperty())
325     Выходит из ближайшего цикла или switch — break;
326   Ветка default
327     Выходит из ближайшего цикла или switch — break;
330 Записывает в ExtraNames значение InOther.GetExtraNames()
```

<a id="sym-569673"></a>

## FPCGAttributePropertySelector::IsValid

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 333 · function

```
bool FPCGAttributePropertySelector::IsValid() const
```

AST · строки 333–346

```
335 Объявляет — const FName ThisAttributeName = GetName();
336 Объявляет — static const FName EmptyName = TEXT("");
338 Если (!ExtraNames.IsEmpty() && ThisAttributeName == EmptyName)
340   Возвращает false
343 Возвращает (Selection != EPCGAttributePropertySelection::Attribute) || PCGAttributePropertySelector::IsReservedAttributeName(ThisAttributeName) || FPCGMetadataAttributeBase::IsValidName(ThisAttributeName)
```

<a id="sym-569674"></a>

## FPCGAttributePropertySelector::Reset

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 348 · function

```
bool FPCGAttributePropertySelector::Reset()
```

AST · строки 348–354

```
350 Объявляет — static const FPCGAttributePropertySelector EmptySelector{};
351 Объявляет — const bool bHasChanged = EmptySelector != *this;
352 Записывает в *this значение EmptySelector
353 Возвращает bHasChanged
```

<a id="sym-569675"></a>

## FPCGAttributePropertySelector::ResetExtraNames

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 356 · function

```
bool FPCGAttributePropertySelector::ResetExtraNames()
```

AST · строки 356–367

```
358 Если (!ExtraNames.IsEmpty())
360   Вызывает ExtraNames.Empty()
361   Возвращает true
363 Иначе
365   Возвращает false
```

<a id="sym-569676"></a>

## FPCGAttributePropertySelector::Update

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 369 · function

```
bool FPCGAttributePropertySelector::Update(const FStringView NewValue)
```

AST с фрагментами · строки 369–430

```
371 Если (NewValue.IsEmpty())
373   Возвращает Reset()
376 Объявляет — TArray<FString> NewValues;
377 Вызывает UE::String::ParseTokens( NewValue, FStringView(PCGAttributePropertySelectorConstants::ExtraSeparator), [&NewValues](FStringView Token) { NewValues.Emplace(Token); }, UE::String::EParseTokensOptions::IgnoreCase )
384 Вызывает check(!NewValues.IsEmpty())
387 Объявляет — const bool bHasDomainName = NewValues[0].Len() > 1 && NewValues[0][0] == PCGAttributePropertySelectorConstants::DomainPrefixChar && !PCGAttributePropertySelector::IsReservedAttributeName(*NewValues[0]);
388 Объявляет — const int32 PropertyIndex = bHasDomainName ? 1 : 0;
389 Объявляет — const bool bHasProperty = NewValues.Num() > PropertyIndex && !NewValues[PropertyIndex].IsEmpty() && NewValues[PropertyIndex][0] == PCGAttributePropertySelectorConstants::PropertyPrefixChar;
391 Объявляет — const int32 ExtraNameIndex = PropertyIndex + 1;
393 Объявляет — TArray<FString> ExtraNamesTemp;
394 Если (NewValues.Num() > ExtraNameIndex)
396   Вызывает ExtraNamesTemp.Append(&NewValues[ExtraNameIndex], NewValues.Num() - ExtraNameIndex)
399 Объявляет — bool bHasChanged = ExtraNamesTemp != ExtraNames;
400 Записывает в ExtraNames значение MoveTemp(ExtraNamesTemp)
402 Объявляет — const FName NewDomainName = bHasDomainName ? FName{*NewValues[0].RightChop(1)} : FName{NAME_None};
403 Обновляет bHasChanged операцией |= с SetDomainName(NewDomainName, /*bResetExtraNames=*/ false)
405 Если (NewValues.Num() <= PropertyIndex)
407   Возвращает SetAttributeName(NAME_None, /*bResetExtraNames=*/ false) || bHasChanged
410 Если (bHasProperty)
412   Объявляет — const FString NewNameWithoutPrefix = NewValues[PropertyIndex].RightChop(1);
413   Объявляет — const UEnum* EnumPtr = StaticEnum<EPCGExtraProperties>();
414   Вызывает check(EnumPtr)
416   Объявляет — const int32 Index = EnumPtr->GetIndexByNameString(NewNameWithoutPrefix);
417   Если (Index != INDEX_NONE)
419     Возвращает SetExtraProperty(static_cast<EPCGExtraProperties>(EnumPtr->GetValueByIndex(Index)), /*bResetExtraNames=*/ false) || bHasChanged
421   Иначе
423     Возвращает SetPropertyName(*NewNameWithoutPrefix, /*bResetExtraNames=*/ false) || bHasChanged
426 Иначе
428   Возвращает SetAttributeName(*NewValues[PropertyIndex], /*bResetExtraNames=*/ false) || bHasChanged
```

<a id="sym-569677"></a>

## FPCGAttributePropertySelector::Update::__anon270a66270102

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 380 · function

```
FPCGAttributePropertySelector::Update::__anon270a66270102(FStringView Token)
```

Лямбда AST · строки 380–380

```
380 Захват лямбды — [&NewValues]
380 Вызывает NewValues.Emplace(Token)
```

<a id="sym-569678"></a>

## FPCGAttributePropertySelector::Update

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 432 · function

```
bool FPCGAttributePropertySelector::Update(const char * NewValue)
```

AST · строки 432–436

```
434 Объявляет — FString Temp(NewValue);
435 Возвращает Update(MakeStringView(Temp))
```

<a id="sym-569679"></a>

## FPCGAttributePropertySelector::AddToCrc

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 438 · function

```
void FPCGAttributePropertySelector::AddToCrc(FArchiveCrc32 & Ar) const
```

AST · строки 438–459

```
440 Объявляет — EPCGAttributePropertySelection RealSelection = GetSelection();
441 Операция — Ar << RealSelection
442 Операция — Ar << const_cast<FName&>(DomainName)
443 Операция — Ar << const_cast<TArray<FString>&>(ExtraNames)
445 Выбор ветви — switch (RealSelection)
447   Ветка EPCGAttributePropertySelection::Attribute
448     Операция — Ar << const_cast<FName&>(AttributeName)
449     Выходит из ближайшего цикла или switch — break;
450   Ветка EPCGAttributePropertySelection::Property
451     Операция — Ar << const_cast<FName&>(PropertyName)
452     Выходит из ближайшего цикла или switch — break;
453   Ветка EPCGAttributePropertySelection::ExtraProperty
454     Операция — Ar << ExtraProperty
455     Выходит из ближайшего цикла или switch — break;
456   Ветка default
457     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-569680"></a>

## GetTypeHash

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 461 · function

```
uint32 GetTypeHash(const FPCGAttributePropertySelector & Selector)
```

AST · строки 461–486

```
463 Объявляет — uint32 Hash = HashCombine(GetTypeHash(Selector.Selection), GetTypeHash(Selector.DomainName));
465 Выбор ветви — switch (Selector.GetSelection())
467   Ветка EPCGAttributePropertySelection::Attribute
468     Записывает в Hash значение HashCombine(Hash, GetTypeHash(Selector.AttributeName))
469     Выходит из ближайшего цикла или switch — break;
470   Ветка EPCGAttributePropertySelection::Property
471     Записывает в Hash значение HashCombine(Hash, GetTypeHash(Selector.PropertyName))
472     Выходит из ближайшего цикла или switch — break;
473   Ветка EPCGAttributePropertySelection::ExtraProperty
474     Записывает в Hash значение HashCombine(Hash, GetTypeHash(Selector.ExtraProperty))
475     Выходит из ближайшего цикла или switch — break;
476   Ветка default
477     Выходит из ближайшего цикла или switch — break;
480 Перебор — for (const FString& ExtraName : Selector.ExtraNames)
482   Записывает в Hash значение HashCombine(Hash, GetTypeHash(ExtraName))
485 Возвращает Hash
```

<a id="sym-569681"></a>

## FPCGAttributePropertySelector::GetPointProperty

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 488 · function

```
EPCGPointProperties FPCGAttributePropertySelector::GetPointProperty() const
```

AST · строки 488–502

```
490 Объявляет — UEnum* EnumPtr = StaticEnum<EPCGPointProperties>();
491 Вызывает check(EnumPtr)
493 Объявляет — const int32 Index = EnumPtr->GetIndexByName(PropertyName);
494 Если (Index != INDEX_NONE)
496   Возвращает static_cast<EPCGPointProperties>(EnumPtr->GetValueByIndex(Index))
498 Иначе
500   Возвращает EPCGPointProperties::Invalid
```

<a id="sym-569682"></a>

## FPCGAttributePropertySelector::IsBasicAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 504 · function

```
bool FPCGAttributePropertySelector::IsBasicAttribute() const
```

AST · строки 504–507

```
506 Возвращает Selection == EPCGAttributePropertySelection::Attribute && ExtraNames.IsEmpty()
```

<a id="sym-569683"></a>

## FPCGAttributePropertyInputSelector::FPCGAttributePropertyInputSelector

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 511 · function

```
FPCGAttributePropertyInputSelector::FPCGAttributePropertyInputSelector()
```

Выполняет присваивание AttributeName из PCGMetadataAttributeConstants::LastAttributeName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 511–514

```
513 Записывает в AttributeName значение PCGMetadataAttributeConstants::LastAttributeName
```

<a id="sym-569684"></a>

## FPCGAttributePropertyInputSelector::CopyAndFixLast

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 516 · function

```
FPCGAttributePropertyInputSelector FPCGAttributePropertyInputSelector::CopyAndFixLast(const UPCGData * InData) const
```

AST · строки 516–540

```
518 Если (Selection == EPCGAttributePropertySelection::Attribute)
521   Если (AttributeName == PCGMetadataAttributeConstants::LastAttributeName && InData && InData->HasCachedLastSelector())
523     Объявляет — FPCGAttributePropertyInputSelector Selector = InData->GetCachedLastSelector();
524     Вызывает Selector.ExtraNames.Append(ExtraNames)
525     Возвращает Selector
527   Иначе
527     Если (AttributeName == PCGMetadataAttributeConstants::LastCreatedAttributeName && InData)
529       Если (const UPCGMetadata* Metadata = PCGMetadataHelpers::GetConstMetadata(InData))
531         Объявляет — FPCGAttributePropertyInputSelector Selector;
532         Вызывает Selector.SetAttributeName(Metadata->GetLatestAttributeNameOrNone())
533         Вызывает Selector.ExtraNames.Append(ExtraNames)
534         Возвращает Selector
539 Возвращает *this
```

<a id="sym-569685"></a>

## FPCGAttributePropertyInputSelector::SerializeFromMismatchedTag

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 542 · function

```
bool FPCGAttributePropertyInputSelector::SerializeFromMismatchedTag(const struct FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 542–558

```
544 Если (Tag.GetType().IsStruct(FPCGAttributePropertySelector::StaticStruct()->GetFName()))
546   Вызывает FPCGAttributePropertyInputSelector::StaticStruct()->SerializeItem(Slot, this, nullptr)
547   Возвращает true
549 Иначе
549   Если (Tag.GetType().GetName() == NAME_NameProperty)
551     Объявляет — FName Value;
552     Операция — Slot << Value
553     Вызывает SetAttributeName(Value)
554     Возвращает true
557 Возвращает false
```

<a id="sym-569686"></a>

## FPCGAttributePropertyInputSelector::ApplyDeprecation

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 560 · function

```
void FPCGAttributePropertyInputSelector::ApplyDeprecation(int32 InPCGCustomVersion)
```

AST · строки 560–566

```
562 Если ((InPCGCustomVersion < FPCGCustomVersion::UpdateAttributePropertyInputSelector) && (Selection == EPCGAttributePropertySelection::Attribute) && (AttributeName == PCGMetadataAttributeConstants::LastAttributeName))
564   Записывает в AttributeName значение PCGMetadataAttributeConstants::LastCreatedAttributeName
```

<a id="sym-569687"></a>

## FPCGAttributePropertyOutputNoSourceSelector::SerializeFromMismatchedTag

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 570 · function

```
bool FPCGAttributePropertyOutputNoSourceSelector::SerializeFromMismatchedTag(const struct FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 570–586

```
572 Если (Tag.GetType().IsStruct(FPCGAttributePropertySelector::StaticStruct()->GetFName()))
574   Вызывает StaticStruct()->SerializeItem(Slot, this, nullptr)
575   Возвращает true
577 Иначе
577   Если (Tag.GetType().GetName() == NAME_NameProperty)
579     Объявляет — FName Value;
580     Операция — Slot << Value
581     Вызывает SetAttributeName(Value)
582     Возвращает true
585 Возвращает false
```

<a id="sym-569688"></a>

## FPCGAttributePropertyOutputSelector::FPCGAttributePropertyOutputSelector

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 588 · function

```
FPCGAttributePropertyOutputSelector::FPCGAttributePropertyOutputSelector()
```

Выполняет присваивание AttributeName из PCGMetadataAttributeConstants::SourceAttributeName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 588–591

```
590 Записывает в AttributeName значение PCGMetadataAttributeConstants::SourceAttributeName
```

<a id="sym-569689"></a>

## FPCGAttributePropertyOutputSelector::CopyAndFixSource

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 593 · function

```
FPCGAttributePropertyOutputSelector FPCGAttributePropertyOutputSelector::CopyAndFixSource(const FPCGAttributePropertyInputSelector * InSourceSelector,const UPCGData * InOptionalData) const
```

AST · строки 593–625

```
595 Если (Selection == EPCGAttributePropertySelection::Attribute)
598   Если (AttributeName == PCGMetadataAttributeConstants::SourceAttributeName && InSourceSelector)
600     Объявляет — FPCGAttributePropertyOutputSelector Selector = FPCGAttributePropertySelector::CreateFromOtherSelector<FPCGAttributePropertyOutputSelector>(*InSourceSelector);
601     Вызывает Selector.ExtraNames.Append(ExtraNames)
602     Возвращает Selector
604   Иначе
604     Если (AttributeName == PCGMetadataAttributeConstants::SourceNameAttributeName && InSourceSelector)
606       Объявляет — FPCGAttributePropertyOutputSelector Selector;
607       Вызывает Selector.SetAttributeName(InSourceSelector->GetName())
608       Вызывает Selector.ExtraNames.Append(ExtraNames)
609       Возвращает Selector
612     Иначе
612       Если (AttributeName == PCGMetadataAttributeConstants::LastCreatedAttributeName && InOptionalData)
614         Если (const UPCGMetadata* Metadata = PCGMetadataHelpers::GetConstMetadata(InOptionalData))
616           Объявляет — FPCGAttributePropertyOutputSelector Selector;
617           Вызывает Selector.SetAttributeName(Metadata->GetLatestAttributeNameOrNone())
618           Вызывает Selector.ExtraNames.Append(ExtraNames)
619           Возвращает Selector
624 Возвращает *this
```

<a id="sym-569690"></a>

## UPCGAttributePropertySelectorBlueprintHelpers::SetPointProperty

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 629 · function

```
bool UPCGAttributePropertySelectorBlueprintHelpers::SetPointProperty(FPCGAttributePropertySelector & Selector,EPCGPointProperties InPointProperty,bool bResetExtraNames)
```

Возвращает результат Selector.SetPointProperty с аргументами InPointProperty, bResetExtraNames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 629–632

```
631 Возвращает Selector.SetPointProperty(InPointProperty, bResetExtraNames)
```

<a id="sym-569691"></a>

## UPCGAttributePropertySelectorBlueprintHelpers::SetAttributeName

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 634 · function

```
bool UPCGAttributePropertySelectorBlueprintHelpers::SetAttributeName(FPCGAttributePropertySelector & Selector,FName InAttributeName,bool bResetExtraNames)
```

Возвращает результат Selector.SetAttributeName с аргументами InAttributeName, bResetExtraNames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 634–637

```
636 Возвращает Selector.SetAttributeName(InAttributeName, bResetExtraNames)
```

<a id="sym-569692"></a>

## UPCGAttributePropertySelectorBlueprintHelpers::SetPropertyName

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 639 · function

```
bool UPCGAttributePropertySelectorBlueprintHelpers::SetPropertyName(FPCGAttributePropertySelector & Selector,FName InPropertyName,bool bResetExtraNames)
```

Возвращает результат Selector.SetPropertyName с аргументами InPropertyName, bResetExtraNames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 639–642

```
641 Возвращает Selector.SetPropertyName(InPropertyName, bResetExtraNames)
```

<a id="sym-569693"></a>

## UPCGAttributePropertySelectorBlueprintHelpers::SetDomainName

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 644 · function

```
bool UPCGAttributePropertySelectorBlueprintHelpers::SetDomainName(FPCGAttributePropertySelector & Selector,FName InDomainName,bool bResetExtraNames)
```

Возвращает результат Selector.SetDomainName с аргументами InDomainName, bResetExtraNames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 644–647

```
646 Возвращает Selector.SetDomainName(InDomainName, bResetExtraNames)
```

<a id="sym-569694"></a>

## UPCGAttributePropertySelectorBlueprintHelpers::SetExtraProperty

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 649 · function

```
bool UPCGAttributePropertySelectorBlueprintHelpers::SetExtraProperty(FPCGAttributePropertySelector & Selector,EPCGExtraProperties InExtraProperty,bool bResetExtraNames)
```

Возвращает результат Selector.SetExtraProperty с аргументами InExtraProperty, bResetExtraNames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 649–652

```
651 Возвращает Selector.SetExtraProperty(InExtraProperty, bResetExtraNames)
```

<a id="sym-569695"></a>

## UPCGAttributePropertySelectorBlueprintHelpers::GetSelection

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 654 · function

```
EPCGAttributePropertySelection UPCGAttributePropertySelectorBlueprintHelpers::GetSelection(const FPCGAttributePropertySelector & Selector)
```

Возвращает результат Selector.GetSelection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 654–657

```
656 Возвращает Selector.GetSelection()
```

<a id="sym-569696"></a>

## UPCGAttributePropertySelectorBlueprintHelpers::GetPointProperty

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 659 · function

```
EPCGPointProperties UPCGAttributePropertySelectorBlueprintHelpers::GetPointProperty(const FPCGAttributePropertySelector & Selector)
```

Возвращает результат Selector.GetPointProperty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 659–662

```
661 Возвращает Selector.GetPointProperty()
```

<a id="sym-569697"></a>

## UPCGAttributePropertySelectorBlueprintHelpers::GetAttributeName

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 664 · function

```
FName UPCGAttributePropertySelectorBlueprintHelpers::GetAttributeName(const FPCGAttributePropertySelector & Selector)
```

Возвращает результат Selector.GetAttributeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 664–667

```
666 Возвращает Selector.GetAttributeName()
```

<a id="sym-569698"></a>

## UPCGAttributePropertySelectorBlueprintHelpers::GetExtraProperty

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 669 · function

```
EPCGExtraProperties UPCGAttributePropertySelectorBlueprintHelpers::GetExtraProperty(const FPCGAttributePropertySelector & Selector)
```

Возвращает результат Selector.GetExtraProperty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 669–672

```
671 Возвращает Selector.GetExtraProperty()
```

<a id="sym-569699"></a>

## UPCGAttributePropertySelectorBlueprintHelpers::GetExtraNames

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 674 · function

```
const TArray<FString> & UPCGAttributePropertySelectorBlueprintHelpers::GetExtraNames(const FPCGAttributePropertySelector & Selector)
```

Возвращает результат Selector.GetExtraNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 674–677

```
676 Возвращает Selector.GetExtraNames()
```

<a id="sym-569700"></a>

## UPCGAttributePropertySelectorBlueprintHelpers::GetPropertyName

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 679 · function

```
FName UPCGAttributePropertySelectorBlueprintHelpers::GetPropertyName(const FPCGAttributePropertySelector & Selector)
```

Возвращает результат Selector.GetPropertyName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 679–682

```
681 Возвращает Selector.GetPropertyName()
```

<a id="sym-569701"></a>

## UPCGAttributePropertySelectorBlueprintHelpers::GetDomainName

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 684 · function

```
FName UPCGAttributePropertySelectorBlueprintHelpers::GetDomainName(const FPCGAttributePropertySelector & Selector)
```

Возвращает результат Selector.GetDomainName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 684–687

```
686 Возвращает Selector.GetDomainName()
```

<a id="sym-569702"></a>

## UPCGAttributePropertySelectorBlueprintHelpers::GetName

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 689 · function

```
FName UPCGAttributePropertySelectorBlueprintHelpers::GetName(const FPCGAttributePropertySelector & Selector)
```

Возвращает результат Selector.GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 689–692

```
691 Возвращает Selector.GetName()
```

<a id="sym-569703"></a>

## UPCGAttributePropertySelectorBlueprintHelpers::CopyAndFixLast

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 694 · function

```
FPCGAttributePropertyInputSelector UPCGAttributePropertySelectorBlueprintHelpers::CopyAndFixLast(const FPCGAttributePropertyInputSelector & Selector,const UPCGData * InData)
```

Возвращает результат Selector.CopyAndFixLast с аргументами InData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 694–697

```
696 Возвращает Selector.CopyAndFixLast(InData)
```

<a id="sym-569704"></a>

## UPCGAttributePropertySelectorBlueprintHelpers::CopyAndFixSource

Plugins/PCG/Source/PCG/Private/Metadata/PCGAttributePropertySelector.cpp, строка 699 · function

```
FPCGAttributePropertyOutputSelector UPCGAttributePropertySelectorBlueprintHelpers::CopyAndFixSource(const FPCGAttributePropertyOutputSelector & OutputSelector,const FPCGAttributePropertyInputSelector & InputSelector,const UPCGData * InOptionalData)
```

Возвращает результат OutputSelector.CopyAndFixSource с аргументами &InputSelector, InOptionalData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 699–702

```
701 Возвращает OutputSelector.CopyAndFixSource(&InputSelector, InOptionalData)
```

<a id="sym-569705"></a>

## PCGInlineConstant::Helpers::IsValidDefaultValueType

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 15 · function

```
bool PCGInlineConstant::Helpers::IsValidDefaultValueType(const EPCGMetadataTypes Type)
```

AST · строки 15–18

```
17 Возвращает Type != EPCGMetadataTypes::Unknown && PCGMetadataHelpers::MetadataTypeSupportsDefaultValues(Type)
```

<a id="sym-569706"></a>

## PCGInlineConstant::Helpers::GetZeroValueSerializedString

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 20 · function

```
FString PCGInlineConstant::Helpers::GetZeroValueSerializedString(const EPCGMetadataTypes InType)
```

AST · строки 20–36

```
22 Возвращает PCGMetadataAttribute::CallbackWithRightType(static_cast<uint16>(InType), []<typename T>(const T&) { const T Value = PCG::Private::MetadataTraits<T>::ZeroValue(); if constexpr (requires { TBaseStructure<T>::Get(); }) { FString Result; TBaseStructure<T>::Get()->ExportText(Result, &Value, /*Defaults=*/nullptr, /*OwnerObject=*/nullptr, PPF_None, /*ExportRootScope=*/nullptr); return Result; } else { return LexToString(Value); } })
```

<a id="sym-569707"></a>

## FPCGInlineConstantState::DefaultValuesAreEnabled

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 39 · function

```
bool FPCGInlineConstantState::DefaultValuesAreEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–42

```
41 Возвращает true
```

<a id="sym-569708"></a>

## FPCGInlineConstantState::IsPinDefaultValueEnabled

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 44 · function

```
bool FPCGInlineConstantState::IsPinDefaultValueEnabled(const FName PinLabel) const
```

AST · строки 44–47

```
46 Возвращает DefaultValueMap.Contains(PinLabel) && DefaultValues.FindProperty(PinLabel)
```

<a id="sym-569709"></a>

## FPCGInlineConstantState::IsPinDefaultValueActivated

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 49 · function

```
bool FPCGInlineConstantState::IsPinDefaultValueActivated(const FName PinLabel) const
```

AST · строки 49–52

```
51 Возвращает IsPinDefaultValueEnabled(PinLabel) && DefaultValues.IsPropertyActivated(PinLabel)
```

<a id="sym-569710"></a>

## FPCGInlineConstantState::GetPinDefaultValueType

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 54 · function

```
EPCGMetadataTypes FPCGInlineConstantState::GetPinDefaultValueType(const FName PinLabel) const
```

AST · строки 54–58

```
56 Объявляет — const FPCGPinDefaultValueInfo* DefaultValueInfo = DefaultValueMap.Find(PinLabel);
57 Возвращает DefaultValueInfo ? DefaultValueInfo->CurrentType : EPCGMetadataTypes::Unknown
```

<a id="sym-569711"></a>

## FPCGInlineConstantState::CreateDefaultValueParamData

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 60 · function

```
const UPCGParamData * FPCGInlineConstantState::CreateDefaultValueParamData(FPCGContext * InContext,const FName PropertyKey,const FName AttributeName) const
```

AST · строки 60–74

```
62 Объявляет — const FPCGPinDefaultValueInfo* DefaultValueInfo = DefaultValueMap.Find(PropertyKey);
63 Если (!DefaultValueInfo)
65   Возвращает nullptr
68 Если (!ensure(DefaultValues.GetCurrentPropertyType(PropertyKey) == DefaultValueInfo->CurrentType))
70   Возвращает nullptr
73 Возвращает DefaultValues.CreateParamData(InContext, PropertyKey, AttributeName)
```

<a id="sym-569712"></a>

## FPCGInlineConstantState::IsPinDefaultValueMetadataTypeValid

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 77 · function

```
bool FPCGInlineConstantState::IsPinDefaultValueMetadataTypeValid(const FName PinLabel,const EPCGMetadataTypes DataType) const
```

AST · строки 77–81

```
79 Объявляет — const FPCGPinDefaultValueInfo* DefaultValueInfo = DefaultValueMap.Find(PinLabel);
80 Возвращает DefaultValueInfo && (DefaultValueInfo->AvailableTypes.IsEmpty() || DefaultValueInfo->AvailableTypes.Contains(DataType))
```

<a id="sym-569713"></a>

## FPCGInlineConstantState::PinIsMapped

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 83 · function

```
bool FPCGInlineConstantState::PinIsMapped(const FName PinLabel) const
```

Возвращает результат DefaultValueMap.Contains с аргументами PinLabel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает DefaultValueMap.Contains(PinLabel)
```

<a id="sym-569714"></a>

## FPCGInlineConstantState::GetPinInitialDefaultValueType

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 88 · function

```
EPCGMetadataTypes FPCGInlineConstantState::GetPinInitialDefaultValueType(const FName PinLabel) const
```

AST · строки 88–92

```
90 Объявляет — const FPCGPinDefaultValueInfo* DefaultValueInfo = DefaultValueMap.Find(PinLabel);
91 Возвращает DefaultValueInfo ? DefaultValueInfo->InitialType : EPCGMetadataTypes::Unknown
```

<a id="sym-569715"></a>

## FPCGInlineConstantState::GetPinDefaultValueAsString

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 94 · function

```
FString FPCGInlineConstantState::GetPinDefaultValueAsString(const FName PinLabel) const
```

AST · строки 94–102

```
96 Если (PinLabel != NAME_None)
98   Возвращает DefaultValues.FindProperty(PinLabel) ? DefaultValues.GetPropertyValueAsString(PinLabel) : GetPinInitialDefaultValueString(PinLabel)
101 Возвращает FString{}
```

<a id="sym-569716"></a>

## FPCGInlineConstantState::GetPinInitialDefaultValueString

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 104 · function

```
FString FPCGInlineConstantState::GetPinInitialDefaultValueString(const FName PinLabel) const
```

AST · строки 104–112

```
106 Если (const FPCGPinDefaultValueInfo* DefaultValueInfo = PinLabel != NAME_None ? DefaultValueMap.Find(PinLabel) : nullptr)
108   Возвращает PCGInlineConstant::Helpers::GetZeroValueSerializedString(DefaultValueInfo->InitialType)
111 Возвращает FString{}
```

<a id="sym-569717"></a>

## FPCGInlineConstantState::GetDefaultValueExtraFlags

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 114 · function

```
EPCGSettingDefaultValueExtraFlags FPCGInlineConstantState::GetDefaultValueExtraFlags(const FName PinLabel) const
```

AST · строки 114–118

```
116 Объявляет — const FPCGPinDefaultValueInfo* DefaultValueInfo = DefaultValueMap.Find(PinLabel);
117 Возвращает DefaultValueInfo ? DefaultValueInfo->ExtraFlags : EPCGSettingDefaultValueExtraFlags::None
```

<a id="sym-569718"></a>

## FPCGInlineConstantState::AddDefaultValueToPin

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 120 · function

```
bool FPCGInlineConstantState::AddDefaultValueToPin(const FName PinLabel,FPCGPinDefaultValueInfo::FInitParams InitParams)
```

AST · строки 120–134

```
122 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGInlineConstantState::AddDefaultValueToPin)
124 Если (DefaultValueMap.Contains(PinLabel))
126   Возвращает false
129 Вызывает DefaultValues.CreateNewProperty(PinLabel, InitParams.InitialType)
130 Вызывает DefaultValues.SetPropertyActivated(PinLabel, InitParams.bStartActivated)
131 Вызывает DefaultValueMap.Add(PinLabel, FPCGPinDefaultValueInfo(MoveTemp(InitParams)))
133 Возвращает true
```

<a id="sym-569719"></a>

## FPCGInlineConstantState::RemoveDefaultValueFromPin

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 136 · function

```
bool FPCGInlineConstantState::RemoveDefaultValueFromPin(const FName PinLabel)
```

AST · строки 136–149

```
138 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGInlineConstantState::RemoveDefaultValueFromPin)
140 Если (!DefaultValueMap.Contains(PinLabel))
142   Возвращает false
145 Вызывает DefaultValueMap.Remove(PinLabel)
146 Вызывает DefaultValues.RemoveProperty(PinLabel)
148 Возвращает true
```

<a id="sym-569720"></a>

## FPCGInlineConstantState::ResetDefaultValues

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 151 · function

```
bool FPCGInlineConstantState::ResetDefaultValues()
```

AST · строки 151–176

```
153 Объявляет — bool bDefaultValuesReset = false;
156 Перебор — for (const TTuple<FName, FPCGPinDefaultValueInfo>& DefaultValue : DefaultValueMap)
158   Если (DefaultValue.Key != NAME_None && DefaultValues.FindProperty(DefaultValue.Key))
160     Записывает в bDefaultValuesReset значение true
161     Выходит из ближайшего цикла или switch — break;
165 Если (!bDefaultValuesReset)
167   Возвращает false
170 Перебор — for (const TTuple<FName, FPCGPinDefaultValueInfo>& DefaultValue : DefaultValueMap)
172   Вызывает ResetDefaultValueInternal(DefaultValue.Key)
175 Возвращает true
```

<a id="sym-569721"></a>

## FPCGInlineConstantState::ResetDefaultValue

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 178 · function

```
bool FPCGInlineConstantState::ResetDefaultValue(const FName PinLabel)
```

AST · строки 178–187

```
180 Если (PinLabel == NAME_None || !DefaultValues.FindProperty(PinLabel) || !DefaultValueMap.Contains(PinLabel))
182   Возвращает false
185 Вызывает ResetDefaultValueInternal(PinLabel)
186 Возвращает true
```

<a id="sym-569722"></a>

## FPCGInlineConstantState::SetPinDefaultValue

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 189 · function

```
bool FPCGInlineConstantState::SetPinDefaultValue(const FName PinLabel,const FString & DefaultValue,const bool bCreateIfNeeded)
```

AST · строки 189–211

```
191 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGInlineConstantState::SetPinDefaultValue)
193 Если (PinLabel == NAME_None)
195   Возвращает false
198 Объявляет — const FProperty* Property = DefaultValues.FindProperty(PinLabel);
199 Если (Property && DefaultValue == DefaultValues.GetPropertyValueAsString(PinLabel))
201   Возвращает false
204 Если (!Property && bCreateIfNeeded)
206   Объявляет — const EPCGMetadataTypes Type = GetPinInitialDefaultValueType(PinLabel);
207   Вызывает DefaultValues.CreateNewProperty(PinLabel, Type)
210 Возвращает DefaultValues.SetPropertyValueFromString(PinLabel, DefaultValue)
```

<a id="sym-569723"></a>

## FPCGInlineConstantState::ConvertPinDefaultValueMetadataType

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 213 · function

```
bool FPCGInlineConstantState::ConvertPinDefaultValueMetadataType(const FName PinLabel,const EPCGMetadataTypes DataType)
```

AST · строки 213–233

```
215 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGInlineConstantState::ConvertPinDefaultValueMetadataType)
217 Если (!ensure(IsPinDefaultValueActivated(PinLabel)))
219   Возвращает false
222 Если (PinLabel == NAME_None || !IsPinDefaultValueMetadataTypeValid(PinLabel, DataType))
224   Возвращает false
227 Если (DefaultValues.ConvertPropertyType(PinLabel, DataType))
229   Записывает в DefaultValueMap[PinLabel].CurrentType значение DataType
232 Возвращает true
```

<a id="sym-569724"></a>

## FPCGInlineConstantState::SetPinDefaultValueIsActivated

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 235 · function

```
bool FPCGInlineConstantState::SetPinDefaultValueIsActivated(const FName PinLabel,const bool bIsActivated)
```

AST · строки 235–250

```
237 Если (!ensure(IsPinDefaultValueEnabled(PinLabel)))
239   Возвращает false
242 Если (DefaultValues.IsPropertyActivated(PinLabel) == bIsActivated)
244   Возвращает false
247 Вызывает DefaultValues.SetPropertyActivated(PinLabel, bIsActivated)
249 Возвращает true
```

<a id="sym-569725"></a>

## FPCGInlineConstantState::ResetDefaultValueInternal

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 252 · function

```
void FPCGInlineConstantState::ResetDefaultValueInternal(const FName PinLabel)
```

AST · строки 252–265

```
254 Если (PinLabel != NAME_None && DefaultValues.FindProperty(PinLabel))
256   Если (!ensure(DefaultValueMap.Contains(PinLabel)))
258     Завершает вызов без значения
261   Вызывает DefaultValues.RemoveProperty(PinLabel)
262   Вызывает DefaultValues.CreateNewProperty(PinLabel, DefaultValueMap[PinLabel].InitialType)
263   Записывает в DefaultValueMap[PinLabel].CurrentType значение DefaultValueMap[PinLabel].InitialType
```

<a id="sym-569726"></a>

## IPCGSettingsInlineConstant::CreateDefaultValueParamData

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 268 · function

```
const UPCGParamData * IPCGSettingsInlineConstant::CreateDefaultValueParamData(FPCGContext * InContext,const FName PropertyKey,const FName AttributeName) const
```

AST · строки 268–272

```
270 Объявляет — const FPCGInlineConstantState* State = GetInlineConstantState();
271 Возвращает State ? State->CreateDefaultValueParamData(InContext, PropertyKey, AttributeName) : nullptr
```

<a id="sym-569727"></a>

## IPCGSettingsInlineConstant::DefaultValuesAreEnabled

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 274 · function

```
bool IPCGSettingsInlineConstant::DefaultValuesAreEnabled() const
```

AST · строки 274–278

```
276 Объявляет — const FPCGInlineConstantState* State = GetInlineConstantState();
277 Возвращает State && State->DefaultValuesAreEnabled()
```

<a id="sym-569728"></a>

## IPCGSettingsInlineConstant::IsPinDefaultValueEnabled

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 280 · function

```
bool IPCGSettingsInlineConstant::IsPinDefaultValueEnabled(const FName PinLabel) const
```

AST · строки 280–290

```
282 Объявляет — const FPCGInlineConstantState* State = GetInlineConstantState();
283 Если (State && State->IsPinDefaultValueEnabled(PinLabel))
285   Возвращает true
289 Возвращает PCGInlineConstant::Helpers::IsValidDefaultValueType(GetPinInitialDefaultValueType(PinLabel))
```

<a id="sym-569729"></a>

## IPCGSettingsInlineConstant::IsPinDefaultValueActivated

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 292 · function

```
bool IPCGSettingsInlineConstant::IsPinDefaultValueActivated(const FName PinLabel) const
```

AST · строки 292–303

```
294 Объявляет — const FPCGInlineConstantState* State = GetInlineConstantState();
295 Если (State && State->IsPinDefaultValueEnabled(PinLabel))
297   Возвращает State->IsPinDefaultValueActivated(PinLabel)
302 Возвращает PCGInlineConstant::Helpers::IsValidDefaultValueType(GetPinInitialDefaultValueType(PinLabel))
```

<a id="sym-569730"></a>

## IPCGSettingsInlineConstant::GetPinDefaultValueType

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 305 · function

```
EPCGMetadataTypes IPCGSettingsInlineConstant::GetPinDefaultValueType(const FName PinLabel) const
```

AST · строки 305–319

```
307 Объявляет — const FPCGInlineConstantState* State = GetInlineConstantState();
308 Если (State)
310   Объявляет — const EPCGMetadataTypes Type = State->GetPinDefaultValueType(PinLabel);
311   Если (Type != EPCGMetadataTypes::Unknown)
313     Возвращает Type
318 Возвращает GetPinInitialDefaultValueType(PinLabel)
```

<a id="sym-569731"></a>

## IPCGSettingsInlineConstant::IsPinDefaultValueMetadataTypeValid

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 322 · function

```
bool IPCGSettingsInlineConstant::IsPinDefaultValueMetadataTypeValid(const FName PinLabel,const EPCGMetadataTypes DataType) const
```

AST · строки 322–326

```
324 Объявляет — const FPCGInlineConstantState* State = GetInlineConstantState();
325 Возвращает State && State->IsPinDefaultValueMetadataTypeValid(PinLabel, DataType)
```

<a id="sym-569732"></a>

## IPCGSettingsInlineConstant::ResetDefaultValues

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 328 · function

```
void IPCGSettingsInlineConstant::ResetDefaultValues()
```

AST · строки 328–342

```
330 Если (FPCGInlineConstantState* State = GetMutableInlineConstantState())
332   Если (UPCGSettings* Settings = Cast<UPCGSettings>(this))
334     Вызывает Settings->Modify()
336     Если (State->ResetDefaultValues())
338       Вызывает Settings->OnSettingsChangedDelegate.Broadcast(Settings, EPCGChangeType::Settings)
```

<a id="sym-569733"></a>

## IPCGSettingsInlineConstant::ResetDefaultValue

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 344 · function

```
void IPCGSettingsInlineConstant::ResetDefaultValue(const FName PinLabel)
```

AST · строки 344–358

```
346 Если (FPCGInlineConstantState* State = GetMutableInlineConstantState())
348   Если (UPCGSettings* Settings = Cast<UPCGSettings>(this))
350     Вызывает Settings->Modify()
352     Если (State->ResetDefaultValue(PinLabel))
354       Вызывает Settings->OnSettingsChangedDelegate.Broadcast(Settings, EPCGChangeType::Settings)
```

<a id="sym-569734"></a>

## IPCGSettingsInlineConstant::SetPinDefaultValue

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 360 · function

```
void IPCGSettingsInlineConstant::SetPinDefaultValue(const FName PinLabel,const FString & DefaultValue,const bool bCreateIfNeeded)
```

AST · строки 360–378

```
362 Если (FPCGInlineConstantState* State = GetMutableInlineConstantState())
364   Объявляет — UPCGSettings* Settings = Cast<UPCGSettings>(this);
365   Если (Settings)
367     Вызывает Settings->Modify()
370   Если (State->SetPinDefaultValue(PinLabel, DefaultValue, bCreateIfNeeded))
372     Если (Settings)
374       Вызывает Settings->OnSettingsChangedDelegate.Broadcast(Settings, EPCGChangeType::Settings)
```

<a id="sym-569735"></a>

## IPCGSettingsInlineConstant::ConvertPinDefaultValueMetadataType

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 380 · function

```
void IPCGSettingsInlineConstant::ConvertPinDefaultValueMetadataType(const FName PinLabel,const EPCGMetadataTypes DataType)
```

AST · строки 380–398

```
382 Если (FPCGInlineConstantState* State = GetMutableInlineConstantState())
384   Объявляет — UPCGSettings* Settings = Cast<UPCGSettings>(this);
385   Если (Settings)
387     Вызывает Settings->Modify()
390   Если (State->ConvertPinDefaultValueMetadataType(PinLabel, DataType))
392     Если (Settings)
394       Вызывает Settings->OnSettingsChangedDelegate.Broadcast(Settings, EPCGChangeType::Node | EPCGChangeType::Edge | EPCGChangeType::Settings)
```

<a id="sym-569736"></a>

## IPCGSettingsInlineConstant::SetPinDefaultValueIsActivated

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 400 · function

```
void IPCGSettingsInlineConstant::SetPinDefaultValueIsActivated(const FName PinLabel,const bool bIsActivated,const bool bDirtySettings)
```

AST · строки 400–439

```
402 Объявляет — FPCGInlineConstantState* State = GetMutableInlineConstantState();
403 Если (!State)
405   Завершает вызов без значения
409 Если (!State->PinIsMapped(PinLabel))
411   Объявляет — const EPCGMetadataTypes InitialType = GetPinInitialDefaultValueType(PinLabel);
412   Если (!PCGInlineConstant::Helpers::IsValidDefaultValueType(InitialType))
414     Завершает вызов без значения
417   Объявляет — FPCGPinDefaultValueInfo::FInitParams InitParams;
418   Записывает в InitParams.InitialType значение InitialType
419   Записывает в InitParams.bStartActivated значение true
420   Вызывает State->AddDefaultValueToPin(PinLabel, MoveTemp(InitParams))
423 Если (ensure(State->IsPinDefaultValueEnabled(PinLabel)))
425   Объявляет — UPCGSettings* Settings = bDirtySettings ? Cast<UPCGSettings>(this) : nullptr;
426   Если (Settings)
428     Вызывает Settings->Modify()
431   Если (State->SetPinDefaultValueIsActivated(PinLabel, bIsActivated))
433     Если (Settings)
435       Вызывает Settings->OnSettingsChangedDelegate.Broadcast(Settings, EPCGChangeType::Node | EPCGChangeType::Edge | EPCGChangeType::Settings)
```

<a id="sym-569737"></a>

## IPCGSettingsInlineConstant::GetPinDefaultValueAsString

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 441 · function

```
FString IPCGSettingsInlineConstant::GetPinDefaultValueAsString(const FName PinLabel) const
```

AST · строки 441–457

```
443 Объявляет — const FPCGInlineConstantState* State = GetInlineConstantState();
444 Если (State && State->IsPinDefaultValueEnabled(PinLabel))
446   Возвращает State->GetPinDefaultValueAsString(PinLabel)
450 Объявляет — const EPCGMetadataTypes InitialType = GetPinInitialDefaultValueType(PinLabel);
451 Если (PCGInlineConstant::Helpers::IsValidDefaultValueType(InitialType))
453   Возвращает PCGInlineConstant::Helpers::GetZeroValueSerializedString(InitialType)
456 Возвращает FString{}
```

<a id="sym-569738"></a>

## IPCGSettingsInlineConstant::GetPinInitialDefaultValueString

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 459 · function

```
FString IPCGSettingsInlineConstant::GetPinInitialDefaultValueString(const FName PinLabel) const
```

AST · строки 459–463

```
461 Объявляет — const FPCGInlineConstantState* State = GetInlineConstantState();
462 Возвращает State ? State->GetPinInitialDefaultValueString(PinLabel) : FString{}
```

<a id="sym-569739"></a>

## IPCGSettingsInlineConstant::GetDefaultValueExtraFlags

Plugins/PCG/Source/PCG/Private/Metadata/PCGInlineConstantInterface.cpp, строка 465 · function

```
EPCGSettingDefaultValueExtraFlags IPCGSettingsInlineConstant::GetDefaultValueExtraFlags(const FName PinLabel) const
```

AST · строки 465–469

```
467 Объявляет — const FPCGInlineConstantState* State = GetInlineConstantState();
468 Возвращает State ? State->GetDefaultValueExtraFlags(PinLabel) : EPCGSettingDefaultValueExtraFlags::None
```

<a id="sym-569740"></a>

## UPCGMetadata::FindFixOrCreateDomainInitializeParams

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 20 · function

```
void UPCGMetadata::FindFixOrCreateDomainInitializeParams(const FPCGMetadataInitializeParams & InParams,const FPCGMetadataDomainID DomainID,const FPCGMetadataDomain & OtherMetadataDomain,Func && InFunc)
```

AST · строки 20–81

```
24 Объявляет — auto FindForDomain = []<typename T>(const FPCGMetadataDomainID& DomainID, const TArray<TTuple<FPCGMetadataDomainID, T>>& Mapping) -> const T* { if (const auto* It = Mapping.FindByPredicate([&DomainID](const auto& Item) { return Item.template Get<0>() == DomainID;})) { return &It->template Get<1>(); } else { return nullptr; } };
36 Объявляет — const FPCGMetadataDomainInitializeParams* Params = nullptr;
37 Объявляет — FPCGMetadataDomainInitializeParams TempParams{nullptr};
39 Записывает в Params значение FindForDomain(DomainID, InParams.DomainInitializeParams)
42 Если (!Params && InParams.Parent->DefaultDomain == DomainID)
44   Записывает в Params значение FindForDomain(PCGMetadataDomainID::Default, InParams.DomainInitializeParams)
48 Если (!Params && DomainID.IsDefault())
50   Записывает в Params значение FindForDomain(InParams.Parent->DefaultDomain, InParams.DomainInitializeParams)
54 Если (!Params || !Params->Parent || Params->Parent != &OtherMetadataDomain)
56   Если (Params)
58     Записывает в TempParams значение *Params
59     Записывает в TempParams.Parent значение &OtherMetadataDomain
61   Иначе
63     Записывает в TempParams значение FPCGMetadataDomainInitializeParams(&OtherMetadataDomain)
66   Записывает в Params значение &TempParams
70 Объявляет — FPCGMetadataDomainID OtherDomain = DomainID;
71 Если (const FPCGMetadataDomainID* It = FindForDomain(DomainID, InParams.DomainMapping))
73   Записывает в OtherDomain значение *It
76 Если (FPCGMetadataDomain* MetadataDomain = FindOrCreateMetadataDomain(OtherDomain))
78   Вызывает check(Params)
79   Вызывает InFunc(*MetadataDomain, *Params)
```

<a id="sym-569741"></a>

## UPCGMetadata::FindFixOrCreateDomainInitializeParams::__anonde55ec6e0102

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 26 · function

```
UPCGMetadata::FindFixOrCreateDomainInitializeParams::__anonde55ec6e0102(const auto& Item)
```

Лямбда AST · строки 26–26

```
26 Захват лямбды — [&DomainID]
26 Возвращает Item.template Get<0>() == DomainID
```

<a id="sym-569742"></a>

## UPCGMetadata::WithMetadataDomain

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 84 · function

```
decltype(auto) UPCGMetadata::WithMetadataDomain(const FPCGMetadataDomainID & InMetadataDomainID,Func InFunc,Args &&...InArgs)
```

AST · строки 84–100

```
86 Если (FPCGMetadataDomain* FoundMetadataDomain = GetMetadataDomain(InMetadataDomainID))
88   Возвращает Invoke(InFunc, *FoundMetadataDomain, std::forward<Args>(InArgs)...)
90 Иначе
92   Вызывает UE_LOGF(LogPCG, Error, "Failed to find MetadataDomain with id %ls", *InMetadataDomainID.DebugName.ToString())
94   Операция — using ReturnType = std::invoke_result_t<Func, FPCGMetadataDomain&, Args...>;
95   Если (!std::is_same_v<ReturnType, void>)
97     Возвращает ReturnType{}
```

<a id="sym-569743"></a>

## UPCGMetadata::WithMetadataDomain_Lambda

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 103 · function

```
decltype(auto) UPCGMetadata::WithMetadataDomain_Lambda(const FPCGMetadataDomainID & InMetadataDomainID,Func InFunc)
```

AST · строки 103–119

```
105 Если (FPCGMetadataDomain* FoundMetadataDomain = GetMetadataDomain(InMetadataDomainID))
107   Возвращает InFunc(FoundMetadataDomain)
109 Иначе
111   Вызывает UE_LOGF(LogPCG, Error, "Failed to find domain with id %ls", *InMetadataDomainID.DebugName.ToString())
113   Операция — using ReturnType = std::invoke_result_t<Func, FPCGMetadataDomain*>;
114   Если (!std::is_same_v<ReturnType, void>)
116     Возвращает ReturnType{}
```

<a id="sym-569744"></a>

## UPCGMetadata::WithConstMetadataDomain

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 122 · function

```
decltype(auto) UPCGMetadata::WithConstMetadataDomain(const FPCGMetadataDomainID & InMetadataDomainID,Func InFunc,Args &&...InArgs) const
```

AST · строки 122–138

```
124 Если (const FPCGMetadataDomain* FoundMetadataDomain = GetConstMetadataDomain(InMetadataDomainID))
126   Возвращает Invoke(InFunc, *FoundMetadataDomain, std::forward<Args>(InArgs)...)
128 Иначе
130   Вызывает UE_LOGF(LogPCG, Error, "Failed to find domain with id %ls", *InMetadataDomainID.DebugName.ToString())
132   Операция — using ReturnType = typename std::invoke_result_t<Func, FPCGMetadataDomain&, Args...>;
133   Если (!std::is_same_v<ReturnType, void>)
135     Возвращает ReturnType{}
```

<a id="sym-569745"></a>

## UPCGMetadata::ForEachValidUniqueConstMetadataDomain

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 141 · function

```
void UPCGMetadata::ForEachValidUniqueConstMetadataDomain(Func InFunc) const
```

AST · строки 141–159

```
143 Перебор — for (const auto& It : MetadataDomains)
145   Объявляет — const FPCGMetadataDomainID DomainID = It.Key;
146   Если (DomainID.IsDefault())
148     Переходит к следующей итерации — continue;
151   Объявляет — const FPCGMetadataDomain* MetadataDomain = It.Value.Get();
152   Если (!MetadataDomain)
154     Переходит к следующей итерации — continue;
157   Вызывает InFunc(It.Key, *MetadataDomain)
```

<a id="sym-569746"></a>

## UPCGMetadata::ForEachValidUniqueMetadataDomain

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 162 · function

```
void UPCGMetadata::ForEachValidUniqueMetadataDomain(Func InFunc)
```

AST · строки 162–180

```
164 Перебор — for (const auto& It : MetadataDomains)
166   Объявляет — const FPCGMetadataDomainID DomainID = It.Key;
167   Если (DomainID.IsDefault())
169     Переходит к следующей итерации — continue;
172   Объявляет — FPCGMetadataDomain* MetadataDomain = It.Value.Get();
173   Если (!MetadataDomain)
175     Переходит к следующей итерации — continue;
178   Вызывает InFunc(It.Key, *MetadataDomain)
```

<a id="sym-569747"></a>

## UPCGMetadata::GetMetadataDomain

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 182 · function

```
FPCGMetadataDomain * UPCGMetadata::GetMetadataDomain(const FPCGMetadataDomainID & InMetadataDomainID)
```

AST · строки 182–185

```
184 Возвращает InMetadataDomainID.IsValid() ? FindOrCreateMetadataDomain(InMetadataDomainID) : nullptr
```

<a id="sym-569748"></a>

## UPCGMetadata::GetMetadataDomainFromSelector

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 187 · function

```
FPCGMetadataDomain * UPCGMetadata::GetMetadataDomainFromSelector(const FPCGAttributePropertySelector & InSelector)
```

AST · строки 187–191

```
189 Объявляет — const UPCGData* OwnerData = Cast<UPCGData>(GetOuter());
190 Возвращает OwnerData ? GetMetadataDomain(OwnerData->GetMetadataDomainIDFromSelector(InSelector)) : nullptr
```

<a id="sym-569749"></a>

## UPCGMetadata::GetConstMetadataDomain

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 193 · function

```
const FPCGMetadataDomain * UPCGMetadata::GetConstMetadataDomain(const FPCGMetadataDomainID & InMetadataDomainID) const
```

AST · строки 193–197

```
195 Объявляет — const TSharedPtr<FPCGMetadataDomain>* FoundMetadataDomain = MetadataDomains.Find(InMetadataDomainID);
196 Возвращает FoundMetadataDomain ? FoundMetadataDomain->Get() : nullptr
```

<a id="sym-569750"></a>

## UPCGMetadata::GetConstMetadataDomainFromSelector

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 199 · function

```
const FPCGMetadataDomain * UPCGMetadata::GetConstMetadataDomainFromSelector(const FPCGAttributePropertySelector & InSelector) const
```

AST · строки 199–203

```
201 Объявляет — const UPCGData* OwnerData = Cast<UPCGData>(GetOuter());
202 Возвращает OwnerData ? GetConstMetadataDomain(OwnerData->GetMetadataDomainIDFromSelector(InSelector)) : nullptr
```

<a id="sym-569751"></a>

## UPCGMetadata::FindOrCreateMetadataDomain

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 205 · function

```
FPCGMetadataDomain * UPCGMetadata::FindOrCreateMetadataDomain(const FPCGMetadataDomainID & InMetadataDomainID)
```

AST · строки 205–226

```
207 Объявляет — TSharedPtr<FPCGMetadataDomain>* FoundMetadataDomain = MetadataDomains.Find(InMetadataDomainID);
208 Если (!FoundMetadataDomain)
210   Возвращает nullptr
213 Если (!FoundMetadataDomain->IsValid())
215   Объявляет — PCG::TScopeLock Lock(MetadataDomainsLock);
217   Записывает в FoundMetadataDomain значение MetadataDomains.Find(InMetadataDomainID)
218   Если (!FoundMetadataDomain->IsValid())
220     Вызывает CreateMetadataDomain_Unsafe(InMetadataDomainID)
225 Возвращает FoundMetadataDomain->Get()
```

<a id="sym-569752"></a>

## UPCGMetadata::CreateMetadataDomain_Unsafe

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 228 · function

```
FPCGMetadataDomain * UPCGMetadata::CreateMetadataDomain_Unsafe(const FPCGMetadataDomainID & InMetadataDomainID)
```

AST · строки 228–241

```
230 Вызывает check(MetadataDomains.Contains(InMetadataDomainID) && !MetadataDomains[InMetadataDomainID].IsValid())
231 Если (!InMetadataDomainID.IsDefault() && InMetadataDomainID == DefaultDomain)
235 Иначе
235   Если (!MetadataDomains[InMetadataDomainID].IsValid())
237     Записывает в MetadataDomains[InMetadataDomainID] значение MakeShared<FPCGMetadataDomain>(this, InMetadataDomainID)
240 Возвращает MetadataDomains[InMetadataDomainID].Get()
```

<a id="sym-569753"></a>

## FPCGMetadataInitializeParams::FPCGMetadataInitializeParams

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 243 · function

```
FPCGMetadataInitializeParams::FPCGMetadataInitializeParams(const UPCGMetadata * InParent,const TArray<PCGMetadataEntryKey> * InOptionalEntriesToCopy)
```

AST · строки 243–255

```
244 Инициализирует — : Parent(InParent)
246 Если (IsValid(InParent))
248   Объявляет — FPCGMetadataDomainInitializeParams& DefaultDomainParams = DomainInitializeParams.Emplace_GetRef(PCGMetadataDomainID::Default, FPCGMetadataDomainInitializeParams(InParent->GetConstDefaultMetadataDomain())).Get<1>();
250   Если (InOptionalEntriesToCopy)
252     Вызывает DefaultDomainParams.OptionalEntriesToCopy.Emplace(PCGValueRangeHelpers::MakeConstValueRange(*InOptionalEntriesToCopy))
```

<a id="sym-569754"></a>

## FPCGMetadataInitializeParams::FPCGMetadataInitializeParams

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 257 · function

```
FPCGMetadataInitializeParams::FPCGMetadataInitializeParams(const UPCGMetadata * InParent,const TSet<FName> & InFilteredAttributes,EPCGMetadataFilterMode InFilterMode,EPCGStringMatchingOperator InMatchOperator,const TArray<PCGMetadataEntryKey> * InOptionalEntriesToCopy)
```

AST · строки 257–272

```
262 Инициализирует — : FPCGMetadataInitializeParams(InParent, InOptionalEntriesToCopy)
265 Объявляет — FPCGMetadataDomainInitializeParams& DefaultDomainParams = DomainInitializeParams[0].Get<1>();
266 Записывает в DefaultDomainParams.FilterMode значение InFilterMode
267 Записывает в DefaultDomainParams.MatchOperator значение InMatchOperator
268 Если (!InFilteredAttributes.IsEmpty())
270   Записывает в DefaultDomainParams.FilteredAttributes значение InFilteredAttributes
```

<a id="sym-569755"></a>

## FPCGMetadataInitializeParams::PopulateDomainInitializeParamsFromParent

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 274 · function

```
void FPCGMetadataInitializeParams::PopulateDomainInitializeParamsFromParent()
```

AST · строки 274–293

```
276 Если (!Parent)
278   Завершает вызов без значения
282 Вызывает DomainInitializeParams.Empty(Parent->MetadataDomains.Num() - 1)
284 Перебор — for (const auto& It : Parent->MetadataDomains)
286   Если (It.Key.IsDefault() || !It.Value)
288     Переходит к следующей итерации — continue;
291   Вызывает DomainInitializeParams.Emplace(It.Key, FPCGMetadataDomainInitializeParams(It.Value.Get()))
```

<a id="sym-569756"></a>

## UPCGMetadata::UPCGMetadata

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 295 · function

```
UPCGMetadata::UPCGMetadata(const FObjectInitializer & ObjectInitializer)
```

AST · строки 295–301

```
296 Инициализирует — : Super(ObjectInitializer)
299 Вызывает SetupDomain(PCGMetadataDomainID::Default, /*bIsDefault=*/true)
300 Вызывает CreateMetadataDomain_Unsafe(PCGMetadataDomainID::Default)
```

<a id="sym-569757"></a>

## UPCGMetadata::SetupDomain

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 303 · function

```
void UPCGMetadata::SetupDomain(FPCGMetadataDomainID DomainID,bool bIsDefault)
```

AST · строки 303–327

```
305 Вызывает check(!MetadataDomains.Contains(DomainID))
306 Если (bIsDefault && !DomainID.IsDefault())
308   Вызывает check(MetadataDomains.Contains(PCGMetadataDomainID::Default) && MetadataDomains[PCGMetadataDomainID::Default].IsValid())
310   Если (!DefaultDomain.IsDefault())
312     Вызывает check(MetadataDomains.Contains(DefaultDomain) && MetadataDomains[DefaultDomain] == MetadataDomains[PCGMetadataDomainID::Default])
313     Вызывает MetadataDomains[DefaultDomain].Reset()
316   Записывает в DefaultDomain значение DomainID
318   Объявляет — TSharedPtr<FPCGMetadataDomain> DefaultIDLayer = MetadataDomains[PCGMetadataDomainID::Default];
319   Записывает в MetadataDomains.Emplace(DomainID, DefaultIDLayer)->DomainID значение DomainID
321   Записывает в DefaultIDLayer->bSupportMultiEntries значение MetadataDomainSupportsMultiEntries(DomainID)
323 Иначе
325   Вызывает MetadataDomains.Emplace(DomainID)
```

<a id="sym-569758"></a>

## UPCGMetadata::SetupDomainsFromPCGDataType

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 329 · function

```
void UPCGMetadata::SetupDomainsFromPCGDataType(const TSubclassOf<UPCGData> & PCGDataType)
```

AST · строки 329–336

```
331 Объявляет — const UPCGData* CDO = *PCGDataType ? CastChecked<const UPCGData>(PCGDataType->GetDefaultObject()) : nullptr;
332 Если (CDO)
334   Вызывает SetupDomainsFromOtherMetadataIfNeeded(CDO->ConstMetadata())
```

<a id="sym-569759"></a>

## UPCGMetadata::Serialize

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 338 · function

```
void UPCGMetadata::Serialize(FArchive & InArchive)
```

AST · строки 338–409

```
340 Вызывает LLM_SCOPE_BYTAG(PCG)
341 Вызывает Super::Serialize(InArchive)
343 Вызывает InArchive.UsingCustomVersion(FPCGCustomVersion::GUID)
345 Объявляет — TArray<FPCGMetadataDomainID> DomainIDs;
347 Если (InArchive.IsLoading())
349   Если (InArchive.CustomVer(FPCGCustomVersion::GUID) < FPCGCustomVersion::MultiLevelMetadata)
351     Объявляет — const UPCGData* Outer = Cast<const UPCGData>(GetOuter());
352     Объявляет — FPCGMetadataDomain* DefaultMetadataDomain = GetDefaultMetadataDomain();
353     Вызывает check(DefaultMetadataDomain)
354     Вызывает DefaultMetadataDomain->Serialize(InArchive)
356   Иначе
358     Объявляет — FPCGMetadataDomainID ArchiveDefaultDomain;
359     Операция — InArchive << ArchiveDefaultDomain
361     Если (ArchiveDefaultDomain != DefaultDomain)
363       Вызывает UE_LOGF(LogPCG, Warning, "Mismatch between default metadata domains while loading. " "You should make sure to update the serialized metadata with the new default. " "Serialized domain: %ls ; Current domain: %ls", *ArchiveDefaultDomain.DebugName.ToString(), *DefaultDomain.DebugName.ToString())
369     Операция — InArchive << DomainIDs
371     Перебор — for (const FPCGMetadataDomainID& DomainID : DomainIDs)
373       Объявляет — bool bIsValid = false;
374       Операция — InArchive << bIsValid
377       Если (!DomainID.IsDefault())
379         Объявляет — FPCGMetadataDomain* NewMetadataDomain = FindOrCreateMetadataDomain(DomainID);
380         Вызывает check(NewMetadataDomain)
381         Если (bIsValid)
383           Вызывает NewMetadataDomain->Serialize(InArchive)
389 Иначе
391   Вызывает MetadataDomains.GetKeys(DomainIDs)
393   Вызывает DomainIDs.Sort()
395   Операция — InArchive << DefaultDomain
396   Операция — InArchive << DomainIDs
397   Перебор — for (const FPCGMetadataDomainID& DomainID : DomainIDs)
399     Объявляет — bool bIsValid = MetadataDomains[DomainID].IsValid();
400     Операция — InArchive << bIsValid
403     Если (bIsValid && !DomainID.IsDefault())
405       Вызывает MetadataDomains[DomainID]->Serialize(InArchive)
```

<a id="sym-569760"></a>

## UPCGMetadata::GetResourceSizeEx

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 411 · function

```
void UPCGMetadata::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 411–424

```
413 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGMetadata::GetResourceSizeEx)
414 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
420 Вызывает ForEachValidUniqueConstMetadataDomain([&CumulativeResourceSize](FPCGMetadataDomainID DomainID, const FPCGMetadataDomain& Domain) { Domain.GetResourceSizeEx(CumulativeResourceSize); })
```

<a id="sym-569761"></a>

## UPCGMetadata::GetResourceSizeEx::__anonde55ec6e0202

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 421 · function

```
UPCGMetadata::GetResourceSizeEx::__anonde55ec6e0202(FPCGMetadataDomainID DomainID, const FPCGMetadataDomain& Domain)
```

Лямбда AST · строки 421–423

```
420 Захват лямбды — [&CumulativeResourceSize]
422 Вызывает Domain.GetResourceSizeEx(CumulativeResourceSize)
```

<a id="sym-569762"></a>

## UPCGMetadata::CreateAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 426 · function

```
FPCGMetadataAttributeBase * UPCGMetadata::CreateAttribute(FPCGAttributeIdentifier AttributeName,const FPCGMetadataAttributeDesc & AttributeDesc,bool bAllowsInterpolation,bool bOverrideParent)
```

AST · строки 426–430

```
428 Объявляет — FPCGMetadataDomain* FoundSubMetadata = FindOrCreateMetadataDomain(AttributeName.MetadataDomain);
429 Возвращает FoundSubMetadata ? FoundSubMetadata->CreateAttribute(AttributeDesc, bAllowsInterpolation, bOverrideParent) : nullptr
```

<a id="sym-569763"></a>

## UPCGMetadata::K2_InitializeAsCopy

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 432 · function

```
void UPCGMetadata::K2_InitializeAsCopy(const UPCGMetadata * InMetadataToCopy,const TArray<int64> & InOptionalEntriesToCopy)
```

AST · строки 432–440

```
434 Если (!IsValid(InMetadataToCopy))
436   Завершает вызов без значения
439 Вызывает InitializeAsCopy(FPCGMetadataInitializeParams(InMetadataToCopy, !InOptionalEntriesToCopy.IsEmpty() ? &InOptionalEntriesToCopy : nullptr))
```

<a id="sym-569764"></a>

## UPCGMetadata::K2_InitializeAsCopyWithAttributeFilter

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 442 · function

```
void UPCGMetadata::K2_InitializeAsCopyWithAttributeFilter(const UPCGMetadata * InMetadataToCopy,const TSet<FName> & InFilteredAttributes,const TArray<int64> & InOptionalEntriesToCopy,EPCGMetadataFilterMode InFilterMode,EPCGStringMatchingOperator InMatchOperator)
```

AST · строки 442–454

```
448 Если (!IsValid(InMetadataToCopy))
450   Завершает вызов без значения
453 Вызывает InitializeAsCopy(FPCGMetadataInitializeParams(InMetadataToCopy, InFilteredAttributes, InFilterMode, InMatchOperator, !InOptionalEntriesToCopy.IsEmpty() ? &InOptionalEntriesToCopy : nullptr))
```

<a id="sym-569765"></a>

## UPCGMetadata::AddToCrc

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 456 · function

```
void UPCGMetadata::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

AST · строки 456–482

```
458 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGMetadata::AddToCrc)
459 Объявляет — const UPCGData* Data = Cast<UPCGData>(GetOuter());
460 Вызывает check(Data)
462 Объявляет — TArray<FPCGMetadataDomainID> DomainIDs;
463 Вызывает MetadataDomains.GetKeys(DomainIDs)
464 Вызывает DomainIDs.Sort()
466 Перебор — for (const FPCGMetadataDomainID& DomainID : DomainIDs)
469   Если (DomainID.IsDefault())
471     Переходит к следующей итерации — continue;
474   Объявляет — bool bIsValid = MetadataDomains[DomainID].IsValid();
475   Операция — Ar << bIsValid
477   Если (bIsValid)
479     Вызывает MetadataDomains[DomainID]->AddToCrc(Ar, Data, bFullDataCrc)
```

<a id="sym-569766"></a>

## UPCGMetadata::Initialize

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 484 · function

```
void UPCGMetadata::Initialize(const UPCGMetadata * InParent)
```

AST · строки 484–492

```
486 Если (!IsValid(InParent))
488   Завершает вызов без значения
491 Вызывает Initialize(FPCGMetadataInitializeParams(InParent))
```

<a id="sym-569767"></a>

## UPCGMetadata::Initialize

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 494 · function

```
void UPCGMetadata::Initialize(const UPCGMetadata * InParent,bool bAddAttributesFromParent)
```

AST · строки 494–505

```
496 Если (!IsValid(InParent))
498   Завершает вызов без значения
503 Объявляет — const FPCGMetadataInitializeParams Params(InParent, TSet<FName>(), bAddAttributesFromParent ? EPCGMetadataFilterMode::ExcludeAttributes : EPCGMetadataFilterMode::IncludeAttributes);
504 Вызывает Initialize(Params)
```

<a id="sym-569768"></a>

## UPCGMetadata::InitializeWithAttributeFilter

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 507 · function

```
void UPCGMetadata::InitializeWithAttributeFilter(const UPCGMetadata * InParent,const TSet<FName> & InFilteredAttributes,EPCGMetadataFilterMode InFilterMode,EPCGStringMatchingOperator InMatchOperator)
```

AST · строки 507–515

```
509 Если (!IsValid(InParent))
511   Завершает вызов без значения
514 Вызывает Initialize(FPCGMetadataInitializeParams(InParent, InFilteredAttributes, InFilterMode, InMatchOperator))
```

<a id="sym-569769"></a>

## UPCGMetadata::Initialize

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 517 · function

```
void UPCGMetadata::Initialize(const FPCGMetadataInitializeParams & InParams)
```

AST · строки 517–542

```
519 Если (Parent || InParams.Parent == this || !InParams.Parent)
522   Завершает вызов без значения
526 Если (InParams.DomainMapping.IsEmpty())
528   Вызывает SetupDomainsFromOtherMetadataIfNeeded(InParams.Parent)
531 Записывает в Parent значение InParams.Parent
533 Вызывает Parent->ForEachValidUniqueConstMetadataDomain([this, &InParams](const FPCGMetadataDomainID& DomainID, const FPCGMetadataDomain& OtherMetadataDomain) { auto InitializeFunc = [](FPCGMetadataDomain& CurrentMetadataDomain, const FPCGMetadataDomainInitializeParams& DomainParams) { CurrentMetadataDomain.Initialize(DomainParams); }; FindFixOrCreateDomainInitializeParams(InParams, DomainID, OtherMetadataDomain, std::move(InitializeFunc)); })
```

<a id="sym-569770"></a>

## UPCGMetadata::Initialize::__anonde55ec6e0302

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 534 · function

```
UPCGMetadata::Initialize::__anonde55ec6e0302(const FPCGMetadataDomainID& DomainID, const FPCGMetadataDomain& OtherMetadataDomain)
```

Лямбда AST · строки 534–541

```
533 Захват лямбды — [this, &InParams]
535 Объявляет — auto InitializeFunc = [](FPCGMetadataDomain& CurrentMetadataDomain, const FPCGMetadataDomainInitializeParams& DomainParams) { CurrentMetadataDomain.Initialize(DomainParams); };
540 Вызывает FindFixOrCreateDomainInitializeParams(InParams, DomainID, OtherMetadataDomain, std::move(InitializeFunc))
```

<a id="sym-569771"></a>

## UPCGMetadata::Initialize::__anonde55ec6e0302::__anonde55ec6e0402

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 536 · function

```
UPCGMetadata::Initialize::__anonde55ec6e0302::__anonde55ec6e0402(FPCGMetadataDomain& CurrentMetadataDomain, const FPCGMetadataDomainInitializeParams& DomainParams)
```

Лямбда AST · строки 536–538

```
535 Захват лямбды — []
537 Вызывает CurrentMetadataDomain.Initialize(DomainParams)
```

<a id="sym-569772"></a>

## UPCGMetadata::InitializeAsCopy

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 544 · function

```
void UPCGMetadata::InitializeAsCopy(const UPCGMetadata * InMetadataToCopy,const TArray<PCGMetadataEntryKey> * EntriesToCopy)
```

AST · строки 544–552

```
546 Если (!IsValid(InMetadataToCopy))
548   Завершает вызов без значения
551 Вызывает InitializeAsCopy(FPCGMetadataInitializeParams(InMetadataToCopy, EntriesToCopy))
```

<a id="sym-569773"></a>

## UPCGMetadata::InitializeAsCopyWithAttributeFilter

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 554 · function

```
void UPCGMetadata::InitializeAsCopyWithAttributeFilter(const UPCGMetadata * InMetadataToCopy,const TSet<FName> & InFilteredAttributes,EPCGMetadataFilterMode InFilterMode,const TArray<PCGMetadataEntryKey> * EntriesToCopy,EPCGStringMatchingOperator InMatchOperator)
```

AST · строки 554–562

```
556 Если (!IsValid(InMetadataToCopy))
558   Завершает вызов без значения
561 Вызывает InitializeAsCopy(FPCGMetadataInitializeParams(InMetadataToCopy, InFilteredAttributes, InFilterMode, InMatchOperator, EntriesToCopy))
```

<a id="sym-569774"></a>

## UPCGMetadata::InitializeAsCopy

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 564 · function

```
void UPCGMetadata::InitializeAsCopy(const FPCGMetadataInitializeParams & InParams)
```

AST · строки 564–607

```
566 Если (!InParams.Parent)
568   Завершает вызов без значения
571 Если (Parent)
573   Вызывает UE_LOGF(LogPCG, Error, "Metadata has already been initialized.")
574   Завершает вызов без значения
579 Объявляет — bool bShouldParent = false;
581 Вызывает SetupDomainsFromOtherMetadataIfNeeded(InParams.Parent)
583 Вызывает InParams.Parent->ForEachValidUniqueConstMetadataDomain([this, &bShouldParent, &InParams](const FPCGMetadataDomainID& DomainID, const FPCGMetadataDomain& OtherMetadataDomain) { auto InitializeFunc = [&bShouldParent, &InParams](FPCGMetadataDomain& CurrentMetadataDomain, const FPCGMetadataDomainInitializeParams& DomainParams) { CurrentMetadataDomain.InitializeAsCopy(DomainParams); // We still validate that the parent was set correctly and it matches the metadata to copy. if (CurrentMetadataDomain.Parent && CurrentMetadataDomain.Parent->TopMetadata == InParams.Parent) { bShouldParent = true; } else { CurrentMetadataDomain.Parent = nullptr; } }; FindFixOrCreateDomainInitializeParams(InParams, DomainID, OtherMetadataDomain, std::move(InitializeFunc)); })
603 Если (bShouldParent)
605   Записывает в Parent значение InParams.Parent
```

<a id="sym-569775"></a>

## UPCGMetadata::InitializeAsCopy::__anonde55ec6e0502

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 584 · function

```
UPCGMetadata::InitializeAsCopy::__anonde55ec6e0502(const FPCGMetadataDomainID& DomainID, const FPCGMetadataDomain& OtherMetadataDomain)
```

Лямбда AST · строки 584–601

```
583 Захват лямбды — [this, &bShouldParent, &InParams]
585 Объявляет — auto InitializeFunc = [&bShouldParent, &InParams](FPCGMetadataDomain& CurrentMetadataDomain, const FPCGMetadataDomainInitializeParams& DomainParams) { CurrentMetadataDomain.InitializeAsCopy(DomainParams); // We still validate that the parent was set correctly and it matches the metadata to copy. if (CurrentMetadataDomain.Parent && CurrentMetadataDomain.Parent->TopMetadata == InParams.Parent) { bShouldParent = true; } else { CurrentMetadataDomain.Parent = nullptr; } };
600 Вызывает FindFixOrCreateDomainInitializeParams(InParams, DomainID, OtherMetadataDomain, std::move(InitializeFunc))
```

<a id="sym-569776"></a>

## UPCGMetadata::InitializeAsCopy::__anonde55ec6e0502::__anonde55ec6e0602

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 586 · function

```
UPCGMetadata::InitializeAsCopy::__anonde55ec6e0502::__anonde55ec6e0602(FPCGMetadataDomain& CurrentMetadataDomain, const FPCGMetadataDomainInitializeParams& DomainParams)
```

Лямбда AST · строки 586–598

```
585 Захват лямбды — [&bShouldParent, &InParams]
587 Вызывает CurrentMetadataDomain.InitializeAsCopy(DomainParams)
590 Если (CurrentMetadataDomain.Parent && CurrentMetadataDomain.Parent->TopMetadata == InParams.Parent)
592   Записывает в bShouldParent значение true
594 Иначе
596   Записывает в CurrentMetadataDomain.Parent значение nullptr
```

<a id="sym-569777"></a>

## UPCGMetadata::AddAttributes

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 609 · function

```
void UPCGMetadata::AddAttributes(const UPCGMetadata * InOther)
```

AST · строки 609–617

```
611 Если (!IsValid(InOther))
613   Завершает вызов без значения
616 Вызывает AddAttributes(FPCGMetadataInitializeParams(InOther))
```

<a id="sym-569778"></a>

## UPCGMetadata::AddAttributesFiltered

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 619 · function

```
void UPCGMetadata::AddAttributesFiltered(const UPCGMetadata * InOther,const TSet<FName> & InFilteredAttributes,EPCGMetadataFilterMode InFilterMode,EPCGStringMatchingOperator InMatchOperator)
```

AST · строки 619–627

```
621 Если (!IsValid(InOther))
623   Завершает вызов без значения
626 Вызывает AddAttributes(FPCGMetadataInitializeParams(InOther, InFilteredAttributes, InFilterMode, InMatchOperator))
```

<a id="sym-569779"></a>

## UPCGMetadata::AddAttributes

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 629 · function

```
void UPCGMetadata::AddAttributes(const FPCGMetadataInitializeParams & InParams)
```

AST · строки 629–647

```
631 Если (!InParams.Parent)
633   Завершает вызов без значения
636 Объявляет — bool bAddSucceeded = false;
638 Вызывает InParams.Parent->ForEachValidUniqueConstMetadataDomain([this, &InParams, &bAddSucceeded](const FPCGMetadataDomainID& DomainID, const FPCGMetadataDomain& OtherMetadataDomain) { auto InitializeFunc = [&bAddSucceeded](FPCGMetadataDomain& CurrentMetadataDomain, const FPCGMetadataDomainInitializeParams& DomainParams) { bAddSucceeded |= CurrentMetadataDomain.AddAttributes(DomainParams); }; FindFixOrCreateDomainInitializeParams(InParams, DomainID, OtherMetadataDomain, std::move(InitializeFunc)); })
```

<a id="sym-569780"></a>

## UPCGMetadata::AddAttributes::__anonde55ec6e0702

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 639 · function

```
UPCGMetadata::AddAttributes::__anonde55ec6e0702(const FPCGMetadataDomainID& DomainID, const FPCGMetadataDomain& OtherMetadataDomain)
```

Лямбда AST · строки 639–646

```
638 Захват лямбды — [this, &InParams, &bAddSucceeded]
640 Объявляет — auto InitializeFunc = [&bAddSucceeded](FPCGMetadataDomain& CurrentMetadataDomain, const FPCGMetadataDomainInitializeParams& DomainParams) { bAddSucceeded |= CurrentMetadataDomain.AddAttributes(DomainParams); };
645 Вызывает FindFixOrCreateDomainInitializeParams(InParams, DomainID, OtherMetadataDomain, std::move(InitializeFunc))
```

<a id="sym-569781"></a>

## UPCGMetadata::AddAttributes::__anonde55ec6e0702::__anonde55ec6e0802

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 641 · function

```
UPCGMetadata::AddAttributes::__anonde55ec6e0702::__anonde55ec6e0802(FPCGMetadataDomain& CurrentMetadataDomain, const FPCGMetadataDomainInitializeParams& DomainParams)
```

Лямбда AST · строки 641–643

```
640 Захват лямбды — [&bAddSucceeded]
642 Обновляет bAddSucceeded операцией |= с CurrentMetadataDomain.AddAttributes(DomainParams)
```

<a id="sym-569782"></a>

## UPCGMetadata::BP_AddAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 649 · function

```
void UPCGMetadata::BP_AddAttribute(const UPCGMetadata * InOther,FName AttributeName)
```

Передаёт управление AddAttribute с аргументами InOther, AttributeName. Сам вызов записан как отдельная инструкция.

AST · строки 649–652

```
651 Вызывает AddAttribute(InOther, AttributeName)
```

<a id="sym-569783"></a>

## UPCGMetadata::AddAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 654 · function

```
void UPCGMetadata::AddAttribute(const UPCGMetadata * InOther,FPCGAttributeIdentifier AttributeName)
```

AST · строки 654–662

```
656 Если (!InOther || !InOther->HasAttribute(AttributeName) || HasAttribute(AttributeName))
658   Завершает вызов без значения
661 Вызывает CopyAttribute(InOther->GetConstAttribute(AttributeName), AttributeName, /*bKeepParent=*/InOther == Parent, /*bCopyEntries=*/false, /*bCopyValues=*/false)
```

<a id="sym-569784"></a>

## UPCGMetadata::CopyAttributes

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 664 · function

```
void UPCGMetadata::CopyAttributes(const UPCGMetadata * InOther)
```

AST · строки 664–684

```
666 Если (!InOther || InOther == Parent)
668   Завершает вызов без значения
671 Если (GetItemCountForChild() != InOther->GetItemCountForChild())
673   Вызывает UE_LOGF(LogPCG, Error, "Mismatch in copy attributes since the entries do not match")
674   Завершает вызов без значения
677 Вызывает InOther->ForEachValidUniqueConstMetadataDomain([this](const FPCGMetadataDomainID& DomainID, const FPCGMetadataDomain& OtherMetadataDomain) { if (FPCGMetadataDomain* CurrentMetadataDomain = FindOrCreateMetadataDomain(DomainID)) { CurrentMetadataDomain->CopyAttributes(&OtherMetadataDomain); } })
```

<a id="sym-569785"></a>

## UPCGMetadata::CopyAttributes::__anonde55ec6e0902

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 678 · function

```
UPCGMetadata::CopyAttributes::__anonde55ec6e0902(const FPCGMetadataDomainID& DomainID, const FPCGMetadataDomain& OtherMetadataDomain)
```

Лямбда AST · строки 678–683

```
677 Захват лямбды — [this]
679 Если (FPCGMetadataDomain* CurrentMetadataDomain = FindOrCreateMetadataDomain(DomainID))
681   Вызывает CurrentMetadataDomain->CopyAttributes(&OtherMetadataDomain)
```

<a id="sym-569786"></a>

## UPCGMetadata::BP_CopyAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 686 · function

```
void UPCGMetadata::BP_CopyAttribute(const UPCGMetadata * InOther,FName AttributeToCopy,FName NewAttributeName)
```

Передаёт управление CopyAttribute с аргументами InOther, AttributeToCopy, NewAttributeName. Сам вызов записан как отдельная инструкция.

AST · строки 686–689

```
688 Вызывает CopyAttribute(InOther, AttributeToCopy, NewAttributeName)
```

<a id="sym-569787"></a>

## UPCGMetadata::CopyAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 691 · function

```
void UPCGMetadata::CopyAttribute(const UPCGMetadata * InOther,FPCGAttributeIdentifier AttributeToCopy,FName NewAttributeName)
```

AST · строки 691–714

```
693 Если (!InOther)
695   Завершает вызов без значения
697 Иначе
697   Если (HasAttribute(NewAttributeName) || !InOther->HasAttribute(AttributeToCopy))
699     Завершает вызов без значения
701   Иначе
701     Если (InOther == Parent)
703       Вызывает CopyExistingAttribute(AttributeToCopy, NewAttributeName)
704       Завершает вызов без значения
707 Если (GetItemCountForChild() != InOther->GetItemCountForChild())
709   Вызывает UE_LOGF(LogPCG, Error, "Mismatch in copy attributes since the entries do not match")
710   Завершает вызов без значения
713 Вызывает CopyAttribute(InOther->GetConstAttribute(AttributeToCopy), NewAttributeName, /*bKeepParent=*/false, /*bCopyEntries=*/true, /*bCopyValues=*/true)
```

<a id="sym-569788"></a>

## UPCGMetadata::GetRoot

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 716 · function

```
const UPCGMetadata * UPCGMetadata::GetRoot() const
```

AST · строки 716–726

```
718 Если (Parent)
720   Возвращает Parent->GetRoot()
722 Иначе
724   Возвращает this
```

<a id="sym-569789"></a>

## UPCGMetadata::HasParent

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 728 · function

```
bool UPCGMetadata::HasParent(const UPCGMetadata * InTentativeParent) const
```

AST · строки 728–742

```
730 Если (!InTentativeParent)
732   Возвращает false
735 Объявляет — const UPCGMetadata* HierarchicalParent = Parent.Get();
736 Цикл с условием — while (HierarchicalParent && HierarchicalParent != InTentativeParent)
738   Записывает в HierarchicalParent значение HierarchicalParent->Parent.Get()
741 Возвращает HierarchicalParent == InTentativeParent
```

<a id="sym-569790"></a>

## UPCGMetadata::Flatten

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 744 · function

```
void UPCGMetadata::Flatten()
```

AST · строки 744–755

```
747 Если (UPCGData* Owner = Cast<UPCGData>(GetOuter()))
749   Вызывает Owner->Flatten()
751 Иначе
753   Вызывает FlattenImpl()
```

<a id="sym-569791"></a>

## UPCGMetadata::FlattenImpl

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 757 · function

```
void UPCGMetadata::FlattenImpl()
```

AST · строки 757–765

```
759 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGMetadata::FlattenImpl)
760 Вызывает Modify()
762 Вызывает ForEachValidUniqueMetadataDomain([](const FPCGMetadataDomainID& DomainID, FPCGMetadataDomain& MetadataDomain) { MetadataDomain.FlattenImpl();})
764 Записывает в Parent значение nullptr
```

<a id="sym-569792"></a>

## UPCGMetadata::FlattenImpl::__anonde55ec6e0a02

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 762 · function

```
UPCGMetadata::FlattenImpl::__anonde55ec6e0a02(const FPCGMetadataDomainID& DomainID, FPCGMetadataDomain& MetadataDomain)
```

Лямбда AST · строки 762–762

```
762 Захват лямбды — []
762 Вызывает MetadataDomain.FlattenImpl()
```

<a id="sym-569793"></a>

## UPCGMetadata::FlattenAndCompress

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 767 · function

```
bool UPCGMetadata::FlattenAndCompress(const TArray<PCGMetadataEntryKey> & InEntryKeysToKeep)
```

AST · строки 767–775

```
769 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGMetadata::FlattenAndCompress)
771 Вызывает ForEachValidUniqueMetadataDomain([&InEntryKeysToKeep](const FPCGMetadataDomainID& DomainID, FPCGMetadataDomain& MetadataDomain){ MetadataDomain.FlattenAndCompress(InEntryKeysToKeep); })
773 Записывает в Parent значение nullptr
774 Возвращает true
```

<a id="sym-569794"></a>

## UPCGMetadata::FlattenAndCompress::__anonde55ec6e0b02

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 771 · function

```
UPCGMetadata::FlattenAndCompress::__anonde55ec6e0b02(const FPCGMetadataDomainID& DomainID, FPCGMetadataDomain& MetadataDomain)
```

Лямбда AST · строки 771–771

```
771 Захват лямбды — [&InEntryKeysToKeep]
771 Вызывает MetadataDomain.FlattenAndCompress(InEntryKeysToKeep)
```

<a id="sym-569795"></a>

## UPCGMetadata::FlattenAndCompress

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 777 · function

```
bool UPCGMetadata::FlattenAndCompress(const TMap<FPCGMetadataDomainID,TArrayView<const PCGMetadataEntryKey>> & InEntryKeysToKeepMapping)
```

AST · строки 777–801

```
779 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGMetadata::FlattenAndCompress)
781 Вызывает ForEachValidUniqueMetadataDomain([this, &InEntryKeysToKeepMapping](const FPCGMetadataDomainID& DomainID, FPCGMetadataDomain& MetadataDomain) { const TArrayView<const PCGMetadataEntryKey>* EntryKeysToKeep = InEntryKeysToKeepMapping.Find(MetadataDomain.GetDomainID()); if (!EntryKeysToKeep && MetadataDomain.GetDomainID() == DefaultDomain) { EntryKeysToKeep = InEntryKeysToKeepMapping.Find(PCGMetadataDomainID::Default); } if (EntryKeysToKeep) { MetadataDomain.FlattenAndCompress(*EntryKeysToKeep); } else { MetadataDomain.FlattenImpl(); } })
799 Записывает в Parent значение nullptr
800 Возвращает true
```

<a id="sym-569796"></a>

## UPCGMetadata::FlattenAndCompress::__anonde55ec6e0c02

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 782 · function

```
UPCGMetadata::FlattenAndCompress::__anonde55ec6e0c02(const FPCGMetadataDomainID& DomainID, FPCGMetadataDomain& MetadataDomain)
```

Лямбда AST · строки 782–797

```
781 Захват лямбды — [this, &InEntryKeysToKeepMapping]
783 Объявляет — const TArrayView<const PCGMetadataEntryKey>* EntryKeysToKeep = InEntryKeysToKeepMapping.Find(MetadataDomain.GetDomainID());
784 Если (!EntryKeysToKeep && MetadataDomain.GetDomainID() == DefaultDomain)
786   Записывает в EntryKeysToKeep значение InEntryKeysToKeepMapping.Find(PCGMetadataDomainID::Default)
789 Если (EntryKeysToKeep)
791   Вызывает MetadataDomain.FlattenAndCompress(*EntryKeysToKeep)
793 Иначе
795   Вызывает MetadataDomain.FlattenImpl()
```

<a id="sym-569797"></a>

## UPCGMetadata::GetMutableAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 803 · function

```
FPCGMetadataAttributeBase * UPCGMetadata::GetMutableAttribute(FPCGAttributeIdentifier AttributeName)
```

Возвращает результат WithMetadataDomain с аргументами AttributeName.MetadataDomain, &FPCGMetadataDomain::GetMutableAttribute, AttributeName.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 803–806

```
805 Возвращает WithMetadataDomain(AttributeName.MetadataDomain, &FPCGMetadataDomain::GetMutableAttribute, AttributeName.Name)
```

<a id="sym-569798"></a>

## UPCGMetadata::GetConstAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 808 · function

```
const FPCGMetadataAttributeBase * UPCGMetadata::GetConstAttribute(FPCGAttributeIdentifier AttributeName) const
```

Возвращает результат WithConstMetadataDomain с аргументами AttributeName.MetadataDomain, &FPCGMetadataDomain::GetConstAttribute, AttributeName.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 808–811

```
810 Возвращает WithConstMetadataDomain(AttributeName.MetadataDomain, &FPCGMetadataDomain::GetConstAttribute, AttributeName.Name)
```

<a id="sym-569799"></a>

## UPCGMetadata::BP_HasAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 813 · function

```
bool UPCGMetadata::BP_HasAttribute(FName AttributeName) const
```

Возвращает результат HasAttribute с аргументами AttributeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 813–816

```
815 Возвращает HasAttribute(AttributeName)
```

<a id="sym-569800"></a>

## UPCGMetadata::HasAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 818 · function

```
bool UPCGMetadata::HasAttribute(FPCGAttributeIdentifier AttributeName) const
```

Возвращает результат WithConstMetadataDomain с аргументами AttributeName.MetadataDomain, &FPCGMetadataDomain::HasAttribute, AttributeName.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 818–821

```
820 Возвращает WithConstMetadataDomain(AttributeName.MetadataDomain, &FPCGMetadataDomain::HasAttribute, AttributeName.Name)
```

<a id="sym-569801"></a>

## UPCGMetadata::HasCommonAttributes

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 823 · function

```
bool UPCGMetadata::HasCommonAttributes(const UPCGMetadata * InMetadata) const
```

AST · строки 823–843

```
825 Если (!InMetadata)
827   Возвращает false
830 Объявляет — bool bHasCommonAttribute = false;
831 Вызывает ForEachValidUniqueConstMetadataDomain([InMetadata, &bHasCommonAttribute](const FPCGMetadataDomainID& DomainID, const FPCGMetadataDomain& MetadataDomain) { if (bHasCommonAttribute) { return; } const FPCGMetadataDomain* OtherMetadataDomain = InMetadata->GetConstMetadataDomain(DomainID); bHasCommonAttribute = OtherMetadataDomain && MetadataDomain.HasCommonAttributes(OtherMetadataDomain); })
842 Возвращает bHasCommonAttribute
```

<a id="sym-569802"></a>

## UPCGMetadata::HasCommonAttributes::__anonde55ec6e0d02

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 832 · function

```
UPCGMetadata::HasCommonAttributes::__anonde55ec6e0d02(const FPCGMetadataDomainID& DomainID, const FPCGMetadataDomain& MetadataDomain)
```

Лямбда AST · строки 832–840

```
831 Захват лямбды — [InMetadata, &bHasCommonAttribute]
833 Если (bHasCommonAttribute)
835   Завершает вызов без значения
838 Объявляет — const FPCGMetadataDomain* OtherMetadataDomain = InMetadata->GetConstMetadataDomain(DomainID);
839 Записывает в bHasCommonAttribute значение OtherMetadataDomain && MetadataDomain.HasCommonAttributes(OtherMetadataDomain)
```

<a id="sym-569803"></a>

## UPCGMetadata::GetAttributeCount

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 845 · function

```
int32 UPCGMetadata::GetAttributeCount() const
```

AST · строки 845–851

```
847 Объявляет — int32 Count = 0;
848 Вызывает ForEachValidUniqueConstMetadataDomain([&Count](const FPCGMetadataDomainID& DomainID, const FPCGMetadataDomain& MetadataDomain) { Count += MetadataDomain.GetAttributeCount(); })
850 Возвращает Count
```

<a id="sym-569804"></a>

## UPCGMetadata::GetAttributeCount::__anonde55ec6e0e02

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 848 · function

```
UPCGMetadata::GetAttributeCount::__anonde55ec6e0e02(const FPCGMetadataDomainID& DomainID, const FPCGMetadataDomain& MetadataDomain)
```

Лямбда AST · строки 848–848

```
848 Захват лямбды — [&Count]
848 Обновляет Count операцией += с MetadataDomain.GetAttributeCount()
```

<a id="sym-569805"></a>

## UPCGMetadata::GetAttributes

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 853 · function

```
void UPCGMetadata::GetAttributes(TArray<FName> & AttributeNames,TArray<EPCGMetadataTypes> & AttributeTypes) const
```

AST · строки 853–862

```
855 Вызывает AttributeNames.Reset()
856 Вызывает AttributeTypes.Reset()
858 Если (const FPCGMetadataDomain* DefaultMetadataDomain = GetConstDefaultMetadataDomain())
860   Вызывает DefaultMetadataDomain->GetAttributes(AttributeNames, AttributeTypes)
```

<a id="sym-569806"></a>

## UPCGMetadata::GetAllAttributes

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 864 · function

```
void UPCGMetadata::GetAllAttributes(TArray<FPCGAttributeIdentifier> & AttributeNames,TArray<EPCGMetadataTypes> & AttributeTypes) const
```

AST · строки 864–877

```
866 Вызывает AttributeNames.Reset()
867 Вызывает AttributeTypes.Reset()
869 Объявляет — TArray<FName> SubAttributeNames;
871 Вызывает ForEachValidUniqueConstMetadataDomain([&AttributeNames, &AttributeTypes, &SubAttributeNames](const FPCGMetadataDomainID& DomainID, const FPCGMetadataDomain& MetadataDomain) { SubAttributeNames.Empty(); MetadataDomain.GetAttributes(SubAttributeNames, AttributeTypes); Algo::Transform(SubAttributeNames, AttributeNames, [&DomainID](const FName Name) { return FPCGAttributeIdentifier(Name, DomainID);}); })
```

<a id="sym-569807"></a>

## UPCGMetadata::GetAllAttributes::__anonde55ec6e0f02

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 872 · function

```
UPCGMetadata::GetAllAttributes::__anonde55ec6e0f02(const FPCGMetadataDomainID& DomainID, const FPCGMetadataDomain& MetadataDomain)
```

Лямбда AST · строки 872–876

```
871 Захват лямбды — [&AttributeNames, &AttributeTypes, &SubAttributeNames]
873 Вызывает SubAttributeNames.Empty()
874 Вызывает MetadataDomain.GetAttributes(SubAttributeNames, AttributeTypes)
875 Вызывает Algo::Transform(SubAttributeNames, AttributeNames, [&DomainID](const FName Name) { return FPCGAttributeIdentifier(Name, DomainID);})
```

<a id="sym-569808"></a>

## UPCGMetadata::GetAllAttributes::__anonde55ec6e0f02::__anonde55ec6e1002

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 875 · function

```
UPCGMetadata::GetAllAttributes::__anonde55ec6e0f02::__anonde55ec6e1002(const FName Name)
```

Лямбда AST · строки 875–875

```
875 Захват лямбды — [&DomainID]
875 Возвращает FPCGAttributeIdentifier(Name, DomainID)
```

<a id="sym-569809"></a>

## UPCGMetadata::GetLatestAttributeNameOrNone

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 879 · function

```
FName UPCGMetadata::GetLatestAttributeNameOrNone() const
```

AST · строки 879–884

```
881 Объявляет — const FPCGMetadataDomain* DefaultMetadataDomain = GetConstDefaultMetadataDomain();
882 Вызывает check(DefaultMetadataDomain)
883 Возвращает DefaultMetadataDomain->GetLatestAttributeNameOrNone()
```

<a id="sym-569810"></a>

## UPCGMetadata::ParentHasAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 886 · function

```
bool UPCGMetadata::ParentHasAttribute(FPCGAttributeIdentifier AttributeName) const
```

AST · строки 886–889

```
888 Возвращает Parent && Parent->HasAttribute(AttributeName)
```

<a id="sym-569811"></a>

## PCG_IMPL_CREATE_TYPED_ATTRIBUTE

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 898 · function

```
PCG_IMPL_CREATE_TYPED_ATTRIBUTE(CreateInteger32Attribute,int32)
```

Границы Ctags · строки 898–920

```
918 Объявляет — FPCGMetadataDomain* FoundMetadataDomain = FindOrCreateMetadataDomain(AttributeName.MetadataDomain);
919 Возвращает FoundMetadataDomain ? FoundMetadataDomain->CreateAttributeFromProperty(AttributeName.Name, Object, InProperty) : false
```

<a id="sym-569812"></a>

## UPCGMetadata::CreateAttributeFromDataProperty

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 922 · function

```
bool UPCGMetadata::CreateAttributeFromDataProperty(FPCGAttributeIdentifier AttributeName,const void * Data,const FProperty * InProperty)
```

AST · строки 922–926

```
924 Объявляет — FPCGMetadataDomain* FoundMetadataDomain = FindOrCreateMetadataDomain(AttributeName.MetadataDomain);
925 Возвращает FoundMetadataDomain ? FoundMetadataDomain->CreateAttributeFromDataProperty(AttributeName.Name, Data, InProperty) : false
```

<a id="sym-569813"></a>

## UPCGMetadata::SetAttributeFromProperty

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 928 · function

```
bool UPCGMetadata::SetAttributeFromProperty(FPCGAttributeIdentifier AttributeName,PCGMetadataEntryKey & EntryKey,const UObject * Object,const FProperty * InProperty,bool bCreate)
```

AST · строки 928–932

```
930 Объявляет — FPCGMetadataDomain* FoundMetadataDomain = FindOrCreateMetadataDomain(AttributeName.MetadataDomain);
931 Возвращает FoundMetadataDomain ? FoundMetadataDomain->SetAttributeFromProperty(AttributeName.Name, EntryKey, Object, InProperty, bCreate) : false
```

<a id="sym-569814"></a>

## UPCGMetadata::SetAttributeFromDataProperty

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 934 · function

```
bool UPCGMetadata::SetAttributeFromDataProperty(FPCGAttributeIdentifier AttributeName,PCGMetadataEntryKey & EntryKey,const void * Data,const FProperty * InProperty,bool bCreate)
```

AST · строки 934–938

```
936 Объявляет — FPCGMetadataDomain* FoundMetadataDomain = FindOrCreateMetadataDomain(AttributeName.MetadataDomain);
937 Возвращает FoundMetadataDomain ? FoundMetadataDomain->SetAttributeFromDataProperty(AttributeName.Name, EntryKey, Data, InProperty, bCreate) : false
```

<a id="sym-569815"></a>

## UPCGMetadata::BP_CopyExistingAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 940 · function

```
bool UPCGMetadata::BP_CopyExistingAttribute(FName AttributeToCopy,FName NewAttributeName,bool bKeepParent)
```

Возвращает результат CopyExistingAttribute с аргументами AttributeToCopy, NewAttributeName, bKeepParent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 940–943

```
942 Возвращает CopyExistingAttribute(AttributeToCopy, NewAttributeName, bKeepParent)
```

<a id="sym-569816"></a>

## UPCGMetadata::CopyExistingAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 945 · function

```
bool UPCGMetadata::CopyExistingAttribute(FPCGAttributeIdentifier AttributeToCopy,FName NewAttributeName,bool bKeepParent)
```

AST · строки 945–948

```
947 Возвращает CopyAttribute(AttributeToCopy, NewAttributeName, bKeepParent, /*bCopyEntries=*/true, /*bCopyValues=*/true) != nullptr
```

<a id="sym-569817"></a>

## UPCGMetadata::CopyAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 950 · function

```
FPCGMetadataAttributeBase * UPCGMetadata::CopyAttribute(FPCGAttributeIdentifier AttributeToCopy,FName NewAttributeName,bool bKeepParent,bool bCopyEntries,bool bCopyValues)
```

AST · строки 950–953

```
952 Возвращает WithMetadataDomain_Lambda(AttributeToCopy.MetadataDomain, [&](FPCGMetadataDomain* MetadataDomain) { return MetadataDomain->CopyAttribute(AttributeToCopy.Name, NewAttributeName, bKeepParent, bCopyEntries, bCopyValues); })
```

<a id="sym-569818"></a>

## UPCGMetadata::CopyAttribute::__anonde55ec6e1102

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 952 · function

```
UPCGMetadata::CopyAttribute::__anonde55ec6e1102(FPCGMetadataDomain* MetadataDomain)
```

Лямбда AST · строки 952–952

```
952 Захват лямбды — [&]
952 Возвращает MetadataDomain->CopyAttribute(AttributeToCopy.Name, NewAttributeName, bKeepParent, bCopyEntries, bCopyValues)
```

<a id="sym-569819"></a>

## UPCGMetadata::CopyAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 955 · function

```
FPCGMetadataAttributeBase * UPCGMetadata::CopyAttribute(const FPCGMetadataAttributeBase * OriginalAttribute,FPCGAttributeIdentifier NewAttributeName,bool bKeepParent,bool bCopyEntries,bool bCopyValues)
```

AST · строки 955–984

```
957 Вызывает check(OriginalAttribute)
958 Объявляет — const FPCGMetadataDomain* OriginalMetadataDomain = OriginalAttribute->GetMetadataDomain();
959 Вызывает check(OriginalMetadataDomain)
961 Ветка препроцессора — #if DO_GUARD_SLOW
962   Объявляет — const UPCGMetadata* RootMetadata = GetRoot();
963   Вызывает checkSlow((RootMetadata && RootMetadata->MetadataDomains.Contains(OriginalMetadataDomain->DomainID) && RootMetadata->MetadataDomains[OriginalMetadataDomain->DomainID].Get() == OriginalMetadataDomain->GetRoot()) || !bKeepParent)
966 Объявляет — FPCGMetadataAttributeBase* Attribute = WithMetadataDomain_Lambda(NewAttributeName.MetadataDomain, [&](FPCGMetadataDomain* MetadataDomain) -> FPCGMetadataAttributeBase* { // TODO: Maybe the operation needs to be handled differently? if (OriginalMetadataDomain->DomainID != MetadataDomain->DomainID) { // UE_LOGF(LogPCG, Error, "[Metadata - CopyAttribute] Can't copy across domains."); // return nullptr; } return MetadataDomain->CopyAttribute(OriginalAttribute, NewAttributeName.Name, bKeepParent, bCopyEntries, bCopyValues); });
978 Если (!Attribute)
980   Вызывает UE_LOGF(LogPCG, Error, "[Metadata - CopyAttribute] Metadata domain does not exist in current metadata or copy failed.")
983 Возвращает Attribute
```

<a id="sym-569820"></a>

## UPCGMetadata::CopyAttribute::__anonde55ec6e1202

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 967 · function

```
FPCGMetadataAttributeBase * UPCGMetadata::CopyAttribute::__anonde55ec6e1202(FPCGMetadataDomain* MetadataDomain)
```

Лямбда AST · строки 967–976

```
966 Захват лямбды — [&]
969 Если (OriginalMetadataDomain->DomainID != MetadataDomain->DomainID)
975 Возвращает MetadataDomain->CopyAttribute(OriginalAttribute, NewAttributeName.Name, bKeepParent, bCopyEntries, bCopyValues)
```

<a id="sym-569821"></a>

## UPCGMetadata::BP_RenameAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 986 · function

```
bool UPCGMetadata::BP_RenameAttribute(FName AttributeToRename,FName NewAttributeName)
```

Возвращает результат RenameAttribute с аргументами AttributeToRename, NewAttributeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 986–989

```
988 Возвращает RenameAttribute(AttributeToRename, NewAttributeName)
```

<a id="sym-569822"></a>

## UPCGMetadata::RenameAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 991 · function

```
bool UPCGMetadata::RenameAttribute(FPCGAttributeIdentifier AttributeToRename,FName NewAttributeName)
```

AST · строки 991–1001

```
993 Если (FPCGMetadataDomain* FoundMetadataDomain = GetMetadataDomain(AttributeToRename.MetadataDomain))
995   Возвращает FoundMetadataDomain->RenameAttribute(AttributeToRename.Name, NewAttributeName)
997 Иначе
999   Возвращает false
```

<a id="sym-569823"></a>

## UPCGMetadata::BP_ClearAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1003 · function

```
void UPCGMetadata::BP_ClearAttribute(FName AttributeToClear)
```

Передаёт управление ClearAttribute с аргументами AttributeToClear. Сам вызов записан как отдельная инструкция.

AST · строки 1003–1006

```
1005 Вызывает ClearAttribute(AttributeToClear)
```

<a id="sym-569824"></a>

## UPCGMetadata::ClearAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1008 · function

```
void UPCGMetadata::ClearAttribute(FPCGAttributeIdentifier AttributeToClear)
```

Возвращает результат WithMetadataDomain с аргументами AttributeToClear.MetadataDomain, &FPCGMetadataDomain::ClearAttribute, AttributeToClear.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1008–1011

```
1010 Возвращает WithMetadataDomain(AttributeToClear.MetadataDomain, &FPCGMetadataDomain::ClearAttribute, AttributeToClear.Name)
```

<a id="sym-569825"></a>

## UPCGMetadata::BP_DeleteAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1013 · function

```
void UPCGMetadata::BP_DeleteAttribute(FName AttributeToDelete)
```

Передаёт управление DeleteAttribute с аргументами AttributeToDelete. Сам вызов записан как отдельная инструкция.

AST · строки 1013–1016

```
1015 Вызывает DeleteAttribute(AttributeToDelete)
```

<a id="sym-569826"></a>

## UPCGMetadata::DeleteAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1018 · function

```
void UPCGMetadata::DeleteAttribute(FPCGAttributeIdentifier AttributeToDelete)
```

Возвращает результат WithMetadataDomain с аргументами AttributeToDelete.MetadataDomain, &FPCGMetadataDomain::DeleteAttribute, AttributeToDelete.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1018–1021

```
1020 Возвращает WithMetadataDomain(AttributeToDelete.MetadataDomain, &FPCGMetadataDomain::DeleteAttribute, AttributeToDelete.Name)
```

<a id="sym-569827"></a>

## UPCGMetadata::ChangeAttributeType

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1023 · function

```
bool UPCGMetadata::ChangeAttributeType(FPCGAttributeIdentifier AttributeName,const FPCGMetadataAttributeDesc & AttributeNewDesc)
```

AST с фрагментами · строки 1023–1027

```
1026 Возвращает WithMetadataDomain(AttributeName.MetadataDomain, static_cast<bool(FPCGMetadataDomain::*)(FName, const FPCGMetadataAttributeDesc&)>(&FPCGMetadataDomain::ChangeAttributeType), AttributeName.Name, AttributeNewDesc)
```

<a id="sym-569828"></a>

## UPCGMetadata::ChangeAttributeType

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1029 · function

```
bool UPCGMetadata::ChangeAttributeType(FPCGAttributeIdentifier AttributeName,int16 AttributeNewType)
```

AST с фрагментами · строки 1029–1035

```
1031 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Need to differentiate overloads. return WithMetadataDomain(AttributeName.MetadataDomain, static_cast<bool(FPCGMetadataDomain::*)(FName, int16)>(&FPCGMetadataDomain::ChangeAttributeType), AttributeName.Name, AttributeNewType);
1034 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-569829"></a>

## UPCGMetadata::GetItemCountForChild

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1037 · function

```
int64 UPCGMetadata::GetItemCountForChild() const
```

Возвращает результат WithConstMetadataDomain с аргументами PCGMetadataDomainID::Default, &FPCGMetadataDomain::GetItemCountForChild. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1037–1040

```
1039 Возвращает WithConstMetadataDomain(PCGMetadataDomainID::Default, &FPCGMetadataDomain::GetItemCountForChild)
```

<a id="sym-569830"></a>

## UPCGMetadata::GetLocalItemCount

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1042 · function

```
int64 UPCGMetadata::GetLocalItemCount() const
```

Возвращает результат WithConstMetadataDomain с аргументами PCGMetadataDomainID::Default, &FPCGMetadataDomain::GetLocalItemCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1042–1045

```
1044 Возвращает WithConstMetadataDomain(PCGMetadataDomainID::Default, &FPCGMetadataDomain::GetLocalItemCount)
```

<a id="sym-569831"></a>

## UPCGMetadata::AddEntry

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1047 · function

```
int64 UPCGMetadata::AddEntry(int64 ParentEntry)
```

Возвращает результат WithMetadataDomain с аргументами PCGMetadataDomainID::Default, &FPCGMetadataDomain::AddEntry, ParentEntry. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1047–1050

```
1049 Возвращает WithMetadataDomain(PCGMetadataDomainID::Default, &FPCGMetadataDomain::AddEntry, ParentEntry)
```

<a id="sym-569832"></a>

## UPCGMetadata::AddEntries

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1052 · function

```
TArray<int64> UPCGMetadata::AddEntries(TArrayView<const int64> ParentEntryKeys)
```

Возвращает результат WithMetadataDomain с аргументами PCGMetadataDomainID::Default, &FPCGMetadataDomain::AddEntries, ParentEntryKeys. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1052–1055

```
1054 Возвращает WithMetadataDomain(PCGMetadataDomainID::Default, &FPCGMetadataDomain::AddEntries, ParentEntryKeys)
```

<a id="sym-569833"></a>

## UPCGMetadata::AddEntriesInPlace

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1057 · function

```
void UPCGMetadata::AddEntriesInPlace(TArrayView<int64 * > ParentEntryKeys)
```

Возвращает результат WithMetadataDomain с аргументами PCGMetadataDomainID::Default, &FPCGMetadataDomain::AddEntriesInPlace, ParentEntryKeys. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1057–1060

```
1059 Возвращает WithMetadataDomain(PCGMetadataDomainID::Default, &FPCGMetadataDomain::AddEntriesInPlace, ParentEntryKeys)
```

<a id="sym-569834"></a>

## UPCGMetadata::AddEntryPlaceholder

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1062 · function

```
int64 UPCGMetadata::AddEntryPlaceholder()
```

Возвращает результат WithMetadataDomain с аргументами PCGMetadataDomainID::Default, &FPCGMetadataDomain::AddEntryPlaceholder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1062–1065

```
1064 Возвращает WithMetadataDomain(PCGMetadataDomainID::Default, &FPCGMetadataDomain::AddEntryPlaceholder)
```

<a id="sym-569835"></a>

## UPCGMetadata::AddDelayedEntries

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1067 · function

```
void UPCGMetadata::AddDelayedEntries(const TArray<TTuple<int64,int64>> & AllEntries)
```

Возвращает результат WithMetadataDomain с аргументами PCGMetadataDomainID::Default, &FPCGMetadataDomain::AddDelayedEntries, AllEntries. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1067–1070

```
1069 Возвращает WithMetadataDomain(PCGMetadataDomainID::Default, &FPCGMetadataDomain::AddDelayedEntries, AllEntries)
```

<a id="sym-569836"></a>

## UPCGMetadata::InitializeOnSet

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1072 · function

```
bool UPCGMetadata::InitializeOnSet(PCGMetadataEntryKey & InOutKey,PCGMetadataEntryKey InParentKeyA,const UPCGMetadata * InParentMetadataA,PCGMetadataEntryKey InParentKeyB,const UPCGMetadata * InParentMetadataB)
```

AST · строки 1072–1075

```
1074 Возвращает WithMetadataDomain(PCGMetadataDomainID::Default, &FPCGMetadataDomain::InitializeOnSet, InOutKey, InParentKeyA, InParentMetadataA ? InParentMetadataA->GetConstMetadataDomain(PCGMetadataDomainID::Default) : nullptr, InParentKeyB, InParentMetadataB ? InParentMetadataB->GetConstMetadataDomain(PCGMetadataDomainID::Default) : nullptr)
```

<a id="sym-569837"></a>

## UPCGMetadata::GetParentKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1077 · function

```
PCGMetadataEntryKey UPCGMetadata::GetParentKey(PCGMetadataEntryKey LocalItemKey) const
```

Возвращает результат WithConstMetadataDomain с аргументами PCGMetadataDomainID::Default, &FPCGMetadataDomain::GetParentKey, LocalItemKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1077–1080

```
1079 Возвращает WithConstMetadataDomain(PCGMetadataDomainID::Default, &FPCGMetadataDomain::GetParentKey, LocalItemKey)
```

<a id="sym-569838"></a>

## UPCGMetadata::GetParentKeys

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1082 · function

```
void UPCGMetadata::GetParentKeys(TArrayView<PCGMetadataEntryKey> LocalItemKeys,const TBitArray<> * Mask) const
```

Возвращает результат WithConstMetadataDomain с аргументами PCGMetadataDomainID::Default, &FPCGMetadataDomain::GetParentKeys, LocalItemKeys, Mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1082–1085

```
1084 Возвращает WithConstMetadataDomain(PCGMetadataDomainID::Default, &FPCGMetadataDomain::GetParentKeys, LocalItemKeys, Mask)
```

<a id="sym-569839"></a>

## UPCGMetadata::MergePointAttributes

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1087 · function

```
void UPCGMetadata::MergePointAttributes(const FPCGPoint & InPointA,const FPCGPoint & InPointB,FPCGPoint & OutPoint,EPCGMetadataOp Op)
```

Передаёт управление MergeAttributes с аргументами InPointA.MetadataEntry, this, InPointB.MetadataEntry, this, OutPoint.MetadataEntry, Op. Сам вызов записан как отдельная инструкция.

AST · строки 1087–1090

```
1089 Вызывает MergeAttributes(InPointA.MetadataEntry, this, InPointB.MetadataEntry, this, OutPoint.MetadataEntry, Op)
```

<a id="sym-569840"></a>

## UPCGMetadata::MergePointAttributesSubset

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1092 · function

```
void UPCGMetadata::MergePointAttributesSubset(const FPCGPoint & InPointA,const UPCGMetadata * InMetadataA,const UPCGMetadata * InMetadataSubsetA,const FPCGPoint & InPointB,const UPCGMetadata * InMetadataB,const UPCGMetadata * InMetadataSubsetB,FPCGPoint & OutPoint,EPCGMetadataOp Op)
```

Передаёт управление MergeAttributesSubset с аргументами InPointA.MetadataEntry, InMetadataA, InMetadataSubsetA, InPointB.MetadataEntry, InMetadataB, InMetadataSubsetB, OutPoint.MetadataEntry, Op. Сам вызов записан как отдельная инструкция.

AST · строки 1092–1095

```
1094 Вызывает MergeAttributesSubset(InPointA.MetadataEntry, InMetadataA, InMetadataSubsetA, InPointB.MetadataEntry, InMetadataB, InMetadataSubsetB, OutPoint.MetadataEntry, Op)
```

<a id="sym-569841"></a>

## UPCGMetadata::MergeAttributes

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1097 · function

```
void UPCGMetadata::MergeAttributes(PCGMetadataEntryKey InKeyA,const UPCGMetadata * InMetadataA,PCGMetadataEntryKey InKeyB,const UPCGMetadata * InMetadataB,PCGMetadataEntryKey & OutKey,EPCGMetadataOp Op)
```

Передаёт управление MergeAttributesSubset с аргументами InKeyA, InMetadataA, InMetadataA, InKeyB, InMetadataB, InMetadataB, OutKey, Op. Сам вызов записан как отдельная инструкция.

AST · строки 1097–1100

```
1099 Вызывает MergeAttributesSubset(InKeyA, InMetadataA, InMetadataA, InKeyB, InMetadataB, InMetadataB, OutKey, Op)
```

<a id="sym-569842"></a>

## UPCGMetadata::MergeAttributesSubset

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1102 · function

```
void UPCGMetadata::MergeAttributesSubset(PCGMetadataEntryKey InKeyA,const UPCGMetadata * InMetadataA,const UPCGMetadata * InMetadataSubsetA,PCGMetadataEntryKey InKeyB,const UPCGMetadata * InMetadataB,const UPCGMetadata * InMetadataSubsetB,PCGMetadataEntryKey & OutKey,EPCGMetadataOp Op)
```

AST · строки 1102–1111

```
1105 Объявляет — const FPCGMetadataDomain* InMetadataDomainA = InMetadataA->GetConstMetadataDomain(PCGMetadataDomainID::Default);
1106 Объявляет — const FPCGMetadataDomain* InMetadataDomainSubsetA = InMetadataSubsetA->GetConstMetadataDomain(PCGMetadataDomainID::Default);
1107 Объявляет — const FPCGMetadataDomain* InMetadataDomainB = InMetadataB->GetConstMetadataDomain(PCGMetadataDomainID::Default);
1108 Объявляет — const FPCGMetadataDomain* InMetadataDomainSubsetB = InMetadataSubsetB->GetConstMetadataDomain(PCGMetadataDomainID::Default);
1110 Возвращает WithMetadataDomain(PCGMetadataDomainID::Default, &FPCGMetadataDomain::MergeAttributesSubset, InKeyA, InMetadataDomainA, InMetadataDomainSubsetA, InKeyB, InMetadataDomainB, InMetadataDomainSubsetB, OutKey, Op)
```

<a id="sym-569843"></a>

## UPCGMetadata::ResetWeightedAttributes

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1113 · function

```
void UPCGMetadata::ResetWeightedAttributes(PCGMetadataEntryKey & OutKey)
```

Возвращает результат WithMetadataDomain с аргументами PCGMetadataDomainID::Default, &FPCGMetadataDomain::ResetWeightedAttributes, OutKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1113–1116

```
1115 Возвращает WithMetadataDomain(PCGMetadataDomainID::Default, &FPCGMetadataDomain::ResetWeightedAttributes, OutKey)
```

<a id="sym-569844"></a>

## UPCGMetadata::AccumulateWeightedAttributes

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1118 · function

```
void UPCGMetadata::AccumulateWeightedAttributes(PCGMetadataEntryKey InKey,const UPCGMetadata * InMetadata,float Weight,bool bSetNonInterpolableAttributes,PCGMetadataEntryKey & OutKey)
```

AST · строки 1118–1122

```
1121 Возвращает WithMetadataDomain(PCGMetadataDomainID::Default, &FPCGMetadataDomain::AccumulateWeightedAttributes, InKey, InMetadata ? InMetadata->GetConstMetadataDomain(PCGMetadataDomainID::Default) : nullptr, Weight, bSetNonInterpolableAttributes, OutKey)
```

<a id="sym-569845"></a>

## UPCGMetadata::ComputePointWeightedAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1124 · function

```
void UPCGMetadata::ComputePointWeightedAttribute(FPCGPoint & OutPoint,const TArrayView<TPair<const FPCGPoint *,float>> & InWeightedPoints,const UPCGMetadata * InMetadata)
```

AST · строки 1124–1131

```
1127 Возвращает WithMetadataDomain_Lambda(PCGMetadataDomainID::Default, [&](FPCGMetadataDomain* MetadataDomain) { PCGMetadataHelpers::ComputePointWeightedAttribute(MetadataDomain, OutPoint, InWeightedPoints, InMetadata->GetConstMetadataDomain(PCGMetadataDomainID::Default)); })
```

<a id="sym-569846"></a>

## UPCGMetadata::ComputePointWeightedAttribute::__anonde55ec6e1302

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1128 · function

```
UPCGMetadata::ComputePointWeightedAttribute::__anonde55ec6e1302(FPCGMetadataDomain* MetadataDomain)
```

Лямбда AST · строки 1128–1130

```
1127 Захват лямбды — [&]
1129 Вызывает PCGMetadataHelpers::ComputePointWeightedAttribute(MetadataDomain, OutPoint, InWeightedPoints, InMetadata->GetConstMetadataDomain(PCGMetadataDomainID::Default))
```

<a id="sym-569847"></a>

## UPCGMetadata::ComputeWeightedAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1133 · function

```
void UPCGMetadata::ComputeWeightedAttribute(PCGMetadataEntryKey & OutKey,const TArrayView<TPair<PCGMetadataEntryKey,float>> & InWeightedKeys,const UPCGMetadata * InMetadata)
```

AST · строки 1133–1142

```
1135 Если (!InMetadata || InWeightedKeys.IsEmpty())
1137   Завершает вызов без значения
1141 Возвращает WithMetadataDomain(PCGMetadataDomainID::Default, &FPCGMetadataDomain::ComputeWeightedAttribute, OutKey, InWeightedKeys, InMetadata->GetConstMetadataDomain(PCGMetadataDomainID::Default))
```

<a id="sym-569848"></a>

## UPCGMetadata::GetItemKeyCountForParent

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1144 · function

```
int64 UPCGMetadata::GetItemKeyCountForParent() const
```

Возвращает результат WithConstMetadataDomain с аргументами PCGMetadataDomainID::Default, &FPCGMetadataDomain::GetItemKeyCountForParent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1144–1147

```
1146 Возвращает WithConstMetadataDomain(PCGMetadataDomainID::Default, &FPCGMetadataDomain::GetItemKeyCountForParent)
```

<a id="sym-569849"></a>

## UPCGMetadata::SetAttributes

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1149 · function

```
void UPCGMetadata::SetAttributes(PCGMetadataEntryKey InKey,const UPCGMetadata * InMetadata,PCGMetadataEntryKey & OutKey)
```

AST · строки 1149–1161

```
1151 Если (!InMetadata)
1153   Завершает вызов без значения
1157 Возвращает WithMetadataDomain_Lambda(PCGMetadataDomainID::Default, [&InKey, InMetadataDomain = InMetadata->GetConstMetadataDomain(PCGMetadataDomainID::Default), &OutKey](FPCGMetadataDomain* MetadataDomain) { return MetadataDomain->SetAttributes(InKey, InMetadataDomain, OutKey); })
```

<a id="sym-569850"></a>

## UPCGMetadata::SetAttributes::__anonde55ec6e1402

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1158 · function

```
UPCGMetadata::SetAttributes::__anonde55ec6e1402(FPCGMetadataDomain* MetadataDomain)
```

Лямбда AST · строки 1158–1160

```
1157 Захват лямбды — [&InKey, InMetadataDomain = InMetadata->GetConstMetadataDomain(PCGMetadataDomainID::Default), &OutKey]
1159 Возвращает MetadataDomain->SetAttributes(InKey, InMetadataDomain, OutKey)
```

<a id="sym-569851"></a>

## UPCGMetadata::SetPointAttributes

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1163 · function

```
void UPCGMetadata::SetPointAttributes(const TArrayView<const FPCGPoint> & InPoints,const UPCGMetadata * InMetadata,const TArrayView<FPCGPoint> & OutPoints,FPCGContext * OptionalContext)
```

AST · строки 1163–1175

```
1165 Если (!InMetadata || InMetadata->GetAttributeCount() == 0 || GetAttributeCount() == 0)
1167   Завершает вызов без значения
1171 Возвращает WithMetadataDomain_Lambda(PCGMetadataDomainID::Default, [&](FPCGMetadataDomain* MetadataDomain) { PCGMetadataHelpers::SetPointAttributes(MetadataDomain, InPoints, InMetadata->GetConstMetadataDomain(PCGMetadataDomainID::Default), OutPoints, OptionalContext); })
```

<a id="sym-569852"></a>

## UPCGMetadata::SetPointAttributes::__anonde55ec6e1502

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1172 · function

```
UPCGMetadata::SetPointAttributes::__anonde55ec6e1502(FPCGMetadataDomain* MetadataDomain)
```

Лямбда AST · строки 1172–1174

```
1171 Захват лямбды — [&]
1173 Вызывает PCGMetadataHelpers::SetPointAttributes(MetadataDomain, InPoints, InMetadata->GetConstMetadataDomain(PCGMetadataDomainID::Default), OutPoints, OptionalContext)
```

<a id="sym-569853"></a>

## UPCGMetadata::SetAttributes

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1177 · function

```
void UPCGMetadata::SetAttributes(const TArrayView<const PCGMetadataEntryKey> & InOriginalKeys,const UPCGMetadata * InMetadata,const TArrayView<PCGMetadataEntryKey> * InOutOptionalKeys,FPCGContext * OptionalContext)
```

AST · строки 1177–1189

```
1179 Если (!InMetadata || InMetadata->GetAttributeCount() == 0 || GetAttributeCount() == 0 || InOriginalKeys.IsEmpty())
1181   Завершает вызов без значения
1185 Возвращает WithMetadataDomain_Lambda(PCGMetadataDomainID::Default, [&](FPCGMetadataDomain* MetadataDomain) { return MetadataDomain->SetAttributes(InOriginalKeys, InMetadata->GetConstMetadataDomain(PCGMetadataDomainID::Default), InOutOptionalKeys, OptionalContext); })
```

<a id="sym-569854"></a>

## UPCGMetadata::SetAttributes::__anonde55ec6e1602

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1186 · function

```
UPCGMetadata::SetAttributes::__anonde55ec6e1602(FPCGMetadataDomain* MetadataDomain)
```

Лямбда AST · строки 1186–1188

```
1185 Захват лямбды — [&]
1187 Возвращает MetadataDomain->SetAttributes(InOriginalKeys, InMetadata->GetConstMetadataDomain(PCGMetadataDomainID::Default), InOutOptionalKeys, OptionalContext)
```

<a id="sym-569855"></a>

## UPCGMetadata::SetAttributes

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1191 · function

```
void UPCGMetadata::SetAttributes(const TArrayView<const PCGMetadataEntryKey> & InKeys,const UPCGMetadata * InMetadata,const TArrayView<PCGMetadataEntryKey> & OutKeys,FPCGContext * OptionalContext)
```

Передаёт управление SetAttributes с аргументами InKeys, InMetadata, &OutKeys, OptionalContext. Сам вызов записан как отдельная инструкция.

AST · строки 1191–1194

```
1193 Вызывает SetAttributes(InKeys, InMetadata, &OutKeys, OptionalContext)
```

<a id="sym-569856"></a>

## UPCGMetadata::MergeAttributesByKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1196 · function

```
void UPCGMetadata::MergeAttributesByKey(int64 KeyA,const UPCGMetadata * MetadataA,int64 KeyB,const UPCGMetadata * MetadataB,int64 TargetKey,EPCGMetadataOp Op,int64 & OutKey)
```

AST · строки 1196–1200

```
1198 Записывает в OutKey значение TargetKey
1199 Вызывает MergeAttributes(KeyA, MetadataA, KeyB, MetadataB, OutKey, Op)
```

<a id="sym-569857"></a>

## UPCGMetadata::SetAttributesByKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1202 · function

```
void UPCGMetadata::SetAttributesByKey(int64 Key,const UPCGMetadata * Metadata,int64 TargetKey,int64 & OutKey)
```

AST · строки 1202–1206

```
1204 Записывает в OutKey значение TargetKey
1205 Вызывает SetAttributes(Key, Metadata, OutKey)
```

<a id="sym-569858"></a>

## UPCGMetadata::ResetWeightedAttributesByKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1208 · function

```
void UPCGMetadata::ResetWeightedAttributesByKey(int64 TargetKey,int64 & OutKey)
```

AST · строки 1208–1212

```
1210 Записывает в OutKey значение TargetKey
1211 Вызывает ResetWeightedAttributes(OutKey)
```

<a id="sym-569859"></a>

## UPCGMetadata::AccumulateWeightedAttributesByKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1214 · function

```
void UPCGMetadata::AccumulateWeightedAttributesByKey(PCGMetadataEntryKey Key,const UPCGMetadata * Metadata,float Weight,bool bSetNonInterpolableAttributes,int64 TargetKey,int64 & OutKey)
```

AST · строки 1214–1218

```
1216 Записывает в OutKey значение TargetKey
1217 Вызывает AccumulateWeightedAttributes(Key, Metadata, Weight, bSetNonInterpolableAttributes, OutKey)
```

<a id="sym-569860"></a>

## UPCGMetadata::MergePointAttributes

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1220 · function

```
void UPCGMetadata::MergePointAttributes(const FPCGPoint & PointA,const UPCGMetadata * MetadataA,const FPCGPoint & PointB,const UPCGMetadata * MetadataB,FPCGPoint & TargetPoint,EPCGMetadataOp Op)
```

Передаёт управление MergeAttributes с аргументами PointA.MetadataEntry, MetadataA, PointB.MetadataEntry, MetadataB, TargetPoint.MetadataEntry, Op. Сам вызов записан как отдельная инструкция.

AST · строки 1220–1223

```
1222 Вызывает MergeAttributes(PointA.MetadataEntry, MetadataA, PointB.MetadataEntry, MetadataB, TargetPoint.MetadataEntry, Op)
```

<a id="sym-569861"></a>

## UPCGMetadata::SetPointAttributes

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1225 · function

```
void UPCGMetadata::SetPointAttributes(const FPCGPoint & Point,const UPCGMetadata * Metadata,FPCGPoint & OutPoint)
```

Передаёт управление SetAttributes с аргументами Point.MetadataEntry, Metadata, OutPoint.MetadataEntry. Сам вызов записан как отдельная инструкция.

AST · строки 1225–1228

```
1227 Вызывает SetAttributes(Point.MetadataEntry, Metadata, OutPoint.MetadataEntry)
```

<a id="sym-569862"></a>

## UPCGMetadata::ResetPointWeightedAttributes

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1230 · function

```
void UPCGMetadata::ResetPointWeightedAttributes(FPCGPoint & OutPoint)
```

Передаёт управление ResetWeightedAttributes с аргументами OutPoint.MetadataEntry. Сам вызов записан как отдельная инструкция.

AST · строки 1230–1233

```
1232 Вызывает ResetWeightedAttributes(OutPoint.MetadataEntry)
```

<a id="sym-569863"></a>

## UPCGMetadata::AccumulatePointWeightedAttributes

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1235 · function

```
void UPCGMetadata::AccumulatePointWeightedAttributes(const FPCGPoint & InPoint,const UPCGMetadata * InMetadata,float Weight,bool bSetNonInterpolableAttributes,FPCGPoint & OutPoint)
```

Передаёт управление AccumulateWeightedAttributes с аргументами InPoint.MetadataEntry, InMetadata, Weight, bSetNonInterpolableAttributes, OutPoint.MetadataEntry. Сам вызов записан как отдельная инструкция.

AST · строки 1235–1238

```
1237 Вызывает AccumulateWeightedAttributes(InPoint.MetadataEntry, InMetadata, Weight, bSetNonInterpolableAttributes, OutPoint.MetadataEntry)
```

<a id="sym-569864"></a>

## UPCGMetadata::SetLastCachedSelectorOnOwner

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1240 · function

```
void UPCGMetadata::SetLastCachedSelectorOnOwner(FName AttributeName,FPCGMetadataDomainID DomainID)
```

AST · строки 1240–1253

```
1242 Если (UPCGData* OwnerData = Cast<UPCGData>(GetOuter()))
1244   Объявляет — FPCGAttributePropertyInputSelector Selector;
1245   Вызывает Selector.SetAttributeName(AttributeName)
1246   Если (!DomainID.IsDefault() && DomainID != DefaultDomain)
1248     Вызывает OwnerData->SetDomainFromDomainID(DomainID, Selector)
1251   Вызывает OwnerData->SetLastSelector(Selector)
```

<a id="sym-569865"></a>

## UPCGMetadata::MetadataDomainSupportsMultiEntries

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1255 · function

```
bool UPCGMetadata::MetadataDomainSupportsMultiEntries(const FPCGMetadataDomainID & InDomainID) const
```

AST · строки 1255–1265

```
1257 Объявляет — const UPCGData* Data = Cast<UPCGData>(GetOuter());
1258 Если (!Data)
1260   Записывает в Data значение GetDefault<UPCGData>()
1263 Вызывает check(Data)
1264 Возвращает Data->MetadataDomainSupportsMultiEntries(InDomainID)
```

<a id="sym-569866"></a>

## UPCGMetadata::MetadataDomainSupportsParenting

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1267 · function

```
bool UPCGMetadata::MetadataDomainSupportsParenting(const FPCGMetadataDomainID & InDomainID) const
```

AST · строки 1267–1277

```
1269 Объявляет — const UPCGData* Data = Cast<UPCGData>(GetOuter());
1270 Если (!Data)
1272   Записывает в Data значение GetDefault<UPCGData>()
1275 Вызывает check(Data)
1276 Возвращает Data->MetadataDomainSupportsParenting(InDomainID)
```

<a id="sym-569867"></a>

## UPCGMetadata::SetupDomainsFromOtherMetadataIfNeeded

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1279 · function

```
void UPCGMetadata::SetupDomainsFromOtherMetadataIfNeeded(const UPCGMetadata * OtherMetadata)
```

AST · строки 1279–1297

```
1283 Если (!OtherMetadata || OtherMetadata->DefaultDomain.IsDefault() || !DefaultDomain.IsDefault() || (GetOuter() && GetOuter()->IsA<UPCGData>()))
1285   Завершает вызов без значения
1288 Перебор — for (const auto& It : OtherMetadata->MetadataDomains)
1290   Если (MetadataDomains.Contains(It.Key))
1292     Переходит к следующей итерации — continue;
1295   Вызывает SetupDomain(It.Key, It.Key == OtherMetadata->DefaultDomain)
```

<a id="sym-569868"></a>

## UPCGMetadata::BP_GetMetadataDomain

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1299 · function

```
FPCGMetadataDomainHandle UPCGMetadata::BP_GetMetadataDomain(const FPCGMetadataDomainID & InMetadataDomainID)
```

AST · строки 1299–1309

```
1301 Объявляет — FPCGMetadataDomainHandle Result{};
1302 Если (FindOrCreateMetadataDomain(InMetadataDomainID) != nullptr)
1304   Записывает в Result.bConst значение false
1305   Записывает в Result.DomainHandle значение MetadataDomains[InMetadataDomainID].ToWeakPtr()
1308 Возвращает Result
```

<a id="sym-569869"></a>

## UPCGMetadata::BP_GetConstMetadataDomain

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadata.cpp, строка 1311 · function

```
FPCGMetadataDomainHandle UPCGMetadata::BP_GetConstMetadataDomain(const FPCGMetadataDomainID & InMetadataDomainID) const
```

AST · строки 1311–1321

```
1313 Объявляет — FPCGMetadataDomainHandle Result{};
1314 Если (const TSharedPtr<FPCGMetadataDomain>* Domain = MetadataDomains.Find(InMetadataDomainID))
1316   Записывает в Result.bConst значение true
1317   Записывает в Result.DomainHandle значение Domain->ToWeakPtr()
1320 Возвращает Result
```

<a id="sym-569870"></a>

## PCGMetadataAccessorHelpers::OnException

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 24 · function

```
void PCGMetadataAccessorHelpers::OnException(const FText & ErrorMessage)
```

Передаёт управление UPCGBlueprintHelpers::ThrowBlueprintException с аргументами ErrorMessage. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает UPCGBlueprintHelpers::ThrowBlueprintException(ErrorMessage)
```

<a id="sym-569871"></a>

## PCGMetadataAccessorHelpers::SetAttributeValue

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 29 · function

```
bool PCGMetadataAccessorHelpers::SetAttributeValue(PCGMetadataEntryKey & OutKey,FPCGMetadataDomain * Metadata,const FName AttributeName,const FProperty * ValueProperty,const void * ValuePtr)
```

AST · строки 29–71

```
31 Если (!Metadata)
33   Вызывает UPCGBlueprintHelpers::ThrowBlueprintException(LOCTEXT("InvalidMetadataOrConst", "[PCG] Metadata is invalid or const."))
34   Возвращает false
37 Если (!ValueProperty || !ValuePtr)
39   Вызывает UPCGBlueprintHelpers::ThrowBlueprintException(InvalidValue)
40   Возвращает false
43 Объявляет — FPCGMetadataAttributeBase* BaseAttribute = Metadata->GetMutableAttribute(AttributeName);
44 Если (!BaseAttribute)
46   Вызывает UPCGBlueprintHelpers::ThrowBlueprintException(FText::Format(InvalidAttribute, FText::FromName(AttributeName)))
47   Возвращает false
50 Объявляет — TUniquePtr<const IPCGAttributeAccessor> PropertyAccessor = PCGAttributeAccessorHelpers::CreatePropertyAccessor(ValueProperty);
51 Если (!PropertyAccessor)
53   Вызывает UPCGBlueprintHelpers::ThrowBlueprintException(InvalidValueType)
54   Возвращает false
57 Объявляет — TUniquePtr<IPCGAttributeAccessor> AttributeAccessor = PCGAttributeAccessorHelpers::CreateAccessor(BaseAttribute, Metadata);
58 Вызывает check(AttributeAccessor)
60 Объявляет — FPCGAttributeAccessorKeysEntries AttributeKeys(MakeArrayView(&OutKey, 1));
61 Объявляет — const FPCGAttributeAccessorKeysGenericPtrs PropertyKeys(MakeArrayView<const void*>(&ValuePtr, 1));
63 Объявляет — const bool bSuccess = PropertyAccessor->CopyTo(PropertyKeys, *AttributeAccessor, AttributeKeys, /*Index=*/0, /*Count=*/1, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible);
64 Если (!bSuccess)
66   Вызывает UPCGBlueprintHelpers::ThrowBlueprintException(FText::Format(LOCTEXT("InvalidOpTypeWrite", "[PCG] Cannot write value ({0}) into the attribute {1} ({2})"), FText::FromString(PropertyAccessor->GetUnderlyingDesc().GetTypeString()), FText::FromName(AttributeName), FText::FromString(AttributeAccessor->GetUnderlyingDesc().GetTypeString())))
70 Возвращает bSuccess
```

<a id="sym-569872"></a>

## PCGMetadataAccessorHelpers::GetAttributeValue

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 73 · function

```
bool PCGMetadataAccessorHelpers::GetAttributeValue(PCGMetadataEntryKey InKey,const FPCGMetadataDomain * Metadata,const FName AttributeName,const FProperty * ValueProperty,void * ValuePtr)
```

AST · строки 73–115

```
75 Если (!Metadata)
77   Вызывает UPCGBlueprintHelpers::ThrowBlueprintException(LOCTEXT("InvalidMetadata", "[PCG] Metadata is invalid"))
78   Возвращает false
81 Если (!ValueProperty || !ValuePtr)
83   Вызывает UPCGBlueprintHelpers::ThrowBlueprintException(InvalidValue)
84   Возвращает false
87 Объявляет — const FPCGMetadataAttributeBase* BaseAttribute = Metadata->GetConstAttribute(AttributeName);
88 Если (!BaseAttribute)
90   Вызывает UPCGBlueprintHelpers::ThrowBlueprintException(FText::Format(InvalidAttribute, FText::FromName(AttributeName)))
91   Возвращает false
94 Объявляет — TUniquePtr<IPCGAttributeAccessor> PropertyAccessor = PCGAttributeAccessorHelpers::CreatePropertyAccessor(ValueProperty);
95 Если (!PropertyAccessor)
97   Вызывает UPCGBlueprintHelpers::ThrowBlueprintException(InvalidValueType)
98   Возвращает false
101 Объявляет — TUniquePtr<const IPCGAttributeAccessor> AttributeAccessor = PCGAttributeAccessorHelpers::CreateConstAccessor(BaseAttribute, Metadata);
102 Вызывает check(AttributeAccessor)
104 Объявляет — const FPCGAttributeAccessorKeysEntries AttributeKeys(MakeArrayView(&InKey, 1));
105 Объявляет — FPCGAttributeAccessorKeysGenericPtrs PropertyKeys(MakeArrayView<void*>(&ValuePtr, 1));
107 Объявляет — const bool bSuccess = AttributeAccessor->CopyTo(AttributeKeys, *PropertyAccessor, PropertyKeys, /*Index=*/0, /*Count=*/1, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible);
108 Если (!bSuccess)
110   Вызывает UPCGBlueprintHelpers::ThrowBlueprintException(FText::Format(LOCTEXT("InvalidOpTypeRead", "[PCG] Cannot read value ({0}) from the attribute {1} ({2})"), FText::FromString(PropertyAccessor->GetUnderlyingDesc().GetTypeString()), FText::FromName(AttributeName), FText::FromString(AttributeAccessor->GetUnderlyingDesc().GetTypeString())))
114 Возвращает bSuccess
```

<a id="sym-569873"></a>

## UPCGMetadataAccessorHelpers::GetAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 120 · function

```
T UPCGMetadataAccessorHelpers::GetAttribute(PCGMetadataEntryKey Key,const UPCGMetadata * Metadata,FName AttributeName)
```

AST · строки 120–159

```
122 Если (!Metadata)
124   Вызывает PCGMetadataAccessorHelpers::OnException(PCGMetadataAccessorHelpers::NoMetadata)
125   Возвращает T{}
128 Объявляет — const FPCGMetadataAttributeBase* AttributeBase = Metadata->GetConstAttribute(AttributeName);
129 Если (!AttributeBase)
131   Вызывает PCGMetadataAccessorHelpers::OnException(FText::Format(PCGMetadataAccessorHelpers::InvalidAttributeNameFormat, FText::FromName(AttributeName)))
132   Возвращает T{}
135 Если (AttributeBase->GetTypeId() == PCG::Private::MetadataTypes<T>::Id)
137   Возвращает static_cast<const FPCGMetadataAttribute<T>*>(AttributeBase)->GetValueFromItemKey(Key)
139 Иначе
139   Если (std::is_same_v<T, FString>)
142     Если (AttributeBase->GetTypeId() == PCG::Private::MetadataTypes<FSoftObjectPath>::Id)
144       Возвращает static_cast<const FPCGMetadataAttribute<FSoftObjectPath>*>(AttributeBase)->GetValueFromItemKey(Key).ToString()
146     Иначе
146       Если (AttributeBase->GetTypeId() == PCG::Private::MetadataTypes<FSoftClassPath>::Id)
148         Возвращает static_cast<const FPCGMetadataAttribute<FSoftClassPath>*>(AttributeBase)->GetValueFromItemKey(Key).ToString()
152 Вызывает PCGMetadataAccessorHelpers::OnException(FText::Format( PCGMetadataAccessorHelpers::InvalidTypeFormat, FText::FromName(AttributeName), FText::FromString(PCG::Private::GetTypeName(AttributeBase->GetTypeId())), FText::FromString(PCG::Private::GetTypeName(PCG::Private::MetadataTypes<T>::Id))))
158 Возвращает T{}
```

<a id="sym-569874"></a>

## UPCGMetadataAccessorHelpers::SetAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 162 · function

```
void UPCGMetadataAccessorHelpers::SetAttribute(PCGMetadataEntryKey & Key,UPCGMetadata * Metadata,FName AttributeName,const T & Value)
```

AST · строки 162–191

```
164 Если (!Metadata)
166   Вызывает PCGMetadataAccessorHelpers::OnException(PCGMetadataAccessorHelpers::NoMetadata)
167   Завершает вызов без значения
170 Вызывает Metadata->InitializeOnSet(Key)
172 Если (Key == PCGInvalidEntryKey)
174   Вызывает PCGMetadataAccessorHelpers::OnException(LOCTEXT("NoMetadataEntry", "[PCG] Metadata key has no entry, therefore can't set values"))
175   Завершает вызов без значения
178 Объявляет — FPCGMetadataAttribute<T>* Attribute = static_cast<FPCGMetadataAttribute<T>*>(Metadata->GetMutableAttribute(AttributeName));
179 Если (Attribute && Attribute->GetTypeId() == PCG::Private::MetadataTypes<T>::Id)
181   Вызывает Attribute->SetValue(Key, Value)
183 Иначе
183   Если (Attribute)
185     Вызывает PCGMetadataAccessorHelpers::OnException(FText::Format(PCGMetadataAccessorHelpers::InvalidTypeFormat, FText::FromName(AttributeName), FText::FromString(PCG::Private::GetTypeName(Attribute->GetTypeId())), FText::FromString(PCG::Private::GetTypeName(PCG::Private::MetadataTypes<T>::Id))))
187   Иначе
189     Вызывает PCGMetadataAccessorHelpers::OnException(FText::Format(PCGMetadataAccessorHelpers::InvalidAttributeNameFormat, FText::FromName(AttributeName)))
```

<a id="sym-569875"></a>

## UPCGMetadataAccessorHelpers::HasAttributeSetByMetadataKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 193 · function

```
bool UPCGMetadataAccessorHelpers::HasAttributeSetByMetadataKey(PCGMetadataEntryKey Key,const UPCGMetadata * Metadata,FName AttributeName)
```

AST · строки 193–216

```
195 Если (!Metadata)
197   Вызывает PCGMetadataAccessorHelpers::OnException(PCGMetadataAccessorHelpers::NoMetadata)
198   Возвращает false
202 Если (Key == PCGInvalidEntryKey)
204   Возвращает false
207 Если (const FPCGMetadataAttributeBase* Attribute = Metadata->GetConstAttribute(AttributeName))
209   Возвращает Attribute->HasNonDefaultValue(Key)
211 Иначе
213   Вызывает PCGMetadataAccessorHelpers::OnException(FText::Format(PCGMetadataAccessorHelpers::InvalidAttributeNameFormat, FText::FromName(AttributeName)))
214   Возвращает false
```

<a id="sym-569876"></a>

## UPCGMetadataAccessorHelpers::GetInteger32AttributeByMetadataKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 218 · function

```
int32 UPCGMetadataAccessorHelpers::GetInteger32AttributeByMetadataKey(int64 Key,const UPCGMetadata * Metadata,FName AttributeName)
```

AST · строки 218–221

```
220 Возвращает GetAttribute<int32>(Key, Metadata, AttributeName)
```

<a id="sym-569877"></a>

## UPCGMetadataAccessorHelpers::SetInteger32AttributeByMetadataKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 223 · function

```
void UPCGMetadataAccessorHelpers::SetInteger32AttributeByMetadataKey(int64 & Key,UPCGMetadata * Metadata,FName AttributeName,int32 Value)
```

Передаёт управление SetAttribute с аргументами Key, Metadata, AttributeName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает SetAttribute(Key, Metadata, AttributeName, Value)
```

<a id="sym-569878"></a>

## UPCGMetadataAccessorHelpers::GetInteger64AttributeByMetadataKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 228 · function

```
int64 UPCGMetadataAccessorHelpers::GetInteger64AttributeByMetadataKey(int64 Key,const UPCGMetadata * Metadata,FName AttributeName)
```

AST · строки 228–231

```
230 Возвращает GetAttribute<int64>(Key, Metadata, AttributeName)
```

<a id="sym-569879"></a>

## UPCGMetadataAccessorHelpers::SetInteger64AttributeByMetadataKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 233 · function

```
void UPCGMetadataAccessorHelpers::SetInteger64AttributeByMetadataKey(int64 & Key,UPCGMetadata * Metadata,FName AttributeName,int64 Value)
```

Передаёт управление SetAttribute с аргументами Key, Metadata, AttributeName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 233–236

```
235 Вызывает SetAttribute(Key, Metadata, AttributeName, Value)
```

<a id="sym-569880"></a>

## UPCGMetadataAccessorHelpers::GetFloatAttributeByMetadataKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 238 · function

```
float UPCGMetadataAccessorHelpers::GetFloatAttributeByMetadataKey(int64 Key,const UPCGMetadata * Metadata,FName AttributeName)
```

AST · строки 238–241

```
240 Возвращает GetAttribute<float>(Key, Metadata, AttributeName)
```

<a id="sym-569881"></a>

## UPCGMetadataAccessorHelpers::SetFloatAttributeByMetadataKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 243 · function

```
void UPCGMetadataAccessorHelpers::SetFloatAttributeByMetadataKey(int64 & Key,UPCGMetadata * Metadata,FName AttributeName,float Value)
```

Передаёт управление SetAttribute с аргументами Key, Metadata, AttributeName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает SetAttribute(Key, Metadata, AttributeName, Value)
```

<a id="sym-569882"></a>

## UPCGMetadataAccessorHelpers::GetDoubleAttributeByMetadataKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 248 · function

```
double UPCGMetadataAccessorHelpers::GetDoubleAttributeByMetadataKey(int64 Key,const UPCGMetadata * Metadata,FName AttributeName)
```

AST · строки 248–251

```
250 Возвращает GetAttribute<double>(Key, Metadata, AttributeName)
```

<a id="sym-569883"></a>

## UPCGMetadataAccessorHelpers::SetDoubleAttributeByMetadataKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 253 · function

```
void UPCGMetadataAccessorHelpers::SetDoubleAttributeByMetadataKey(int64 & Key,UPCGMetadata * Metadata,FName AttributeName,double Value)
```

Передаёт управление SetAttribute с аргументами Key, Metadata, AttributeName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 253–256

```
255 Вызывает SetAttribute(Key, Metadata, AttributeName, Value)
```

<a id="sym-569884"></a>

## UPCGMetadataAccessorHelpers::GetVectorAttributeByMetadataKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 258 · function

```
FVector UPCGMetadataAccessorHelpers::GetVectorAttributeByMetadataKey(int64 Key,const UPCGMetadata * Metadata,FName AttributeName)
```

AST · строки 258–261

```
260 Возвращает GetAttribute<FVector>(Key, Metadata, AttributeName)
```

<a id="sym-569885"></a>

## UPCGMetadataAccessorHelpers::SetVectorAttributeByMetadataKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 263 · function

```
void UPCGMetadataAccessorHelpers::SetVectorAttributeByMetadataKey(int64 & Key,UPCGMetadata * Metadata,FName AttributeName,const FVector & Value)
```

Передаёт управление SetAttribute с аргументами Key, Metadata, AttributeName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 263–266

```
265 Вызывает SetAttribute(Key, Metadata, AttributeName, Value)
```

<a id="sym-569886"></a>

## UPCGMetadataAccessorHelpers::GetVector4AttributeByMetadataKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 268 · function

```
FVector4 UPCGMetadataAccessorHelpers::GetVector4AttributeByMetadataKey(int64 Key,const UPCGMetadata * Metadata,FName AttributeName)
```

AST · строки 268–271

```
270 Возвращает GetAttribute<FVector4>(Key, Metadata, AttributeName)
```

<a id="sym-569887"></a>

## UPCGMetadataAccessorHelpers::SetVector4AttributeByMetadataKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 273 · function

```
void UPCGMetadataAccessorHelpers::SetVector4AttributeByMetadataKey(int64 & Key,UPCGMetadata * Metadata,FName AttributeName,const FVector4 & Value)
```

Передаёт управление SetAttribute с аргументами Key, Metadata, AttributeName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает SetAttribute(Key, Metadata, AttributeName, Value)
```

<a id="sym-569888"></a>

## UPCGMetadataAccessorHelpers::GetVector2AttributeByMetadataKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 278 · function

```
FVector2D UPCGMetadataAccessorHelpers::GetVector2AttributeByMetadataKey(int64 Key,const UPCGMetadata * Metadata,FName AttributeName)
```

AST · строки 278–281

```
280 Возвращает GetAttribute<FVector2D>(Key, Metadata, AttributeName)
```

<a id="sym-569889"></a>

## UPCGMetadataAccessorHelpers::SetVector2AttributeByMetadataKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 283 · function

```
void UPCGMetadataAccessorHelpers::SetVector2AttributeByMetadataKey(int64 & Key,UPCGMetadata * Metadata,FName AttributeName,const FVector2D & Value)
```

Передаёт управление SetAttribute с аргументами Key, Metadata, AttributeName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 283–286

```
285 Вызывает SetAttribute(Key, Metadata, AttributeName, Value)
```

<a id="sym-569890"></a>

## UPCGMetadataAccessorHelpers::GetRotatorAttributeByMetadataKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 288 · function

```
FRotator UPCGMetadataAccessorHelpers::GetRotatorAttributeByMetadataKey(int64 Key,const UPCGMetadata * Metadata,FName AttributeName)
```

AST · строки 288–291

```
290 Возвращает GetAttribute<FRotator>(Key, Metadata, AttributeName)
```

<a id="sym-569891"></a>

## UPCGMetadataAccessorHelpers::SetRotatorAttributeByMetadataKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 293 · function

```
void UPCGMetadataAccessorHelpers::SetRotatorAttributeByMetadataKey(int64 & Key,UPCGMetadata * Metadata,FName AttributeName,const FRotator & Value)
```

Передаёт управление SetAttribute с аргументами Key, Metadata, AttributeName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 293–296

```
295 Вызывает SetAttribute(Key, Metadata, AttributeName, Value)
```

<a id="sym-569892"></a>

## UPCGMetadataAccessorHelpers::GetQuatAttributeByMetadataKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 298 · function

```
FQuat UPCGMetadataAccessorHelpers::GetQuatAttributeByMetadataKey(int64 Key,const UPCGMetadata * Metadata,FName AttributeName)
```

AST · строки 298–301

```
300 Возвращает GetAttribute<FQuat>(Key, Metadata, AttributeName)
```

<a id="sym-569893"></a>

## UPCGMetadataAccessorHelpers::SetQuatAttributeByMetadataKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 303 · function

```
void UPCGMetadataAccessorHelpers::SetQuatAttributeByMetadataKey(int64 & Key,UPCGMetadata * Metadata,FName AttributeName,const FQuat & Value)
```

Передаёт управление SetAttribute с аргументами Key, Metadata, AttributeName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 303–306

```
305 Вызывает SetAttribute(Key, Metadata, AttributeName, Value)
```

<a id="sym-569894"></a>

## UPCGMetadataAccessorHelpers::GetTransformAttributeByMetadataKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 308 · function

```
FTransform UPCGMetadataAccessorHelpers::GetTransformAttributeByMetadataKey(int64 Key,const UPCGMetadata * Metadata,FName AttributeName)
```

AST · строки 308–311

```
310 Возвращает GetAttribute<FTransform>(Key, Metadata, AttributeName)
```

<a id="sym-569895"></a>

## UPCGMetadataAccessorHelpers::SetTransformAttributeByMetadataKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 313 · function

```
void UPCGMetadataAccessorHelpers::SetTransformAttributeByMetadataKey(int64 & Key,UPCGMetadata * Metadata,FName AttributeName,const FTransform & Value)
```

Передаёт управление SetAttribute с аргументами Key, Metadata, AttributeName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 313–316

```
315 Вызывает SetAttribute(Key, Metadata, AttributeName, Value)
```

<a id="sym-569896"></a>

## UPCGMetadataAccessorHelpers::GetStringAttributeByMetadataKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 318 · function

```
FString UPCGMetadataAccessorHelpers::GetStringAttributeByMetadataKey(int64 Key,const UPCGMetadata * Metadata,FName AttributeName)
```

AST · строки 318–321

```
320 Возвращает GetAttribute<FString>(Key, Metadata, AttributeName)
```

<a id="sym-569897"></a>

## UPCGMetadataAccessorHelpers::SetStringAttributeByMetadataKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 323 · function

```
void UPCGMetadataAccessorHelpers::SetStringAttributeByMetadataKey(int64 & Key,UPCGMetadata * Metadata,FName AttributeName,const FString & Value)
```

Передаёт управление SetAttribute с аргументами Key, Metadata, AttributeName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 323–326

```
325 Вызывает SetAttribute(Key, Metadata, AttributeName, Value)
```

<a id="sym-569898"></a>

## UPCGMetadataAccessorHelpers::GetBoolAttributeByMetadataKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 328 · function

```
bool UPCGMetadataAccessorHelpers::GetBoolAttributeByMetadataKey(int64 Key,const UPCGMetadata * Metadata,FName AttributeName)
```

AST · строки 328–331

```
330 Возвращает GetAttribute<bool>(Key, Metadata, AttributeName)
```

<a id="sym-569899"></a>

## UPCGMetadataAccessorHelpers::SetBoolAttributeByMetadataKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 333 · function

```
void UPCGMetadataAccessorHelpers::SetBoolAttributeByMetadataKey(int64 & Key,UPCGMetadata * Metadata,FName AttributeName,bool Value)
```

Передаёт управление SetAttribute с аргументами Key, Metadata, AttributeName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 333–336

```
335 Вызывает SetAttribute(Key, Metadata, AttributeName, Value)
```

<a id="sym-569900"></a>

## UPCGMetadataAccessorHelpers::GetSoftObjectPathAttributeByMetadataKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 338 · function

```
FSoftObjectPath UPCGMetadataAccessorHelpers::GetSoftObjectPathAttributeByMetadataKey(int64 Key,const UPCGMetadata * Metadata,FName AttributeName)
```

AST · строки 338–341

```
340 Возвращает GetAttribute<FSoftObjectPath>(Key, Metadata, AttributeName)
```

<a id="sym-569901"></a>

## UPCGMetadataAccessorHelpers::SetSoftObjectPathAttributeByMetadataKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 343 · function

```
void UPCGMetadataAccessorHelpers::SetSoftObjectPathAttributeByMetadataKey(int64 & Key,UPCGMetadata * Metadata,FName AttributeName,const FSoftObjectPath & Value)
```

Передаёт управление SetAttribute с аргументами Key, Metadata, AttributeName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 343–346

```
345 Вызывает SetAttribute(Key, Metadata, AttributeName, Value)
```

<a id="sym-569902"></a>

## UPCGMetadataAccessorHelpers::GetSoftClassPathAttributeByMetadataKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 348 · function

```
FSoftClassPath UPCGMetadataAccessorHelpers::GetSoftClassPathAttributeByMetadataKey(int64 Key,const UPCGMetadata * Metadata,FName AttributeName)
```

AST · строки 348–351

```
350 Возвращает GetAttribute<FSoftClassPath>(Key, Metadata, AttributeName)
```

<a id="sym-569903"></a>

## UPCGMetadataAccessorHelpers::SetSoftClassPathAttributeByMetadataKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 353 · function

```
void UPCGMetadataAccessorHelpers::SetSoftClassPathAttributeByMetadataKey(int64 & Key,UPCGMetadata * Metadata,FName AttributeName,const FSoftClassPath & Value)
```

Передаёт управление SetAttribute с аргументами Key, Metadata, AttributeName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 353–356

```
355 Вызывает SetAttribute(Key, Metadata, AttributeName, Value)
```

<a id="sym-569904"></a>

## UPCGMetadataAccessorHelpers::SetAttributeFromPropertyByMetadataKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 358 · function

```
bool UPCGMetadataAccessorHelpers::SetAttributeFromPropertyByMetadataKey(int64 & Key,UPCGMetadata * Metadata,FName AttributeName,const UObject * Object,FName PropertyName)
```

AST · строки 358–372

```
360 Если (!Object)
362   Возвращает false
365 Объявляет — const FProperty* Property = FindFProperty<FProperty>(Object->GetClass(), PropertyName);
366 Если (!Property)
368   Возвращает false
371 Возвращает Metadata->SetAttributeFromProperty(AttributeName, Key, Object, Property, /*bCreate=*/ true)
```

<a id="sym-569905"></a>

## UPCGMetadataAccessorHelpers::CopyPoint

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 375 · function

```
void UPCGMetadataAccessorHelpers::CopyPoint(const FPCGPoint & InPoint,FPCGPoint & OutPoint,bool bCopyMetadata,const UPCGMetadata * InMetadata,UPCGMetadata * OutMetadata)
```

AST · строки 375–389

```
378 Записывает в OutPoint значение InPoint
381 Если (bCopyMetadata)
383   Вызывает InitializeMetadata(OutPoint, OutMetadata, InPoint, InMetadata)
385 Иначе
387   Записывает в OutPoint.MetadataEntry значение PCGInvalidEntryKey
```

<a id="sym-569906"></a>

## UPCGMetadataAccessorHelpers::InitializeMetadata

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 391 · function

```
void UPCGMetadataAccessorHelpers::InitializeMetadata(FPCGPoint & Point,UPCGMetadata * Metadata)
```

AST · строки 391–394

```
393 Записывает в Point.MetadataEntry значение Metadata ? Metadata->AddEntry() : PCGInvalidEntryKey
```

<a id="sym-569907"></a>

## UPCGMetadataAccessorHelpers::InitializeMetadata

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 396 · function

```
void UPCGMetadataAccessorHelpers::InitializeMetadata(FPCGPoint & Point,UPCGMetadata * Metadata,const FPCGPoint & ParentPoint,const UPCGMetadata * ParentMetadata)
```

AST · строки 396–416

```
398 Если (Metadata)
401   Если (!ParentMetadata || Metadata->HasParent(ParentMetadata))
403     Записывает в Point.MetadataEntry значение Metadata->AddEntry(ParentPoint.MetadataEntry)
405   Иначе
408     Записывает в Point.MetadataEntry значение Metadata->AddEntry()
409     Вызывает Metadata->SetPointAttributes(ParentPoint, ParentMetadata, Point)
412 Иначе
414   Записывает в Point.MetadataEntry значение PCGInvalidEntryKey
```

<a id="sym-569908"></a>

## UPCGMetadataAccessorHelpers::InitializeMetadataWithParent

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 418 · function

```
void UPCGMetadataAccessorHelpers::InitializeMetadataWithParent(FPCGPoint & Point,UPCGMetadata * Metadata,const FPCGPoint & ParentPoint,const UPCGMetadata * ParentMetadata)
```

AST · строки 418–421

```
420 Записывает в Point.MetadataEntry значение Metadata ? (Metadata->HasParent(ParentMetadata) ? Metadata->AddEntry(ParentPoint.MetadataEntry) : Metadata->AddEntry()) : PCGInvalidEntryKey
```

<a id="sym-569909"></a>

## UPCGMetadataAccessorHelpers::GetInteger32Attribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 423 · function

```
int32 UPCGMetadataAccessorHelpers::GetInteger32Attribute(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

AST · строки 423–426

```
425 Возвращает GetAttribute<int32>(Point.MetadataEntry, Metadata, AttributeName)
```

<a id="sym-569910"></a>

## UPCGMetadataAccessorHelpers::SetInteger32Attribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 428 · function

```
void UPCGMetadataAccessorHelpers::SetInteger32Attribute(FPCGPoint & Point,UPCGMetadata * Metadata,FName AttributeName,int32 Value)
```

Передаёт управление SetAttribute с аргументами Point.MetadataEntry, Metadata, AttributeName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 428–431

```
430 Вызывает SetAttribute(Point.MetadataEntry, Metadata, AttributeName, Value)
```

<a id="sym-569911"></a>

## UPCGMetadataAccessorHelpers::GetInteger64Attribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 433 · function

```
int64 UPCGMetadataAccessorHelpers::GetInteger64Attribute(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

AST · строки 433–436

```
435 Возвращает GetAttribute<int64>(Point.MetadataEntry, Metadata, AttributeName)
```

<a id="sym-569912"></a>

## UPCGMetadataAccessorHelpers::SetInteger64Attribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 438 · function

```
void UPCGMetadataAccessorHelpers::SetInteger64Attribute(FPCGPoint & Point,UPCGMetadata * Metadata,FName AttributeName,int64 Value)
```

Передаёт управление SetAttribute с аргументами Point.MetadataEntry, Metadata, AttributeName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 438–441

```
440 Вызывает SetAttribute(Point.MetadataEntry, Metadata, AttributeName, Value)
```

<a id="sym-569913"></a>

## UPCGMetadataAccessorHelpers::GetFloatAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 443 · function

```
float UPCGMetadataAccessorHelpers::GetFloatAttribute(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

AST · строки 443–446

```
445 Возвращает GetAttribute<float>(Point.MetadataEntry, Metadata, AttributeName)
```

<a id="sym-569914"></a>

## UPCGMetadataAccessorHelpers::SetFloatAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 448 · function

```
void UPCGMetadataAccessorHelpers::SetFloatAttribute(FPCGPoint & Point,UPCGMetadata * Metadata,FName AttributeName,float Value)
```

Передаёт управление SetAttribute с аргументами Point.MetadataEntry, Metadata, AttributeName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 448–451

```
450 Вызывает SetAttribute(Point.MetadataEntry, Metadata, AttributeName, Value)
```

<a id="sym-569915"></a>

## UPCGMetadataAccessorHelpers::GetDoubleAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 453 · function

```
double UPCGMetadataAccessorHelpers::GetDoubleAttribute(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

AST · строки 453–456

```
455 Возвращает GetAttribute<double>(Point.MetadataEntry, Metadata, AttributeName)
```

<a id="sym-569916"></a>

## UPCGMetadataAccessorHelpers::SetDoubleAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 458 · function

```
void UPCGMetadataAccessorHelpers::SetDoubleAttribute(FPCGPoint & Point,UPCGMetadata * Metadata,FName AttributeName,double Value)
```

Передаёт управление SetAttribute с аргументами Point.MetadataEntry, Metadata, AttributeName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 458–461

```
460 Вызывает SetAttribute(Point.MetadataEntry, Metadata, AttributeName, Value)
```

<a id="sym-569917"></a>

## UPCGMetadataAccessorHelpers::GetVectorAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 463 · function

```
FVector UPCGMetadataAccessorHelpers::GetVectorAttribute(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

AST · строки 463–466

```
465 Возвращает GetAttribute<FVector>(Point.MetadataEntry, Metadata, AttributeName)
```

<a id="sym-569918"></a>

## UPCGMetadataAccessorHelpers::SetVectorAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 468 · function

```
void UPCGMetadataAccessorHelpers::SetVectorAttribute(FPCGPoint & Point,UPCGMetadata * Metadata,FName AttributeName,const FVector & Value)
```

Передаёт управление SetAttribute с аргументами Point.MetadataEntry, Metadata, AttributeName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 468–471

```
470 Вызывает SetAttribute(Point.MetadataEntry, Metadata, AttributeName, Value)
```

<a id="sym-569919"></a>

## UPCGMetadataAccessorHelpers::GetVector4Attribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 473 · function

```
FVector4 UPCGMetadataAccessorHelpers::GetVector4Attribute(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

AST · строки 473–476

```
475 Возвращает GetAttribute<FVector4>(Point.MetadataEntry, Metadata, AttributeName)
```

<a id="sym-569920"></a>

## UPCGMetadataAccessorHelpers::SetVector4Attribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 478 · function

```
void UPCGMetadataAccessorHelpers::SetVector4Attribute(FPCGPoint & Point,UPCGMetadata * Metadata,FName AttributeName,const FVector4 & Value)
```

Передаёт управление SetAttribute с аргументами Point.MetadataEntry, Metadata, AttributeName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 478–481

```
480 Вызывает SetAttribute(Point.MetadataEntry, Metadata, AttributeName, Value)
```

<a id="sym-569921"></a>

## UPCGMetadataAccessorHelpers::GetVector2Attribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 483 · function

```
FVector2D UPCGMetadataAccessorHelpers::GetVector2Attribute(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

AST · строки 483–486

```
485 Возвращает GetAttribute<FVector2D>(Point.MetadataEntry, Metadata, AttributeName)
```

<a id="sym-569922"></a>

## UPCGMetadataAccessorHelpers::SetVector2Attribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 488 · function

```
void UPCGMetadataAccessorHelpers::SetVector2Attribute(FPCGPoint & Point,UPCGMetadata * Metadata,FName AttributeName,const FVector2D & Value)
```

Передаёт управление SetAttribute с аргументами Point.MetadataEntry, Metadata, AttributeName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 488–491

```
490 Вызывает SetAttribute(Point.MetadataEntry, Metadata, AttributeName, Value)
```

<a id="sym-569923"></a>

## UPCGMetadataAccessorHelpers::GetRotatorAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 493 · function

```
FRotator UPCGMetadataAccessorHelpers::GetRotatorAttribute(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

AST · строки 493–496

```
495 Возвращает GetAttribute<FRotator>(Point.MetadataEntry, Metadata, AttributeName)
```

<a id="sym-569924"></a>

## UPCGMetadataAccessorHelpers::SetRotatorAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 498 · function

```
void UPCGMetadataAccessorHelpers::SetRotatorAttribute(FPCGPoint & Point,UPCGMetadata * Metadata,FName AttributeName,const FRotator & Value)
```

Передаёт управление SetAttribute с аргументами Point.MetadataEntry, Metadata, AttributeName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 498–501

```
500 Вызывает SetAttribute(Point.MetadataEntry, Metadata, AttributeName, Value)
```

<a id="sym-569925"></a>

## UPCGMetadataAccessorHelpers::GetQuatAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 503 · function

```
FQuat UPCGMetadataAccessorHelpers::GetQuatAttribute(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

AST · строки 503–506

```
505 Возвращает GetAttribute<FQuat>(Point.MetadataEntry, Metadata, AttributeName)
```

<a id="sym-569926"></a>

## UPCGMetadataAccessorHelpers::SetQuatAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 508 · function

```
void UPCGMetadataAccessorHelpers::SetQuatAttribute(FPCGPoint & Point,UPCGMetadata * Metadata,FName AttributeName,const FQuat & Value)
```

Передаёт управление SetAttribute с аргументами Point.MetadataEntry, Metadata, AttributeName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 508–511

```
510 Вызывает SetAttribute(Point.MetadataEntry, Metadata, AttributeName, Value)
```

<a id="sym-569927"></a>

## UPCGMetadataAccessorHelpers::GetTransformAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 513 · function

```
FTransform UPCGMetadataAccessorHelpers::GetTransformAttribute(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

AST · строки 513–516

```
515 Возвращает GetAttribute<FTransform>(Point.MetadataEntry, Metadata, AttributeName)
```

<a id="sym-569928"></a>

## UPCGMetadataAccessorHelpers::SetTransformAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 518 · function

```
void UPCGMetadataAccessorHelpers::SetTransformAttribute(FPCGPoint & Point,UPCGMetadata * Metadata,FName AttributeName,const FTransform & Value)
```

Передаёт управление SetAttribute с аргументами Point.MetadataEntry, Metadata, AttributeName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 518–521

```
520 Вызывает SetAttribute(Point.MetadataEntry, Metadata, AttributeName, Value)
```

<a id="sym-569929"></a>

## UPCGMetadataAccessorHelpers::GetStringAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 523 · function

```
FString UPCGMetadataAccessorHelpers::GetStringAttribute(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

AST · строки 523–526

```
525 Возвращает GetAttribute<FString>(Point.MetadataEntry, Metadata, AttributeName)
```

<a id="sym-569930"></a>

## UPCGMetadataAccessorHelpers::SetStringAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 528 · function

```
void UPCGMetadataAccessorHelpers::SetStringAttribute(FPCGPoint & Point,UPCGMetadata * Metadata,FName AttributeName,const FString & Value)
```

Передаёт управление SetAttribute с аргументами Point.MetadataEntry, Metadata, AttributeName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 528–531

```
530 Вызывает SetAttribute(Point.MetadataEntry, Metadata, AttributeName, Value)
```

<a id="sym-569931"></a>

## UPCGMetadataAccessorHelpers::GetNameAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 533 · function

```
FName UPCGMetadataAccessorHelpers::GetNameAttribute(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

AST · строки 533–536

```
535 Возвращает GetAttribute<FName>(Point.MetadataEntry, Metadata, AttributeName)
```

<a id="sym-569932"></a>

## UPCGMetadataAccessorHelpers::SetNameAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 538 · function

```
void UPCGMetadataAccessorHelpers::SetNameAttribute(FPCGPoint & Point,UPCGMetadata * Metadata,FName AttributeName,const FName & Value)
```

Передаёт управление SetAttribute с аргументами Point.MetadataEntry, Metadata, AttributeName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 538–541

```
540 Вызывает SetAttribute(Point.MetadataEntry, Metadata, AttributeName, Value)
```

<a id="sym-569933"></a>

## UPCGMetadataAccessorHelpers::GetBoolAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 543 · function

```
bool UPCGMetadataAccessorHelpers::GetBoolAttribute(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

AST · строки 543–546

```
545 Возвращает GetAttribute<bool>(Point.MetadataEntry, Metadata, AttributeName)
```

<a id="sym-569934"></a>

## UPCGMetadataAccessorHelpers::SetBoolAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 548 · function

```
void UPCGMetadataAccessorHelpers::SetBoolAttribute(FPCGPoint & Point,UPCGMetadata * Metadata,FName AttributeName,bool Value)
```

Передаёт управление SetAttribute с аргументами Point.MetadataEntry, Metadata, AttributeName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 548–551

```
550 Вызывает SetAttribute(Point.MetadataEntry, Metadata, AttributeName, Value)
```

<a id="sym-569935"></a>

## UPCGMetadataAccessorHelpers::GetSoftObjectPathAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 553 · function

```
FSoftObjectPath UPCGMetadataAccessorHelpers::GetSoftObjectPathAttribute(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

AST · строки 553–556

```
555 Возвращает GetAttribute<FSoftObjectPath>(Point.MetadataEntry, Metadata, AttributeName)
```

<a id="sym-569936"></a>

## UPCGMetadataAccessorHelpers::SetSoftObjectPathAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 558 · function

```
void UPCGMetadataAccessorHelpers::SetSoftObjectPathAttribute(FPCGPoint & Point,UPCGMetadata * Metadata,FName AttributeName,const FSoftObjectPath & Value)
```

Передаёт управление SetAttribute с аргументами Point.MetadataEntry, Metadata, AttributeName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 558–561

```
560 Вызывает SetAttribute(Point.MetadataEntry, Metadata, AttributeName, Value)
```

<a id="sym-569937"></a>

## UPCGMetadataAccessorHelpers::GetSoftClassPathAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 563 · function

```
FSoftClassPath UPCGMetadataAccessorHelpers::GetSoftClassPathAttribute(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

AST · строки 563–566

```
565 Возвращает GetAttribute<FSoftClassPath>(Point.MetadataEntry, Metadata, AttributeName)
```

<a id="sym-569938"></a>

## UPCGMetadataAccessorHelpers::SetSoftClassPathAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 568 · function

```
void UPCGMetadataAccessorHelpers::SetSoftClassPathAttribute(FPCGPoint & Point,UPCGMetadata * Metadata,FName AttributeName,const FSoftClassPath & Value)
```

Передаёт управление SetAttribute с аргументами Point.MetadataEntry, Metadata, AttributeName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 568–571

```
570 Вызывает SetAttribute(Point.MetadataEntry, Metadata, AttributeName, Value)
```

<a id="sym-569939"></a>

## UPCGMetadataAccessorHelpers::HasAttributeSet

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 573 · function

```
bool UPCGMetadataAccessorHelpers::HasAttributeSet(const FPCGPoint & Point,const UPCGMetadata * Metadata,FName AttributeName)
```

Возвращает результат HasAttributeSetByMetadataKey с аргументами Point.MetadataEntry, Metadata, AttributeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 573–576

```
575 Возвращает HasAttributeSetByMetadataKey(Point.MetadataEntry, Metadata, AttributeName)
```

<a id="sym-569940"></a>

## PCGMetadataAccessorHelpers::GetSetAttributeValue

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 584 · function

```
void PCGMetadataAccessorHelpers::GetSetAttributeValue(KeyType Key,MetadataType * Metadata,UObject * Context,FFrame & Stack,RESULT_DECL)
```

AST с фрагментами · строки 584–612

```
586 Записывает в P_GET_PROPERTY(FNameProperty, Name) // Read wildcard value input. Stack.MostRecentPropertyContainer значение nullptr
590 Записывает в Stack.MostRecentProperty значение nullptr
591 Вызывает Stack.StepCompiledIn<FProperty>(nullptr)
593 Объявляет — const FProperty* TargetProperty = Stack.MostRecentProperty;
594 Объявляет — void* TargetPtr = Stack.MostRecentPropertyContainer;
596 Операция — P_FINISH
598 Операция — P_NATIVE_BEGIN
600 Операция — static_assert(std::is_const_v<MetadataType> != std::is_reference_v<KeyType>);
602 Если (std::is_const_v<MetadataType>)
604   Записывает в *static_cast<bool*>(RESULT_PARAM) значение PCGMetadataAccessorHelpers::GetAttributeValue(Key, Metadata, Name, TargetProperty, TargetPtr)
606 Иначе
608   Записывает в *static_cast<bool*>(RESULT_PARAM) значение PCGMetadataAccessorHelpers::SetAttributeValue(Key, Metadata, Name, TargetProperty, TargetPtr)
611 Операция — P_NATIVE_END
```

<a id="sym-569941"></a>

## DEFINE_FUNCTION

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 615 · function

```
DEFINE_FUNCTION(UPCGMetadataAccessorHelpers::execSetAttributeValueByMetadataKey)
```

AST с фрагментами · строки 615–621

```
617 Вызывает P_GET_OBJECT(UPCGMetadata, Metadata)
618 Вызывает P_GET_PROPERTY_REF(FInt64Property, Key)
620 Вызывает PCGMetadataAccessorHelpers::GetSetAttributeValue<PCGMetadataEntryKey&, FPCGMetadataDomain>(Key, Metadata ? Metadata->GetDefaultMetadataDomain() : nullptr, Context, Stack, RESULT_PARAM)
```

<a id="sym-569942"></a>

## DEFINE_FUNCTION

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 623 · function

```
DEFINE_FUNCTION(UPCGMetadataAccessorHelpers::execGetAttributeValueByMetadataKey)
```

AST с фрагментами · строки 623–629

```
625 Фрагмент с неоднозначным синтаксисом — P_GET_OBJECT(const UPCGMetadata, Metadata) P_GET_PROPERTY(FInt64Property, Key)
628 Вызывает PCGMetadataAccessorHelpers::GetSetAttributeValue<PCGMetadataEntryKey, const FPCGMetadataDomain>(Key, Metadata ? Metadata->GetConstDefaultMetadataDomain() : nullptr, Context, Stack, RESULT_PARAM)
```

<a id="sym-569943"></a>

## DEFINE_FUNCTION

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 631 · function

```
DEFINE_FUNCTION(UPCGMetadataAccessorHelpers::execSetAttributeValue)
```

AST с фрагментами · строки 631–637

```
633 Вызывает P_GET_OBJECT(UPCGMetadata, Metadata)
634 Вызывает P_GET_STRUCT_REF(FPCGPoint, Point)
636 Вызывает PCGMetadataAccessorHelpers::GetSetAttributeValue<PCGMetadataEntryKey&, FPCGMetadataDomain>(Point.MetadataEntry, Metadata ? Metadata->GetDefaultMetadataDomain() : nullptr, Context, Stack, RESULT_PARAM)
```

<a id="sym-569944"></a>

## DEFINE_FUNCTION

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 639 · function

```
DEFINE_FUNCTION(UPCGMetadataAccessorHelpers::execGetAttributeValue)
```

AST с фрагментами · строки 639–645

```
641 Фрагмент с неоднозначным синтаксисом — P_GET_OBJECT(const UPCGMetadata, Metadata) P_GET_STRUCT_REF(FPCGPoint, Point)
644 Вызывает PCGMetadataAccessorHelpers::GetSetAttributeValue<PCGMetadataEntryKey, const FPCGMetadataDomain>(Point.MetadataEntry, Metadata ? Metadata->GetConstDefaultMetadataDomain() : nullptr, Context, Stack, RESULT_PARAM)
```

<a id="sym-569945"></a>

## DEFINE_FUNCTION

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 647 · function

```
DEFINE_FUNCTION(UPCGMetadataAccessorHelpers::execSetAttributeValueByMetadataKeyOnDomain)
```

AST с фрагментами · строки 647–653

```
649 Вызывает P_GET_STRUCT(FPCGMetadataDomainHandle, MetadataDomain)
650 Вызывает P_GET_PROPERTY_REF(FInt64Property, Key)
652 Вызывает PCGMetadataAccessorHelpers::GetSetAttributeValue<PCGMetadataEntryKey&, FPCGMetadataDomain>(Key, MetadataDomain.GetMutableDomain(), Context, Stack, RESULT_PARAM)
```

<a id="sym-569946"></a>

## DEFINE_FUNCTION

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAccessor.cpp, строка 655 · function

```
DEFINE_FUNCTION(UPCGMetadataAccessorHelpers::execGetAttributeValueByMetadataKeyOnDomain)
```

AST с фрагментами · строки 655–661

```
657 Вызывает P_GET_STRUCT(FPCGMetadataDomainHandle, MetadataDomain)
658 Вызывает P_GET_PROPERTY(FInt64Property, Key)
660 Вызывает PCGMetadataAccessorHelpers::GetSetAttributeValue<PCGMetadataEntryKey, const FPCGMetadataDomain>(Key, MetadataDomain.GetConstDomain(), Context, Stack, RESULT_PARAM)
```

<a id="sym-569947"></a>

## PCG::Private::FPartitionResultBucketIndices::FPartitionResultBucketIndices

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 17 · function

```
PCG::Private::FPartitionResultBucketIndices::FPartitionResultBucketIndices(int32 InCount)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-569948"></a>

## PCG::Private::FPartitionResultBucketIndices::AddNewUniqueValue

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 19 · function

```
void PCG::Private::FPartitionResultBucketIndices::AddNewUniqueValue(int32 FoundValueKey)
```

AST · строки 19–23

```
21 Вызывает check(!Result.IsValidIndex(FoundValueKey))
22 Вызывает Result.Emplace()
```

<a id="sym-569949"></a>

## PCG::Private::FPartitionResultBucketIndices::AddValue

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 25 · function

```
void PCG::Private::FPartitionResultBucketIndices::AddValue(int32 FoundValueKey,int32 i)
```

AST · строки 25–29

```
27 Вызывает check(Result.IsValidIndex(FoundValueKey))
28 Вызывает Result[FoundValueKey].Add(i)
```

<a id="sym-569950"></a>

## PCG::Private::FPartitionResultBucketIndices::Finish

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 31 · function

```
void PCG::Private::FPartitionResultBucketIndices::Finish(TArray<int32> & UniqueValuesIndices)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-569951"></a>

## PCG::Private::FPartitionResultBucketBitArray::FPartitionResultBucketBitArray

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 38 · function

```
PCG::Private::FPartitionResultBucketBitArray::FPartitionResultBucketBitArray(int32 InCount)
```

AST · строки 38–42

```
40 Вызывает check(InCount > 0)
41 Записывает в Count значение InCount
```

<a id="sym-569952"></a>

## PCG::Private::FPartitionResultBucketBitArray::AddNewUniqueValue

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 44 · function

```
void PCG::Private::FPartitionResultBucketBitArray::AddNewUniqueValue(int32 FoundValueKey)
```

AST · строки 44–48

```
46 Вызывает check(!Result.IsValidIndex(FoundValueKey))
47 Вызывает Result.Emplace_GetRef().Init(false, Count)
```

<a id="sym-569953"></a>

## PCG::Private::FPartitionResultBucketBitArray::AddValue

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 50 · function

```
void PCG::Private::FPartitionResultBucketBitArray::AddValue(int32 FoundValueKey,int32 i)
```

AST · строки 50–54

```
52 Вызывает check(Result.IsValidIndex(FoundValueKey))
53 Записывает в Result[FoundValueKey][i] значение true
```

<a id="sym-569954"></a>

## PCG::Private::FPartitionResultBucketBitArray::Finish

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 56 · function

```
void PCG::Private::FPartitionResultBucketBitArray::Finish(TArray<int32> & UniqueValuesIndices)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-569955"></a>

## PCG::Private::FPartitionResultUniqueIndices::FPartitionResultUniqueIndices

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 64 · function

```
PCG::Private::FPartitionResultUniqueIndices::FPartitionResultUniqueIndices(int32 InCount)
```

AST · строки 64–67

```
66 Вызывает Result.Get<1>().Reserve(InCount)
```

<a id="sym-569956"></a>

## PCG::Private::FPartitionResultUniqueIndices::AddNewUniqueValue

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 69 · function

```
void PCG::Private::FPartitionResultUniqueIndices::AddNewUniqueValue(int32 FoundValueKey)
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-569957"></a>

## PCG::Private::FPartitionResultUniqueIndices::AddValue

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 71 · function

```
void PCG::Private::FPartitionResultUniqueIndices::AddValue(int32 FoundValueKey,int32 i)
```

AST · строки 71–74

```
73 Вызывает Result.Get<1>().Emplace(FoundValueKey)
```

<a id="sym-569958"></a>

## PCG::Private::FPartitionResultUniqueIndices::Finish

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 76 · function

```
void PCG::Private::FPartitionResultUniqueIndices::Finish(TArray<int32> & UniqueValuesIndices)
```

AST · строки 76–79

```
78 Записывает в Result.Get<0>() значение MoveTemp(UniqueValuesIndices)
```

<a id="sym-569959"></a>

## PCG::Private::MakePartition

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 87 · function

```
FPartitionResult PCG::Private::MakePartition(TConstArrayView<TTuple<const void *,int32>> Values,const FProperty * InProperty)
```

AST · строки 87–186

```
89 Операция — static_assert(std::is_same_v<FPartitionResult, FPartitionResultBucketIndices> || std::is_same_v<FPartitionResult, FPartitionResultBucketBitArray> || std::is_same_v<FPartitionResult, FPartitionResultUniqueIndices>);
91 Объявляет — const int32 Count = Values.Num();
92 Вызывает check(Count > 0)
94 Объявляет — TArray<int32> UniqueValuesIndices;
96 Объявляет — FPartitionResult Result{Count};
98 Объявляет — auto Compare = [InProperty, Values](int32 LHS, int32 RHS) -> bool { auto [DataPtr1, NumElements1] = Values[LHS]; auto [DataPtr2, NumElements2] = Values[RHS]; return CompareArrays(InProperty, DataPtr1, NumElements1, DataPtr2, NumElements2); };
116 Если (InProperty->HasAllPropertyFlags(CPF_HasGetValueTypeHash))
118   Объявляет — TMap<uint32, TArray<int32, TInlineAllocator<4>>> HashBuckets;
120   Цикл — for (int32 i = 0; i < Count; ++i)
122     Объявляет — int32 FoundValueKey = INDEX_NONE;
123     Объявляет — auto [ValuePtr, ArrayNum] = Values[i];
124     Объявляет — TOptional<int32> Hash = ComputeHash(InProperty, ValuePtr, ArrayNum);
126     Если (Hash.IsSet())
128       Если (TArray<int32, TInlineAllocator<4>>* Bucket = HashBuckets.Find(*Hash))
131         Перебор — for (const int32 UniqueIdx : *Bucket)
133           Если (Compare(i, UniqueValuesIndices[UniqueIdx]))
135             Записывает в FoundValueKey значение UniqueIdx
136             Выходит из ближайшего цикла или switch — break;
141       Если (FoundValueKey == INDEX_NONE)
143         Записывает в FoundValueKey значение UniqueValuesIndices.Add(i)
144         Вызывает HashBuckets.FindOrAdd(*Hash).Add(FoundValueKey)
145         Вызывает Result.AddNewUniqueValue(FoundValueKey)
148     Иначе
151       Записывает в FoundValueKey значение UniqueValuesIndices.Add(i)
152       Вызывает Result.AddNewUniqueValue(FoundValueKey)
155     Вызывает Result.AddValue(FoundValueKey, i)
158 Иначе
161   Цикл — for (int32 i = 0; i < Count; ++i)
163     Объявляет — int32 FoundValueKey = INDEX_NONE;
164     Цикл — for (int32 j = 0; j < UniqueValuesIndices.Num(); ++j)
166       Если (Compare(i, UniqueValuesIndices[j]))
168         Записывает в FoundValueKey значение j
169         Выходит из ближайшего цикла или switch — break;
173     Если (FoundValueKey == INDEX_NONE)
175       Записывает в FoundValueKey значение UniqueValuesIndices.Add(i)
176       Вызывает Result.AddNewUniqueValue(FoundValueKey)
179     Вызывает Result.AddValue(FoundValueKey, i)
183 Вызывает Result.Finish(UniqueValuesIndices)
185 Возвращает Result
```

<a id="sym-569960"></a>

## PCG::Private::MakePartition::__anon067944820102

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 99 · function

```
bool PCG::Private::MakePartition::__anon067944820102(int32 LHS, int32 RHS)
```

Лямбда AST · строки 99–103

```
98 Захват лямбды — [InProperty, Values]
100 Объявляет — auto [DataPtr1, NumElements1] = Values[LHS];
101 Объявляет — auto [DataPtr2, NumElements2] = Values[RHS];
102 Возвращает CompareArrays(InProperty, DataPtr1, NumElements1, DataPtr2, NumElements2)
```

<a id="sym-569961"></a>

## FPCGAttributeDefaultValue::~FPCGAttributeDefaultValue

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 189 · function

```
FPCGAttributeDefaultValue::~FPCGAttributeDefaultValue()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 189–192

```
191 Вызывает Destroy()
```

<a id="sym-569962"></a>

## FPCGAttributeDefaultValue::Init

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 194 · function

```
void FPCGAttributeDefaultValue::Init(TSharedPtr<FPCGAttributeProperty> InUnderlyingProperty)
```

AST · строки 194–216

```
196 Если (!InUnderlyingProperty || !InUnderlyingProperty->IsValid())
198   Завершает вызов без значения
203 Если (UnderlyingProperty && UnderlyingProperty->IsValid() && Memory)
205   Если (UnderlyingProperty->GetProperty()->SameType(InUnderlyingProperty->GetProperty()))
207     Записывает в UnderlyingProperty значение MoveTemp(InUnderlyingProperty)
208     Завершает вызов без значения
212 Вызывает Destroy()
214 Записывает в UnderlyingProperty значение MoveTemp(InUnderlyingProperty)
215 Записывает в Memory значение UnderlyingProperty->GetProperty()->Inner->AllocateAndInitializeValue()
```

<a id="sym-569963"></a>

## FPCGAttributeDefaultValue::CopyFrom

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 218 · function

```
void FPCGAttributeDefaultValue::CopyFrom(const void * SrcData)
```

AST · строки 218–222

```
220 Вызывает check(Memory)
221 Вызывает UnderlyingProperty->Copy(Memory, SrcData, /*Count=*/1)
```

<a id="sym-569964"></a>

## FPCGAttributeDefaultValue::Destroy

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 224 · function

```
void FPCGAttributeDefaultValue::Destroy()
```

AST · строки 224–238

```
226 Если (Memory)
228   Если (ensureMsgf(UnderlyingProperty && UnderlyingProperty->IsValid(), TEXT("Memory is allocated but we do not have an underlying property. This is ill-formed and will leak memory")))
231     Вызывает UnderlyingProperty->GetProperty()->Inner->DestroyValue(Memory)
234   Вызывает FMemory::Free(Memory)
237 Записывает в Memory значение nullptr
```

<a id="sym-569965"></a>

## PCGMetadataAttributeBase::IsValidNameCharacter

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 252 · function

```
bool PCGMetadataAttributeBase::IsValidNameCharacter(TCHAR Character)
```

AST · строки 252–268

```
254 Если (FChar::IsAlpha(Character) || FChar::IsDigit(Character))
256   Возвращает true
259 Перебор — for (const TCHAR AllowedSpecialCharacter : AllowedSpecialCharacters)
261   Если (AllowedSpecialCharacter == Character)
263     Возвращает true
267 Возвращает false
```

<a id="sym-569966"></a>

## FPCGMetadataAttributeBase::FPCGMetadataAttributeBase

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 271 · function

```
FPCGMetadataAttributeBase::FPCGMetadataAttributeBase(FPCGMetadataDomain * InMetadata,FName InName,const FPCGMetadataAttributeBase * InParent,bool bInAllowsInterpolation)
```

AST · строки 271–277

```
272 Инициализирует — : Metadata(InMetadata) , Parent(InParent) , bAllowsInterpolation(bInAllowsInterpolation) , Name(InName)
276 Пустое тело функции.
```

<a id="sym-569967"></a>

## FPCGMetadataAttributeBase::FPCGMetadataAttributeBase

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 279 · function

```
FPCGMetadataAttributeBase::FPCGMetadataAttributeBase(const FPCGMetadataAttributeDesc & InAttributeDesc,FPCGMetadataDomain * InMetadata,bool bInAllowsInterpolation)
```

AST · строки 279–295

```
280 Инициализирует — : Metadata(InMetadata) , bAllowsInterpolation(bInAllowsInterpolation) , CachedDesc(InAttributeDesc) , UnderlyingProperty(MakeShared<FPCGAttributeProperty>(CachedDesc)) , Name(InAttributeDesc.Name)
287 Если (!ensure(CachedDesc.ContainerTypes.Num() <= 1))
289   Вызывает UnderlyingProperty.Reset()
290   Записывает в CachedDesc значение FPCGMetadataAttributeDesc{}
291   Завершает вызов без значения
294 Вызывает Init()
```

<a id="sym-569968"></a>

## FPCGMetadataAttributeBase::FPCGMetadataAttributeBase

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 297 · function

```
FPCGMetadataAttributeBase::FPCGMetadataAttributeBase(TNotNull<const FPCGMetadataAttributeBase * > InParent,FPCGMetadataDomain * InMetadata,bool bInAllowsInterpolation,TOptional<FName> InName)
```

AST · строки 297–316

```
298 Инициализирует — : Metadata(InMetadata) , Parent(InParent) , bAllowsInterpolation(bInAllowsInterpolation) , CachedDesc(InParent->CachedDesc) , UnderlyingProperty(InParent->UnderlyingProperty) , Name(InName.Get(InParent->CachedDesc.Name))
305 Записывает в CachedDesc.Name значение InName.Get(InParent->CachedDesc.Name)
307 Вызывает Init()
309 Записывает в ValueKeyOffset значение InParent->GetValueKeyOffsetForChild()
311 Если (ensure(DefaultValue.IsValid() && InParent->DefaultValue.IsValid()))
314   Вызывает DefaultValue.CopyFrom(InParent->DefaultValue.GetRawPtr())
```

<a id="sym-569969"></a>

## FPCGMetadataAttributeBase::FPCGMetadataAttributeBase

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 318 · function

```
FPCGMetadataAttributeBase::FPCGMetadataAttributeBase(const FPCGMetadataAttributeDesc & InAttributeDesc,const FPCGMetadataAttributeBase * InParent,FPCGMetadataDomain * InMetadata,bool bInAllowsInterpolation)
```

AST · строки 318–337

```
319 Инициализирует — : Metadata(InMetadata) , Parent(InParent) , bAllowsInterpolation(bInAllowsInterpolation) , CachedDesc(InAttributeDesc) , UnderlyingProperty(InParent ? InParent->UnderlyingProperty : MakeShared<FPCGAttributeProperty>(CachedDesc)) , Name(InAttributeDesc.Name)
326 Вызывает check(!InParent || InParent->GetAttributeDesc().IsSameType(CachedDesc))
328 Вызывает Init()
330 Записывает в ValueKeyOffset значение InParent ? InParent->GetValueKeyOffsetForChild() : 0
332 Если (InParent && ensure(DefaultValue.IsValid() && InParent->DefaultValue.IsValid()))
335   Вызывает DefaultValue.CopyFrom(InParent->DefaultValue.GetRawPtr())
```

<a id="sym-569970"></a>

## FPCGMetadataAttributeBase::~FPCGMetadataAttributeBase

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 339 · function

```
FPCGMetadataAttributeBase::~FPCGMetadataAttributeBase()
```

AST · строки 339–346

```
342 Если (TOptional<FScriptArrayHelper> Helper = MakeArrayHelper(); ensure(Values.IsEmpty() || Helper.IsSet()) && Helper)
344   Вызывает Helper->EmptyValues()
```

<a id="sym-569971"></a>

## FPCGMetadataAttributeBase::GetResourceSizeEx

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 349 · function

```
void FPCGMetadataAttributeBase::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize) const
```

AST · строки 349–408

```
351 Объявляет — const int SizeLevel = FPCGGraphCache::CacheSizeDetailLevel();
353 Если (SizeLevel == 2)
355   Завершает вызов без значения
358 Объявляет — size_t ComputedResourceSize = 0;
361 Объявляет — PCG::TSharedScopeLock ReadLock(EntryMapLock);
362 Обновляет ComputedResourceSize операцией += с EntryToValueKeyMap.GetAllocatedSize()
366 Если (SizeLevel == 0)
369   Объявляет — FArchiveCountMem Archive(nullptr);
371   Вызывает FPCGMetadataAttributeDesc::StaticStruct()->SerializeItem(FStructuredArchiveFromArchive(Archive).GetSlot(), const_cast<FPCGMetadataAttributeDesc*>(&CachedDesc), /*Defaults*/nullptr)
373   Если (UnderlyingProperty && UnderlyingProperty->GetProperty())
375     Объявляет — PCG::TSharedScopeLock ReadLock(ValueLock);
376     Если (UnderlyingProperty->IsPlainOldData())
379       Обновляет ComputedResourceSize операцией += с (1 + Values.Num()) * UnderlyingProperty->GetInnerElementSize()
381     Иначе
383       Если (UnderlyingProperty->GetProperty()->Inner && DefaultValue.GetRawPtr())
386         Вызывает UnderlyingProperty->GetProperty()->Inner->SerializeItem(FStructuredArchiveFromArchive(Archive).GetSlot(), const_cast<void*>(DefaultValue.GetRawPtr()), /*Defaults*/nullptr)
390       Если (Values.Num() > 0)
392         Вызывает UnderlyingProperty->GetProperty()->SerializeItem(FStructuredArchiveFromArchive(Archive).GetSlot(), const_cast<FScriptArray*>(&Values), /*Defaults*/nullptr)
397   Обновляет ComputedResourceSize операцией += с Archive.GetNum()
400 Иначе
400   Если (UnderlyingProperty && UnderlyingProperty->GetProperty())
402     Объявляет — PCG::TSharedScopeLock ReadLock(ValueLock);
404     Обновляет ComputedResourceSize операцией += с (1 + Values.Num()) * UnderlyingProperty->GetInnerElementSize()
407 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(ComputedResourceSize)
```

<a id="sym-569972"></a>

## FPCGMetadataAttributeBase::GetValueKeyOffsetForChild

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 410 · function

```
PCGMetadataValueKey FPCGMetadataAttributeBase::GetValueKeyOffsetForChild() const
```

AST · строки 410–414

```
412 Объявляет — PCG::TSharedScopeLock ReadLock(ValueLock);
413 Возвращает Values.Num() + ValueKeyOffset
```

<a id="sym-569973"></a>

## FPCGMetadataAttributeBase::BaseSerialize

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 416 · function

```
void FPCGMetadataAttributeBase::BaseSerialize(FPCGMetadataDomain * InMetadata,FArchive & InArchive)
```

AST · строки 416–437

```
418 Операция — InArchive << EntryToValueKeyMap
419 Записывает в Metadata значение InMetadata
421 Объявляет — int32 ParentAttributeId = (Parent ? Parent->AttributeId : -1);
422 Операция — InArchive << ParentAttributeId
424 Если (InArchive.IsLoading())
426   Вызывает ensure(ParentAttributeId < 0 || Metadata->GetParent())
427   Если (ParentAttributeId >= 0 && Metadata->GetParent())
429     Записывает в Parent значение Metadata->GetParent()->GetConstAttributeById(ParentAttributeId)
430     Вызывает check(Parent)
435 Операция — InArchive << Name
436 Операция — InArchive << AttributeId
```

<a id="sym-569974"></a>

## FPCGMetadataAttributeBase::Serialize

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 439 · function

```
void FPCGMetadataAttributeBase::Serialize(FPCGMetadataDomain * InMetadata,FArchive & InArchive)
```

AST · строки 439–481

```
441 Вызывает BaseSerialize(InMetadata, InArchive)
444 Если (!Parent)
446   Вызывает FPCGMetadataAttributeDesc::StaticStruct()->SerializeItem(FStructuredArchiveFromArchive(InArchive).GetSlot(), &CachedDesc, /*Defaults*/nullptr)
447   Если (InArchive.IsLoading() && !UnderlyingProperty)
449     Записывает в UnderlyingProperty значение MakeShared<FPCGAttributeProperty>(CachedDesc)
452 Иначе
452   Если (InArchive.IsLoading() )
454     Записывает в CachedDesc значение Parent->CachedDesc
455     Записывает в CachedDesc.Name значение Name
456     Записывает в UnderlyingProperty значение Parent->UnderlyingProperty
459 Если (InArchive.IsLoading() && !DefaultValue.IsValid())
462   Вызывает Init()
465 Если (UnderlyingProperty && UnderlyingProperty->IsValid())
468   Если (DefaultValue.IsValid())
470     Вызывает UnderlyingProperty->GetProperty()->Inner->SerializeItem(FStructuredArchiveFromArchive(InArchive).GetSlot(), DefaultValue.GetRawPtr(), /*Defaults*/nullptr)
474   Вызывает UnderlyingProperty->GetProperty()->SerializeItem(FStructuredArchiveFromArchive(InArchive).GetSlot(), &Values, /*Defaults*/nullptr)
476   Если (InArchive.IsLoading())
478     Записывает в ValueKeyOffset значение GetParent() ? GetParent()->GetValueKeyOffsetForChild() : 0
```

<a id="sym-569975"></a>

## FPCGMetadataAttributeBase::AddReferencedObjects

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 483 · function

```
void FPCGMetadataAttributeBase::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 483–487

```
484 Пустое тело функции.
```

<a id="sym-569976"></a>

## FPCGMetadataAttributeBase::SerializeValuesForEntryKeys

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 489 · function

```
void FPCGMetadataAttributeBase::SerializeValuesForEntryKeys(TConstArrayView<PCGMetadataEntryKey> EntryKeys,FArchive & InArchive) const
```

AST · строки 489–501

```
491 Если (!UnderlyingProperty.IsValid())
493   Завершает вызов без значения
496 Объявляет — TArray<PCGMetadataValueKey> ValueKeys;
497 Вызывает GetValueKeys(EntryKeys, ValueKeys)
498 Вызывает check(ValueKeys.Num() == EntryKeys.Num())
500 Вызывает SerializeValues(ValueKeys, InArchive)
```

<a id="sym-569977"></a>

## FPCGMetadataAttributeBase::SerializeValues

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 503 · function

```
void FPCGMetadataAttributeBase::SerializeValues(TConstArrayView<PCGMetadataValueKey> ValueKeys,FArchive & InArchive) const
```

AST · строки 503–521

```
505 Если (!UnderlyingProperty.IsValid())
507   Завершает вызов без значения
510 Объявляет — const FProperty* InnerProperty = UnderlyingProperty->GetProperty()->Inner;
512 Объявляет — PCG::TSharedScopeLock ReadLock(ValueLock);
514 Перебор — for (const PCGMetadataValueKey ValueKey : ValueKeys)
516   Если (void* ValuePtr = const_cast<void*>(GetReadAddressForValueKey_Unsafe(ValueKey)))
518     Вызывает InnerProperty->SerializeItem(FStructuredArchiveFromArchive(InArchive).GetSlot(), ValuePtr, /*Defaults*/nullptr)
```

<a id="sym-569978"></a>

## FPCGMetadataAttributeBase::AddValues_Internal

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 523 · function

```
TArray<PCGMetadataValueKey> FPCGMetadataAttributeBase::AddValues_Internal(const PCG::Private::FInValues & InValues,int32 Count,int32 ExistingIndex,bool bLockless,TOptional<TConstArrayView<int32>> OptionalIndices)
```

AST с фрагментами · строки 523–717

```
525 Объявляет — using namespace PCG::Private;
527 Вызывает check(!OptionalIndices || Count == OptionalIndices->Num())
529 Если (const FInValuesSubset* InValuesSubset = InValues.TryGet<FInValuesSubset>())
531   Если (OptionalIndices)
538     Операция — check(InValuesSubset->Indices.Num() >= OptionalIndices->Num()) TArray<int32, TInlineAllocator<256>> IndicesSubset
541     Вызывает IndicesSubset.Reserve(OptionalIndices->Num())
542     Перебор — for (int32 i : *OptionalIndices)
544       Вызывает IndicesSubset.Add(InValuesSubset->Indices[i])
547     Возвращает AddValues_Internal(*static_cast<const FInValues*>(InValuesSubset->InValues), IndicesSubset.Num(), ExistingIndex, bLockless, MakeConstArrayView(IndicesSubset))
550   Вызывает check(InValuesSubset->Indices.Num() <= Count)
553   Возвращает AddValues_Internal(*static_cast<const FInValues*>(InValuesSubset->InValues), InValuesSubset->Indices.Num(), ExistingIndex, bLockless, MakeConstArrayView(InValuesSubset->Indices))
556 Объявляет — TArray<PCGMetadataValueKey> ValueKeys;
558 Объявляет — int32 StartWriteIndex = INDEX_NONE;
560 Объявляет — TOptional<FScriptArrayHelper> Helper = MakeArrayHelper();
561 Если (!Helper.IsSet() || Count <= 0)
563   Возвращает ValueKeys
567 Если (!ensure(ExistingIndex != ExistingIndexForDefaultValue || Count == 1))
569   Записывает в Count значение 1
573 Объявляет — PCG::TUniqueScopeLock WriteLock(ValueLock, /*bShouldLock=*/!bLockless);
574 Если (ExistingIndex == INDEX_NONE)
577   Вызывает check(!bLockless || ValueLock.IsLocked())
578   Записывает в StartWriteIndex значение AllocateValues_Unsafe(Count)
580 Иначе
580   Если (ExistingIndex != ExistingIndexForDefaultValue)
583     Вызывает check(Helper->Num() >= ExistingIndex + Count)
584     Записывает в StartWriteIndex значение ExistingIndex
586   Иначе
589     Вызывает check(DefaultValue.GetRawPtr() != nullptr)
590     Записывает в StartWriteIndex значение ExistingIndex
593 Вызывает check(StartWriteIndex != INDEX_NONE)
595 Объявляет — auto GetRawPtr = [this, &Helper, StartWriteIndex](const int32 Index) { return StartWriteIndex == ExistingIndexForDefaultValue ? DefaultValue.GetRawPtr() : Helper->GetRawPtr(Index); };
600 Объявляет — auto Loop = [&OptionalIndices, Count, StartWriteIndex](auto Callback) { if (!OptionalIndices) { for (int32 i = 0; i < Count; ++i) { Callback(/*ReadIndex=*/i, /*WriteIndex=*/StartWriteIndex + i); } } else { for (int32 i = 0; i < Count; ++i) { Callback(/*ReadIndex=*/(*OptionalIndices)[i], /*WriteIndex=*/StartWriteIndex + i); } } };
618 Вызывает Visit([this, &GetRawPtr, StartWriteIndex, Count, &OptionalIndices, &Loop](auto&& Value) { using T = std::decay_t<decltype(Value)>; if constexpr(std::is_same_v<T, FInValuesByValue>) { if (!OptionalIndices) { const void* SrcPtr = Value.InValues; void* DestPtr = GetRawPtr(StartWriteIndex); UnderlyingProperty->Copy(DestPtr, SrcPtr, Count); } else { for (int32 i = 0; i < OptionalIndices->Num(); ++i) { const void* SrcPtr = UnderlyingProperty->GetPtrInArray(Value.InValues, (*OptionalIndices)[i]); void* DestPtr = GetRawPtr(StartWriteIndex + i); UnderlyingProperty->Copy(DestPtr, SrcPtr, 1); } } } else if constexpr(std::is_same_v<T, FInValuesByPtr>) { Loop([this, &GetRawPtr, &Value](int32 ReadIndex, int32 WriteIndex) { const void* SrcPtr = Value.InValues[ReadIndex]; void* DestPtr = GetRawPtr(WriteIndex); UnderlyingProperty->Copy(DestPtr, SrcPtr, 1); }); } else if constexpr(std::is_same_v<T, FInValuesSubset>) { // Must be caught earlier checkNoEntry(); } else if constexpr (std::is_same_v<T, FInValuesAsSet>) { const FSetProperty* InnerProperty = CastFieldChecked<FSetProperty>(UnderlyingProperty->GetProperty()->Inner); Loop([InnerProperty, &GetRawPtr, &Value](int32 ReadIndex, int32 WriteIndex) { FScriptSetHelper OtherHelper(InnerProperty, GetRawPtr(WriteIndex)); const int32 Num = Value.InValues[ReadIndex].Num(); for (int j = 0; j < Num; ++j) { OtherHelper.AddElement(Value.InValues[ReadIndex][j]); } }); } else if constexpr (std::is_same_v<T, FInValuesAsMap>) { const FMapProperty* InnerProperty = CastFieldChecked<FMapProperty>(UnderlyingProperty->GetProperty()->Inner); Loop([InnerProperty, &GetRawPtr, &Value](int32 ReadIndex, int32 WriteIndex) { FScriptMapHelper OtherHelper(InnerProperty, GetRawPtr(WriteIndex)); const int32 Num = Value.InValues[ReadIndex].Num(); for (int j = 0; j < Num; ++j) { OtherHelper.AddPair(Value.InValues[ReadIndex][j].Key, Value.InValues[ReadIndex][j].Value); } }); } else if constexpr (std::is_same_v<T, FInValuesAsArray>) { const FArrayProperty* InnerProperty = CastFieldChecked<FArrayProperty>(UnderlyingProperty->GetProperty()->Inner); Loop([InnerProperty, &GetRawPtr, &Value](int32 ReadIndex, int32 WriteIndex) { FScriptArrayHelper OtherHelper(InnerProperty, GetRawPtr(WriteIndex)); const int32 Num = Value.InValues[ReadIndex].template Get<1>(); if (InnerProperty->HasAnyPropertyFlags(CPF_IsPlainOldData)) { OtherHelper.AddUninitializedValues(Num); } else { OtherHelper.AddValues(Num); } PCG::Private::CopyArray(InnerProperty, OtherHelper.GetRawPtr(), Value.InValues[ReadIndex].template Get<0>(), Num); }); } else { static_assert(!std::is_same_v<T, T>, "Missing variant case for AddValues_Internal"); } }, InValues)
710 Вызывает ValueKeys.SetNum(Count)
711 Цикл — for (int ValueIndex = 0; ValueIndex < Count; ++ValueIndex)
713   Записывает в ValueKeys[ValueIndex] значение ValueKeyOffset + StartWriteIndex + ValueIndex
716 Возвращает ValueKeys
```

<a id="sym-569979"></a>

## FPCGMetadataAttributeBase::AddValues_Internal::__anon067944820202

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 596 · function

```
FPCGMetadataAttributeBase::AddValues_Internal::__anon067944820202(const int32 Index)
```

Лямбда AST · строки 596–598

```
595 Захват лямбды — [this, &Helper, StartWriteIndex]
597 Возвращает StartWriteIndex == ExistingIndexForDefaultValue ? DefaultValue.GetRawPtr() : Helper->GetRawPtr(Index)
```

<a id="sym-569980"></a>

## FPCGMetadataAttributeBase::AddValues_Internal::__anon067944820302

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 601 · function

```
FPCGMetadataAttributeBase::AddValues_Internal::__anon067944820302(auto Callback)
```

Лямбда AST · строки 601–616

```
600 Захват лямбды — [&OptionalIndices, Count, StartWriteIndex]
602 Если (!OptionalIndices)
604   Цикл — for (int32 i = 0; i < Count; ++i)
606     Вызывает Callback(/*ReadIndex=*/i, /*WriteIndex=*/StartWriteIndex + i)
609 Иначе
611   Цикл — for (int32 i = 0; i < Count; ++i)
613     Вызывает Callback(/*ReadIndex=*/(*OptionalIndices)[i], /*WriteIndex=*/StartWriteIndex + i)
```

<a id="sym-569981"></a>

## FPCGMetadataAttributeBase::AddValues_Internal::__anon067944820402

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 619 · function

```
FPCGMetadataAttributeBase::AddValues_Internal::__anon067944820402(auto&& Value)
```

Лямбда AST · строки 619–707

```
618 Захват лямбды — [this, &GetRawPtr, StartWriteIndex, Count, &OptionalIndices, &Loop]
620 Операция — using T = std::decay_t<decltype(Value)>;
621 Если (std::is_same_v<T, FInValuesByValue>)
623   Если (!OptionalIndices)
625     Объявляет — const void* SrcPtr = Value.InValues;
626     Объявляет — void* DestPtr = GetRawPtr(StartWriteIndex);
627     Вызывает UnderlyingProperty->Copy(DestPtr, SrcPtr, Count)
629   Иначе
631     Цикл — for (int32 i = 0; i < OptionalIndices->Num(); ++i)
633       Объявляет — const void* SrcPtr = UnderlyingProperty->GetPtrInArray(Value.InValues, (*OptionalIndices)[i]);
634       Объявляет — void* DestPtr = GetRawPtr(StartWriteIndex + i);
635       Вызывает UnderlyingProperty->Copy(DestPtr, SrcPtr, 1)
639 Иначе
639   Если (std::is_same_v<T, FInValuesByPtr>)
641     Вызывает Loop([this, &GetRawPtr, &Value](int32 ReadIndex, int32 WriteIndex) { const void* SrcPtr = Value.InValues[ReadIndex]; void* DestPtr = GetRawPtr(WriteIndex); UnderlyingProperty->Copy(DestPtr, SrcPtr, 1); })
648   Иначе
648     Если (std::is_same_v<T, FInValuesSubset>)
651       Вызывает checkNoEntry()
653     Иначе
653       Если (std::is_same_v<T, FInValuesAsSet>)
655         Объявляет — const FSetProperty* InnerProperty = CastFieldChecked<FSetProperty>(UnderlyingProperty->GetProperty()->Inner);
657         Вызывает Loop([InnerProperty, &GetRawPtr, &Value](int32 ReadIndex, int32 WriteIndex) { FScriptSetHelper OtherHelper(InnerProperty, GetRawPtr(WriteIndex)); const int32 Num = Value.InValues[ReadIndex].Num(); for (int j = 0; j < Num; ++j) { OtherHelper.AddElement(Value.InValues[ReadIndex][j]); } })
668       Иначе
668         Если (std::is_same_v<T, FInValuesAsMap>)
670           Объявляет — const FMapProperty* InnerProperty = CastFieldChecked<FMapProperty>(UnderlyingProperty->GetProperty()->Inner);
672           Вызывает Loop([InnerProperty, &GetRawPtr, &Value](int32 ReadIndex, int32 WriteIndex) { FScriptMapHelper OtherHelper(InnerProperty, GetRawPtr(WriteIndex)); const int32 Num = Value.InValues[ReadIndex].Num(); for (int j = 0; j < Num; ++j) { OtherHelper.AddPair(Value.InValues[ReadIndex][j].Key, Value.InValues[ReadIndex][j].Value); } })
683         Иначе
683           Если (std::is_same_v<T, FInValuesAsArray>)
685             Объявляет — const FArrayProperty* InnerProperty = CastFieldChecked<FArrayProperty>(UnderlyingProperty->GetProperty()->Inner);
687             Вызывает Loop([InnerProperty, &GetRawPtr, &Value](int32 ReadIndex, int32 WriteIndex) { FScriptArrayHelper OtherHelper(InnerProperty, GetRawPtr(WriteIndex)); const int32 Num = Value.InValues[ReadIndex].template Get<1>(); if (InnerProperty->HasAnyPropertyFlags(CPF_IsPlainOldData)) { OtherHelper.AddUninitializedValues(Num); } else { OtherHelper.AddValues(Num); } PCG::Private::CopyArray(InnerProperty, OtherHelper.GetRawPtr(), Value.InValues[ReadIndex].template Get<0>(), Num); })
703           Иначе
705             Операция — static_assert(!std::is_same_v<T, T>, "Missing variant case for AddValues_Internal");
```

<a id="sym-569982"></a>

## FPCGMetadataAttributeBase::AddValues_Internal::__anon067944820402::__anon067944820502

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 642 · function

```
FPCGMetadataAttributeBase::AddValues_Internal::__anon067944820402::__anon067944820502(int32 ReadIndex, int32 WriteIndex)
```

Лямбда AST · строки 642–646

```
641 Захват лямбды — [this, &GetRawPtr, &Value]
643 Объявляет — const void* SrcPtr = Value.InValues[ReadIndex];
644 Объявляет — void* DestPtr = GetRawPtr(WriteIndex);
645 Вызывает UnderlyingProperty->Copy(DestPtr, SrcPtr, 1)
```

<a id="sym-569983"></a>

## FPCGMetadataAttributeBase::AddValues_Internal::__anon067944820402::__anon067944820602

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 658 · function

```
FPCGMetadataAttributeBase::AddValues_Internal::__anon067944820402::__anon067944820602(int32 ReadIndex, int32 WriteIndex)
```

Лямбда AST · строки 658–666

```
657 Захват лямбды — [InnerProperty, &GetRawPtr, &Value]
659 Объявляет — FScriptSetHelper OtherHelper(InnerProperty, GetRawPtr(WriteIndex));
660 Объявляет — const int32 Num = Value.InValues[ReadIndex].Num();
662 Цикл — for (int j = 0; j < Num; ++j)
664   Вызывает OtherHelper.AddElement(Value.InValues[ReadIndex][j])
```

<a id="sym-569984"></a>

## FPCGMetadataAttributeBase::AddValues_Internal::__anon067944820402::__anon067944820702

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 673 · function

```
FPCGMetadataAttributeBase::AddValues_Internal::__anon067944820402::__anon067944820702(int32 ReadIndex, int32 WriteIndex)
```

Лямбда AST · строки 673–681

```
672 Захват лямбды — [InnerProperty, &GetRawPtr, &Value]
674 Объявляет — FScriptMapHelper OtherHelper(InnerProperty, GetRawPtr(WriteIndex));
675 Объявляет — const int32 Num = Value.InValues[ReadIndex].Num();
677 Цикл — for (int j = 0; j < Num; ++j)
679   Вызывает OtherHelper.AddPair(Value.InValues[ReadIndex][j].Key, Value.InValues[ReadIndex][j].Value)
```

<a id="sym-569985"></a>

## FPCGMetadataAttributeBase::AddValues_Internal::__anon067944820402::__anon067944820802

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 688 · function

```
FPCGMetadataAttributeBase::AddValues_Internal::__anon067944820402::__anon067944820802(int32 ReadIndex, int32 WriteIndex)
```

Лямбда AST · строки 688–701

```
687 Захват лямбды — [InnerProperty, &GetRawPtr, &Value]
689 Объявляет — FScriptArrayHelper OtherHelper(InnerProperty, GetRawPtr(WriteIndex));
690 Объявляет — const int32 Num = Value.InValues[ReadIndex].template Get<1>();
691 Если (InnerProperty->HasAnyPropertyFlags(CPF_IsPlainOldData))
693   Вызывает OtherHelper.AddUninitializedValues(Num)
695 Иначе
697   Вызывает OtherHelper.AddValues(Num)
700 Вызывает PCG::Private::CopyArray(InnerProperty, OtherHelper.GetRawPtr(), Value.InValues[ReadIndex].template Get<0>(), Num)
```

<a id="sym-569986"></a>

## FPCGMetadataAttributeBase::AddCompressedValues

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 719 · function

```
TArray<PCGMetadataValueKey> FPCGMetadataAttributeBase::AddCompressedValues(PCG::Private::FInValues InUniqueValues,int32 Count,TArray<PCGMetadataValueKey> & FoundValueKeys)
```

AST · строки 719–794

```
721 Объявляет — using namespace PCG::Private;
724 Если (!ensure(InUniqueValues.IsType<FInValuesByValue>() || InUniqueValues.IsType<FInValuesSubset>() || InUniqueValues.IsType<FInValuesAsArray>() || InUniqueValues.IsType<FInValuesByPtr>()))
726   Возвращает {}
730 Если (!ensure(Count <= FoundValueKeys.Num()))
732   Возвращает {}
735 Объявляет — const bool bHasDuplicateValues = (Count != FoundValueKeys.Num());
737 Объявляет — TArray<PCGMetadataValueKey> FoundUniqueValueKeys;
738 Объявляет — TArray<PCGMetadataValueKey>& FoundKeys = (bHasDuplicateValues ? FoundUniqueValueKeys : FoundValueKeys);
741 Объявляет — int32 ValueKeySet = 0;
742 Объявляет — bool bAtLeastOneValueNotFound = !FindValues(FoundKeys, InUniqueValues, Count, &ValueKeySet);
744 Если (bAtLeastOneValueNotFound)
749   Объявляет — PCG::TUniqueScopeLock Lock(ValueLock);
752   Записывает в bAtLeastOneValueNotFound значение !FindValues(MakeArrayView(FoundKeys), InUniqueValues, Count, &ValueKeySet, /*bShouldLock=*/false)
754   Если (bAtLeastOneValueNotFound)
758     Объявляет — FInValuesSubset ValueSubset{};
759     Записывает в ValueSubset.InValues значение &InUniqueValues
760     Вызывает ValueSubset.Indices.Reserve(Count)
762     Цикл — for (int ValueIndex = 0; ValueIndex < Count; ++ValueIndex)
764       Если (FoundKeys[ValueIndex] == PCGNotFoundValueKey)
766         Вызывает ValueSubset.Indices.Add(ValueIndex)
770     Объявляет — const int32 SubCount = ValueSubset.Indices.Num();
771     Объявляет — TArray<PCGMetadataValueKey> NewValueKeys = AddValues_Internal(FInValues{TInPlaceType<FInValuesSubset>{}, MoveTemp(ValueSubset)}, SubCount, /*ExistingIndex=*/INDEX_NONE, /*bLockless=*/true);
773     Объявляет — int32 NewlyAddedValueKeyIndex = 0;
774     Цикл — for (int ValueIndex = 0; ValueIndex < Count; ++ValueIndex)
776       Если (FoundKeys[ValueIndex] == PCGNotFoundValueKey)
778         Записывает в FoundKeys[ValueIndex] значение NewValueKeys[NewlyAddedValueKeyIndex++]
785 Если (bHasDuplicateValues)
787   Перебор — for (PCGMetadataValueKey& ValueToRemap : FoundValueKeys)
789     Записывает в ValueToRemap значение FoundUniqueValueKeys[ValueToRemap]
793 Возвращает FoundValueKeys
```

<a id="sym-569987"></a>

## FPCGMetadataAttributeBase::AddCompressedValues

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 796 · function

```
TArray<PCGMetadataValueKey> FPCGMetadataAttributeBase::AddCompressedValues(const PCG::Private::FInValues & InValues,int32 Count)
```

AST с фрагментами · строки 796–853

```
798 Объявляет — using namespace PCG::Private;
800 Если (!UnderlyingProperty || !UnderlyingProperty->IsValid() || Count <= 0 || !ensure(InValues.IsType<FInValuesByValue>() || InValues.IsType<FInValuesAsArray>() || InValues.IsType<FInValuesByPtr>()))
802   Возвращает {}
805 Вызывает check(UnderlyingProperty->CompressData())
809 Объявляет — const FProperty* InnerProperty = UnderlyingProperty->GetProperty()->Inner;
811 Объявляет — const bool bIsArray = InValues.IsType<FInValuesAsArray>();
812 Объявляет — const bool bIsPtr = InValues.IsType<FInValuesByPtr>();
813 Записывает в InnerProperty значение bIsArray ? CastFieldChecked<FArrayProperty>(InnerProperty)->Inner : InnerProperty
815 Вызывает check(InnerProperty)
816 Операция — check(bIsArray == CachedDesc.IsArray()) TArray<TTuple<const void*, int32>> ValuesToCompare
819 Объявляет — TConstArrayView<TTuple<const void*, int32>> ValuesToCompareView;
820 Если (const FInValuesByValue* InValuesByValue = InValues.TryGet<FInValuesByValue>())
822   Вызывает ValuesToCompare.Reserve(Count)
823   Цикл — for (int32 i = 0; i < Count; ++i)
825     Вызывает ValuesToCompare.Emplace(UnderlyingProperty->GetPtrInArray(InValuesByValue->InValues, i), 1)
828   Записывает в ValuesToCompareView значение MakeConstArrayView(ValuesToCompare)
830 Иначе
830   Если (const FInValuesByPtr* InValuesByPtr = InValues.TryGet<FInValuesByPtr>())
832     Вызывает ValuesToCompare.Reserve(Count)
833     Цикл — for (int32 i = 0; i < Count; ++i)
835       Вызывает ValuesToCompare.Emplace(InValuesByPtr->InValues[i], 1)
838     Записывает в ValuesToCompareView значение MakeConstArrayView(ValuesToCompare)
840   Иначе
840     Если (const FInValuesAsArray* InValuesAsArray = InValues.TryGet<FInValuesAsArray>())
842       Записывает в ValuesToCompareView значение InValuesAsArray->InValues
844     Иначе
846       Вызывает checkNoEntry()
849 Объявляет — auto [UniqueValuesIndices, FoundValueKeys] = MakePartition<FPartitionResultUniqueIndices>(ValuesToCompareView, InnerProperty).Result;
851 Объявляет — const int32 UniqueCount = UniqueValuesIndices.Num();
852 Возвращает AddCompressedValues(FInValues{TInPlaceType<FInValuesSubset>{}, &InValues, MoveTemp(UniqueValuesIndices)}, UniqueCount, FoundValueKeys)
```

<a id="sym-569988"></a>

## FPCGMetadataAttributeBase::FindValues

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 855 · function

```
bool FPCGMetadataAttributeBase::FindValues(TArray<PCGMetadataValueKey> & OutValueKeys,const PCG::Private::FInValues & InValues,int32 Count,int32 * OutValueKeysSet,bool bShouldLock) const
```

AST · строки 855–860

```
857 Вызывает OutValueKeys.Init(PCGNotFoundValueKey, Count)
859 Возвращает FindValues(MakeArrayView(OutValueKeys), InValues, Count, OutValueKeysSet, bShouldLock)
```

<a id="sym-569989"></a>

## FPCGMetadataAttributeBase::FindValues

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 862 · function

```
bool FPCGMetadataAttributeBase::FindValues(TArrayView<PCGMetadataValueKey> OutValueKeys,const PCG::Private::FInValues & InValues,int32 Count,int32 * OutValueKeysSet,bool bShouldLock) const
```

AST · строки 862–870

```
864 Вызывает check(OutValueKeys.Num() == Count)
865 Объявляет — int TempValueKeysSet = 0;
866 Объявляет — int& ValueKeysSet = OutValueKeysSet ? *OutValueKeysSet : TempValueKeysSet;
867 Вызывает FindValuesInternal(InValues, Count, OutValueKeys, ValueKeysSet, /*bIsRoot=*/true, /*bShouldLock=*/bShouldLock)
869 Возвращает (ValueKeysSet == Count)
```

<a id="sym-569990"></a>

## FPCGMetadataAttributeBase::FindValuesInternal

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 872 · function

```
void FPCGMetadataAttributeBase::FindValuesInternal(const PCG::Private::FInValues & InValues,int32 Count,TArrayView<PCGMetadataValueKey> ValueKeys,int & ValueKeysSet,bool bIsRoot,bool bShouldLock) const
```

AST с фрагментами · строки 872–1034

```
874 Объявляет — using namespace PCG::Private;
876 Вызывает check(Count == ValueKeys.Num())
878 Если (!ensure(UnderlyingProperty))
880   Завершает вызов без значения
884 Объявляет — const TArray<int32>* OptionalIndices = nullptr;
885 Объявляет — const void* UnderlyingValues = nullptr;
886 Объявляет — TArrayView<TTuple<const void*, int32>> UnderlyingValuesAsArray;
887 Объявляет — TConstArrayView<const void*> UnderlyingValuesAsPtr;
889 Объявляет — bool bIsArray = false;
890 Объявляет — bool bIsPtr = false;
892 Вызывает Visit([this, &OptionalIndices, &UnderlyingValues, &UnderlyingValuesAsArray, &UnderlyingValuesAsPtr, &bIsArray, &bIsPtr](auto&& InValue) { using T = std::decay_t<decltype(InValue)>; if constexpr (std::is_same_v<T, FInValuesAsSet> || std::is_same_v<T, FInValuesAsMap>) { // Unsupported return; } else if constexpr (std::is_same_v<T, FInValuesByValue>) { UnderlyingValues = InValue.InValues; } else if constexpr (std::is_same_v<T, FInValuesByPtr>) { UnderlyingValuesAsPtr = InValue.InValues; bIsPtr = true; } else if constexpr (std::is_same_v<T, FInValuesSubset>) { const FInValues* UnderlyingVariant = static_cast<const FInValues*>(InValue.InValues); OptionalIndices = &InValue.Indices; if (const FInValuesByValue* UnderlyingValue = UnderlyingVariant->TryGet<FInValuesByValue>()) { UnderlyingValues = UnderlyingValue->InValues; } else if (const FInValuesAsArray* UnderlyingValueAsArray = UnderlyingVariant->TryGet<FInValuesAsArray>()) { UnderlyingValuesAsArray = UnderlyingValueAsArray->InValues; bIsArray = true; } else if (const FInValuesByPtr* UnderlyingValueAsPtr = UnderlyingVariant->TryGet<FInValuesByPtr>()) { UnderlyingValuesAsPtr = UnderlyingValueAsPtr->InValues; bIsPtr = true; } else { // Unsupported return; } } else if constexpr (std::is_same_v<T, FInValuesAsArray>) { UnderlyingValuesAsArray = InValue.InValues; bIsArray = true; } else { static_assert(!std::is_same_v<T, T>, "Missing variant case for FindValuesInternal"); } }, InValues)
945 Если (!UnderlyingValues && UnderlyingValuesAsArray.IsEmpty() && UnderlyingValuesAsPtr.IsEmpty())
948   Завершает вызов без значения
952 Объявляет — const int Set = (UnderlyingValues != nullptr) + !UnderlyingValuesAsArray.IsEmpty() + !UnderlyingValuesAsPtr.IsEmpty();
953 Вызывает check(Set == 1)
954 Вызывает check(!(bIsArray && bIsPtr))
956 Объявляет — const FProperty* InnerProperty = UnderlyingProperty->GetProperty()->Inner;
958 Записывает в InnerProperty значение bIsArray ? CastFieldChecked<FArrayProperty>(InnerProperty)->Inner : InnerProperty
960 Вызывает check(InnerProperty)
961 Вызывает check(bIsArray == CachedDesc.IsArray())
963 Объявляет — auto Compare = [this, InnerProperty, UnderlyingValues, UnderlyingValuesAsArray, UnderlyingValuesAsPtr, bIsArray, bIsPtr](int32 InValueIndex, PCGMetadataValueKey ValueKey) -> bool { if (bIsArray) { // This is a FScriptArray, we need to access the data ptr and the number of elements const void* ArrayValue = GetReadAddressForValueKey_Unsafe(ValueKey); const void* DataPtr1 = ArrayValue ? static_cast<const FScriptArray*>(ArrayValue)->GetData() : nullptr; const int32 NumElements1 = ArrayValue ? static_cast<const FScriptArray*>(ArrayValue)->Num() : 0; auto [DataPtr2, NumElements2] = UnderlyingValuesAsArray[InValueIndex]; return CompareArrays(InnerProperty, DataPtr1, NumElements1, DataPtr2, NumElements2); } else { const void* Value1 = GetReadAddressForValueKey_Unsafe(ValueKey); const void* Value2 = bIsPtr ? UnderlyingValuesAsPtr[InValueIndex] : UnderlyingProperty->GetPtrInArray(UnderlyingValues, InValueIndex); return CompareArrays(InnerProperty, Value1, 1, Value2, 1); } };
984 Если (bIsRoot)
986   Цикл — for (int ValueIndex = 0; ValueIndex < Count; ++ValueIndex)
988     Если (ValueKeys[ValueIndex] != PCGNotFoundValueKey)
990       Переходит к следующей итерации — continue;
993     Если (Compare(OptionalIndices ? (*OptionalIndices)[ValueIndex] : ValueIndex, PCGDefaultValueKey))
995       Записывает в ValueKeys[ValueIndex] значение PCGDefaultValueKey
996       Операция — ++ValueKeysSet
1002 Если (ValueKeysSet != Count)
1004   Объявляет — PCG::TSharedScopeLock ReadLock(ValueLock, /*bShouldLock=*/bShouldLock);
1005   Цикл — for (int ValueIndex = 0; ValueIndex < Count; ++ValueIndex)
1007     Если (ValueKeys[ValueIndex] != PCGNotFoundValueKey)
1009       Переходит к следующей итерации — continue;
1012     Цикл — for (PCGMetadataValueKey ValueKey = 0; ValueKey < Values.Num(); ++ValueKey)
1014       Объявляет — const PCGMetadataValueKey OffsetKey = ValueKey + ValueKeyOffset;
1015       Если (Compare(OptionalIndices ? (*OptionalIndices)[ValueIndex] : ValueIndex, OffsetKey))
1017         Записывает в ValueKeys[ValueIndex] значение OffsetKey
1018         Операция — ++ValueKeysSet
1019         Выходит из ближайшего цикла или switch — break;
1026 Если (ValueKeysSet != Count)
1028   Если (const FPCGMetadataAttributeBase* ThisParent = GetParent())
1031     Вызывает ThisParent->FindValuesInternal(InValues, Count, ValueKeys, ValueKeysSet, /*bIsRoot=*/false, /*bShouldLock=*/false)
```

<a id="sym-569991"></a>

## FPCGMetadataAttributeBase::FindValuesInternal::__anon067944820902

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 893 · function

```
FPCGMetadataAttributeBase::FindValuesInternal::__anon067944820902(auto&& InValue)
```

Лямбда AST · строки 893–943

```
892 Захват лямбды — [this, &OptionalIndices, &UnderlyingValues, &UnderlyingValuesAsArray, &UnderlyingValuesAsPtr, &bIsArray, &bIsPtr]
894 Операция — using T = std::decay_t<decltype(InValue)>;
895 Если (std::is_same_v<T, FInValuesAsSet> || std::is_same_v<T, FInValuesAsMap>)
898   Завершает вызов без значения
900 Иначе
900   Если (std::is_same_v<T, FInValuesByValue>)
902     Записывает в UnderlyingValues значение InValue.InValues
904   Иначе
904     Если (std::is_same_v<T, FInValuesByPtr>)
906       Записывает в UnderlyingValuesAsPtr значение InValue.InValues
907       Записывает в bIsPtr значение true
909     Иначе
909       Если (std::is_same_v<T, FInValuesSubset>)
911         Объявляет — const FInValues* UnderlyingVariant = static_cast<const FInValues*>(InValue.InValues);
912         Записывает в OptionalIndices значение &InValue.Indices
914         Если (const FInValuesByValue* UnderlyingValue = UnderlyingVariant->TryGet<FInValuesByValue>())
916           Записывает в UnderlyingValues значение UnderlyingValue->InValues
918         Иначе
918           Если (const FInValuesAsArray* UnderlyingValueAsArray = UnderlyingVariant->TryGet<FInValuesAsArray>())
920             Записывает в UnderlyingValuesAsArray значение UnderlyingValueAsArray->InValues
921             Записывает в bIsArray значение true
923           Иначе
923             Если (const FInValuesByPtr* UnderlyingValueAsPtr = UnderlyingVariant->TryGet<FInValuesByPtr>())
925               Записывает в UnderlyingValuesAsPtr значение UnderlyingValueAsPtr->InValues
926               Записывает в bIsPtr значение true
928             Иначе
931               Завершает вызов без значения
934       Иначе
934         Если (std::is_same_v<T, FInValuesAsArray>)
936           Записывает в UnderlyingValuesAsArray значение InValue.InValues
937           Записывает в bIsArray значение true
939         Иначе
941           Операция — static_assert(!std::is_same_v<T, T>, "Missing variant case for FindValuesInternal");
```

<a id="sym-569992"></a>

## FPCGMetadataAttributeBase::FindValuesInternal::__anon067944820a02

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 964 · function

```
bool FPCGMetadataAttributeBase::FindValuesInternal::__anon067944820a02(int32 InValueIndex, PCGMetadataValueKey ValueKey)
```

Лямбда AST · строки 964–982

```
963 Захват лямбды — [this, InnerProperty, UnderlyingValues, UnderlyingValuesAsArray, UnderlyingValuesAsPtr, bIsArray, bIsPtr]
965 Если (bIsArray)
968   Объявляет — const void* ArrayValue = GetReadAddressForValueKey_Unsafe(ValueKey);
969   Объявляет — const void* DataPtr1 = ArrayValue ? static_cast<const FScriptArray*>(ArrayValue)->GetData() : nullptr;
970   Объявляет — const int32 NumElements1 = ArrayValue ? static_cast<const FScriptArray*>(ArrayValue)->Num() : 0;
972   Объявляет — auto [DataPtr2, NumElements2] = UnderlyingValuesAsArray[InValueIndex];
974   Возвращает CompareArrays(InnerProperty, DataPtr1, NumElements1, DataPtr2, NumElements2)
976 Иначе
978   Объявляет — const void* Value1 = GetReadAddressForValueKey_Unsafe(ValueKey);
979   Объявляет — const void* Value2 = bIsPtr ? UnderlyingValuesAsPtr[InValueIndex] : UnderlyingProperty->GetPtrInArray(UnderlyingValues, InValueIndex);
980   Возвращает CompareArrays(InnerProperty, Value1, 1, Value2, 1)
```

<a id="sym-569993"></a>

## FPCGMetadataAttributeBase::Init

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1036 · function

```
void FPCGMetadataAttributeBase::Init()
```

AST · строки 1036–1048

```
1038 Если (!ensure(UnderlyingProperty) || !ensure(!DefaultValue.IsValid()) || !UnderlyingProperty->IsValid())
1040   Завершает вызов без значения
1044 Вызывает CachedDesc.FixLegacyTypeId()
1047 Вызывает DefaultValue.Init(UnderlyingProperty)
```

<a id="sym-569994"></a>

## FPCGMetadataAttributeBase::Flatten

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1050 · function

```
void FPCGMetadataAttributeBase::Flatten()
```

AST · строки 1050–1113

```
1056 Если (Parent && UnderlyingProperty)
1058   Объявляет — PCG::TUniqueScopeLock WriteLock(ValueLock);
1060   Объявляет — TArray<const FScriptArray*> OriginalValues;
1062   Объявляет — int32 ValueCount = 0;
1064   Объявляет — const FPCGMetadataAttributeBase* Current = this;
1065   Цикл с условием — while (Current)
1067     Обновляет ValueCount операцией += с Current->Values.Num()
1068     Вызывает OriginalValues.Add(&Current->Values)
1070     Если (Current->Parent)
1072       Записывает в Current значение Current->Parent
1074     Иначе
1076       Записывает в Current значение nullptr
1081   Объявляет — FScriptArray NewValues{};
1082   Объявляет — FScriptArrayHelper NewValuesHelper{UnderlyingProperty->GetProperty(), &NewValues};
1084   Если (UnderlyingProperty->IsPlainOldData())
1086     Вызывает NewValuesHelper.AddUninitializedValues(ValueCount)
1088   Иначе
1090     Вызывает NewValuesHelper.AddValues(ValueCount)
1094   Объявляет — int32 Count = 0;
1095   Цикл — for (int32 ValuesIndex = OriginalValues.Num() - 1; ValuesIndex >= 0; --ValuesIndex)
1097     Объявляет — FScriptArrayHelper OtherHelper{UnderlyingProperty->GetProperty(), OriginalValues[ValuesIndex]};
1098     Объявляет — const int32 OtherCount = OtherHelper.Num();
1099     Вызывает UnderlyingProperty->Copy(NewValuesHelper.GetRawPtr(Count), OtherHelper.GetRawPtr(0), /*Count=*/OtherCount)
1100     Обновляет Count операцией += с OtherCount
1104   Если (TOptional<FScriptArrayHelper> Helper = MakeArrayHelper(); ensure(Helper.IsSet()))
1106     Вызывает Helper->MoveAssign(&NewValues)
1111 Записывает в ValueKeyOffset значение 0
1112 Записывает в Parent значение nullptr
```

<a id="sym-569995"></a>

## FPCGMetadataAttributeBase::FlattenAndCompress

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1115 · function

```
void FPCGMetadataAttributeBase::FlattenAndCompress(const TArrayView<const PCGMetadataEntryKey> & InEntryKeysToKeep)
```

AST · строки 1115–1214

```
1118 Если (InEntryKeysToKeep.IsEmpty() || !UnderlyingProperty)
1120   Вызывает Reset()
1121   Завершает вызов без значения
1124 Объявляет — TArray<PCGMetadataValueKey> AllValueKeys;
1125 Объявляет — TArray<PCGMetadataValueKey> AllUniqueValueKeys;
1126 Вызывает AllValueKeys.Reserve(InEntryKeysToKeep.Num())
1127 Объявляет — bool bUseValueKeys = UsesValueKeys();
1128 Если (bUseValueKeys)
1130   Вызывает AllUniqueValueKeys.Reserve(InEntryKeysToKeep.Num())
1136 Объявляет — int32 NonDefaultValuesNum = 0;
1137 Перебор — for (const PCGMetadataEntryKey& EntryKey : InEntryKeysToKeep)
1139   Вызывает AllValueKeys.Add(GetValueKey(EntryKey))
1140   Если (AllValueKeys.Last() != PCGDefaultValueKey)
1142     Операция — NonDefaultValuesNum++
1143     Если (bUseValueKeys)
1145       Вызывает AllUniqueValueKeys.AddUnique(AllValueKeys.Last())
1153 Объявляет — TMap<PCGMetadataValueKey, PCGMetadataValueKey> ValueKeyMapping;
1154 Объявляет — FScriptArray NewValues{};
1155 Объявляет — FScriptArrayHelper NewValuesHelper{UnderlyingProperty->GetProperty(), &NewValues};
1157 Объявляет — const TArray<PCGMetadataValueKey>& AllValueKeysRef = !bUseValueKeys ? AllValueKeys : AllUniqueValueKeys;
1158 Объявляет — const int32 NumValuesToAllocate = !bUseValueKeys ? NonDefaultValuesNum : AllUniqueValueKeys.Num();
1159 Если (UnderlyingProperty->IsPlainOldData())
1161   Вызывает NewValuesHelper.AddUninitializedValues(NumValuesToAllocate)
1163 Иначе
1165   Вызывает NewValuesHelper.AddValues(NumValuesToAllocate)
1168 Вызывает ValueKeyMapping.Reserve(NumValuesToAllocate)
1170 Объявляет — int32 Count = 0;
1171 Перебор — for (PCGMetadataValueKey ValueKey : AllValueKeysRef)
1173   Если (ValueKey != PCGDefaultValueKey)
1175     Вызывает ValueKeyMapping.Add(ValueKey, Count)
1178     Объявляет — const void* SrcPtr = GetReadAddressForValueKey_Unsafe(ValueKey);
1179     Вызывает UnderlyingProperty->Copy(NewValuesHelper.GetRawPtr(Count++), SrcPtr, /*Count=*/1)
1184 Если (TOptional<FScriptArrayHelper> Helper = MakeArrayHelper(); ensure(Helper.IsSet()))
1186   Объявляет — PCG::TUniqueScopeLock WriteLock(ValueLock);
1187   Вызывает Helper->MoveAssign(&NewValues)
1195 Объявляет — TMap<PCGMetadataEntryKey, PCGMetadataValueKey> NewMap;
1196 Цикл — for (int32 i = 0; i < InEntryKeysToKeep.Num(); ++i)
1198   Объявляет — PCGMetadataValueKey ValueKey = AllValueKeys[i];
1199   Если (ValueKey != PCGDefaultValueKey && ensure(InEntryKeysToKeep[i] != PCGInvalidEntryKey))
1201     Вызывает NewMap.Add(i, ValueKeyMapping[ValueKey])
1207 Объявляет — PCG::TUniqueScopeLock WriteLock(EntryMapLock);
1208 Записывает в EntryToValueKeyMap значение MoveTemp(NewMap)
1212 Записывает в ValueKeyOffset значение 0
1213 Записывает в Parent значение nullptr
```

<a id="sym-569996"></a>

## FPCGMetadataAttributeBase::Reset

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1216 · function

```
void FPCGMetadataAttributeBase::Reset()
```

AST · строки 1216–1231

```
1218 Записывает в ValueKeyOffset значение 0
1219 Записывает в Parent значение nullptr
1222 Объявляет — PCG::TUniqueScopeLock WriteLock(EntryMapLock);
1223 Вызывает EntryToValueKeyMap.Empty()
1226 Если (TOptional<FScriptArrayHelper> Helper = MakeArrayHelper(); Helper.IsSet())
1228   Объявляет — PCG::TUniqueScopeLock WriteLock(ValueLock);
1229   Вызывает Helper->EmptyValues()
```

<a id="sym-569997"></a>

## FPCGMetadataAttributeBase::Copy

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1233 · function

```
FPCGMetadataAttributeBase * FPCGMetadataAttributeBase::Copy(FName NewName,FPCGMetadataDomain * InMetadata,bool bKeepParent,bool bCopyEntries,bool bCopyValues) const
```

AST · строки 1233–1264

```
1239 Вызывает checkSlow(!bKeepParent || PCGMetadataHelpers::HasSameRoot(Metadata, InMetadata))
1242 Если (!IsValidName(NewName))
1244   Вызывает UE_LOGF(LogPCG, Error, "Try to create a new attribute with an invalid name: %ls", *NewName.ToString())
1245   Возвращает nullptr
1249 Объявляет — FPCGMetadataAttributeBase* AttributeCopy = nullptr;
1250 Если (bKeepParent)
1252   Записывает в AttributeCopy значение new FPCGMetadataAttributeBase(this, InMetadata, bAllowsInterpolation, NewName)
1254 Иначе
1256   Объявляет — FPCGMetadataAttributeDesc NewDesc = CachedDesc;
1257   Записывает в NewDesc.Name значение NewName
1258   Записывает в AttributeCopy значение new FPCGMetadataAttributeBase(NewDesc, InMetadata, bAllowsInterpolation)
1261 Вызывает CopyInternal(AttributeCopy, bKeepParent, bCopyEntries, bCopyValues)
1263 Возвращает AttributeCopy
```

<a id="sym-569998"></a>

## FPCGMetadataAttributeBase::CopyToAnotherType

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1266 · function

```
FPCGMetadataAttributeBase * FPCGMetadataAttributeBase::CopyToAnotherType(int16 Type) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1266–1271

```
1270 Возвращает nullptr
```

<a id="sym-569999"></a>

## FPCGMetadataAttributeBase::CopyInternal

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1273 · function

```
void FPCGMetadataAttributeBase::CopyInternal(FPCGMetadataAttributeBase * NewAttribute,bool bKeepParent,bool bCopyEntries,bool bCopyValues,FCopyFunctor CopyFunctor) const
```

AST · строки 1273–1366

```
1275 Вызывает check(NewAttribute)
1277 Если (!CopyFunctor)
1280   Записывает в CopyFunctor значение [&UnderlyingProperty = this->UnderlyingProperty](void* DestData, const void* SrcData, const int32 Count) { UnderlyingProperty->Copy(DestData, SrcData, Count); }
1286 Вызывает check(CopyFunctor)
1288 Если (ensure(DefaultValue.IsValid()) && ensure(NewAttribute->DefaultValue.IsValid()))
1291   Вызывает CopyFunctor(NewAttribute->DefaultValue.GetRawPtr(), DefaultValue.GetRawPtr(), 1)
1296 Объявляет — TArray<const FPCGMetadataAttributeBase*, TInlineAllocator<2>> Parents = { this };
1297 Если (!bKeepParent && (bCopyEntries || bCopyValues))
1299   Объявляет — const FPCGMetadataDomain* CurrentMetadata = Metadata;
1300   Объявляет — const FPCGMetadataAttributeBase* Current = this;
1302   Объявляет — const FPCGMetadataDomain* ParentMetadata = PCGMetadataHelpers::GetParentMetadata(CurrentMetadata);
1303   Цикл с условием — while (ParentMetadata && Current->Parent)
1305     Записывает в CurrentMetadata значение ParentMetadata
1306     Записывает в Current значение Current->Parent
1307     Вызывает Parents.Add(Current)
1309     Записывает в ParentMetadata значение PCGMetadataHelpers::GetParentMetadata(CurrentMetadata)
1313 Если (bCopyEntries)
1317   Цикл — for (int32 i = Parents.Num() - 1; i >= 0; --i)
1319     Объявляет — const FPCGMetadataAttributeBase* Current = Parents[i];
1322     Объявляет — PCG::TSharedScopeLock ReadLock(Current->EntryMapLock, /*bShouldLock=*/Current == this);
1323     Вызывает NewAttribute->EntryToValueKeyMap.Append(Current->EntryToValueKeyMap)
1327 Если (bCopyValues)
1331   Если (TOptional<FScriptArrayHelper> Helper = NewAttribute->MakeArrayHelper(); Helper.IsSet())
1334     Вызывает Helper->EmptyValues()
1336     Цикл — for (int32 i = Parents.Num() - 1; i >= 0; --i)
1338       Объявляет — const FPCGMetadataAttributeBase* Current = Parents[i];
1341       Объявляет — PCG::TSharedScopeLock ReadLock(Current->ValueLock, /*bShouldLock=*/Current == this);
1343       Объявляет — TOptional<FScriptArrayHelper> ParentHelper = Current->MakeArrayHelper();
1344       Если (!ParentHelper.IsSet())
1346         Переходит к следующей итерации — continue;
1349       Объявляет — const int32 NumValuesToCopy = ParentHelper->Num();
1350       Если (NumValuesToCopy <= 0)
1352         Переходит к следующей итерации — continue;
1355       Объявляет — const int32 StartIndex = NewAttribute->AllocateValues_Unsafe(NumValuesToCopy);
1357       Если (StartIndex == INDEX_NONE)
1359         Переходит к следующей итерации — continue;
1362       Вызывает CopyFunctor(Helper->GetRawPtr(StartIndex), ParentHelper->GetRawPtr(0), NumValuesToCopy)
```

<a id="sym-570000"></a>

## FPCGMetadataAttributeBase::CopyInternal::__anon067944820b02

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1281 · function

```
FPCGMetadataAttributeBase::CopyInternal::__anon067944820b02(void* DestData, const void* SrcData, const int32 Count)
```

Лямбда AST · строки 1281–1283

```
1280 Захват лямбды — [&UnderlyingProperty = this->UnderlyingProperty]
1282 Вызывает UnderlyingProperty->Copy(DestData, SrcData, Count)
```

