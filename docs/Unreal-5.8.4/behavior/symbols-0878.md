# Записи 877001–878000

[По модулям](README.md) · [Предыдущий том](symbols-0877.md) · [Следующий том](symbols-0879.md)

<a id="sym-877001"></a>

## UDynamicMaterialModelDynamic::GetGeneratedMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModelDynamic.h, строка 105 · prototype

```
UMaterial * UDynamicMaterialModelDynamic::GetGeneratedMaterial() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876271)

<a id="sym-877002"></a>

## UDynamicMaterialModelDynamic::ApplyComponents

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModelDynamic.h, строка 106 · prototype

```
void UDynamicMaterialModelDynamic::ApplyComponents(UMaterialInstanceDynamic * InMID)
```

[Разбор связанной реализации](symbols-0877.md#sym-876267)

<a id="sym-877003"></a>

## UDynamicMaterialModelDynamic::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModelDynamic.h, строка 110 · prototype

```
void UDynamicMaterialModelDynamic::PostLoad()
```

[Разбор связанной реализации](symbols-0877.md#sym-876272)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-877004"></a>

## UDynamicMaterialModelDynamic::EnsureParentModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModelDynamic.h, строка 140 · prototype

```
UDynamicMaterialModel * UDynamicMaterialModelDynamic::EnsureParentModel()
```

[Разбор связанной реализации](symbols-0877.md#sym-876273)

Комментарий исходника

```
Loads the parent model from the soft reference, if it is not already loaded.
@return The loaded parent model or nullptr.
```

<a id="sym-877005"></a>

## UDynamicMaterialModelDynamic::InitComponents

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModelDynamic.h, строка 144 · prototype

```
void UDynamicMaterialModelDynamic::InitComponents()
```

[Разбор связанной реализации](symbols-0877.md#sym-876274)

Комментарий исходника

```
Scans the parent Material Model and adds all the components from there as Instance Components. Should not be called twice.
```

<a id="sym-877006"></a>

## IDMMaterialBuildStateInterface::~IDMMaterialBuildStateInterface

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDMMaterialBuildStateInterface.h, строка 25 · prototype

```
IDMMaterialBuildStateInterface::~IDMMaterialBuildStateInterface()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-877007"></a>

## IDMMaterialBuildStateInterface::GetDynamicMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDMMaterialBuildStateInterface.h, строка 28 · prototype

```
UMaterial * IDMMaterialBuildStateInterface::GetDynamicMaterial() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-877008"></a>

## IDMMaterialBuildStateInterface::GetMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDMMaterialBuildStateInterface.h, строка 31 · prototype

```
UDynamicMaterialModel * IDMMaterialBuildStateInterface::GetMaterialModel() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-877009"></a>

## IDMMaterialBuildStateInterface::GetBuildUtils

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDMMaterialBuildStateInterface.h, строка 34 · prototype

```
IDMMaterialBuildUtilsInterface & IDMMaterialBuildStateInterface::GetBuildUtils() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-877010"></a>

## IDMMaterialBuildStateInterface::HasValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDMMaterialBuildStateInterface.h, строка 37 · prototype

```
bool IDMMaterialBuildStateInterface::HasValue(const UDMMaterialValue * InValue) const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-877011"></a>

## IDMMaterialBuildStateInterface::GetValueExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDMMaterialBuildStateInterface.h, строка 39 · prototype

```
const TArray<UMaterialExpression * > & IDMMaterialBuildStateInterface::GetValueExpressions(const UDMMaterialValue * InValue) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-877012"></a>

## IDMMaterialBuildStateInterface::GetLastValueExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDMMaterialBuildStateInterface.h, строка 41 · prototype

```
UMaterialExpression * IDMMaterialBuildStateInterface::GetLastValueExpression(const UDMMaterialValue * InValue) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-877013"></a>

## IDMMaterialBuildStateInterface::AddValueExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDMMaterialBuildStateInterface.h, строка 43 · prototype

```
void IDMMaterialBuildStateInterface::AddValueExpressions(const UDMMaterialValue * InValue,const TArray<UMaterialExpression * > & InValueExpressions)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-877014"></a>

## IDMMaterialBuildStateInterface::GetValues

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDMMaterialBuildStateInterface.h, строка 45 · prototype

```
TArray<const UDMMaterialValue * > IDMMaterialBuildStateInterface::GetValues() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-877015"></a>

## IDMMaterialBuildStateInterface::GetValueMap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDMMaterialBuildStateInterface.h, строка 47 · prototype

```
const TMap<const UDMMaterialValue *,TArray<UMaterialExpression * >> & IDMMaterialBuildStateInterface::GetValueMap() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-877016"></a>

## IDMMaterialBuildStateInterface::AddOtherExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDMMaterialBuildStateInterface.h, строка 50 · prototype

```
void IDMMaterialBuildStateInterface::AddOtherExpressions(const TArray<UMaterialExpression * > & InOtherExpressions)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-877017"></a>

## IDMMaterialBuildStateInterface::GetOtherExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDMMaterialBuildStateInterface.h, строка 52 · prototype

```
const TSet<UMaterialExpression * > & IDMMaterialBuildStateInterface::GetOtherExpressions()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-877018"></a>

## IDMMaterialBuildUtilsInterface::~IDMMaterialBuildUtilsInterface

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDMMaterialBuildUtilsInterface.h, строка 36 · prototype

```
IDMMaterialBuildUtilsInterface::~IDMMaterialBuildUtilsInterface()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-877019"></a>

## IDMMaterialBuildUtilsInterface::CreateExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDMMaterialBuildUtilsInterface.h, строка 43 · prototype

```
UMaterialExpression * IDMMaterialBuildUtilsInterface::CreateExpression(TSubclassOf<UMaterialExpression> InExpressionClass,const FString & InComment,UObject * InAsset=nullptr) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-877020"></a>

## IDMMaterialBuildUtilsInterface::CreateExpressionParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDMMaterialBuildUtilsInterface.h, строка 52 · prototype

```
UMaterialExpression * IDMMaterialBuildUtilsInterface::CreateExpressionParameter(TSubclassOf<UMaterialExpression> InExpressionClass,FName InParameterName,EDMMaterialParameterGroup InParameterGroup,const FString & InComment,UObject * InAsset=nullptr) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-877021"></a>

## IDMMaterialBuildUtilsInterface::CreateExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDMMaterialBuildUtilsInterface.h, строка 57 · function

```
InExpressionClass * IDMMaterialBuildUtilsInterface::CreateExpression(const FString & InComment,UObject * InAsset=nullptr) const
```

AST · строки 57–60

```
59 Возвращает Cast<InExpressionClass>(CreateExpression(TSubclassOf<UMaterialExpression>(InExpressionClass::StaticClass()), InComment, InAsset))
```

<a id="sym-877022"></a>

## IDMMaterialBuildUtilsInterface::CreateExpressionParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDMMaterialBuildUtilsInterface.h, строка 64 · function

```
InExpressionClass * IDMMaterialBuildUtilsInterface::CreateExpressionParameter(FName InParameterName,EDMMaterialParameterGroup InParameterGroup,const FString & InComment,UObject * InAsset=nullptr) const
```

AST · строки 64–68

```
66 Возвращает Cast<InExpressionClass>(CreateExpressionParameter(TSubclassOf<UMaterialExpression>(InExpressionClass::StaticClass()), InParameterName, InParameterGroup, InComment, InAsset))
```

<a id="sym-877023"></a>

## IDMMaterialBuildUtilsInterface::CreateExpressionInputs

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDMMaterialBuildUtilsInterface.h, строка 71 · prototype

```
TArray<UMaterialExpression * > IDMMaterialBuildUtilsInterface::CreateExpressionInputs(const TArray<FDMMaterialStageConnection> & InInputConnectionMap,int32 InStageSourceInputIdx,const TArray<UDMMaterialStageInput * > & InStageInputs,int32 & OutOutputIndex,int32 & OutOutputChannel) const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-877024"></a>

## IDMMaterialBuildUtilsInterface::CreateExpressionInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDMMaterialBuildUtilsInterface.h, строка 76 · prototype

```
TArray<UMaterialExpression * > IDMMaterialBuildUtilsInterface::CreateExpressionInput(UDMMaterialStageInput * InInput) const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-877025"></a>

## IDMMaterialBuildUtilsInterface::FindOutputForBitmask

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDMMaterialBuildUtilsInterface.h, строка 79 · prototype

```
int32 IDMMaterialBuildUtilsInterface::FindOutputForBitmask(UMaterialExpression * InExpression,int32 InOutputChannels) const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-877026"></a>

## IDMMaterialBuildUtilsInterface::CreateExpressionBitMask

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDMMaterialBuildUtilsInterface.h, строка 82 · prototype

```
UMaterialExpressionComponentMask * IDMMaterialBuildUtilsInterface::CreateExpressionBitMask(UMaterialExpression * InExpression,int32 InOutputIndex,int32 InOutputChannels) const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-877027"></a>

## IDMMaterialBuildUtilsInterface::CreateExpressionAppend

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDMMaterialBuildUtilsInterface.h, строка 86 · prototype

```
UMaterialExpressionAppendVector * IDMMaterialBuildUtilsInterface::CreateExpressionAppend(UMaterialExpression * InExpressionA,int32 InOutputIndexA,UMaterialExpression * InExpressionB,int32 InOutputIndexB) const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-877028"></a>

## IDMMaterialBuildUtilsInterface::UpdatePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDMMaterialBuildUtilsInterface.h, строка 90 · prototype

```
void IDMMaterialBuildUtilsInterface::UpdatePreviewMaterial(UMaterialExpression * InLastExpression,int32 InOutputIndex,int32 InOutputChannel,int32 InSize) const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-877029"></a>

## IDynamicMaterialModelEditorOnlyDataInterface::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDynamicMaterialModelEditorOnlyDataInterface.h, строка 55 · prototype

```
void IDynamicMaterialModelEditorOnlyDataInterface::PostEditorDuplicate()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-877030"></a>

## IDynamicMaterialModelEditorOnlyDataInterface::OnValueUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDynamicMaterialModelEditorOnlyDataInterface.h, строка 58 · prototype

```
void IDynamicMaterialModelEditorOnlyDataInterface::OnValueUpdated(UDMMaterialValue * InValue,EDMUpdateType InUpdateType)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-877031"></a>

## IDynamicMaterialModelEditorOnlyDataInterface::OnValueListUpdate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDynamicMaterialModelEditorOnlyDataInterface.h, строка 61 · prototype

```
void IDynamicMaterialModelEditorOnlyDataInterface::OnValueListUpdate()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-877032"></a>

## IDynamicMaterialModelEditorOnlyDataInterface::OnTextureUVUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDynamicMaterialModelEditorOnlyDataInterface.h, строка 64 · prototype

```
void IDynamicMaterialModelEditorOnlyDataInterface::OnTextureUVUpdated(UDMTextureUV * InTextureUV)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-877033"></a>

## IDynamicMaterialModelEditorOnlyDataInterface::RequestMaterialBuild

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDynamicMaterialModelEditorOnlyDataInterface.h, строка 69 · prototype

```
void IDynamicMaterialModelEditorOnlyDataInterface::RequestMaterialBuild(EDMBuildRequestType InRequestType=EDMBuildRequestType::Preview)
```

Явное объявление · строки 69–69

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-877034"></a>

## IDynamicMaterialModelEditorOnlyDataInterface::SetPropertyComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDynamicMaterialModelEditorOnlyDataInterface.h, строка 75 · prototype

```
void IDynamicMaterialModelEditorOnlyDataInterface::SetPropertyComponent(EDMMaterialPropertyType InPropertyType,FName InComponentName,UDMMaterialComponent * InComponent)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-877035"></a>

## IDynamicMaterialModelEditorOnlyDataInterface::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDynamicMaterialModelEditorOnlyDataInterface.h, строка 79 · prototype

```
UDMMaterialComponent * IDynamicMaterialModelEditorOnlyDataInterface::GetSubComponentByPath(FDMComponentPath & InPath) const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-877036"></a>

## IDynamicMaterialModelEditorOnlyDataInterface::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDynamicMaterialModelEditorOnlyDataInterface.h, строка 82 · prototype

```
UDMMaterialComponent * IDynamicMaterialModelEditorOnlyDataInterface::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-877037"></a>

## IDynamicMaterialModelEditorOnlyDataInterface::ReinitComponents

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/IDynamicMaterialModelEditorOnlyDataInterface.h, строка 86 · prototype

```
void IDynamicMaterialModelEditorOnlyDataInterface::ReinitComponents()
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-877038"></a>

## FDMJsonUtils::Serialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMJsonUtils.h, строка 38 · prototype

```
TSharedPtr<FJsonValue> FDMJsonUtils::Serialize(bool bInValue)
```

[Разбор связанной реализации](symbols-0877.md#sym-876285)

<a id="sym-877039"></a>

## FDMJsonUtils::Serialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMJsonUtils.h, строка 39 · prototype

```
TSharedPtr<FJsonValue> FDMJsonUtils::Serialize(const FString & InString)
```

[Разбор связанной реализации](symbols-0877.md#sym-876286)

<a id="sym-877040"></a>

## FDMJsonUtils::Serialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMJsonUtils.h, строка 40 · prototype

```
TSharedPtr<FJsonValue> FDMJsonUtils::Serialize(const FText & InText)
```

[Разбор связанной реализации](symbols-0877.md#sym-876287)

<a id="sym-877041"></a>

## FDMJsonUtils::Serialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMJsonUtils.h, строка 41 · prototype

```
TSharedPtr<FJsonValue> FDMJsonUtils::Serialize(const FName & InName)
```

[Разбор связанной реализации](symbols-0877.md#sym-876288)

<a id="sym-877042"></a>

## FDMJsonUtils::Serialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMJsonUtils.h, строка 42 · prototype

```
TSharedPtr<FJsonValue> FDMJsonUtils::Serialize(const UClass * InClass)
```

[Разбор связанной реализации](symbols-0877.md#sym-876289)

<a id="sym-877043"></a>

## FDMJsonUtils::Serialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMJsonUtils.h, строка 43 · prototype

```
TSharedPtr<FJsonValue> FDMJsonUtils::Serialize(const UScriptStruct * InScriptStruct,const void * InData)
```

[Разбор связанной реализации](symbols-0877.md#sym-876290)

<a id="sym-877044"></a>

## FDMJsonUtils::Serialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMJsonUtils.h, строка 44 · prototype

```
TSharedPtr<FJsonValue> FDMJsonUtils::Serialize(const UObject * InObject)
```

[Разбор связанной реализации](symbols-0877.md#sym-876291)

<a id="sym-877045"></a>

## FDMJsonUtils::Serialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMJsonUtils.h, строка 45 · prototype

```
TSharedPtr<FJsonValue> FDMJsonUtils::Serialize(const FObjectPtr & InObject)
```

[Разбор связанной реализации](symbols-0877.md#sym-876292)

<a id="sym-877046"></a>

## FDMJsonUtils::Serialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMJsonUtils.h, строка 46 · prototype

```
TSharedPtr<FJsonValue> FDMJsonUtils::Serialize(const TMap<FJsonObject::FStringType,TSharedPtr<FJsonValue>> & InMap)
```

[Разбор связанной реализации](symbols-0877.md#sym-876293)

<a id="sym-877047"></a>

## FDMJsonUtils::Serialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMJsonUtils.h, строка 50 · function

```
TSharedPtr<FJsonValue> FDMJsonUtils::Serialize(InArithmeticType InValue)
```

AST · строки 50–53

```
52 Возвращает SerializeNumber(static_cast<double>(InValue))
```

<a id="sym-877048"></a>

## FDMJsonUtils::Serialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMJsonUtils.h, строка 57 · function

```
TSharedPtr<FJsonValue> FDMJsonUtils::Serialize(InEnumType InValue)
```

AST · строки 57–60

```
59 Возвращает SerializeNumber(static_cast<double>(InValue))
```

<a id="sym-877049"></a>

## FDMJsonUtils::Serialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMJsonUtils.h, строка 64 · function

```
TSharedPtr<FJsonValue> FDMJsonUtils::Serialize(const InStructType & InStruct)
```

AST · строки 64–67

```
66 Возвращает Serialize(TBaseStructure<InStructType>::Get(), static_cast<const void*>(&InStruct))
```

<a id="sym-877050"></a>

## FDMJsonUtils::Serialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMJsonUtils.h, строка 71 · function

```
TSharedPtr<FJsonValue> FDMJsonUtils::Serialize(const TSubclassOf<InClassType> & InClass)
```

AST · строки 71–74

```
73 Возвращает Serialize(InClass.Get())
```

<a id="sym-877051"></a>

## FDMJsonUtils::Deserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMJsonUtils.h, строка 76 · prototype

```
bool FDMJsonUtils::Deserialize(const TSharedPtr<FJsonValue> & InJsonValue,bool & bOutValue)
```

[Разбор связанной реализации](symbols-0877.md#sym-876295)

<a id="sym-877052"></a>

## FDMJsonUtils::Deserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMJsonUtils.h, строка 77 · prototype

```
bool FDMJsonUtils::Deserialize(const TSharedPtr<FJsonValue> & InJsonValue,FString & OutString)
```

[Разбор связанной реализации](symbols-0877.md#sym-876296)

<a id="sym-877053"></a>

## FDMJsonUtils::Deserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMJsonUtils.h, строка 78 · prototype

```
bool FDMJsonUtils::Deserialize(const TSharedPtr<FJsonValue> & InJsonValue,FText & OutText)
```

[Разбор связанной реализации](symbols-0877.md#sym-876297)

<a id="sym-877054"></a>

## FDMJsonUtils::Deserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMJsonUtils.h, строка 79 · prototype

```
bool FDMJsonUtils::Deserialize(const TSharedPtr<FJsonValue> & InJsonValue,FName & OutName)
```

[Разбор связанной реализации](symbols-0877.md#sym-876298)

<a id="sym-877055"></a>

## FDMJsonUtils::Deserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMJsonUtils.h, строка 80 · prototype

```
bool FDMJsonUtils::Deserialize(const TSharedPtr<FJsonValue> & InJsonValue,UClass * & OutClass)
```

[Разбор связанной реализации](symbols-0877.md#sym-876299)

<a id="sym-877056"></a>

## FDMJsonUtils::Deserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMJsonUtils.h, строка 81 · prototype

```
bool FDMJsonUtils::Deserialize(const TSharedPtr<FJsonValue> & InJsonValue,const UScriptStruct * InScriptStruct,void * OutData)
```

[Разбор связанной реализации](symbols-0877.md#sym-876300)

<a id="sym-877057"></a>

## FDMJsonUtils::Deserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMJsonUtils.h, строка 82 · prototype

```
bool FDMJsonUtils::Deserialize(const TSharedPtr<FJsonValue> & InJsonValue,const UEnum * InEnum,int64 & OutValue)
```

[Разбор связанной реализации](symbols-0877.md#sym-876302)

<a id="sym-877058"></a>

## FDMJsonUtils::Deserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMJsonUtils.h, строка 83 · prototype

```
bool FDMJsonUtils::Deserialize(const TSharedPtr<FJsonValue> & InJsonValue,UObject * & OutObject,UObject * InOuter=nullptr)
```

[Разбор связанной реализации](symbols-0877.md#sym-876303)

<a id="sym-877059"></a>

## FDMJsonUtils::Deserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMJsonUtils.h, строка 84 · prototype

```
bool FDMJsonUtils::Deserialize(const TSharedPtr<FJsonValue> & InJsonValue,FObjectPtr & OutObject,UObject * InOuter=nullptr)
```

[Разбор связанной реализации](symbols-0877.md#sym-876301)

<a id="sym-877060"></a>

## FDMJsonUtils::Deserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMJsonUtils.h, строка 85 · prototype

```
bool FDMJsonUtils::Deserialize(const TSharedPtr<FJsonValue> & InJsonValue,TMap<FJsonObject::FStringType,TSharedPtr<FJsonValue>> & OutMap)
```

[Разбор связанной реализации](symbols-0877.md#sym-876304)

<a id="sym-877061"></a>

## FDMJsonUtils::Deserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMJsonUtils.h, строка 89 · function

```
bool FDMJsonUtils::Deserialize(const TSharedPtr<FJsonValue> & InJsonValue,InArithmeticType & OutValue)
```

AST · строки 89–107

```
91 Объявляет — double Value;
93 Если (DeserializeNumber(InJsonValue, Value))
95   Если (TIsIntegral<InArithmeticType>::Value)
97     Записывает в OutValue значение FMath::RoundToInt(Value)
99   Иначе
101     Записывает в OutValue значение static_cast<InArithmeticType>(Value)
103   Возвращает true
106 Возвращает false
```

<a id="sym-877062"></a>

## FDMJsonUtils::Deserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMJsonUtils.h, строка 111 · function

```
bool FDMJsonUtils::Deserialize(const TSharedPtr<FJsonValue> & InJsonValue,InEnumType & OutValue)
```

AST · строки 111–122

```
113 Объявляет — int64 Value;
115 Если (Deserialize(InJsonValue, StaticEnum<InEnumType>(), Value))
117   Записывает в OutValue значение static_cast<InEnumType>(Value)
118   Возвращает true
121 Возвращает false
```

<a id="sym-877063"></a>

## FDMJsonUtils::Deserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMJsonUtils.h, строка 126 · function

```
bool FDMJsonUtils::Deserialize(const TSharedPtr<FJsonValue> & InJsonValue,InStructType & OutStruct)
```

AST · строки 126–129

```
128 Возвращает Deserialize(InJsonValue, TBaseStructure<InStructType>::Get(), static_cast<void*>(&OutStruct))
```

<a id="sym-877064"></a>

## FDMJsonUtils::Deserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMJsonUtils.h, строка 133 · function

```
bool FDMJsonUtils::Deserialize(const TSharedPtr<FJsonValue> & InJsonValue,InClassType * & OutObject,UObject * InOuter=nullptr)
```

AST · строки 133–147

```
135 Объявляет — UObject* Object;
137 Если (Deserialize(InJsonValue, Object, InOuter))
139   Если (!Object || Object->IsA<InClassType>())
141     Записывает в OutObject значение Cast<InClassType>(Object)
142     Возвращает true
146 Возвращает false
```

<a id="sym-877065"></a>

## FDMJsonUtils::Deserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMJsonUtils.h, строка 151 · function

```
bool FDMJsonUtils::Deserialize(const TSharedPtr<FJsonValue> & InJsonValue,TSubclassOf<InClassType> & OutSubclass)
```

AST · строки 151–165

```
153 Объявляет — UClass* Class = nullptr;
155 Если (Deserialize(InJsonValue, Class))
157   Если (!Class || Class->IsChildOf(InClassType::StaticClass()))
159     Записывает в OutSubclass значение Class
160     Возвращает true
164 Возвращает false
```

<a id="sym-877066"></a>

## FDMJsonUtils::SerializeNumber

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMJsonUtils.h, строка 168 · prototype

```
TSharedPtr<FJsonValue> FDMJsonUtils::SerializeNumber(double InNumber)
```

[Разбор связанной реализации](symbols-0877.md#sym-876284)

<a id="sym-877067"></a>

## FDMJsonUtils::DeserializeNumber

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMJsonUtils.h, строка 169 · prototype

```
bool FDMJsonUtils::DeserializeNumber(const TSharedPtr<FJsonValue> & InJsonValue,double & OutNumber)
```

[Разбор связанной реализации](symbols-0877.md#sym-876294)

<a id="sym-877068"></a>

## FDMUtils::CreateNodeComment

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMUtils.h, строка 17 · prototype

```
FString FDMUtils::CreateNodeComment(const ANSICHAR * InFile,int InLine,const ANSICHAR * InFunction,const FString * InComment=nullptr)
```

[Разбор связанной реализации](symbols-0877.md#sym-876305)

Комментарий исходника

```
Designed to be used with preprocessor macros.
```

<a id="sym-877069"></a>

## FDMUtils::MaterialPropertyTypeToTextureSetMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMUtils.h, строка 21 · prototype

```
EDMTextureSetMaterialProperty FDMUtils::MaterialPropertyTypeToTextureSetMaterialProperty(EDMMaterialPropertyType InPropertyType)
```

[Разбор связанной реализации](symbols-0877.md#sym-876306)

Комментарий исходника

```
Converts EDMMaterialPropertyType to EDMTextureSetMaterialProperty.
```

<a id="sym-877070"></a>

## FDMUtils::TextureSetMaterialPropertyToMaterialPropertyType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMUtils.h, строка 24 · prototype

```
EDMMaterialPropertyType FDMUtils::TextureSetMaterialPropertyToMaterialPropertyType(EDMTextureSetMaterialProperty InPropertyType)
```

[Разбор связанной реализации](symbols-0877.md#sym-876307)

Комментарий исходника

```
Converts EDMTextureSetMaterialProperty to EDMMaterialPropertyType.
```

<a id="sym-877071"></a>

## FDMUtils::MaterialPropertyTypeToMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMUtils.h, строка 27 · prototype

```
EMaterialProperty FDMUtils::MaterialPropertyTypeToMaterialProperty(EDMMaterialPropertyType InPropertyType)
```

[Разбор связанной реализации](symbols-0877.md#sym-876308)

Комментарий исходника

```
Converts EDMMaterialPropertyType to EMaterialProperty.
```

<a id="sym-877072"></a>

## FDMUtils::MaterialPropertyToMaterialPropertyType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Utils/DMUtils.h, строка 30 · prototype

```
EDMMaterialPropertyType FDMUtils::MaterialPropertyToMaterialPropertyType(EMaterialProperty InPropertyType)
```

[Разбор связанной реализации](symbols-0877.md#sym-876309)

Комментарий исходника

```
Converts EMaterialProperty to EDMMaterialPropertyType.
```

<a id="sym-877073"></a>

## UDMMaterialEffect::StageTypeToEffectType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffect.cpp, строка 13 · function

```
EDMMaterialEffectTarget UDMMaterialEffect::StageTypeToEffectType(EDMMaterialLayerStage InStageType)
```

AST · строки 13–26

```
15 Если (EnumHasAnyFlags(InStageType, EDMMaterialLayerStage::Base))
17   Возвращает EDMMaterialEffectTarget::BaseStage
20 Если (EnumHasAnyFlags(InStageType, EDMMaterialLayerStage::Mask))
22   Возвращает EDMMaterialEffectTarget::MaskStage
25 Возвращает EDMMaterialEffectTarget::None
```

<a id="sym-877074"></a>

## UDMMaterialEffect::CreateEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffect.cpp, строка 28 · function

```
UDMMaterialEffect * UDMMaterialEffect::CreateEffect(UDMMaterialEffectStack * InEffectStack,TSubclassOf<UDMMaterialEffect> InEffectClass)
```

AST · строки 28–34

```
30 Вызывает check(InEffectStack)
31 Вызывает check(InEffectClass.Get() != UDMMaterialEffect::StaticClass())
33 Возвращает NewObject<UDMMaterialEffect>(InEffectStack, InEffectClass, NAME_None, RF_Transactional)
```

<a id="sym-877075"></a>

## UDMMaterialEffect::UDMMaterialEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffect.cpp, строка 36 · function

```
UDMMaterialEffect::UDMMaterialEffect()
```

AST · строки 36–40

```
37 Инициализирует — : EffectTarget(EDMMaterialEffectTarget::None) , bEnabled(true)
39 Пустое тело функции.
```

<a id="sym-877076"></a>

## UDMMaterialEffect::GetEffectStack

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffect.cpp, строка 42 · function

```
UDMMaterialEffectStack * UDMMaterialEffect::GetEffectStack() const
```

AST · строки 42–45

```
44 Возвращает Cast<UDMMaterialEffectStack>(GetOuterSafe())
```

<a id="sym-877077"></a>

## UDMMaterialEffect::FindIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffect.cpp, строка 47 · function

```
int32 UDMMaterialEffect::FindIndex() const
```

AST · строки 47–60

```
49 Если (UDMMaterialEffectStack* EffectStack = GetEffectStack())
51   Возвращает EffectStack->GetEffects().IndexOfByPredicate( [this](const TObjectPtr<UDMMaterialEffect>& InElement) { return this == InElement; } )
59 Возвращает INDEX_NONE
```

<a id="sym-877078"></a>

## UDMMaterialEffect::FindIndex::__anonbec3099d0102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffect.cpp, строка 53 · function

```
UDMMaterialEffect::FindIndex::__anonbec3099d0102(const TObjectPtr<UDMMaterialEffect>& InElement)
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — [this]
54 Возвращает this == InElement
```

<a id="sym-877079"></a>

## UDMMaterialEffect::IsEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffect.cpp, строка 62 · function

```
bool UDMMaterialEffect::IsEnabled() const
```

AST · строки 62–65

```
64 Возвращает bEnabled
```

<a id="sym-877080"></a>

## UDMMaterialEffect::SetEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffect.cpp, строка 67 · function

```
bool UDMMaterialEffect::SetEnabled(bool bInIsEnabled)
```

AST · строки 67–79

```
69 Если (bEnabled == bInIsEnabled)
71   Возвращает false
74 Записывает в bEnabled значение bInIsEnabled
76 Вызывает Update(this, EDMUpdateType::Structure)
78 Возвращает true
```

<a id="sym-877081"></a>

## UDMMaterialEffect::GetEffectTarget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffect.cpp, строка 81 · function

```
EDMMaterialEffectTarget UDMMaterialEffect::GetEffectTarget() const
```

AST · строки 81–84

```
83 Возвращает EffectTarget
```

<a id="sym-877082"></a>

## UDMMaterialEffect::GetEffectName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffect.cpp, строка 86 · function

```
FText UDMMaterialEffect::GetEffectName() const
```

Возвращает результат GetComponentDescription без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает GetComponentDescription()
```

<a id="sym-877083"></a>

## UDMMaterialEffect::GetParentComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffect.cpp, строка 91 · function

```
UDMMaterialComponent * UDMMaterialEffect::GetParentComponent() const
```

Возвращает результат GetEffectStack без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает GetEffectStack()
```

<a id="sym-877084"></a>

## UDMMaterialEffect::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffect.cpp, строка 96 · function

```
FString UDMMaterialEffect::GetComponentPathComponent() const
```

AST · строки 96–105

```
98 Возвращает FString::Printf( TEXT("%s%c%i%c"), *UDMMaterialEffectStack::EffectsPathToken, FDMComponentPath::ParameterOpen, FindIndex(), FDMComponentPath::ParameterClose )
```

<a id="sym-877085"></a>

## UDMMaterialEffect::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffect.cpp, строка 107 · function

```
FText UDMMaterialEffect::GetComponentDescription() const
```

AST · строки 107–111

```
109 Объявляет — static const FText Description = LOCTEXT("Effect", "Effect");
110 Возвращает Description
```

<a id="sym-877086"></a>

## UDMMaterialEffect::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffect.cpp, строка 113 · function

```
void UDMMaterialEffect::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

AST · строки 113–168

```
115 Если (!FDMUpdateGuard::CanUpdate())
117   Завершает вызов без значения
120 Если (!IsComponentValid())
122   Завершает вызов без значения
125 Если (HasComponentBeenRemoved())
127   Завершает вызов без значения
130 Объявляет — UDMMaterialEffectStack* EffectStack = GetEffectStack();
132 Если (!EffectStack)
134   Завершает вызов без значения
137 Объявляет — const int32 Index = FindIndex();
139 Если (Index != INDEX_NONE && EffectStack->GetEffects().IsValidIndex(Index + 1))
141   Вызывает EffectStack->GetEffects()[Index + 1]->Update(InSource, InUpdateType)
143 Иначе
145   Вызывает EffectStack->Update(InSource, InUpdateType)
148 Вызывает Super::Update(InSource, InUpdateType)
150 Если (UDMMaterialLayerObject* Layer = EffectStack->GetLayer())
152   Если (EffectTarget == EDMMaterialEffectTarget::BaseStage || EffectTarget == EDMMaterialEffectTarget::TextureUV)
154     Если (UDMMaterialStage* BaseStage = Layer->GetStage(EDMMaterialLayerStage::Base))
156       Вызывает BaseStage->Update(InSource, InUpdateType)
160   Если (EffectTarget == EDMMaterialEffectTarget::MaskStage || EffectTarget == EDMMaterialEffectTarget::TextureUV)
162     Если (UDMMaterialStage* MaskStage = Layer->GetStage(EDMMaterialLayerStage::Mask))
164       Вызывает MaskStage->Update(InSource, InUpdateType)
```

<a id="sym-877087"></a>

## UDMMaterialEffect::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffect.cpp, строка 170 · function

```
void UDMMaterialEffect::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

AST · строки 170–178

```
172 Вызывает Super::PostEditorDuplicate(InMaterialModel, InParent)
174 Если (GetOuter() != InParent)
176   Вызывает Rename(nullptr, InParent, UE::DynamicMaterial::RenameFlags)
```

<a id="sym-877088"></a>

## UDMMaterialEffect::PostEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffect.cpp, строка 180 · function

```
void UDMMaterialEffect::PostEditUndo()
```

AST · строки 180–200

```
182 Вызывает Super::PostEditUndo()
184 Если (!IsComponentValid())
186   Завершает вызов без значения
189 Объявляет — UDMMaterialEffectStack* EffectStack = GetEffectStack();
191 Если (!EffectStack)
193   Вызывает SetComponentState(EDMComponentLifetimeState::Removed)
194   Завершает вызов без значения
197 Вызывает MarkComponentDirty()
199 Вызывает Update(this, EDMUpdateType::Structure)
```

<a id="sym-877089"></a>

## UDMMaterialEffectFunction::UDMMaterialEffectFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectFunction.cpp, строка 35 · function

```
UDMMaterialEffectFunction::UDMMaterialEffectFunction()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-877090"></a>

## UDMMaterialEffectFunction::GetMaterialFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectFunction.cpp, строка 39 · function

```
UMaterialFunctionInterface * UDMMaterialEffectFunction::GetMaterialFunction() const
```

AST · строки 39–42

```
41 Возвращает MaterialFunctionPtr
```

<a id="sym-877091"></a>

## UDMMaterialEffectFunction::SetMaterialFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectFunction.cpp, строка 44 · function

```
bool UDMMaterialEffectFunction::SetMaterialFunction(UMaterialFunctionInterface * InFunction)
```

AST · строки 44–58

```
46 Если (MaterialFunctionPtr == InFunction)
48   Возвращает false
51 Записывает в MaterialFunctionPtr значение InFunction
53 Вызывает OnMaterialFunctionChanged()
55 Вызывает Update(this, EDMUpdateType::Structure)
57 Возвращает true
```

<a id="sym-877092"></a>

## UDMMaterialEffectFunction::GetInputValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectFunction.cpp, строка 60 · function

```
UDMMaterialValue * UDMMaterialEffectFunction::GetInputValue(int32 InIndex) const
```

AST · строки 60–68

```
62 Если (InputValues.IsValidIndex(InIndex))
64   Возвращает InputValues[InIndex]
67 Возвращает nullptr
```

<a id="sym-877093"></a>

## UDMMaterialEffectFunction::BP_GetInputValues

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectFunction.cpp, строка 70 · function

```
TArray<UDMMaterialValue * > UDMMaterialEffectFunction::BP_GetInputValues() const
```

AST · строки 70–81

```
72 Объявляет — TArray<UDMMaterialValue*> Values;
73 Вызывает Values.Reserve(InputValues.Num())
75 Перебор — for (const TObjectPtr<UDMMaterialValue>& Value : InputValues)
77   Вызывает Values.Add(Value)
80 Возвращает Values
```

<a id="sym-877094"></a>

## UDMMaterialEffectFunction::GetInputValues

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectFunction.cpp, строка 83 · function

```
const TArray<TObjectPtr<UDMMaterialValue>> & UDMMaterialEffectFunction::GetInputValues() const
```

Границы Ctags · строки 83–86

```
85 Возвращает InputValues
```

<a id="sym-877095"></a>

## UDMMaterialEffectFunction::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectFunction.cpp, строка 88 · function

```
TSharedPtr<FJsonValue> UDMMaterialEffectFunction::JsonSerialize() const
```

AST · строки 88–117

```
90 Объявляет — TArray<TSharedPtr<FJsonValue>> ValueArray;
92 Если (MaterialFunctionPtr)
94   Цикл — for (int32 InputIndex = 0; InputIndex < InputValues.Num(); ++InputIndex)
97     Если (InputIndex == 0)
99       Вызывает ValueArray.Add(MakeShared<FJsonValueNull>())
101     Иначе
101       Если (InputValues[InputIndex])
103         Вызывает ValueArray.Add(InputValues[InputIndex]->JsonSerialize())
105       Иначе
107         Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Null input found when serializing material effect function."), true, this)
112 Возвращает FDMJsonUtils::Serialize({ {FJsonObject::FStringType(GET_MEMBER_NAME_STRING_CHECKED(ThisClass, bEnabled)), FDMJsonUtils::Serialize(bEnabled)}, {FJsonObject::FStringType(GET_MEMBER_NAME_STRING_CHECKED(ThisClass, MaterialFunctionPtr)), FDMJsonUtils::Serialize(MaterialFunctionPtr)}, {FJsonObject::FStringType(GET_MEMBER_NAME_STRING_CHECKED(ThisClass, InputValues)), MakeShared<FJsonValueArray>(ValueArray)}, })
```

<a id="sym-877096"></a>

## UDMMaterialEffectFunction::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectFunction.cpp, строка 119 · function

```
bool UDMMaterialEffectFunction::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

AST · строки 119–190

```
121 Объявляет — TMap<FJsonObject::FStringType, TSharedPtr<FJsonValue>> Data;
123 Если (!FDMJsonUtils::Deserialize(InJsonValue, Data))
125   Возвращает false
128 Объявляет — bool bSuccess = false;
130 Если (const TSharedPtr<FJsonValue>* JsonValue = Data.Find(FJsonObject::FStringType(GET_MEMBER_NAME_STRING_CHECKED(ThisClass, bEnabled))))
132   Объявляет — bool bEnabledJson = false;
134   Если (FDMJsonUtils::Deserialize(*JsonValue, bEnabledJson))
136     Объявляет — const FDMUpdateGuard Guard;
137     Вызывает SetEnabled(bEnabledJson)
138     Записывает в bSuccess значение true
142 Если (const TSharedPtr<FJsonValue>* JsonValue = Data.Find(FJsonObject::FStringType(GET_MEMBER_NAME_STRING_CHECKED(ThisClass, MaterialFunctionPtr))))
144   Объявляет — UMaterialFunctionInterface* MaterialFunctionJson = nullptr;
146   Если (FDMJsonUtils::Deserialize(*JsonValue, MaterialFunctionJson))
148     Объявляет — const FDMUpdateGuard Guard;
149     Вызывает SetMaterialFunction(MaterialFunctionJson)
150     Записывает в bSuccess значение true
155 Если (MaterialFunctionPtr)
157   Если (const TSharedPtr<FJsonValue>* JsonValue = Data.Find(FJsonObject::FStringType(GET_MEMBER_NAME_STRING_CHECKED(ThisClass, InputValues))))
159     Объявляет — const TArray<TSharedPtr<FJsonValue>>* InputValuesJson = nullptr;
161     Если ((*JsonValue)->TryGetArray(InputValuesJson))
163       Если (InputValuesJson->Num() != InputValues.Num())
165         Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Mismatched input value count deserializing effect function."), true, this)
166         Записывает в bSuccess значение false
168       Иначе
171         Цикл — for (int32 InputIndex = 1; InputIndex < InputValues.Num(); ++InputIndex)
173           Если (!InputValues[InputIndex]->JsonDeserialize((*InputValuesJson)[InputIndex]))
175             Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Unable to deserialize input value while deserializing material effect function."), true, this)
176             Записывает в bSuccess значение false
184 Если (bSuccess)
186   Вызывает Update(this, EDMUpdateType::Structure)
189 Возвращает bSuccess
```

<a id="sym-877097"></a>

## UDMMaterialEffectFunction::GetEffectName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectFunction.cpp, строка 192 · function

```
FText UDMMaterialEffectFunction::GetEffectName() const
```

AST · строки 192–206

```
194 Если (UMaterialFunctionInterface* MaterialFunction = MaterialFunctionPtr.Get())
196   Объявляет — const FString Caption = MaterialFunction->GetUserExposedCaption();
198   Если (!Caption.IsEmpty())
200     Возвращает FText::FromString(Caption)
204 Объявляет — static const FText Name = LOCTEXT("EffectFunction", "Effect Function");
205 Возвращает Name
```

<a id="sym-877098"></a>

## UDMMaterialEffectFunction::GetEffectDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectFunction.cpp, строка 208 · function

```
FText UDMMaterialEffectFunction::GetEffectDescription() const
```

AST · строки 208–221

```
210 Если (UMaterialFunctionInterface* MaterialFunction = MaterialFunctionPtr.Get())
212   Объявляет — const FString& Description = MaterialFunction->GetDescription();
214   Если (!Description.IsEmpty())
216     Возвращает FText::FromString(Description)
220 Возвращает FText::GetEmpty()
```

<a id="sym-877099"></a>

## UDMMaterialEffectFunction::IsCompatibleWith

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectFunction.cpp, строка 223 · function

```
bool UDMMaterialEffectFunction::IsCompatibleWith(UDMMaterialEffect * InEffect) const
```

AST · строки 223–233

```
225 Если (!MaterialFunctionPtr)
227   Возвращает false
230 Объявляет — UDMMaterialEffectFunction* EffectFunction = Cast<UDMMaterialEffectFunction>(InEffect);
232 Возвращает !EffectFunction || EffectFunction->GetMaterialFunction() != MaterialFunctionPtr
```

<a id="sym-877100"></a>

## UDMMaterialEffectFunction::ApplyTo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectFunction.cpp, строка 235 · function

```
void UDMMaterialEffectFunction::ApplyTo(const TSharedRef<FDMMaterialBuildState> & InBuildState,TArray<UMaterialExpression * > & InOutStageExpressions,int32 & InOutLastExpressionOutputChannel,int32 & InOutLastExpressionOutputIndex) const
```

AST · строки 235–355

```
238 Если (!IsComponentValid() || !IsComponentAdded())
240   Завершает вызов без значения
243 Если (InOutStageExpressions.IsEmpty())
245   Завершает вызов без значения
248 Объявляет — UMaterialFunctionInterface* MaterialFunction = MaterialFunctionPtr;
250 Если (!IsValid(MaterialFunction))
252   Завершает вызов без значения
255 Объявляет — UMaterialExpressionMaterialFunctionCall* FunctionCall = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionMaterialFunctionCall>(UE_DM_NodeComment_Default);
256 Вызывает FunctionCall->SetMaterialFunction(MaterialFunction)
257 Вызывает FunctionCall->UpdateFromFunctionResource()
259 Если (FunctionCall->FunctionInputs.Num() != InputValues.Num())
261   Завершает вызов без значения
264 Объявляет — UMaterialExpression* LastStageExpression = InOutStageExpressions.Last();
266 Объявляет — TArray<UMaterialExpression*> LastInputExpressions;
267 Вызывает LastInputExpressions.Reserve(InputValues.Num() + 1)
269 Перебор — for (const TObjectPtr<UDMMaterialValue>& InputValue : InputValues)
272   Если (!InputValue)
274     Вызывает LastInputExpressions.Add(nullptr)
275     Переходит к следующей итерации — continue;
278   Вызывает InputValue->GenerateExpression(InBuildState)
280   Если (InBuildState->HasValue(InputValue))
282     Объявляет — const TArray<UMaterialExpression*>& ValueExpressions = InBuildState->GetValueExpressions(InputValue);
284     Если (!ValueExpressions.IsEmpty())
286       Вызывает LastInputExpressions.Add(ValueExpressions.Last())
287       Вызывает InOutStageExpressions.Append(ValueExpressions)
288       Переходит к следующей итерации — continue;
292   Вызывает LastInputExpressions.Add(nullptr)
295 Записывает в LastInputExpressions[0] значение LastStageExpression
297 Цикл — for (int32 InputIndex = 0; InputIndex < InputValues.Num(); ++InputIndex)
299   Если (LastInputExpressions[InputIndex])
301     Если (InputIndex == 0)
303       Если (InOutLastExpressionOutputChannel != FDMMaterialStageConnectorChannel::WHOLE_CHANNEL)
305         Объявляет — const int32 MaskedOutput = InBuildState->GetBuildUtils().FindOutputForBitmask( LastInputExpressions[0], InOutLastExpressionOutputChannel );
310         Если (MaskedOutput == INDEX_NONE)
312           Объявляет — UMaterialExpression* Mask = InBuildState->GetBuildUtils().CreateExpressionBitMask( LastInputExpressions[0], InOutLastExpressionOutputIndex, InOutLastExpressionOutputChannel );
318           Вызывает FunctionCall->FunctionInputs[InputIndex].Input.Connect(0, Mask)
320           Вызывает InOutStageExpressions.Add(Mask)
322         Иначе
324           Вызывает FunctionCall->FunctionInputs[InputIndex].Input.Connect( MaskedOutput, LastInputExpressions[0] )
330       Иначе
332         Вызывает FunctionCall->FunctionInputs[InputIndex].Input.Connect( InOutLastExpressionOutputIndex, LastInputExpressions[0] )
338     Иначе
340       Вызывает FunctionCall->FunctionInputs[InputIndex].Input.Connect(0, LastInputExpressions[InputIndex])
343   Иначе
345     Записывает в FunctionCall->FunctionInputs[InputIndex].Input.Expression значение nullptr
346     Записывает в FunctionCall->FunctionInputs[InputIndex].Input.OutputIndex значение 0
350 Вызывает InOutStageExpressions.Add(FunctionCall)
353 Записывает в InOutLastExpressionOutputIndex значение 0
354 Записывает в InOutLastExpressionOutputChannel значение FDMMaterialStageConnectorChannel::WHOLE_CHANNEL
```

<a id="sym-877101"></a>

## UDMMaterialEffectFunction::GetAsset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectFunction.cpp, строка 357 · function

```
UObject * UDMMaterialEffectFunction::GetAsset() const
```

Возвращает результат GetMaterialFunction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–360

```
359 Возвращает GetMaterialFunction()
```

<a id="sym-877102"></a>

## UDMMaterialEffectFunction::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectFunction.cpp, строка 362 · function

```
FText UDMMaterialEffectFunction::GetComponentDescription() const
```

Возвращает результат GetEffectName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–365

```
364 Возвращает GetEffectName()
```

<a id="sym-877103"></a>

## UDMMaterialEffectFunction::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectFunction.cpp, строка 367 · function

```
void UDMMaterialEffectFunction::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

AST · строки 367–378

```
369 Вызывает Super::PostEditorDuplicate(InMaterialModel, InParent)
371 Перебор — for (const TObjectPtr<UDMMaterialValue>& Value : InputValues)
373   Если (Value)
375     Вызывает Value->PostEditorDuplicate(InMaterialModel, this)
```

<a id="sym-877104"></a>

## UDMMaterialEffectFunction::Modify

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectFunction.cpp, строка 380 · function

```
bool UDMMaterialEffectFunction::Modify(bool bInAlwaysMarkDirty)
```

AST · строки 380–393

```
382 Объявляет — const bool bSaved = Super::Modify(bInAlwaysMarkDirty);
384 Перебор — for (const TObjectPtr<UDMMaterialValue>& Value : InputValues)
386   Если (Value)
388     Вызывает Value->Modify(bInAlwaysMarkDirty)
392 Возвращает bSaved
```

<a id="sym-877105"></a>

## UDMMaterialEffectFunction::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectFunction.cpp, строка 395 · function

```
void UDMMaterialEffectFunction::PostLoad()
```

AST · строки 395–403

```
397 Вызывает Super::PostLoad()
399 Если (NeedsFunctionInit())
401   Вызывает InitFunction()
```

<a id="sym-877106"></a>

## UDMMaterialEffectFunction::OnMaterialFunctionChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectFunction.cpp, строка 405 · function

```
void UDMMaterialEffectFunction::OnMaterialFunctionChanged()
```

AST · строки 405–409

```
407 Вызывает DeinitFunction()
408 Вызывает InitFunction()
```

<a id="sym-877107"></a>

## UDMMaterialEffectFunction::DeinitFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectFunction.cpp, строка 411 · function

```
void UDMMaterialEffectFunction::DeinitFunction()
```

AST · строки 411–422

```
413 Перебор — for (const TObjectPtr<UDMMaterialValue>& Value : InputValues)
415   Если (Value)
417     Вызывает Value->SetComponentState(EDMComponentLifetimeState::Removed)
421 Вызывает InputValues.Empty()
```

<a id="sym-877108"></a>

## UDMMaterialEffectFunction::NeedsFunctionInit

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectFunction.cpp, строка 424 · function

```
bool UDMMaterialEffectFunction::NeedsFunctionInit() const
```

AST · строки 424–526

```
426 Если (!IsValid(MaterialFunctionPtr))
429   Возвращает !InputValues.IsEmpty()
432 Объявляет — TArray<FFunctionExpressionInput> Inputs;
433 Объявляет — TArray<FFunctionExpressionOutput> Outputs;
434 Вызывает MaterialFunctionPtr->GetInputsAndOutputs(Inputs, Outputs)
436 Если (Outputs.IsEmpty())
438   Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Effect Function must have at least one output."), true, this)
439   Возвращает false
442 Объявляет — const EMaterialValueType InputType = Inputs[0].ExpressionInput ? Inputs[0].ExpressionInput->GetInputValueType(0) : MCT_Unknown;
443 Объявляет — const bool bInputTypeIsFloat = (InputType & MCT_Float) != 0;
445 Объявляет — const EMaterialValueType OutputType = Outputs[0].ExpressionOutput ? Outputs[0].ExpressionOutput->GetOutputValueType(0) : MCT_Unknown;
446 Объявляет — const bool bOutputTypeIsFloat = (InputType & MCT_Float) != 0;
452 Объявляет — bool bValidThroughput = true;
454 Если (InputType == MCT_Unknown || OutputType == MCT_Unknown)
456   Записывает в bValidThroughput значение false
458 Иначе
458   Если (bInputTypeIsFloat && bOutputTypeIsFloat)
461     Если (InputType != MCT_Float && OutputType != MCT_Float)
463       Записывает в bValidThroughput значение InputType == OutputType
466   Иначе
466     Если (InputType != OutputType)
468       Записывает в bValidThroughput значение false
471 Если (!bValidThroughput)
473   Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Effect Function's first input must match its first output."), true, this)
474   Возвращает false
477 Если (Inputs.Num() != InputValues.Num())
479   Возвращает true
482 Цикл — for (int32 InputIndex = 0; InputIndex < Inputs.Num(); ++InputIndex)
484   Объявляет — UMaterialExpressionFunctionInput* FunctionInput = Inputs[InputIndex].ExpressionInput.Get();
486   Если (!IsValid(FunctionInput))
488     Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Effect Function has missing input object."), true, this)
489     Возвращает false
493   Если (InputIndex == 0)
495     Выбор ветви — switch (FunctionInput->InputType)
497       Ветка EFunctionInputType::FunctionInput_Scalar
498       Ветка EFunctionInputType::FunctionInput_Vector2
499       Ветка EFunctionInputType::FunctionInput_Vector3
500       Ветка EFunctionInputType::FunctionInput_Vector4
501         Выходит из ближайшего цикла или switch — break;
503       Ветка default
504         Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Effect Function has invalid first input -  must be a scalar or vector."), true, this)
505         Возвращает false
508     Переходит к следующей итерации — continue;
511   Объявляет — const EDMValueType ValueType = UDMMaterialFunctionFunctionLibrary::GetInputValueType(FunctionInput);
513   Если (ValueType == EDMValueType::VT_None)
515     Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Effect Function has invalid input type -  must be a scalar, vector or texture."), true, this)
516     Возвращает false
519   Если (ValueType != InputValues[InputIndex]->GetType())
521     Возвращает true
525 Возвращает false
```

<a id="sym-877109"></a>

## UDMMaterialEffectFunction::InitFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectFunction.cpp, строка 528 · function

```
void UDMMaterialEffectFunction::InitFunction()
```

AST · строки 528–649

```
530 Если (!IsValid(MaterialFunctionPtr))
532   Завершает вызов без значения
535 Объявляет — UDMMaterialSlot* Slot = GetTypedParent<UDMMaterialSlot>(/* bAllowSubclasses */ true);
537 Если (!Slot)
539   Записывает в MaterialFunctionPtr значение nullptr
540   Завершает вызов без значения
543 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = Slot->GetMaterialModelEditorOnlyData();
545 Если (!EditorOnlyData)
547   Записывает в MaterialFunctionPtr значение nullptr
548   Завершает вызов без значения
551 Объявляет — UDynamicMaterialModel* MaterialModel = EditorOnlyData->GetMaterialModel();
553 Если (!MaterialModel)
555   Записывает в MaterialFunctionPtr значение nullptr
556   Завершает вызов без значения
559 Объявляет — TArray<FFunctionExpressionInput> Inputs;
560 Объявляет — TArray<FFunctionExpressionOutput> Outputs;
561 Вызывает MaterialFunctionPtr->GetInputsAndOutputs(Inputs, Outputs)
563 Если (Inputs.IsEmpty())
565   Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Effect Function must have at least one input."), true, this)
566   Записывает в MaterialFunctionPtr значение nullptr
567   Завершает вызов без значения
570 Если (Outputs.IsEmpty())
572   Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Effect Function must have at least one output."), true, this)
573   Записывает в MaterialFunctionPtr значение nullptr
574   Завершает вызов без значения
577 Вызывает InputValues.Reserve(Inputs.Num())
579 Объявляет — const bool bSetValueAdded = IsComponentAdded();
581 Цикл — for (int32 InputIndex = 0; InputIndex < Inputs.Num(); ++InputIndex)
583   Объявляет — UMaterialExpressionFunctionInput* FunctionInput = Inputs[InputIndex].ExpressionInput.Get();
585   Если (!IsValid(FunctionInput))
587     Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Effect Function has missing input object."), true, this)
588     Записывает в MaterialFunctionPtr значение nullptr
589     Завершает вызов без значения
593   Если (InputIndex == 0)
595     Выбор ветви — switch (FunctionInput->InputType)
597       Ветка EFunctionInputType::FunctionInput_Scalar
598         Записывает в EffectTarget значение EDMMaterialEffectTarget::MaskStage
599         Выходит из ближайшего цикла или switch — break;
601       Ветка EFunctionInputType::FunctionInput_Vector2
602         Записывает в EffectTarget значение EDMMaterialEffectTarget::TextureUV
603         Выходит из ближайшего цикла или switch — break;
605       Ветка EFunctionInputType::FunctionInput_Vector3
606         Записывает в EffectTarget значение EDMMaterialEffectTarget::BaseStage
607         Выходит из ближайшего цикла или switch — break;
609       Ветка EFunctionInputType::FunctionInput_Vector4
610         Записывает в EffectTarget значение EDMMaterialEffectTarget::Slot
611         Выходит из ближайшего цикла или switch — break;
613       Ветка default
614         Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Effect Function has invalid first input -  must be a scalar or vector."), true, this)
615         Записывает в MaterialFunctionPtr значение nullptr
616         Завершает вызов без значения
619     Вызывает InputValues.Add(nullptr)
620     Переходит к следующей итерации — continue;
623   Объявляет — const EDMValueType ValueType = UDMMaterialFunctionFunctionLibrary::GetInputValueType(FunctionInput);
625   Если (ValueType == EDMValueType::VT_None)
627     Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Effect Function has invalid input type -  must be a scalar, vector or texture."), true, this)
628     Записывает в MaterialFunctionPtr значение nullptr
629     Завершает вызов без значения
632   Объявляет — UDMMaterialValue* Value = UDMMaterialValue::CreateMaterialValue( MaterialModel, TEXT(""), UDMValueDefinitionLibrary::GetValueDefinition(ValueType).GetValueClass(), /* bInLocal */ true );
638   Вызывает check(Value)
640   Вызывает InputValues.Add(Value)
642   Вызывает UDMMaterialFunctionFunctionLibrary::SetInputDefault(FunctionInput, Value)
644   Если (bSetValueAdded)
646     Вызывает Value->SetComponentState(EDMComponentLifetimeState::Added)
```

<a id="sym-877110"></a>

## UDMMaterialEffectFunction::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectFunction.cpp, строка 651 · function

```
UDMMaterialComponent * UDMMaterialEffectFunction::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

AST · строки 651–667

```
653 Если (InPathSegment.GetToken() == InputsPathToken)
655   Объявляет — int32 InputIndex;
657   Если (InPathSegment.GetParameter(InputIndex))
659     Если (InputValues.IsValidIndex(InputIndex))
661       Возвращает InputValues[InputIndex]->GetComponentByPath(InPath)
666 Возвращает Super::GetSubComponentByPath(InPath, InPathSegment)
```

<a id="sym-877111"></a>

## UDMMaterialEffectFunction::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectFunction.cpp, строка 669 · function

```
void UDMMaterialEffectFunction::OnComponentAdded()
```

AST · строки 669–682

```
671 Если (!IsComponentValid())
673   Завершает вызов без значения
676 Если (NeedsFunctionInit())
678   Вызывает InitFunction()
681 Вызывает Super::OnComponentAdded()
```

<a id="sym-877112"></a>

## UDMMaterialEffectFunction::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectFunction.cpp, строка 684 · function

```
void UDMMaterialEffectFunction::OnComponentRemoved()
```

AST · строки 684–689

```
686 Вызывает DeinitFunction()
688 Вызывает Super::OnComponentRemoved()
```

<a id="sym-877113"></a>

## UDMMaterialEffectStack::CreateEffectStack

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 18 · function

```
UDMMaterialEffectStack * UDMMaterialEffectStack::CreateEffectStack(UDMMaterialSlot * InSlot)
```

AST · строки 18–23

```
20 Вызывает check(InSlot)
22 Возвращает NewObject<UDMMaterialEffectStack>(InSlot, NAME_None, RF_Transactional)
```

<a id="sym-877114"></a>

## UDMMaterialEffectStack::CreateEffectStack

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 25 · function

```
UDMMaterialEffectStack * UDMMaterialEffectStack::CreateEffectStack(UDMMaterialLayerObject * InLayer)
```

AST · строки 25–30

```
27 Вызывает check(InLayer)
29 Возвращает NewObject<UDMMaterialEffectStack>(InLayer, NAME_None, RF_Transactional)
```

<a id="sym-877115"></a>

## UDMMaterialEffectStack::UDMMaterialEffectStack

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 32 · function

```
UDMMaterialEffectStack::UDMMaterialEffectStack()
```

AST · строки 32–36

```
33 Инициализирует — : bEnabled(true)
35 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialEffectStack, Effects))
```

<a id="sym-877116"></a>

## UDMMaterialEffectStack::GetSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 38 · function

```
UDMMaterialSlot * UDMMaterialEffectStack::GetSlot() const
```

AST · строки 38–41

```
40 Возвращает Cast<UDMMaterialSlot>(GetOuterSafe())
```

<a id="sym-877117"></a>

## UDMMaterialEffectStack::GetLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 43 · function

```
UDMMaterialLayerObject * UDMMaterialEffectStack::GetLayer() const
```

AST · строки 43–46

```
45 Возвращает Cast<UDMMaterialLayerObject>(GetOuterSafe())
```

<a id="sym-877118"></a>

## UDMMaterialEffectStack::IsEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 48 · function

```
bool UDMMaterialEffectStack::IsEnabled() const
```

AST · строки 48–51

```
50 Возвращает bEnabled
```

<a id="sym-877119"></a>

## UDMMaterialEffectStack::SetEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 53 · function

```
bool UDMMaterialEffectStack::SetEnabled(bool bInIsEnabled)
```

AST · строки 53–65

```
55 Если (bEnabled == bInIsEnabled)
57   Возвращает false
60 Записывает в bEnabled значение bInIsEnabled
62 Вызывает Update(this, EDMUpdateType::Structure)
64 Возвращает true
```

<a id="sym-877120"></a>

## UDMMaterialEffectStack::GetEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 67 · function

```
UDMMaterialEffect * UDMMaterialEffectStack::GetEffect(int32 InIndex) const
```

AST · строки 67–75

```
69 Если (Effects.IsValidIndex(InIndex))
71   Возвращает Effects[InIndex]
74 Возвращает nullptr
```

<a id="sym-877121"></a>

## UDMMaterialEffectStack::BP_GetEffects

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 77 · function

```
TArray<UDMMaterialEffect * > UDMMaterialEffectStack::BP_GetEffects() const
```

AST · строки 77–88

```
79 Объявляет — TArray<UDMMaterialEffect*> EffectObjects;
80 Вызывает EffectObjects.Reserve(Effects.Num())
82 Перебор — for (const TObjectPtr<UDMMaterialEffect>& Effect : Effects)
84   Вызывает EffectObjects.Add(Effect)
87 Возвращает EffectObjects
```

<a id="sym-877122"></a>

## UDMMaterialEffectStack::GetEffects

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 90 · function

```
const TArray<TObjectPtr<UDMMaterialEffect>> & UDMMaterialEffectStack::GetEffects() const
```

Границы Ctags · строки 90–93

```
92 Возвращает Effects
```

<a id="sym-877123"></a>

## UDMMaterialEffectStack::HasEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 95 · function

```
bool UDMMaterialEffectStack::HasEffect(const UDMMaterialEffect * InEffect) const
```

AST · строки 95–114

```
97 Если (!IsValid(InEffect))
99   Возвращает false
102 Перебор — for (const TObjectPtr<UDMMaterialEffect>& EffectPtr : ReverseIterate(Effects))
104   Если (UDMMaterialEffect* Effect = EffectPtr.Get())
106     Если (Effect == InEffect)
108       Возвращает true
113 Возвращает false
```

<a id="sym-877124"></a>

## UDMMaterialEffectStack::AddEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 116 · function

```
bool UDMMaterialEffectStack::AddEffect(UDMMaterialEffect * InEffect)
```

AST · строки 116–166

```
118 Если (!IsValid(InEffect))
120   Возвращает false
123 Если (GUndo)
125   Вызывает Modify()
126   Вызывает InEffect->Modify()
129 Вызывает Effects.Remove(nullptr)
130 Объявляет — TArray<UDMMaterialEffect*> IncompatibleEffects = GetIncompatibleEffects(InEffect);
132 Если (IncompatibleEffects.Num() == 1)
134   Цикл — for (int32 ReplaceIndex = 0; ReplaceIndex < Effects.Num(); ++ReplaceIndex)
136     Если (Effects[ReplaceIndex] == IncompatibleEffects[0])
138       Вызывает SetEffect(ReplaceIndex, InEffect)
139       Возвращает true
144 Вызывает RemoveIncompatibleEffects(InEffect)
146 Если (UDMMaterialEffectStack* OldStack = InEffect->GetEffectStack())
148   Если (GUndo)
150     Вызывает OldStack->Modify()
153   Вызывает OldStack->RemoveEffect(InEffect)
156 Вызывает Effects.Add(InEffect)
158 Если (IsComponentAdded())
160   Вызывает InEffect->SetComponentState(EDMComponentLifetimeState::Added)
163 Вызывает InEffect->Update(this, EDMUpdateType::Structure)
165 Возвращает true
```

<a id="sym-877125"></a>

## UDMMaterialEffectStack::SetEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 168 · function

```
UDMMaterialEffect * UDMMaterialEffectStack::SetEffect(int32 InIndex,UDMMaterialEffect * InEffect)
```

AST · строки 168–200

```
170 Если (!Effects.IsValidIndex(InIndex) || !IsValid(InEffect))
172   Возвращает nullptr
175 Объявляет — UDMMaterialEffect* OldEffect = Effects[InIndex];
177 Если (OldEffect)
179   Если (GUndo)
181     Вызывает OldEffect->Modify()
184   Вызывает OldEffect->SetEnabled(false)
185   Вызывает OldEffect->SetComponentState(EDMComponentLifetimeState::Removed)
188 Если (GUndo)
190   Вызывает InEffect->Modify()
193 Вызывает InEffect->SetEnabled(true)
194 Вызывает InEffect->SetComponentState(EDMComponentLifetimeState::Added)
196 Записывает в Effects[InIndex] значение InEffect
197 Вызывает Effects[InIndex]->Update(this, EDMUpdateType::Structure)
199 Возвращает OldEffect
```

<a id="sym-877126"></a>

## UDMMaterialEffectStack::MoveEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 202 · function

```
bool UDMMaterialEffectStack::MoveEffect(int32 InIndex,int32 InNewIndex)
```

AST · строки 202–233

```
204 Если (!IsComponentValid())
206   Возвращает false
209 Вызывает check(Effects.IsValidIndex(InIndex))
211 Записывает в InNewIndex значение FMath::Clamp(InNewIndex, 0, Effects.Num() - 1)
213 Если (InNewIndex == InIndex)
215   Возвращает false
218 Объявляет — UDMMaterialEffect* MovedEffect = Effects[InIndex];
220 Если (GUndo)
222   Вызывает Modify()
225 Вызывает Effects.RemoveAt(InIndex, EAllowShrinking::No)
226 Вызывает Effects.Insert(MovedEffect, InNewIndex)
228 Объявляет — const int MinIndex = FMath::Min(InIndex, InNewIndex);
230 Вызывает Effects[MinIndex]->Update(this, EDMUpdateType::Structure)
232 Возвращает true
```

<a id="sym-877127"></a>

## UDMMaterialEffectStack::MoveEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 235 · function

```
bool UDMMaterialEffectStack::MoveEffect(UDMMaterialEffect * InEffect,int32 InNewIndex)
```

AST · строки 235–255

```
237 Если (!IsValid(InEffect))
239   Возвращает false
242 Объявляет — const int32 EffectIndex = Effects.IndexOfByPredicate( [InEffect](const TObjectPtr<UDMMaterialEffect>& InElement) { return InEffect == InElement; } );
249 Если (EffectIndex != INDEX_NONE)
251   Возвращает MoveEffect(EffectIndex, InNewIndex)
254 Возвращает false
```

<a id="sym-877128"></a>

## UDMMaterialEffectStack::MoveEffect::__anonca5497b30102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 244 · function

```
UDMMaterialEffectStack::MoveEffect::__anonca5497b30102(const TObjectPtr<UDMMaterialEffect>& InElement)
```

Лямбда AST · строки 244–246

```
243 Захват лямбды — [InEffect]
245 Возвращает InEffect == InElement
```

<a id="sym-877129"></a>

## UDMMaterialEffectStack::RemoveEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 257 · function

```
UDMMaterialEffect * UDMMaterialEffectStack::RemoveEffect(int32 InIndex)
```

AST · строки 257–280

```
259 Если (!Effects.IsValidIndex(InIndex))
261   Возвращает nullptr
264 Объявляет — UDMMaterialEffect* Effect = Effects[InIndex];
266 Если (GUndo)
268   Вызывает Modify()
269   Вызывает Effect->Modify()
272 Вызывает Effect->SetEnabled(false)
273 Вызывает Effect->SetComponentState(EDMComponentLifetimeState::Removed)
275 Вызывает Effects.RemoveAt(InIndex)
277 Вызывает Update(this, EDMUpdateType::Structure)
279 Возвращает Effect
```

<a id="sym-877130"></a>

## UDMMaterialEffectStack::RemoveEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 282 · function

```
bool UDMMaterialEffectStack::RemoveEffect(UDMMaterialEffect * InEffect)
```

AST · строки 282–302

```
284 Если (!IsValid(InEffect))
286   Возвращает false
289 Объявляет — const int32 EffectIndex = Effects.IndexOfByPredicate( [InEffect](const TObjectPtr<UDMMaterialEffect>& InElement) { return InEffect == InElement; } );
296 Если (EffectIndex != INDEX_NONE)
298   Возвращает !!RemoveEffect(EffectIndex)
301 Возвращает false
```

<a id="sym-877131"></a>

## UDMMaterialEffectStack::RemoveEffect::__anonca5497b30202

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 291 · function

```
UDMMaterialEffectStack::RemoveEffect::__anonca5497b30202(const TObjectPtr<UDMMaterialEffect>& InElement)
```

Лямбда AST · строки 291–293

```
290 Захват лямбды — [InEffect]
292 Возвращает InEffect == InElement
```

<a id="sym-877132"></a>

## UDMMaterialEffectStack::ApplyEffects

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 304 · function

```
bool UDMMaterialEffectStack::ApplyEffects(const TSharedRef<FDMMaterialBuildState> & InBuildState,EDMMaterialEffectTarget InEffectTarget,TArray<UMaterialExpression * > & InOutStageExpressions,int32 & InOutLastExpressionOutputChannel,int32 & InOutLastExpressionOutputIndex) const
```

AST · строки 304–322

```
307 Объявляет — bool bAppliedEffect = false;
309 Перебор — for (const TObjectPtr<UDMMaterialEffect>& EffectPtr : Effects)
311   Если (UDMMaterialEffect* Effect = EffectPtr.Get())
313     Если (IsValid(Effect) && InEffectTarget == Effect->GetEffectTarget() && Effect->IsEnabled())
315       Вызывает Effect->ApplyTo(InBuildState, InOutStageExpressions, InOutLastExpressionOutputChannel, InOutLastExpressionOutputIndex)
316       Записывает в bAppliedEffect значение true
321 Возвращает bAppliedEffect
```

<a id="sym-877133"></a>

## UDMMaterialEffectStack::CreatePreset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 324 · function

```
FDMMaterialEffectStackJson UDMMaterialEffectStack::CreatePreset()
```

AST · строки 324–339

```
326 Объявляет — FDMMaterialEffectStackJson Preset;
327 Записывает в Preset.bEnabled значение bEnabled
329 Вызывает Preset.Effects.Reserve(Effects.Num())
331 Перебор — for (const TObjectPtr<UDMMaterialEffect>& Effect : Effects)
333   Объявляет — FDMMaterialEffectJson& EffectJson = Preset.Effects.AddDefaulted_GetRef();
334   Записывает в EffectJson.Class значение Effect->GetClass()
335   Записывает в EffectJson.Data значение Effect->JsonSerialize()
338 Возвращает Preset
```

<a id="sym-877134"></a>

## UDMMaterialEffectStack::ApplyPreset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 341 · function

```
void UDMMaterialEffectStack::ApplyPreset(const FDMMaterialEffectStackJson & InPreset)
```

AST · строки 341–365

```
343 Вызывает SetEnabled(InPreset.bEnabled)
345 Перебор — for (const FDMMaterialEffectJson& EffectJson : InPreset.Effects)
347   Если (!EffectJson.Class.Get())
349     Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Invalid class when applying effect preset."), true, this)
350     Переходит к следующей итерации — continue;
353   Объявляет — UDMMaterialEffect* Effect = UDMMaterialEffect::CreateEffect(this, EffectJson.Class);
355   Если (!Effect)
357     Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Failed creating class when applying effect preset."), true, this)
358     Переходит к следующей итерации — continue;
361   Вызывает Effect->JsonDeserialize(EffectJson.Data)
363   Вызывает AddEffect(Effect)
```

<a id="sym-877135"></a>

## UDMMaterialEffectStack::GetParentComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 367 · function

```
UDMMaterialComponent * UDMMaterialEffectStack::GetParentComponent() const
```

AST · строки 367–382

```
369 Объявляет — UObject* Outer = GetOuterSafe();
371 Если (UDMMaterialSlot* Slot = Cast<UDMMaterialSlot>(Outer))
373   Возвращает Slot
376 Если (UDMMaterialLayerObject* Layer = Cast<UDMMaterialLayerObject>(Outer))
378   Возвращает Layer
381 Возвращает nullptr
```

<a id="sym-877136"></a>

## UDMMaterialEffectStack::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 384 · function

```
FString UDMMaterialEffectStack::GetComponentPathComponent() const
```

AST · строки 384–387

```
386 Возвращает UDMMaterialLayerObject::EffectStackPathToken
```

<a id="sym-877137"></a>

## UDMMaterialEffectStack::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 389 · function

```
FText UDMMaterialEffectStack::GetComponentDescription() const
```

AST · строки 389–393

```
391 Объявляет — static const FText Description = LOCTEXT("EffectStack", "Effect Stack");
392 Возвращает Description
```

<a id="sym-877138"></a>

## UDMMaterialEffectStack::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 395 · function

```
void UDMMaterialEffectStack::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

AST · строки 395–418

```
397 Если (!FDMUpdateGuard::CanUpdate())
399   Завершает вызов без значения
402 Если (!IsComponentValid())
404   Завершает вызов без значения
407 Если (HasComponentBeenRemoved())
409   Завершает вызов без значения
412 Вызывает Super::Update(InSource, InUpdateType)
414 Если (UDMMaterialComponent* Parent = GetParentComponent())
416   Вызывает Parent->Update(InSource, InUpdateType)
```

<a id="sym-877139"></a>

## UDMMaterialEffectStack::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 420 · function

```
void UDMMaterialEffectStack::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

AST · строки 420–436

```
422 Вызывает Super::PostEditorDuplicate(InMaterialModel, InParent)
424 Если (GetOuter() != InParent)
426   Вызывает Rename(nullptr, InParent, UE::DynamicMaterial::RenameFlags)
429 Перебор — for (const TObjectPtr<UDMMaterialEffect>& Effect : Effects)
431   Если (Effect)
433     Вызывает Effect->PostEditorDuplicate(InMaterialModel, this)
```

<a id="sym-877140"></a>

## UDMMaterialEffectStack::Modify

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 438 · function

```
bool UDMMaterialEffectStack::Modify(bool bInAlwaysMarkDirty)
```

AST · строки 438–451

```
440 Объявляет — const bool bSaved = Super::Modify(bInAlwaysMarkDirty);
442 Перебор — for (const TObjectPtr<UDMMaterialEffect>& Effect : Effects)
444   Если (Effect)
446     Вызывает Effect->Modify(bInAlwaysMarkDirty)
450 Возвращает bSaved
```

<a id="sym-877141"></a>

## UDMMaterialEffectStack::PostEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 453 · function

```
void UDMMaterialEffectStack::PostEditUndo()
```

AST · строки 453–473

```
455 Вызывает Super::PostEditUndo()
457 Если (!IsComponentValid())
459   Завершает вызов без значения
462 Объявляет — UDMMaterialComponent* Parent = GetParentComponent();
464 Если (!Parent)
466   Вызывает SetComponentState(EDMComponentLifetimeState::Removed)
467   Завершает вызов без значения
470 Вызывает MarkComponentDirty()
472 Вызывает Update(this, EDMUpdateType::Structure)
```

<a id="sym-877142"></a>

## UDMMaterialEffectStack::GetIncompatibleEffects

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 475 · function

```
TArray<UDMMaterialEffect * > UDMMaterialEffectStack::GetIncompatibleEffects(UDMMaterialEffect * InEffect)
```

AST · строки 475–493

```
477 Если (!InEffect)
479   Возвращает {}
482 Объявляет — TArray<UDMMaterialEffect*> IncompatibleEffects;
484 Перебор — for (const TObjectPtr<UDMMaterialEffect>& Effect : Effects)
486   Если (!Effect || !Effect->IsCompatibleWith(InEffect))
488     Вызывает IncompatibleEffects.Add(Effect)
492 Возвращает IncompatibleEffects
```

<a id="sym-877143"></a>

## UDMMaterialEffectStack::RemoveIncompatibleEffects

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 495 · function

```
TArray<UDMMaterialEffect * > UDMMaterialEffectStack::RemoveIncompatibleEffects(UDMMaterialEffect * InEffect)
```

AST · строки 495–516

```
497 Если (!InEffect)
499   Возвращает {}
502 Объявляет — TArray<UDMMaterialEffect*> IncompatibleEffects;
504 Цикл — for (int32 Index = Effects.Num() - 1; Index >= 0; --Index)
506   Объявляет — UDMMaterialEffect* Effect = Effects[Index];
508   Если (!Effect || !Effect->IsCompatibleWith(InEffect))
510     Вызывает IncompatibleEffects.Add(Effect)
511     Вызывает RemoveEffect(Index)
515 Возвращает IncompatibleEffects
```

<a id="sym-877144"></a>

## UDMMaterialEffectStack::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 518 · function

```
UDMMaterialComponent * UDMMaterialEffectStack::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

AST · строки 518–534

```
520 Если (InPathSegment.GetToken() == EffectsPathToken)
522   Объявляет — int32 EffectIndex;
524   Если (InPathSegment.GetParameter(EffectIndex))
526     Если (Effects.IsValidIndex(EffectIndex))
528       Возвращает Effects[EffectIndex]->GetComponentByPath(InPath)
533 Возвращает Super::GetSubComponentByPath(InPath, InPathSegment)
```

<a id="sym-877145"></a>

## UDMMaterialEffectStack::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 536 · function

```
void UDMMaterialEffectStack::OnComponentAdded()
```

AST · строки 536–552

```
538 Вызывает Super::OnComponentAdded()
540 Если (!IsComponentValid())
542   Завершает вызов без значения
545 Перебор — for (const TObjectPtr<UDMMaterialEffect>& Effect : Effects)
547   Если (Effect)
549     Вызывает Effect->SetComponentState(EDMComponentLifetimeState::Added)
```

<a id="sym-877146"></a>

## UDMMaterialEffectStack::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialEffectStack.cpp, строка 554 · function

```
void UDMMaterialEffectStack::OnComponentRemoved()
```

AST · строки 554–565

```
556 Вызывает Super::OnComponentRemoved()
558 Перебор — for (const TObjectPtr<UDMMaterialEffect>& Effect : Effects)
560   Если (Effect)
562     Вызывает Effect->SetComponentState(EDMComponentLifetimeState::Removed)
```

<a id="sym-877147"></a>

## FDMMaterialLayerObjectFactory::FDMMaterialLayerObjectFactory

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 35 · function

```
FDMMaterialLayerObjectFactory::FDMMaterialLayerObjectFactory()
```

AST · строки 35–38

```
36 Инициализирует — : FCustomizableTextObjectFactory(GWarn)
37 Пустое тело функции.
```

<a id="sym-877148"></a>

## FDMMaterialLayerObjectFactory::CanCreateClass

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 41 · function

```
bool FDMMaterialLayerObjectFactory::CanCreateClass(UClass * ObjectClass,bool & bOmitSubObjs) const
```

AST · строки 41–45

```
44 Возвращает ObjectClass->IsChildOf(UDMMaterialLayerObject::StaticClass())
```

<a id="sym-877149"></a>

## FDMMaterialLayerObjectFactory::ProcessConstructedObject

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 47 · function

```
void FDMMaterialLayerObjectFactory::ProcessConstructedObject(UObject * NewObject)
```

AST · строки 47–50

```
49 Вызывает CreatedLayers.Add(CastChecked<UDMMaterialLayerObject>(NewObject))
```

<a id="sym-877150"></a>

## UDMMaterialLayerObject::CreateLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 59 · function

```
UDMMaterialLayerObject * UDMMaterialLayerObject::CreateLayer(UDMMaterialSlot * InSlot,EDMMaterialPropertyType InMaterialProperty,const TArray<UDMMaterialStage * > & InStages)
```

AST · строки 59–75

```
62 Вызывает check(InSlot)
63 Вызывает check(InMaterialProperty != EDMMaterialPropertyType::None)
65 Объявляет — UDMMaterialLayerObject* NewLayer = NewObject<UDMMaterialLayerObject>(InSlot, NAME_None, RF_Transactional);
66 Записывает в NewLayer->MaterialProperty значение InMaterialProperty
67 Записывает в NewLayer->Stages значение InStages
69 Перебор — for (UDMMaterialStage* Stage : InStages)
71   Вызывает Stage->Rename(nullptr, NewLayer, UE::DynamicMaterial::RenameFlags)
74 Возвращает NewLayer
```

<a id="sym-877151"></a>

## UDMMaterialLayerObject::UDMMaterialLayerObject

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 77 · function

```
UDMMaterialLayerObject::UDMMaterialLayerObject()
```

AST · строки 77–82

```
78 Инициализирует — : bEnabled(true) , bLinkedUVs(true)
81 Записывает в EffectStack значение CreateDefaultSubobject<UDMMaterialEffectStack>("EffectStack")
```

<a id="sym-877152"></a>

## UDMMaterialLayerObject::GetSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 84 · function

```
UDMMaterialSlot * UDMMaterialLayerObject::GetSlot() const
```

AST · строки 84–87

```
86 Возвращает Cast<UDMMaterialSlot>(GetOuterSafe())
```

<a id="sym-877153"></a>

## UDMMaterialLayerObject::FindIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 89 · function

```
int32 UDMMaterialLayerObject::FindIndex() const
```

AST · строки 89–107

```
91 Если (!IsComponentValid())
93   Возвращает INDEX_NONE
96 Если (UDMMaterialSlot* Slot = GetSlot())
98   Возвращает Slot->GetLayers().IndexOfByPredicate( [this](const TObjectPtr<UDMMaterialLayerObject>& InElement) { return InElement == this; } )
106 Возвращает INDEX_NONE
```

<a id="sym-877154"></a>

## UDMMaterialLayerObject::FindIndex::__anon305a78ad0102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 100 · function

```
UDMMaterialLayerObject::FindIndex::__anon305a78ad0102(const TObjectPtr<UDMMaterialLayerObject>& InElement)
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — [this]
101 Возвращает InElement == this
```

<a id="sym-877155"></a>

## UDMMaterialLayerObject::GetStageType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 109 · function

```
EDMMaterialLayerStage UDMMaterialLayerObject::GetStageType(const UDMMaterialStage * InStage) const
```

AST · строки 109–131

```
111 Объявляет — const int32 Index = Stages.IndexOfByPredicate( [InStage](const TObjectPtr<UDMMaterialStage> InElement) { return InElement == InStage; } );
118 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
120 Выбор ветви — switch (Index)
122   Ветка BaseIndex
123     Возвращает EDMMaterialLayerStage::Base
125   Ветка MaskIndex
126     Возвращает EDMMaterialLayerStage::Mask
128   Ветка default
129     Возвращает EDMMaterialLayerStage::None
```

<a id="sym-877156"></a>

## UDMMaterialLayerObject::GetStageType::__anon305a78ad0202

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 113 · function

```
UDMMaterialLayerObject::GetStageType::__anon305a78ad0202(const TObjectPtr<UDMMaterialStage> InElement)
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — [InStage]
114 Возвращает InElement == InStage
```

<a id="sym-877157"></a>

## UDMMaterialLayerObject::SetLayerName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 133 · function

```
void UDMMaterialLayerObject::SetLayerName(const FText & InName)
```

Выполняет присваивание LayerName из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 133–136

```
135 Записывает в LayerName значение InName
```

<a id="sym-877158"></a>

## UDMMaterialLayerObject::AreAllStagesValid

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 138 · function

```
bool UDMMaterialLayerObject::AreAllStagesValid(EDMMaterialLayerStage InStageScope) const
```

AST · строки 138–149

```
140 Перебор — for (UDMMaterialStage* Stage : GetStages(InStageScope))
142   Если (!IsValid(Stage))
144     Возвращает false
148 Возвращает true
```

<a id="sym-877159"></a>

## UDMMaterialLayerObject::AreAllStagesEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 151 · function

```
bool UDMMaterialLayerObject::AreAllStagesEnabled(EDMMaterialLayerStage InStageScope) const
```

AST · строки 151–162

```
153 Перебор — for (UDMMaterialStage* Stage : GetStages(InStageScope))
155   Если (!IsValid(Stage) || !Stage->IsEnabled())
157     Возвращает false
161 Возвращает true
```

<a id="sym-877160"></a>

## UDMMaterialLayerObject::GetMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 164 · function

```
EDMMaterialPropertyType UDMMaterialLayerObject::GetMaterialProperty() const
```

AST · строки 164–167

```
166 Возвращает MaterialProperty
```

<a id="sym-877161"></a>

## UDMMaterialLayerObject::SetMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 169 · function

```
bool UDMMaterialLayerObject::SetMaterialProperty(EDMMaterialPropertyType InMaterialProperty)
```

AST · строки 169–181

```
171 Если (MaterialProperty == InMaterialProperty)
173   Возвращает false
176 Записывает в MaterialProperty значение InMaterialProperty
178 Вызывает Update(this, EDMUpdateType::Structure)
180 Возвращает true
```

<a id="sym-877162"></a>

## UDMMaterialLayerObject::IsTextureUVLinkEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 183 · function

```
bool UDMMaterialLayerObject::IsTextureUVLinkEnabled() const
```

AST · строки 183–186

```
185 Возвращает bLinkedUVs
```

<a id="sym-877163"></a>

## UDMMaterialLayerObject::SetTextureUVLinkEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 188 · function

```
bool UDMMaterialLayerObject::SetTextureUVLinkEnabled(bool bInValue)
```

AST · строки 188–200

```
190 Если (bLinkedUVs == bInValue)
192   Возвращает false
195 Записывает в bLinkedUVs значение bInValue
197 Вызывает Update(this, EDMUpdateType::Structure)
199 Возвращает true
```

<a id="sym-877164"></a>

## UDMMaterialLayerObject::ToggleTextureUVLinkEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 202 · function

```
bool UDMMaterialLayerObject::ToggleTextureUVLinkEnabled()
```

Возвращает результат SetTextureUVLinkEnabled с аргументами !bLinkedUVs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает SetTextureUVLinkEnabled(!bLinkedUVs)
```

<a id="sym-877165"></a>

## UDMMaterialLayerObject::GetPreviousLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 207 · function

```
UDMMaterialLayerObject * UDMMaterialLayerObject::GetPreviousLayer(EDMMaterialPropertyType InUsingProperty,EDMMaterialLayerStage InSearchFor) const
```

AST · строки 207–241

```
209 Если (!IsComponentValid())
211   Возвращает nullptr
214 Объявляет — UDMMaterialSlot* Slot = GetSlot();
216 Если (!Slot)
218   Возвращает nullptr
221 Объявляет — int32 Index = FindIndex();
223 Если (Index == INDEX_NONE)
225   Возвращает nullptr
228 Объявляет — const TArray<UDMMaterialLayerObject*>& Layers = Slot->GetLayers();
230 Цикл — for (Index = Index - 1; Index >= 0; --Index)
232   Если ((InUsingProperty == EDMMaterialPropertyType::Any || Layers[Index]->GetMaterialProperty() == InUsingProperty) && Layers[Index]->IsEnabled() && Layers[Index]->GetStage(InSearchFor, /* bEnabledOnly */ true))
236     Возвращает Layers[Index]
240 Возвращает nullptr
```

<a id="sym-877166"></a>

## UDMMaterialLayerObject::GetNextLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 243 · function

```
UDMMaterialLayerObject * UDMMaterialLayerObject::GetNextLayer(EDMMaterialPropertyType InUsingProperty,EDMMaterialLayerStage InSearchFor) const
```

AST · строки 243–277

```
245 Если (!IsComponentValid())
247   Возвращает nullptr
250 Объявляет — UDMMaterialSlot* Slot = GetSlot();
252 Если (!Slot)
254   Возвращает nullptr
257 Объявляет — int32 Index = FindIndex();
259 Если (Index == INDEX_NONE)
261   Возвращает nullptr
264 Объявляет — const TArray<UDMMaterialLayerObject*>& Layers = Slot->GetLayers();
266 Цикл — for (Index = Index + 1; Index < Layers.Num(); ++Index)
268   Если ((InUsingProperty == EDMMaterialPropertyType::Any || Layers[Index]->GetMaterialProperty() == InUsingProperty) && Layers[Index]->IsEnabled() && Layers[Index]->GetStage(InSearchFor, /* bEnabledOnly */ true))
272     Возвращает Layers[Index]
276 Возвращает nullptr
```

<a id="sym-877167"></a>

## UDMMaterialLayerObject::GetFirstValidStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 279 · function

```
UDMMaterialStage * UDMMaterialLayerObject::GetFirstValidStage(EDMMaterialLayerStage InStageScope) const
```

AST · строки 279–290

```
281 Перебор — for (UDMMaterialStage* Stage : GetStages(InStageScope))
283   Если (IsValid(Stage))
285     Возвращает Stage
289 Возвращает nullptr
```

<a id="sym-877168"></a>

## UDMMaterialLayerObject::GetLastValidStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 292 · function

```
UDMMaterialStage * UDMMaterialLayerObject::GetLastValidStage(EDMMaterialLayerStage InStageScope) const
```

AST · строки 292–305

```
294 Объявляет — TArray<UDMMaterialStage*> ScopedStages = GetStages(InStageScope);
296 Перебор — for (UDMMaterialStage* Stage : ReverseIterate(ScopedStages))
298   Если (IsValid(Stage))
300     Возвращает Stage
304 Возвращает nullptr
```

<a id="sym-877169"></a>

## UDMMaterialLayerObject::GetFirstEnabledStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 307 · function

```
UDMMaterialStage * UDMMaterialLayerObject::GetFirstEnabledStage(EDMMaterialLayerStage InStageScope) const
```

AST · строки 307–318

```
309 Перебор — for (UDMMaterialStage* Stage : GetStages(InStageScope))
311   Если (IsValid(Stage) && Stage->IsEnabled())
313     Возвращает Stage
317 Возвращает nullptr
```

<a id="sym-877170"></a>

## UDMMaterialLayerObject::GetLastEnabledStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 320 · function

```
UDMMaterialStage * UDMMaterialLayerObject::GetLastEnabledStage(EDMMaterialLayerStage InStageScope) const
```

AST · строки 320–333

```
322 Объявляет — TArray<UDMMaterialStage*> ScopedStages = GetStages(InStageScope);
324 Перебор — for (UDMMaterialStage* Stage : ReverseIterate(ScopedStages))
326   Если (IsValid(Stage) && Stage->IsEnabled())
328     Возвращает Stage
332 Возвращает nullptr
```

<a id="sym-877171"></a>

## UDMMaterialLayerObject::SetStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 335 · function

```
bool UDMMaterialLayerObject::SetStage(EDMMaterialLayerStage InStageType,UDMMaterialStage * InStage)
```

AST · строки 335–382

```
337 Если (!IsComponentValid())
339   Возвращает false
342 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
344 Объявляет — int32 Index = INDEX_NONE;
346 Если (EnumHasAnyFlags(InStageType, EDMMaterialLayerStage::Base))
348   Записывает в Index значение BaseIndex
350 Иначе
350   Если (EnumHasAnyFlags(InStageType, EDMMaterialLayerStage::Mask))
352     Записывает в Index значение MaskIndex
355 Если (Index == INDEX_NONE)
357   Возвращает false
360 Если (!Stages.IsValidIndex(Index))
362   Вызывает Stages.SetNum(Index + 1)
364 Иначе
364   Если (IsValid(Stages[Index]))
366     Вызывает Stages[Index]->SetComponentState(EDMComponentLifetimeState::Removed)
369 Записывает в Stages[Index] значение InStage
371 Если (IsValid(InStage))
373   Вызывает InStage->Rename(nullptr, this, UE::DynamicMaterial::RenameFlags)
375   Если (IsComponentAdded())
377     Вызывает InStage->SetComponentState(EDMComponentLifetimeState::Added)
381 Возвращает true
```

<a id="sym-877172"></a>

## UDMMaterialLayerObject::ForEachValidStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 384 · function

```
void UDMMaterialLayerObject::ForEachValidStage(EDMMaterialLayerStage InStageScope,FStageCallbackFunc InCallback) const
```

AST · строки 384–393

```
386 Перебор — for (UDMMaterialStage* Stage : GetStages(InStageScope))
388   Если (IsValid(Stage))
390     Вызывает InCallback(Stage)
```

<a id="sym-877173"></a>

## UDMMaterialLayerObject::ForEachEnabledStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 395 · function

```
void UDMMaterialLayerObject::ForEachEnabledStage(EDMMaterialLayerStage InStageScope,FStageCallbackFunc InCallback) const
```

AST · строки 395–404

```
397 Перебор — for (UDMMaterialStage* Stage : GetStages(InStageScope))
399   Если (IsValid(Stage) && Stage->IsEnabled())
401     Вызывает InCallback(Stage)
```

<a id="sym-877174"></a>

## UDMMaterialLayerObject::GetEffectStack

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 406 · function

```
UDMMaterialEffectStack * UDMMaterialLayerObject::GetEffectStack() const
```

AST · строки 406–409

```
408 Возвращает EffectStack
```

<a id="sym-877175"></a>

## UDMMaterialLayerObject::GetStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 411 · function

```
UDMMaterialStage * UDMMaterialLayerObject::GetStage(EDMMaterialLayerStage InStageType,bool bInCheckEnabled) const
```

AST · строки 411–421

```
413 Объявляет — TArray<UDMMaterialStage*> FilteredStages = GetStages(InStageType, bInCheckEnabled);
415 Если (!FilteredStages.IsEmpty())
417   Возвращает FilteredStages[0]
420 Возвращает nullptr
```

<a id="sym-877176"></a>

## UDMMaterialLayerObject::GetStages

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 423 · function

```
TArray<UDMMaterialStage * > UDMMaterialLayerObject::GetStages(EDMMaterialLayerStage InStageType,bool bInCheckEnabled) const
```

AST · строки 423–453

```
425 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
427 Объявляет — TArray<UDMMaterialStage*> FilteredStages;
428 Вызывает FilteredStages.Reserve(Stages.Num())
430 Если (EnumHasAnyFlags(InStageType, EDMMaterialLayerStage::Base))
432   Если (Stages.IsValidIndex(BaseIndex))
434     Если ((!bInCheckEnabled || Stages[BaseIndex]->IsEnabled()) && IsValid(Stages[BaseIndex]))
436       Вызывает FilteredStages.Add(Stages[BaseIndex])
441 Если (EnumHasAnyFlags(InStageType, EDMMaterialLayerStage::Mask))
443   Если (Stages.IsValidIndex(MaskIndex))
445     Если ((!bInCheckEnabled || Stages[MaskIndex]->IsEnabled()) && IsValid(Stages[MaskIndex]))
447       Вызывает FilteredStages.Add(Stages[MaskIndex])
452 Возвращает FilteredStages
```

<a id="sym-877177"></a>

## UDMMaterialLayerObject::GetAllStages

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 455 · function

```
const TArray<TObjectPtr<UDMMaterialStage>> & UDMMaterialLayerObject::GetAllStages() const
```

Границы Ctags · строки 455–458

```
457 Возвращает Stages
```

<a id="sym-877178"></a>

## UDMMaterialLayerObject::HasValidStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 460 · function

```
bool UDMMaterialLayerObject::HasValidStage(const UDMMaterialStage * InStage) const
```

AST · строки 460–463

```
462 Возвращает GetStageType(InStage) != EDMMaterialLayerStage::None
```

<a id="sym-877179"></a>

## UDMMaterialLayerObject::HasValidStageOfType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 465 · function

```
bool UDMMaterialLayerObject::HasValidStageOfType(EDMMaterialLayerStage InStageScope) const
```

AST · строки 465–468

```
467 Возвращает IsValid(GetStage(InStageScope))
```

<a id="sym-877180"></a>

## UDMMaterialLayerObject::IsEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 470 · function

```
bool UDMMaterialLayerObject::IsEnabled() const
```

AST · строки 470–473

```
472 Возвращает bEnabled
```

<a id="sym-877181"></a>

## UDMMaterialLayerObject::SetEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 475 · function

```
bool UDMMaterialLayerObject::SetEnabled(bool bInIsEnabled)
```

AST · строки 475–487

```
477 Если (bEnabled == bInIsEnabled)
479   Возвращает false
482 Записывает в bEnabled значение bInIsEnabled
484 Вызывает Update(this, EDMUpdateType::Structure)
486 Возвращает true
```

<a id="sym-877182"></a>

## UDMMaterialLayerObject::IsStageEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 489 · function

```
bool UDMMaterialLayerObject::IsStageEnabled(EDMMaterialLayerStage InStageType) const
```

AST · строки 489–497

```
491 Если (UDMMaterialStage* Stage = GetStage(InStageType))
493   Возвращает Stage->IsEnabled()
496 Возвращает false
```

<a id="sym-877183"></a>

## UDMMaterialLayerObject::CanMoveLayerAbove

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 499 · function

```
bool UDMMaterialLayerObject::CanMoveLayerAbove(UDMMaterialLayerObject * InLayer) const
```

AST · строки 499–618

```
501 Если (!IsComponentValid())
503   Возвращает false
506 Если (!InLayer || InLayer == this)
508   Возвращает false
511 Объявляет — const int32 ThisIndex = FindIndex();
514 Если (ThisIndex == 0 || ThisIndex == INDEX_NONE)
516   Возвращает false
519 Объявляет — const int32 DraggedLayerIndex = InLayer->FindIndex();
521 Если (DraggedLayerIndex == INDEX_NONE)
523   Возвращает false
526 Объявляет — const UDMMaterialSlot* const ThisSlot = GetSlot();
528 Если (!IsValid(ThisSlot))
530   Возвращает false
533 Объявляет — const UDMMaterialSlot* const DraggedLayerSlot = InLayer->GetSlot();
535 Если (!IsValid(DraggedLayerSlot))
537   Возвращает false
540 Если (ThisSlot != DraggedLayerSlot)
542   Возвращает false
545 Объявляет — UDMMaterialStage* ThisBase = GetStage(EDMMaterialLayerStage::Base);
547 Если (!ThisBase)
549   Возвращает false
552 Объявляет — UDMMaterialStage* DraggedLayerBase = InLayer->GetStage(EDMMaterialLayerStage::Base);
554 Если (!DraggedLayerBase)
556   Возвращает false
559 Объявляет — UDMMaterialLayerObject* PreviousLayer = GetPreviousLayer(EDMMaterialPropertyType::Any, EDMMaterialLayerStage::All);
560 Объявляет — UDMMaterialLayerObject* NextLayer = GetNextLayer(EDMMaterialPropertyType::Any, EDMMaterialLayerStage::All);
563 Если (!PreviousLayer && !NextLayer)
565   Возвращает true
568 Если (ThisIndex < DraggedLayerIndex)
570   Если (PreviousLayer)
572     Объявляет — const bool bIsCompatibleWithBase = DraggedLayerBase->IsCompatibleWithPreviousStage(PreviousLayer->GetStage(EDMMaterialLayerStage::Base));
573     Объявляет — const bool bIsCompatibleWithNextStage = DraggedLayerBase->IsCompatibleWithNextStage(ThisBase);
575     Если (!bIsCompatibleWithBase || !bIsCompatibleWithNextStage)
577       Возвращает false
581 Иначе
583   Если (NextLayer)
585     Объявляет — const bool bIsCompatibleWithPreviousStage = DraggedLayerBase->IsCompatibleWithPreviousStage(ThisBase);
586     Объявляет — const bool bIsCompatibleWithNextStage = DraggedLayerBase->IsCompatibleWithNextStage(NextLayer->GetStage(EDMMaterialLayerStage::Base));
588     Если (!bIsCompatibleWithPreviousStage || !bIsCompatibleWithNextStage)
590       Возвращает false
595 Записывает в PreviousLayer значение InLayer->GetPreviousLayer(EDMMaterialPropertyType::Any, EDMMaterialLayerStage::All)
596 Записывает в NextLayer значение InLayer->GetNextLayer(EDMMaterialPropertyType::Any, EDMMaterialLayerStage::All)
598 Если (PreviousLayer && NextLayer)
600   Объявляет — UDMMaterialStage* PreviousLayerBase = PreviousLayer->GetStage(EDMMaterialLayerStage::Base);
601   Объявляет — UDMMaterialStage* NextLayerBase = NextLayer->GetStage(EDMMaterialLayerStage::Base);
603   Если (PreviousLayerBase && NextLayerBase)
605     Если (!PreviousLayerBase->IsCompatibleWithNextStage(NextLayerBase))
607       Возвращает false
610     Если (!NextLayerBase->IsCompatibleWithPreviousStage(PreviousLayerBase))
612       Возвращает false
617 Возвращает true
```

<a id="sym-877184"></a>

## UDMMaterialLayerObject::CanMoveLayerBelow

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 620 · function

```
bool UDMMaterialLayerObject::CanMoveLayerBelow(UDMMaterialLayerObject * InLayer) const
```

AST · строки 620–667

```
622 Если (!IsComponentValid())
624   Возвращает false
627 Если (!InLayer || InLayer == this)
629   Возвращает false
632 Объявляет — const UDMMaterialSlot* const ThisSlot = GetSlot();
634 Если (!IsValid(ThisSlot))
636   Возвращает false
639 Объявляет — const int32 ThisIndex = FindIndex();
642 Если (ThisIndex == (ThisSlot->GetLayers().Num() - 1) || ThisIndex == INDEX_NONE)
644   Возвращает false
647 Объявляет — const int32 DraggedLayerIndex = InLayer->FindIndex();
649 Если (DraggedLayerIndex == INDEX_NONE)
651   Возвращает false
654 Объявляет — const UDMMaterialSlot* const DraggedLayerSlot = InLayer->GetSlot();
656 Если (!IsValid(DraggedLayerSlot))
658   Возвращает false
661 Если (ThisSlot != DraggedLayerSlot)
663   Возвращает false
666 Возвращает true
```

<a id="sym-877185"></a>

## UDMMaterialLayerObject::SerializeToString

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 669 · function

```
FString UDMMaterialLayerObject::SerializeToString() const
```

AST · строки 669–679

```
671 Объявляет — TSharedPtr<FJsonObject> LayerJson = MakeShared<FJsonObject>();
672 Вызывает FJsonObjectConverter::UStructToJsonObject(UDMMaterialLayerObject::StaticClass(), this, LayerJson.ToSharedRef(), 0, CPF_Deprecated | CPF_Transient | CPF_TextExportTransient)
674 Объявляет — FString SerializedString;
675 Объявляет — const TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&SerializedString);
676 Вызывает FJsonSerializer::Serialize(LayerJson.ToSharedRef(), Writer)
678 Возвращает SerializedString
```

<a id="sym-877186"></a>

## UDMMaterialLayerObject::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 681 · function

```
void UDMMaterialLayerObject::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

AST · строки 681–715

```
683 Если (!IsComponentValid() || !IsComponentAdded())
685   Завершает вызов без значения
688 Если (InBuildState->HasLayer(this) || Stages.IsEmpty())
690   Завершает вызов без значения
693 Объявляет — UDMMaterialStage* BaseStage = GetStage(EDMMaterialLayerStage::Base, /* Enabled Only */ true);
696 Если (!BaseStage)
698   Завершает вызов без значения
701 Объявляет — TArray<UMaterialExpression*> LayerExpressions;
703 Перебор — for (UDMMaterialStage* Stage : GetStages(EDMMaterialLayerStage::All, /* bEnabledOnly*/ true))
705   Вызывает Stage->GenerateExpressions(InBuildState)
706   Вызывает LayerExpressions.Append(InBuildState->GetStageExpressions(Stage))
709 Если (LayerExpressions.IsEmpty())
711   Завершает вызов без значения
714 Вызывает InBuildState->AddLayerExpressions(this, LayerExpressions)
```

<a id="sym-877187"></a>

## UDMMaterialLayerObject::ApplyEffects

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 717 · function

```
bool UDMMaterialLayerObject::ApplyEffects(const TSharedRef<FDMMaterialBuildState> & InBuildState,const UDMMaterialStage * InStage,TArray<UMaterialExpression * > & InOutStageExpressions,int32 & InOutLastExpressionOutputChannel,int32 & InOutLastExpressionOutputIndex) const
```

AST · строки 717–739

```
720 Если (InOutStageExpressions.IsEmpty())
722   Возвращает false
725 Если (!IsValid(EffectStack))
727   Возвращает false
730 Объявляет — EDMMaterialLayerStage StageType = GetStageType(InStage);
732 Если (StageType == EDMMaterialLayerStage::None)
734   Возвращает false
737 Возвращает EffectStack->ApplyEffects(InBuildState, UDMMaterialEffect::StageTypeToEffectType(StageType), InOutStageExpressions, InOutLastExpressionOutputChannel, InOutLastExpressionOutputIndex)
```

<a id="sym-877188"></a>

## UDMMaterialLayerObject::GetParentComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 741 · function

```
UDMMaterialComponent * UDMMaterialLayerObject::GetParentComponent() const
```

Возвращает результат GetSlot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 741–744

```
743 Возвращает GetSlot()
```

<a id="sym-877189"></a>

## UDMMaterialLayerObject::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 746 · function

```
FString UDMMaterialLayerObject::GetComponentPathComponent() const
```

AST · строки 746–755

```
748 Возвращает FString::Printf( TEXT("%s%c%i%c"), *UDMMaterialSlot::LayersPathToken, FDMComponentPath::ParameterOpen, FindIndex(), FDMComponentPath::ParameterClose )
```

<a id="sym-877190"></a>

## UDMMaterialLayerObject::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 757 · function

```
FText UDMMaterialLayerObject::GetComponentDescription() const
```

AST · строки 757–767

```
759 Если (LayerName.IsEmpty())
761   Объявляет — static const FText NameFormat = LOCTEXT("LayerName", "Layer {0}");
763   Возвращает FText::Format(NameFormat, FText::AsNumber(FindIndex()))
766 Возвращает LayerName
```

<a id="sym-877191"></a>

## UDMMaterialLayerObject::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 769 · function

```
void UDMMaterialLayerObject::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

AST · строки 769–807

```
771 Если (!FDMUpdateGuard::CanUpdate())
773   Завершает вызов без значения
776 Если (!IsComponentValid())
778   Завершает вызов без значения
781 Если (HasComponentBeenRemoved())
783   Завершает вызов без значения
786 Если (UDMMaterialLayerObject* NextLayer = GetNextLayer(MaterialProperty, EDMMaterialLayerStage::All))
788   Если (UDMMaterialStage* FirstStage = NextLayer->GetFirstEnabledStage(EDMMaterialLayerStage::All))
790     Вызывает FirstStage->Update(InSource, InUpdateType)
792   Иначе
792     Если (UDMMaterialEffectStack* NextEffectStack = NextLayer->GetEffectStack())
794       Вызывает NextEffectStack->Update(InSource, InUpdateType)
796     Иначе
798       Вызывает NextLayer->Update(InSource, InUpdateType)
801 Иначе
801   Если (UDMMaterialSlot* Slot = GetSlot())
803     Вызывает Slot->Update(InSource, InUpdateType)
806 Вызывает Super::Update(InSource, InUpdateType)
```

<a id="sym-877192"></a>

## UDMMaterialLayerObject::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 809 · function

```
void UDMMaterialLayerObject::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

AST · строки 809–825

```
811 Вызывает Super::PostEditorDuplicate(InMaterialModel, InParent)
813 Если (GetOuter() != InParent)
815   Вызывает Rename(nullptr, InParent, UE::DynamicMaterial::RenameFlags)
818 Перебор — for (const TObjectPtr<UDMMaterialStage>& Stage : Stages)
820   Если (Stage)
822     Вызывает Stage->PostEditorDuplicate(InMaterialModel, this)
```

<a id="sym-877193"></a>

## UDMMaterialLayerObject::Modify

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 827 · function

```
bool UDMMaterialLayerObject::Modify(bool bInAlwaysMarkDirty)
```

AST · строки 827–840

```
829 Объявляет — const bool bSaved = Super::Modify(bInAlwaysMarkDirty);
831 Перебор — for (const TObjectPtr<UDMMaterialStage>& Stage : Stages)
833   Если (Stage)
835     Вызывает Stage->Modify(bInAlwaysMarkDirty)
839 Возвращает bSaved
```

<a id="sym-877194"></a>

## UDMMaterialLayerObject::PostEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 842 · function

```
void UDMMaterialLayerObject::PostEditUndo()
```

AST · строки 842–862

```
844 Вызывает Super::PostEditUndo()
846 Если (!IsComponentValid())
848   Завершает вызов без значения
851 Объявляет — UDMMaterialSlot* Slot = GetSlot();
853 Если (!Slot)
855   Вызывает SetComponentState(EDMComponentLifetimeState::Removed)
856   Завершает вызов без значения
859 Вызывает MarkComponentDirty()
861 Вызывает Update(this, EDMUpdateType::Structure)
```

<a id="sym-877195"></a>

## UDMMaterialLayerObject::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 864 · function

```
UDMMaterialComponent * UDMMaterialLayerObject::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

AST · строки 864–895

```
866 Если (InPathSegment.GetToken() == BasePathToken)
868   Возвращает GetStage(EDMMaterialLayerStage::Base, /* bCheckEnabled */ false)
871 Если (InPathSegment.GetToken() == MaskPathToken)
873   Возвращает GetStage(EDMMaterialLayerStage::Mask, /* bCheckEnabled */ false)
876 Если (InPathSegment.GetToken() == EffectStackPathToken)
878   Возвращает EffectStack
881 Если (InPathSegment.GetToken() == StagesPathToken)
883   Объявляет — int32 StageIndex;
885   Если (InPathSegment.GetParameter(StageIndex))
887     Если (Stages.IsValidIndex(StageIndex))
889       Возвращает Stages[StageIndex]->GetComponentByPath(InPath)
894 Возвращает Super::GetSubComponentByPath(InPath, InPathSegment)
```

<a id="sym-877196"></a>

## UDMMaterialLayerObject::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 897 · function

```
void UDMMaterialLayerObject::OnComponentAdded()
```

AST · строки 897–918

```
899 Вызывает Super::OnComponentAdded()
901 Если (!IsComponentValid())
903   Завершает вызов без значения
906 Перебор — for (const TObjectPtr<UDMMaterialStage>& Stage : Stages)
908   Если (Stage)
910     Вызывает Stage->SetComponentState(EDMComponentLifetimeState::Added)
914 Если (IsValid(EffectStack))
916   Вызывает EffectStack->SetComponentState(EDMComponentLifetimeState::Added)
```

<a id="sym-877197"></a>

## UDMMaterialLayerObject::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 920 · function

```
void UDMMaterialLayerObject::OnComponentRemoved()
```

AST · строки 920–936

```
922 Вызывает Super::OnComponentRemoved()
924 Перебор — for (const TObjectPtr<UDMMaterialStage>& Stage : Stages)
926   Если (Stage)
928     Вызывает Stage->SetComponentState(EDMComponentLifetimeState::Removed)
932 Если (IsValid(EffectStack))
934   Вызывает EffectStack->SetComponentState(EDMComponentLifetimeState::Removed)
```

<a id="sym-877198"></a>

## UDMMaterialLayerObject::DeserializeFromString

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialLayer.cpp, строка 938 · function

```
UDMMaterialLayerObject * UDMMaterialLayerObject::DeserializeFromString(UDMMaterialSlot * InOuter,const FString & InSerializedString)
```

AST · строки 938–968

```
940 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = InOuter->GetMaterialModelEditorOnlyData();
942 Если (!EditorOnlyData)
944   Возвращает nullptr
947 Объявляет — UDynamicMaterialModel* MaterialModel = EditorOnlyData->GetMaterialModel();
949 Если (!MaterialModel)
951   Возвращает nullptr
954 Объявляет — TSharedPtr<FJsonObject> LayerJson;
955 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(InSerializedString);
957 Объявляет — UDMMaterialLayerObject* PastedLayer = NewObject<UDMMaterialLayerObject>(InOuter, NAME_None, RF_Transactional);
959 Если (!FJsonSerializer::Deserialize(Reader, LayerJson))
961   Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Unable to deserialise clipboard data."))
962   Возвращает nullptr
965 Вызывает FJsonObjectConverter::JsonObjectToUStruct(LayerJson.ToSharedRef(), StaticClass(), PastedLayer)
967 Возвращает PastedLayer
```

<a id="sym-877199"></a>

## UDMMaterialProperty::UDMMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 46 · function

```
UDMMaterialProperty::UDMMaterialProperty()
```

AST · строки 46–49

```
47 Инициализирует — : UDMMaterialProperty(EDMMaterialPropertyType::None, EDMValueType::VT_Float1)
48 Пустое тело функции.
```

<a id="sym-877200"></a>

## UDMMaterialProperty::UDMMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 51 · function

```
UDMMaterialProperty::UDMMaterialProperty(EDMMaterialPropertyType InMaterialProperty,EDMValueType InInputConnectorType)
```

AST · строки 51–56

```
52 Инициализирует — : MaterialProperty(InMaterialProperty) , bEnabled(true) , InputConnectorType(InInputConnectorType)
55 Пустое тело функции.
```

<a id="sym-877201"></a>

## UDMMaterialProperty::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 58 · function

```
FString UDMMaterialProperty::GetComponentPathComponent() const
```

AST · строки 58–61

```
60 Возвращает StaticEnum<EDMMaterialPropertyType>()->GetNameStringByValue(static_cast<int64>(MaterialProperty))
```

<a id="sym-877202"></a>

## UDMMaterialProperty::CreateCustomMaterialPropertyDefaultSubobject

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 63 · function

```
UDMMaterialProperty * UDMMaterialProperty::CreateCustomMaterialPropertyDefaultSubobject(UDynamicMaterialModelEditorOnlyData * InModelEditorOnlyData,EDMMaterialPropertyType InMaterialProperty,const FName & InSubObjName)
```

AST · строки 63–74

```
66 Вызывает check(InModelEditorOnlyData)
67 Вызывает check(InMaterialProperty >= EDMMaterialPropertyType::Custom1 && InMaterialProperty <= EDMMaterialPropertyType::Custom4)
69 Объявляет — UDMMaterialProperty* NewMaterialProperty = InModelEditorOnlyData->CreateDefaultSubobject<UDMMaterialProperty>(InSubObjName);
70 Записывает в NewMaterialProperty->MaterialProperty значение InMaterialProperty
71 Записывает в NewMaterialProperty->InputConnectorType значение EDMValueType::VT_None
73 Возвращает NewMaterialProperty
```

<a id="sym-877203"></a>

## UDMMaterialProperty::GetMaterialModelEditorOnlyData

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 76 · function

```
UDynamicMaterialModelEditorOnlyData * UDMMaterialProperty::GetMaterialModelEditorOnlyData() const
```

AST · строки 76–79

```
78 Возвращает Cast<UDynamicMaterialModelEditorOnlyData>(GetOuterSafe())
```

<a id="sym-877204"></a>

## UDMMaterialProperty::SetEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 81 · function

```
void UDMMaterialProperty::SetEnabled(bool bInEnabled)
```

AST · строки 81–91

```
83 Если (bEnabled == bInEnabled)
85   Завершает вызов без значения
88 Записывает в bEnabled значение bInEnabled
90 Вызывает Update(this, EDMUpdateType::Structure | EDMUpdateType::AllowParentUpdate)
```

<a id="sym-877205"></a>

## UDMMaterialProperty::GetDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 93 · function

```
FText UDMMaterialProperty::GetDescription() const
```

Возвращает результат UE::DynamicMaterialEditor::Private::GetMaterialPropertyLongDisplayName с аргументами MaterialProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает UE::DynamicMaterialEditor::Private::GetMaterialPropertyLongDisplayName(MaterialProperty)
```

<a id="sym-877206"></a>

## UDMMaterialProperty::IsMaterialPin

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 98 · function

```
bool UDMMaterialProperty::IsMaterialPin() const
```

AST · строки 98–113

```
100 Выбор ветви — switch (MaterialProperty)
102   Ветка EDMMaterialPropertyType::None
103   Ветка EDMMaterialPropertyType::Any
104   Ветка EDMMaterialPropertyType::Custom1
105   Ветка EDMMaterialPropertyType::Custom2
106   Ветка EDMMaterialPropertyType::Custom3
107   Ветка EDMMaterialPropertyType::Custom4
108     Возвращает false
110   Ветка default
111     Возвращает true
```

<a id="sym-877207"></a>

## UDMMaterialProperty::ResetInputConnectionMap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 115 · function

```
void UDMMaterialProperty::ResetInputConnectionMap()
```

AST · строки 115–150

```
117 Если (!IsComponentValid())
119   Завершает вызов без значения
122 Вызывает InputConnectionMap.Channels.Empty()
124 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = GetMaterialModelEditorOnlyData();
125 Вызывает check(ModelEditorOnlyData)
127 Объявляет — UDMMaterialSlot* Slot = ModelEditorOnlyData->GetSlotForMaterialProperty(MaterialProperty);
129 Если (!Slot || Slot->GetLayers().IsEmpty())
131   Завершает вызов без значения
134 Объявляет — const TArray<EDMValueType>& SlotOutputTypes = Slot->GetOutputConnectorTypesForMaterialProperty(MaterialProperty);
136 Цикл — for (int32 SlotOutputIdx = 0; SlotOutputIdx < SlotOutputTypes.Num(); ++SlotOutputIdx)
138   Если (UDMValueDefinitionLibrary::AreTypesCompatible(SlotOutputTypes[SlotOutputIdx], InputConnectorType))
140     Вызывает InputConnectionMap.Channels.Add({ FDMMaterialStageConnectorChannel::PREVIOUS_STAGE, MaterialProperty, SlotOutputIdx, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL })
147     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-877208"></a>

## UDMMaterialProperty::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 152 · function

```
UMaterialExpression * UDMMaterialProperty::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 152–155

```
154 Возвращает nullptr
```

<a id="sym-877209"></a>

## UDMMaterialProperty::GetTextureSamplerType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 157 · function

```
TEnumAsByte<EMaterialSamplerType> UDMMaterialProperty::GetTextureSamplerType() const
```

AST · строки 157–160

```
159 Возвращает EMaterialSamplerType::SAMPLERTYPE_LinearColor
```

<a id="sym-877210"></a>

## UDMMaterialProperty::OnSlotAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 162 · function

```
void UDMMaterialProperty::OnSlotAdded(UDMMaterialSlot * InSlot)
```

AST · строки 162–170

```
164 Если (!IsValid(InSlot))
166   Завершает вызов без значения
169 Вызывает InSlot->AddDefaultLayer(MaterialProperty)
```

<a id="sym-877211"></a>

## UDMMaterialProperty::AddDefaultBaseStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 172 · function

```
void UDMMaterialProperty::AddDefaultBaseStage(UDMMaterialLayerObject * InLayer)
```

AST · строки 172–220

```
174 Если (!IsValid(InLayer))
176   Завершает вызов без значения
179 Если (InLayer->GetMaterialProperty() == EDMMaterialPropertyType::None)
181   Вызывает InLayer->SetMaterialProperty(MaterialProperty)
184 Объявляет — UDMMaterialStage* DefaultStage = UDMMaterialStageBlend::CreateStage(UDMMaterialStageBlendNormal::StaticClass());
185 Вызывает check(DefaultStage)
187 Вызывает InLayer->SetStage(EDMMaterialLayerStage::Base, DefaultStage)
189 Объявляет — const FDMDefaultMaterialPropertySlotValue& DefaultValue = UDynamicMaterialEditorSettings::Get()->GetDefaultSlotValue(MaterialProperty);
191 Выбор ветви — switch (DefaultValue.DefaultType)
193   Ветка EDMDefaultMaterialPropertySlotValueType::Texture
195     Объявляет — UDMMaterialStageInputExpression* BaseInputExpression = UDMMaterialStageInputExpression::ChangeStageInput_Expression( DefaultStage, UDMMaterialStageExpressionTextureSample::StaticClass(), UDMMaterialStageBlendNormal::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL );
204     Выходит из ближайшего цикла или switch — break;
207   Ветка EDMDefaultMaterialPropertySlotValueType::Color
209     Объявляет — UDMMaterialStageInputValue* InputValue = UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( DefaultStage, UDMMaterialStageBlendNormal::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, EDMValueType::VT_Float3_RGB, 0 );
217     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-877212"></a>

## UDMMaterialProperty::AddDefaultMaskStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 222 · function

```
void UDMMaterialProperty::AddDefaultMaskStage(UDMMaterialLayerObject * InLayer)
```

AST · строки 222–233

```
224 Если (!IsValid(InLayer))
226   Завершает вызов без значения
229 Объявляет — UDMMaterialStage* MaskStage = UDMMaterialStageThroughputLayerBlend::CreateStage();
230 Вызывает check(MaskStage)
232 Вызывает InLayer->SetStage(EDMMaterialLayerStage::Mask, MaskStage)
```

<a id="sym-877213"></a>

## UDMMaterialProperty::AddComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 235 · function

```
UDMMaterialComponent * UDMMaterialProperty::AddComponent(FName InName,UDMMaterialComponent * InComponent)
```

AST · строки 235–274

```
237 Если (!IsValid(InComponent))
239   Записывает в InComponent значение nullptr
242 Объявляет — const TObjectPtr<UDMMaterialComponent>* CurrentComponentPtr = Components.Find(InName);
244 Если (CurrentComponentPtr && IsValid(*CurrentComponentPtr))
246   Если ((*CurrentComponentPtr) == InComponent)
248     Возвращает nullptr
251   Вызывает (*CurrentComponentPtr)->SetComponentState(EDMComponentLifetimeState::Removed)
253 Иначе
253   Если (!InComponent)
255     Возвращает nullptr
258 Если (InComponent)
260   Записывает в Components.FindOrAdd(InName) значение InComponent
261   Вызывает InComponent->SetComponentState(EDMComponentLifetimeState::Added)
263 Иначе
263   Если (CurrentComponentPtr)
265     Вызывает Components.Remove(InName)
268 Если (CurrentComponentPtr)
270   Возвращает *CurrentComponentPtr
273 Возвращает nullptr
```

<a id="sym-877214"></a>

## UDMMaterialProperty::HasComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 276 · function

```
bool UDMMaterialProperty::HasComponent(FName InName) const
```

Возвращает результат Components.Contains с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–279

```
278 Возвращает Components.Contains(InName)
```

<a id="sym-877215"></a>

## UDMMaterialProperty::GetComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 281 · function

```
UDMMaterialComponent * UDMMaterialProperty::GetComponent(FName InName) const
```

AST · строки 281–289

```
283 Если (const TObjectPtr<UDMMaterialComponent>* CurrentComponentPtr = Components.Find(InName))
285   Возвращает *CurrentComponentPtr
288 Возвращает nullptr
```

<a id="sym-877216"></a>

## UDMMaterialProperty::RemoveComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 291 · function

```
UDMMaterialComponent * UDMMaterialProperty::RemoveComponent(FName InName)
```

AST · строки 291–300

```
293 Если (const TObjectPtr<UDMMaterialComponent>* CurrentComponentPtr = Components.Find(InName))
295   Вызывает Components.Remove(InName)
296   Возвращает *CurrentComponentPtr
299 Возвращает nullptr
```

<a id="sym-877217"></a>

## UDMMaterialProperty::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 302 · function

```
void UDMMaterialProperty::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

AST · строки 302–355

```
304 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = GetMaterialModelEditorOnlyData();
306 Если (!EditorOnlyData || !IsValidForModel(*EditorOnlyData))
308   Завершает вызов без значения
312 Объявляет — FExpressionInput* MaterialPropertyPtr = InBuildState->GetMaterialProperty(MaterialProperty);
314 Если (!MaterialPropertyPtr)
316   Завершает вызов без значения
319 Записывает в MaterialPropertyPtr->Expression значение nullptr
320 Записывает в MaterialPropertyPtr->OutputIndex значение 0
322 Объявляет — UDMMaterialSlot* Slot = EditorOnlyData->GetSlotForMaterialProperty(MaterialProperty);
324 Если (!Slot || Slot->GetLayers().IsEmpty())
326   Завершает вызов без значения
329 Вызывает InBuildState->SetCurrentMaterialProperty(this)
331 Вызывает Slot->GenerateExpressions(InBuildState)
333 Если (InBuildState->GetSlotExpressions(Slot).IsEmpty())
335   Завершает вызов без значения
338 Объявляет — UMaterialExpression* LastPropertyExpression = InBuildState->GetLastSlotPropertyExpression(Slot, MaterialProperty);
340 Если (!LastPropertyExpression)
342   Завершает вызов без значения
345 Записывает в MaterialPropertyPtr->Expression значение LastPropertyExpression
347 Если (InputConnectionMap.Channels.IsEmpty() == false)
349   Записывает в MaterialPropertyPtr->OutputIndex значение InputConnectionMap.Channels[0].OutputIndex
351 Иначе
353   Записывает в MaterialPropertyPtr->OutputIndex значение 0
```

<a id="sym-877218"></a>

## UDMMaterialProperty::GenerateOpacityExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 357 · function

```
void UDMMaterialProperty::GenerateOpacityExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState,UDMMaterialSlot * InFromSlot,EDMMaterialPropertyType InFromProperty,UMaterialExpression * & OutExpression,int32 & OutOutputIndex,int32 & OutOutputChannel)
```

AST · строки 357–480

```
360 Объявляет — const TArray<TObjectPtr<UDMMaterialLayerObject>>& SlotLayers = InFromSlot->GetLayers();
361 Записывает в OutExpression значение nullptr
363 Перебор — for (const TObjectPtr<UDMMaterialLayerObject>& Layer : SlotLayers)
365   Если (!IsValid(Layer))
367     Переходит к следующей итерации — continue;
372   Если (Layer->GetMaterialProperty() != InFromProperty || !Layer->IsEnabled() || !Layer->IsStageEnabled(EDMMaterialLayerStage::Base))
374     Переходит к следующей итерации — continue;
377   Объявляет — UDMMaterialStage* BaseStage = Layer->GetStage(EDMMaterialLayerStage::Base);
378   Объявляет — UDMMaterialStage* MaskStage = Layer->GetStage(EDMMaterialLayerStage::Mask);
380   Если (!MaskStage->IsEnabled())
382     Переходит к следующей итерации — continue;
385   Вызывает MaskStage->GenerateExpressions(InBuildState)
386   Объявляет — UDMMaterialStageThroughputLayerBlend* LayerBlend = Cast<UDMMaterialStageThroughputLayerBlend>(MaskStage->GetSource());
388   Если (!LayerBlend)
390     Переходит к следующей итерации — continue;
393   Объявляет — UMaterialExpression* MaskOutputExpression;
394   Объявляет — int32 MaskOutputIndex;
395   Объявляет — int32 MaskOutputChannel;
396   Вызывает LayerBlend->GetMaskOutput(InBuildState, MaskOutputExpression, MaskOutputIndex, MaskOutputChannel)
398   Если (!MaskOutputExpression)
400     Переходит к следующей итерации — continue;
403   Если (LayerBlend->UsePremultiplyAlpha())
405     Если (UDMMaterialStageSource* Source = BaseStage->GetSource())
407       Объявляет — UMaterialExpression* LayerAlphaOutputExpression;
408       Объявляет — int32 LayerAlphaOutputIndex;
409       Объявляет — int32 LayerAlphaOutputChannel;
411       Вызывает Source->GetMaskAlphaBlendNode(InBuildState, LayerAlphaOutputExpression, LayerAlphaOutputIndex, LayerAlphaOutputChannel)
413       Если (LayerAlphaOutputExpression)
415         Объявляет — UMaterialExpressionMultiply* AlphaMultiply = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionMultiply>(UE_DM_NodeComment_Default);
417         Записывает в AlphaMultiply->A.Expression значение MaskOutputExpression
418         Записывает в AlphaMultiply->A.OutputIndex значение MaskOutputIndex
419         Записывает в AlphaMultiply->A.Mask значение 0
421         Если (MaskOutputChannel != FDMMaterialStageConnectorChannel::WHOLE_CHANNEL)
423           Записывает в AlphaMultiply->A.Mask значение 1
424           Записывает в AlphaMultiply->A.MaskR значение !!(MaskOutputChannel & FDMMaterialStageConnectorChannel::FIRST_CHANNEL)
425           Записывает в AlphaMultiply->A.MaskG значение !!(MaskOutputChannel & FDMMaterialStageConnectorChannel::SECOND_CHANNEL)
426           Записывает в AlphaMultiply->A.MaskB значение !!(MaskOutputChannel & FDMMaterialStageConnectorChannel::THIRD_CHANNEL)
427           Записывает в AlphaMultiply->A.MaskA значение !!(MaskOutputChannel & FDMMaterialStageConnectorChannel::FOURTH_CHANNEL)
430         Записывает в AlphaMultiply->B.Expression значение LayerAlphaOutputExpression
431         Записывает в AlphaMultiply->B.OutputIndex значение LayerAlphaOutputIndex
432         Записывает в AlphaMultiply->B.Mask значение 0
434         Если (LayerAlphaOutputChannel != FDMMaterialStageConnectorChannel::WHOLE_CHANNEL)
436           Записывает в AlphaMultiply->B.Mask значение 1
437           Записывает в AlphaMultiply->B.MaskR значение !!(LayerAlphaOutputChannel & FDMMaterialStageConnectorChannel::FIRST_CHANNEL)
438           Записывает в AlphaMultiply->B.MaskG значение !!(LayerAlphaOutputChannel & FDMMaterialStageConnectorChannel::SECOND_CHANNEL)
439           Записывает в AlphaMultiply->B.MaskB значение !!(LayerAlphaOutputChannel & FDMMaterialStageConnectorChannel::THIRD_CHANNEL)
440           Записывает в AlphaMultiply->B.MaskA значение !!(LayerAlphaOutputChannel & FDMMaterialStageConnectorChannel::FOURTH_CHANNEL)
443         Записывает в MaskOutputExpression значение AlphaMultiply
444         Записывает в MaskOutputIndex значение 0
445         Записывает в MaskOutputChannel значение FDMMaterialStageConnectorChannel::WHOLE_CHANNEL
450   Если (OutExpression == nullptr)
452     Записывает в OutExpression значение MaskOutputExpression
455     Записывает в OutOutputIndex значение MaskOutputIndex
456     Записывает в OutOutputChannel значение MaskOutputChannel
457     Переходит к следующей итерации — continue;
460   Объявляет — TArray<UMaterialExpression*> BaseExpressions;
461   Объявляет — int32 BlendedOutputIndex;
462   Объявляет — int32 BlendedOutputChannel;
464   Если (UDMMaterialStageBlend* BaseBlend = Cast<UDMMaterialStageBlend>(BaseStage->GetSource()))
466     Вызывает BaseBlend->BlendOpacityLayer(InBuildState, OutExpression, OutOutputIndex, OutOutputChannel, MaskOutputExpression, MaskOutputIndex, MaskOutputChannel, BaseExpressions, BlendedOutputIndex, BlendedOutputChannel)
469   Иначе
471     Вызывает UDMMaterialStageBlend::CreateBlendOpacityLayer<UMaterialExpressionMax>(InBuildState, OutExpression, OutOutputIndex, OutOutputChannel, MaskOutputExpression, MaskOutputIndex, MaskOutputChannel, BaseExpressions, BlendedOutputIndex, BlendedOutputChannel)
476   Записывает в OutExpression значение BaseExpressions.Last()
477   Записывает в OutOutputIndex значение BlendedOutputIndex
478   Записывает в OutOutputChannel значение BlendedOutputChannel
```

<a id="sym-877219"></a>

## UDMMaterialProperty::AddAlphaMultiplier

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 482 · function

```
void UDMMaterialProperty::AddAlphaMultiplier(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

AST · строки 482–521

```
484 Объявляет — UDMMaterialValueFloat1* AlphaValue = GetTypedComponent<UDMMaterialValueFloat1>(UDynamicMaterialModelEditorOnlyData::AlphaValueName);
486 Если (!AlphaValue)
488   Завершает вызов без значения
491 Объявляет — FExpressionInput* PropertyInputExpression = InBuildState->GetMaterialProperty(MaterialProperty);
493 Если (!PropertyInputExpression || !PropertyInputExpression->Expression)
495   Завершает вызов без значения
498 Вызывает AlphaValue->GenerateExpression(InBuildState)
500 Объявляет — UMaterialExpression* GlobalOpacityExpression = InBuildState->GetLastValueExpression(AlphaValue);
502 Если (!GlobalOpacityExpression)
504   Завершает вызов без значения
507 Объявляет — UMaterialExpressionMultiply* OpacityMultiply = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionMultiply>(UE_DM_NodeComment_Default);
508 Записывает в OpacityMultiply->A.Expression значение PropertyInputExpression->Expression
509 Записывает в OpacityMultiply->A.Mask значение PropertyInputExpression->Mask
510 Записывает в OpacityMultiply->A.MaskR значение PropertyInputExpression->MaskR
511 Записывает в OpacityMultiply->A.MaskG значение PropertyInputExpression->MaskG
512 Записывает в OpacityMultiply->A.MaskB значение PropertyInputExpression->MaskB
513 Записывает в OpacityMultiply->A.MaskA значение PropertyInputExpression->MaskA
514 Записывает в OpacityMultiply->A.OutputIndex значение PropertyInputExpression->OutputIndex
516 Записывает в OpacityMultiply->B.Expression значение GlobalOpacityExpression
517 Вызывает OpacityMultiply->B.SetMask(1, 1, 0, 0, 0)
518 Записывает в OpacityMultiply->B.OutputIndex значение 0
520 Записывает в PropertyInputExpression->Expression значение OpacityMultiply
```

<a id="sym-877220"></a>

## UDMMaterialProperty::AddOutputProcessor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 523 · function

```
void UDMMaterialProperty::AddOutputProcessor(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

AST · строки 523–560

```
525 Если (!OutputProcessor)
527   Завершает вызов без значения
530 Объявляет — FExpressionInput* MaterialPropertyPtr = InBuildState->GetMaterialProperty(MaterialProperty);
532 Если (!MaterialPropertyPtr)
534   Завершает вызов без значения
537 Объявляет — UMaterialExpression* LastPropertyExpression = MaterialPropertyPtr->Expression;
539 Если (!LastPropertyExpression)
541   Завершает вызов без значения
544 Объявляет — UMaterialExpressionMaterialFunctionCall* MaterialFunctionCall = FDMMaterialFunctionLibrary::Get().MakeExpression( InBuildState->GetDynamicMaterial(), OutputProcessor, UE_DM_NodeComment_Default );
550 Объявляет — FExpressionInput* FirstInput = MaterialFunctionCall->GetInput(0);
551 Если (!FirstInput)
553   Завершает вызов без значения
556 Вызывает LastPropertyExpression->ConnectExpression(FirstInput, MaterialPropertyPtr->OutputIndex)
557 Вызывает MaterialFunctionCall->ConnectExpression(MaterialPropertyPtr, 0)
559 Записывает в MaterialPropertyPtr->OutputIndex значение 0
```

<a id="sym-877221"></a>

## UDMMaterialProperty::GeneratePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 562 · function

```
void UDMMaterialProperty::GeneratePreviewMaterial(UMaterial * InPreviewMaterial)
```

AST · строки 562–670

```
564 Если (!IsComponentValid())
566   Завершает вызов без значения
569 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = GetMaterialModelEditorOnlyData();
571 Если (!EditorOnlyData)
573   Завершает вызов без значения
576 Записывает в InPreviewMaterial->BlendMode значение EBlendMode::BLEND_Translucent
578 Объявляет — TSharedRef<FDMMaterialBuildState> BuildState = EditorOnlyData->CreateBuildState(InPreviewMaterial);
579 Вызывает BuildState->SetPreviewObject(this)
581 Вызывает UE_LOGF(LogDynamicMaterialEditor, Display, "Building Material Designer Property Preview (%ls)...", *GetName())
583 Вызывает UE::DynamicMaterial::ForEachMaterialPropertyType( [this, &BuildState](EDMMaterialPropertyType InType) { if (FExpressionInput* Input = BuildState->GetMaterialProperty(InType)) { Input->Expression = nullptr; } return EDMIterationResult::Continue; })
595 Если (!IsEnabled() || !EditorOnlyData->GetSlotForMaterialProperty(MaterialProperty))
597   Завершает вызов без значения
600 Вызывает GenerateExpressions(BuildState)
602 Вызывает AddAlphaMultiplier(BuildState)
605 Если (MaterialProperty != EDMMaterialPropertyType::EmissiveColor)
607   Если (FExpressionInput* EmissiveExpressionInput = BuildState->GetMaterialProperty(EDMMaterialPropertyType::EmissiveColor))
609     Объявляет — FExpressionInput* MyFirstExpressionInput = nullptr;
611     Вызывает UE::DynamicMaterial::ForEachMaterialPropertyType( [this, &BuildState, &MyFirstExpressionInput](EDMMaterialPropertyType InType) { using namespace UE::DynamicMaterialEditor::Private; MyFirstExpressionInput = BuildState->GetMaterialProperty(InType); if (!MyFirstExpressionInput || MyFirstExpressionInput->Expression == nullptr) { MyFirstExpressionInput = nullptr; return EDMIterationResult::Continue; } return EDMIterationResult::Break; })
627     Если (MyFirstExpressionInput)
630       Записывает в EmissiveExpressionInput->Expression значение MyFirstExpressionInput->Expression
631       Записывает в EmissiveExpressionInput->Mask значение MyFirstExpressionInput->Mask
632       Записывает в EmissiveExpressionInput->MaskR значение MyFirstExpressionInput->MaskR
633       Записывает в EmissiveExpressionInput->MaskG значение MyFirstExpressionInput->MaskG
634       Записывает в EmissiveExpressionInput->MaskB значение MyFirstExpressionInput->MaskB
635       Записывает в EmissiveExpressionInput->MaskA значение MyFirstExpressionInput->MaskA
636       Записывает в EmissiveExpressionInput->OutputIndex значение MyFirstExpressionInput->OutputIndex
638       Записывает в MyFirstExpressionInput->Expression значение nullptr
644 Объявляет — FExpressionInput* OpacityExpression = BuildState->GetMaterialProperty(EDMMaterialPropertyType::Opacity);
646 Если (OpacityExpression && !OpacityExpression->Expression)
648   Объявляет — UDMMaterialSlot* MySlot = EditorOnlyData->GetSlotForMaterialProperty(MaterialProperty);
649   Объявляет — UMaterialExpression* OpacityOutputNode;
650   Объявляет — int32 OutputIndex;
651   Объявляет — int32 OutputChannel;
652   Вызывает GenerateOpacityExpressions(BuildState, MySlot, MaterialProperty, OpacityOutputNode, OutputIndex, OutputChannel)
654   Если (OpacityOutputNode)
656     Записывает в OpacityExpression->Expression значение OpacityOutputNode
657     Записывает в OpacityExpression->OutputIndex значение 0
658     Записывает в OpacityExpression->Mask значение 0
660     Если (OutputChannel != FDMMaterialStageConnectorChannel::WHOLE_CHANNEL)
662       Записывает в OpacityExpression->Mask значение 1
663       Записывает в OpacityExpression->MaskR значение !!(OutputChannel & FDMMaterialStageConnectorChannel::FIRST_CHANNEL)
664       Записывает в OpacityExpression->MaskG значение !!(OutputChannel & FDMMaterialStageConnectorChannel::SECOND_CHANNEL)
665       Записывает в OpacityExpression->MaskB значение !!(OutputChannel & FDMMaterialStageConnectorChannel::THIRD_CHANNEL)
666       Записывает в OpacityExpression->MaskA значение !!(OutputChannel & FDMMaterialStageConnectorChannel::FOURTH_CHANNEL)
```

<a id="sym-877222"></a>

## UDMMaterialProperty::GeneratePreviewMaterial::__anondf736a350102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 585 · function

```
UDMMaterialProperty::GeneratePreviewMaterial::__anondf736a350102(EDMMaterialPropertyType InType)
```

Лямбда AST · строки 585–592

```
584 Захват лямбды — [this, &BuildState]
586 Если (FExpressionInput* Input = BuildState->GetMaterialProperty(InType))
588   Записывает в Input->Expression значение nullptr
591 Возвращает EDMIterationResult::Continue
```

<a id="sym-877223"></a>

## UDMMaterialProperty::GeneratePreviewMaterial::__anondf736a350202

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 613 · function

```
UDMMaterialProperty::GeneratePreviewMaterial::__anondf736a350202(EDMMaterialPropertyType InType)
```

Лямбда AST · строки 613–625

```
612 Захват лямбды — [this, &BuildState, &MyFirstExpressionInput]
614 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
616 Записывает в MyFirstExpressionInput значение BuildState->GetMaterialProperty(InType)
618 Если (!MyFirstExpressionInput || MyFirstExpressionInput->Expression == nullptr)
620   Записывает в MyFirstExpressionInput значение nullptr
621   Возвращает EDMIterationResult::Continue
624 Возвращает EDMIterationResult::Break
```

<a id="sym-877224"></a>

## UDMMaterialProperty::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 672 · function

```
void UDMMaterialProperty::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

AST · строки 672–698

```
674 Если (!FDMUpdateGuard::CanUpdate())
676   Завершает вызов без значения
679 Если (!IsComponentValid())
681   Завершает вызов без значения
684 Если (HasComponentBeenRemoved())
686   Завершает вызов без значения
689 Вызывает Super::Update(InSource, InUpdateType)
691 Если (EnumHasAnyFlags(InUpdateType, EDMUpdateType::Structure))
693   Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = GetMaterialModelEditorOnlyData();
694   Вызывает check(ModelEditorOnlyData)
696   Вызывает ModelEditorOnlyData->OnPropertyUpdate(this)
```

<a id="sym-877225"></a>

## UDMMaterialProperty::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 700 · function

```
void UDMMaterialProperty::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

AST · строки 700–710

```
702 Вызывает Super::PostEditorDuplicate(InMaterialModel, InParent)
704 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(InMaterialModel);
706 Если (ModelEditorOnlyData && GetOuter() != ModelEditorOnlyData)
708   Вызывает Rename(nullptr, ModelEditorOnlyData, UE::DynamicMaterial::RenameFlags)
```

<a id="sym-877226"></a>

## UDMMaterialProperty::PreEditChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 712 · function

```
void UDMMaterialProperty::PreEditChange(FProperty * InPropertyAboutToChange)
```

AST · строки 712–722

```
714 Вызывает Super::PreEditChange(InPropertyAboutToChange)
716 Объявляет — static const FName OutputProcessorName = GET_MEMBER_NAME_CHECKED(UDMMaterialProperty, OutputProcessor);
718 Если (InPropertyAboutToChange->GetFName() == OutputProcessorName)
720   Записывает в OutputProcessor_PreUpdate значение OutputProcessor
```

<a id="sym-877227"></a>

## UDMMaterialProperty::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 724 · function

```
void UDMMaterialProperty::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 724–734

```
726 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
728 Объявляет — static const FName OutputProcessorName = GET_MEMBER_NAME_CHECKED(UDMMaterialProperty, OutputProcessor);
730 Если (InPropertyChangedEvent.Property && InPropertyChangedEvent.Property->GetFName() == OutputProcessorName)
732   Вызывает OnOutputProcessorUpdated()
```

<a id="sym-877228"></a>

## UDMMaterialProperty::LoadDeprecatedModelData

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 736 · function

```
void UDMMaterialProperty::LoadDeprecatedModelData(UDMMaterialProperty * InOldProperty)
```

AST · строки 736–740

```
738 Записывает в InputConnectionMap значение InOldProperty->InputConnectionMap
739 Записывает в OutputProcessor значение InOldProperty->OutputProcessor
```

<a id="sym-877229"></a>

## UDMMaterialProperty::SetOutputProcessor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 742 · function

```
void UDMMaterialProperty::SetOutputProcessor(UMaterialFunctionInterface * InFunction)
```

AST · строки 742–753

```
744 Если (OutputProcessor == InFunction)
746   Завершает вызов без значения
749 Записывает в OutputProcessor_PreUpdate значение OutputProcessor
750 Записывает в OutputProcessor значение InFunction
752 Вызывает OnOutputProcessorUpdated()
```

<a id="sym-877230"></a>

## UDMMaterialProperty::IsValidForModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 755 · function

```
bool UDMMaterialProperty::IsValidForModel(const UDynamicMaterialModelEditorOnlyData & InEditorOnlyData) const
```

AST · строки 755–763

```
757 Если (UMaterial* GeneratedMaterial = InEditorOnlyData.GetGeneratedMaterial())
759   Возвращает GeneratedMaterial->IsPropertyActiveInEditor(FDMUtils::MaterialPropertyTypeToMaterialProperty(MaterialProperty))
762 Возвращает false
```

<a id="sym-877231"></a>

## UDMMaterialProperty::OnOutputProcessorUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 765 · function

```
void UDMMaterialProperty::OnOutputProcessorUpdated()
```

AST · строки 765–816

```
767 Если (!OutputProcessor)
769   Если (OutputProcessor_PreUpdate)
771     Вызывает Update(this, EDMUpdateType::Structure)
774   Записывает в OutputProcessor значение nullptr
775   Записывает в OutputProcessor_PreUpdate значение nullptr
776   Завершает вызов без значения
779 Объявляет — using namespace UE::DynamicMaterialEditor;
781 Объявляет — bool bValid = true;
783 Тело цикла — do
785   Объявляет — TArray<FFunctionExpressionInput> Inputs;
786   Объявляет — TArray<FFunctionExpressionOutput> Outputs;
788   Вызывает OutputProcessor->GetInputsAndOutputs(Inputs, Outputs)
790   Если (Inputs.IsEmpty() || Outputs.IsEmpty())
792     Записывает в bValid значение false
793     Выходит из ближайшего цикла или switch — break;
783 Условие продолжения — (false)
798 Если (!bValid)
800   Если (IsValid(OutputProcessor_PreUpdate))
803     Записывает в OutputProcessor значение OutputProcessor_PreUpdate
804     Записывает в OutputProcessor_PreUpdate значение nullptr
805     Завершает вызов без значения
807   Иначе
810     Записывает в OutputProcessor значение nullptr
811     Записывает в OutputProcessor_PreUpdate значение nullptr
815 Вызывает Update(this, EDMUpdateType::Structure)
```

<a id="sym-877232"></a>

## UDMMaterialProperty::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 818 · function

```
UDMMaterialComponent * UDMMaterialProperty::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

AST · строки 818–836

```
820 Если (InPathSegment.GetToken() == ComponentsPathToken)
822   Объявляет — FString ComponentString;
824   Если (InPathSegment.GetParameter(ComponentString))
826     Объявляет — const FName ComponentName = *ComponentString;
828     Если (const TObjectPtr<UDMMaterialComponent>* CurrentComponentPtr = Components.Find(ComponentName))
830       Возвращает *CurrentComponentPtr
835 Возвращает Super::GetSubComponentByPath(InPath, InPathSegment)
```

<a id="sym-877233"></a>

## UDMMaterialProperty::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 838 · function

```
void UDMMaterialProperty::OnComponentAdded()
```

AST · строки 838–849

```
840 Вызывает Super::OnComponentAdded()
842 Перебор — for (const TPair<FName, TObjectPtr<UDMMaterialComponent>>& Pair : Components)
844   Если (IsValid(Pair.Value))
846     Вызывает Pair.Value->SetComponentState(EDMComponentLifetimeState::Added)
```

<a id="sym-877234"></a>

## UDMMaterialProperty::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 851 · function

```
void UDMMaterialProperty::OnComponentRemoved()
```

AST · строки 851–862

```
853 Вызывает Super::OnComponentRemoved()
855 Перебор — for (const TPair<FName, TObjectPtr<UDMMaterialComponent>>& Pair : Components)
857   Если (IsValid(Pair.Value))
859     Вызывает Pair.Value->SetComponentState(EDMComponentLifetimeState::Removed)
```

<a id="sym-877235"></a>

## UDMMaterialProperty::CreateConstant

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 864 · function

```
UMaterialExpression * UDMMaterialProperty::CreateConstant(const TSharedRef<FDMMaterialBuildState> & InBuildState,float InDefaultValue)
```

AST · строки 864–873

```
867 Объявляет — UMaterialExpressionConstant* Constant = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionConstant>(UE_DM_NodeComment_Default);
868 Записывает в Constant->R значение InDefaultValue
870 Вызывает InBuildState->AddOtherExpressions({Constant})
872 Возвращает Constant
```

<a id="sym-877236"></a>

## UDMMaterialProperty::CreateConstant

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 875 · function

```
UMaterialExpression * UDMMaterialProperty::CreateConstant(const TSharedRef<FDMMaterialBuildState> & InBuildState,const FVector2d & InDefaultValue)
```

AST · строки 875–885

```
878 Объявляет — UMaterialExpressionConstant2Vector* Constant = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionConstant2Vector>(UE_DM_NodeComment_Default);
879 Записывает в Constant->R значение InDefaultValue.X
880 Записывает в Constant->G значение InDefaultValue.Y
882 Вызывает InBuildState->AddOtherExpressions({Constant})
884 Возвращает Constant
```

<a id="sym-877237"></a>

## UDMMaterialProperty::CreateConstant

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 887 · function

```
UMaterialExpression * UDMMaterialProperty::CreateConstant(const TSharedRef<FDMMaterialBuildState> & InBuildState,const FVector3d & InDefaultValue)
```

AST · строки 887–899

```
890 Объявляет — UMaterialExpressionConstant3Vector* Constant = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionConstant3Vector>(UE_DM_NodeComment_Default);
891 Записывает в Constant->Constant.R значение InDefaultValue.X
892 Записывает в Constant->Constant.G значение InDefaultValue.Y
893 Записывает в Constant->Constant.B значение InDefaultValue.Z
894 Записывает в Constant->Constant.A значение 0.f
896 Вызывает InBuildState->AddOtherExpressions({Constant})
898 Возвращает Constant
```

<a id="sym-877238"></a>

## UDMMaterialProperty::CreateConstant

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialProperty.cpp, строка 901 · function

```
UMaterialExpression * UDMMaterialProperty::CreateConstant(const TSharedRef<FDMMaterialBuildState> & InBuildState,const FVector4d & InDefaultValue)
```

AST · строки 901–913

```
904 Объявляет — UMaterialExpressionConstant4Vector* Constant = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionConstant4Vector>(UE_DM_NodeComment_Default);
905 Записывает в Constant->Constant.R значение InDefaultValue.X
906 Записывает в Constant->Constant.G значение InDefaultValue.Y
907 Записывает в Constant->Constant.B значение InDefaultValue.Z
908 Записывает в Constant->Constant.A значение InDefaultValue.W
910 Вызывает InBuildState->AddOtherExpressions({Constant})
912 Возвращает Constant
```

<a id="sym-877239"></a>

## UDMMaterialSlot::MoveLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 29 · function

```
bool UDMMaterialSlot::MoveLayer(UDMMaterialLayerObject * InLayer,int32 InNewIndex)
```

AST · строки 29–97

```
31 Если (!IsComponentValid())
33   Возвращает false
36 Вызывает check(InLayer)
38 Записывает в InNewIndex значение FMath::Clamp(InNewIndex, 0, LayerObjects.Num() - 1)
39 Объявляет — const int32 CurrentIndex = InLayer->FindIndex();
41 Если (InNewIndex == CurrentIndex)
43   Возвращает false
46 Если (InNewIndex == 0 && !InLayer->IsStageEnabled(EDMMaterialLayerStage::Base))
48   Если (UDMMaterialStage* Stage = InLayer->GetStage(EDMMaterialLayerStage::Base))
50     Если (GUndo)
52       Вызывает Stage->Modify()
55     Вызывает Stage->SetEnabled(true)
59 Объявляет — const int MinIndex = FMath::Min(CurrentIndex, InNewIndex);
60 Объявляет — const int MaxIndex = FMath::Max(CurrentIndex, InNewIndex);
62 Вызывает LayerObjects.RemoveAt(CurrentIndex, EAllowShrinking::No)
63 Вызывает LayerObjects.Insert(InLayer, InNewIndex)
65 Цикл — for (int32 LayerIndex = MinIndex; LayerIndex <= MaxIndex; ++LayerIndex)
67   Вызывает LayerObjects[LayerIndex]->ForEachValidStage( EDMMaterialLayerStage::All, [](UDMMaterialStage* InStage) { if (GUndo) { InStage->Modify(); } InStage->ResetInputConnectionMap(); })
80 Если (InNewIndex == (LayerObjects.Num() - 1))
82   Вызывает UpdateOutputConnectorTypes()
85 Если (UDMMaterialStage* Stage = LayerObjects[MinIndex]->GetFirstEnabledStage(EDMMaterialLayerStage::All))
87   Вызывает Stage->Update(this, EDMUpdateType::Structure)
89 Иначе
91   Вызывает Update(this, EDMUpdateType::Structure)
94 Вызывает OnLayersUpdateDelegate.Broadcast(this)
96 Возвращает true
```

<a id="sym-877240"></a>

## UDMMaterialSlot::MoveLayer::__anon4ac2c5b20102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 70 · function

```
UDMMaterialSlot::MoveLayer::__anon4ac2c5b20102(UDMMaterialStage* InStage)
```

Лямбда AST · строки 70–77

```
69 Захват лямбды — []
71 Если (GUndo)
73   Вызывает InStage->Modify()
76 Вызывает InStage->ResetInputConnectionMap()
```

<a id="sym-877241"></a>

## UDMMaterialSlot::MoveLayerBefore

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 99 · function

```
bool UDMMaterialSlot::MoveLayerBefore(UDMMaterialLayerObject * InLayer,UDMMaterialLayerObject * InBeforeLayer)
```

AST · строки 99–111

```
101 Вызывает check(InLayer)
103 Если (InBeforeLayer == nullptr)
105   Возвращает MoveLayer(InLayer, 0)
107 Иначе
109   Возвращает MoveLayer(InLayer, InBeforeLayer->FindIndex() - 1)
```

<a id="sym-877242"></a>

## UDMMaterialSlot::MoveLayerAfter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 113 · function

```
bool UDMMaterialSlot::MoveLayerAfter(UDMMaterialLayerObject * InLayer,UDMMaterialLayerObject * InAfterLayer)
```

AST · строки 113–125

```
115 Вызывает check(InLayer)
117 Если (InAfterLayer == nullptr)
119   Возвращает MoveLayer(InLayer, LayerObjects.Num())
121 Иначе
123   Возвращает MoveLayer(InLayer, InAfterLayer->FindIndex() + 1)
```

<a id="sym-877243"></a>

## UDMMaterialSlot::FindLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 127 · function

```
UDMMaterialLayerObject * UDMMaterialSlot::FindLayer(const UDMMaterialStage * InBaseOrMask) const
```

AST · строки 127–147

```
129 Если (const UDMMaterialSubStage* SubStage = Cast<UDMMaterialSubStage>(InBaseOrMask))
131   Записывает в InBaseOrMask значение SubStage->GetParentMostStage()
134 Объявляет — const TObjectPtr<UDMMaterialLayerObject>* FoundLayer = LayerObjects.FindByPredicate( [InBaseOrMask](const TObjectPtr<UDMMaterialLayerObject>& Element) { return IsValid(Element) && Element->HasValidStage(InBaseOrMask); } );
141 Если (FoundLayer)
143   Возвращает FoundLayer->Get()
146 Возвращает nullptr
```

<a id="sym-877244"></a>

## UDMMaterialSlot::FindLayer::__anon4ac2c5b20202

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 136 · function

```
UDMMaterialSlot::FindLayer::__anon4ac2c5b20202(const TObjectPtr<UDMMaterialLayerObject>& Element)
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — [InBaseOrMask]
137 Возвращает IsValid(Element) && Element->HasValidStage(InBaseOrMask)
```

<a id="sym-877245"></a>

## UDMMaterialSlot::BP_GetLayers

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 149 · function

```
TArray<UDMMaterialLayerObject * > UDMMaterialSlot::BP_GetLayers() const
```

AST · строки 149–157

```
151 Объявляет — TArray<UDMMaterialLayerObject*> OutLayerObjects;
152 Вызывает OutLayerObjects.Reserve(LayerObjects.Num())
154 Вызывает Algo::Transform(LayerObjects, OutLayerObjects, [](const TObjectPtr<UDMMaterialLayerObject> InElement) { return InElement; })
156 Возвращает OutLayerObjects
```

<a id="sym-877246"></a>

## UDMMaterialSlot::BP_GetLayers::__anon4ac2c5b20302

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 154 · function

```
UDMMaterialSlot::BP_GetLayers::__anon4ac2c5b20302(const TObjectPtr<UDMMaterialLayerObject> InElement)
```

Лямбда AST · строки 154–154

```
154 Захват лямбды — []
154 Возвращает InElement
```

<a id="sym-877247"></a>

## UDMMaterialSlot::GetLastLayerForMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 159 · function

```
UDMMaterialLayerObject * UDMMaterialSlot::GetLastLayerForMaterialProperty(EDMMaterialPropertyType InMaterialProperty) const
```

AST · строки 159–177

```
161 Цикл — for (int32 LayerIndex = LayerObjects.Num() - 1; LayerIndex >= 0; --LayerIndex)
163   Если (!LayerObjects[LayerIndex]->IsStageEnabled(EDMMaterialLayerStage::Base))
165     Переходит к следующей итерации — continue;
168   Если (LayerObjects[LayerIndex]->GetMaterialProperty() != InMaterialProperty)
170     Переходит к следующей итерации — continue;
173   Возвращает LayerObjects[LayerIndex]
176 Возвращает nullptr
```

<a id="sym-877248"></a>

## UDMMaterialSlot::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 179 · function

```
void UDMMaterialSlot::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

AST · строки 179–211

```
181 Если (!FDMUpdateGuard::CanUpdate())
183   Завершает вызов без значения
186 Если (!IsComponentValid())
188   Завершает вызов без значения
191 Если (HasComponentBeenRemoved())
193   Завершает вызов без значения
196 Если (EnumHasAnyFlags(InUpdateType, EDMUpdateType::Structure))
198   Вызывает MarkComponentDirty()
199   Вызывает UpdateMaterialProperties()
202 Вызывает Super::Update(InSource, InUpdateType)
204 Если (EnumHasAnyFlags(InUpdateType, EDMUpdateType::Structure))
206   Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = GetMaterialModelEditorOnlyData();
207   Вызывает check(ModelEditorOnlyData)
209   Вызывает ModelEditorOnlyData->RequestMaterialBuild()
```

<a id="sym-877249"></a>

## UDMMaterialSlot::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 213 · function

```
void UDMMaterialSlot::OnComponentAdded()
```

AST · строки 213–231

```
215 Если (!IsComponentValid())
217   Завершает вызов без значения
220 Вызывает Super::OnComponentAdded()
222 Перебор — for (const TObjectPtr<UDMMaterialLayerObject>& LayerObj : LayerObjects)
224   Если (GUndo)
226     Вызывает LayerObj->Modify()
229   Вызывает LayerObj->SetComponentState(EDMComponentLifetimeState::Added)
```

<a id="sym-877250"></a>

## UDMMaterialSlot::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 233 · function

```
void UDMMaterialSlot::OnComponentRemoved()
```

AST · строки 233–246

```
235 Вызывает Super::OnComponentRemoved()
237 Перебор — for (const TObjectPtr<UDMMaterialLayerObject>& LayerObj : LayerObjects)
239   Если (GUndo)
241     Вызывает LayerObj->Modify()
244   Вызывает LayerObj->SetComponentState(EDMComponentLifetimeState::Removed)
```

<a id="sym-877251"></a>

## UDMMaterialSlot::UpdateOutputConnectorTypes

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 248 · function

```
void UDMMaterialSlot::UpdateOutputConnectorTypes()
```

AST · строки 248–292

```
250 Если (!IsComponentValid())
252   Завершает вызов без значения
255 Вызывает OutputConnectorTypes.Empty()
257 Если (LayerObjects.IsEmpty())
259   Завершает вызов без значения
262 Объявляет — TMap<EDMMaterialPropertyType, UDMMaterialLayerObject*> LastOutputForProperty;
264 Перебор — for (const TObjectPtr<UDMMaterialLayerObject>& Layer : LayerObjects)
266   Записывает в LastOutputForProperty.FindOrAdd(Layer->GetMaterialProperty()) значение Layer
269 Перебор — for (const TPair<EDMMaterialPropertyType, UDMMaterialLayerObject*>& PropStage : LastOutputForProperty)
271   Если (UDMMaterialStage* Mask = PropStage.Value->GetStage(EDMMaterialLayerStage::Mask, /* Enabled Only */ true))
273     Если (UDMMaterialStageSource* Source = Mask->GetSource())
275       Объявляет — TArray<EDMValueType> MaterialPropertyORutputConnectorTypes;
276       Объявляет — const TArray<FDMMaterialStageConnector>& LastStageOutputConnectors = Source->GetOutputConnectors();
278       Перебор — for (const FDMMaterialStageConnector& Connector : LastStageOutputConnectors)
280         Вызывает MaterialPropertyORutputConnectorTypes.Add(Connector.Type)
283       Объявляет — FDMMaterialSlotOutputConnectorTypes ConnectorTypes = {MaterialPropertyORutputConnectorTypes};
284       Вызывает OutputConnectorTypes.Emplace(PropStage.Key, ConnectorTypes)
289 Вызывает UpdateMaterialProperties()
291 Вызывает OnConnectorsUpdateDelegate.Broadcast(this)
```

<a id="sym-877252"></a>

## UDMMaterialSlot::UpdateMaterialProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 294 · function

```
void UDMMaterialSlot::UpdateMaterialProperties()
```

AST · строки 294–360

```
296 Если (!IsComponentValid())
298   Завершает вызов без значения
301 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = GetMaterialModelEditorOnlyData();
302 Вызывает check(ModelEditorOnlyData)
304 Если (LayerObjects.IsEmpty())
306   Завершает вызов без значения
309 Объявляет — TSet<EDMMaterialPropertyType> CurrentStageMaterialProperties;
311 Перебор — for (const TObjectPtr<UDMMaterialLayerObject>& Layer : LayerObjects)
313   Объявляет — EDMMaterialPropertyType StageProperty = Layer->GetMaterialProperty();
315   Если (StageProperty != EDMMaterialPropertyType::None && StageProperty != EDMMaterialPropertyType::Any)
317     Вызывает CurrentStageMaterialProperties.Add(StageProperty)
321 Объявляет — const TArray<EDMMaterialPropertyType> CurrentSlotMaterialProperties = ModelEditorOnlyData->GetMaterialPropertiesForSlot(this);
323 Перебор — for (EDMMaterialPropertyType MaterialProperty : CurrentSlotMaterialProperties)
325   Если (!CurrentStageMaterialProperties.Contains(MaterialProperty))
327     Объявляет — UDMMaterialSlot* CurrentSlot = ModelEditorOnlyData->GetSlotForMaterialProperty(MaterialProperty);
328     Вызывает check(CurrentSlot == nullptr || CurrentSlot == this)
330     Если (CurrentSlot == this)
332       Если (GUndo)
334         Вызывает ModelEditorOnlyData->Modify()
337       Вызывает ModelEditorOnlyData->UnassignMaterialProperty(MaterialProperty)
342 Перебор — for (EDMMaterialPropertyType MaterialProperty : CurrentStageMaterialProperties)
344   Если (!CurrentSlotMaterialProperties.Contains(MaterialProperty))
346     Объявляет — UDMMaterialSlot* CurrentSlot = ModelEditorOnlyData->GetSlotForMaterialProperty(MaterialProperty);
347     Вызывает check(CurrentSlot == nullptr || CurrentSlot == this)
349     Если (CurrentSlot == nullptr)
351       Если (GUndo)
353         Вызывает ModelEditorOnlyData->Modify()
356       Вызывает ModelEditorOnlyData->AssignMaterialPropertyToSlot(MaterialProperty, this)
```

<a id="sym-877253"></a>

## UDMMaterialSlot::UDMMaterialSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 362 · function

```
UDMMaterialSlot::UDMMaterialSlot()
```

AST · строки 362–365

```
363 Инициализирует — : Index(INDEX_NONE)
364 Пустое тело функции.
```

<a id="sym-877254"></a>

## UDMMaterialSlot::GetMaterialModelEditorOnlyData

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 367 · function

```
UDynamicMaterialModelEditorOnlyData * UDMMaterialSlot::GetMaterialModelEditorOnlyData() const
```

AST · строки 367–370

```
369 Возвращает Cast<UDynamicMaterialModelEditorOnlyData>(GetOuterSafe())
```

<a id="sym-877255"></a>

## UDMMaterialSlot::GetDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 372 · function

```
FText UDMMaterialSlot::GetDescription() const
```

AST · строки 372–377

```
374 Объявляет — static const FText Template = LOCTEXT("StageInputSlotTempate", "Slot {0}");
376 Возвращает FText::Format(Template, FText::AsNumber(Index))
```

<a id="sym-877256"></a>

## UDMMaterialSlot::GetLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 379 · function

```
UDMMaterialLayerObject * UDMMaterialSlot::GetLayer(int32 InLayerIndex) const
```

AST · строки 379–387

```
381 Если (!LayerObjects.IsValidIndex(InLayerIndex))
383   Возвращает nullptr
386 Возвращает LayerObjects[InLayerIndex]
```

<a id="sym-877257"></a>

## UDMMaterialSlot::GetOutputConnectorTypesForMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 389 · function

```
const TArray<EDMValueType> & UDMMaterialSlot::GetOutputConnectorTypesForMaterialProperty(EDMMaterialPropertyType InMaterialProperty) const
```

Границы Ctags · строки 389–401

```
391 Объявляет — static const TArray<EDMValueType> NoConnectors;
393 Объявляет — const FDMMaterialSlotOutputConnectorTypes* ConnectorTypes = OutputConnectorTypes.Find(InMaterialProperty);
395 Если (!ConnectorTypes)
397   Возвращает NoConnectors
400 Возвращает ConnectorTypes->ConnectorTypes
```

<a id="sym-877258"></a>

## UDMMaterialSlot::GetAllOutputConnectorTypes

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 403 · function

```
TSet<EDMValueType> UDMMaterialSlot::GetAllOutputConnectorTypes() const
```

AST · строки 403–416

```
405 Объявляет — TSet<EDMValueType> AllOutputTypes;
407 Перебор — for (const TPair<EDMMaterialPropertyType, FDMMaterialSlotOutputConnectorTypes>& OutputTypes : OutputConnectorTypes)
409   Перебор — for (EDMValueType OutputType : OutputTypes.Value.ConnectorTypes)
411     Вызывает AllOutputTypes.Emplace(OutputType)
415 Возвращает AllOutputTypes
```

<a id="sym-877259"></a>

## UDMMaterialSlot::AddDefaultLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 418 · function

```
UDMMaterialLayerObject * UDMMaterialSlot::AddDefaultLayer(EDMMaterialPropertyType InMaterialProperty)
```

AST · строки 418–452

```
420 Если (!IsComponentValid())
422   Возвращает nullptr
425 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = GetMaterialModelEditorOnlyData();
426 Вызывает check(ModelEditorOnlyData)
428 Объявляет — UDMMaterialProperty* Property = ModelEditorOnlyData->GetMaterialProperty(InMaterialProperty);
429 Вызывает check(Property)
431 Объявляет — UDMMaterialLayerObject* NewLayer = UDMMaterialLayerObject::CreateLayer(this, InMaterialProperty, {});
432 Вызывает LayerObjects.Add(NewLayer)
434 Если (IsComponentAdded())
436   Вызывает NewLayer->SetComponentState(EDMComponentLifetimeState::Added)
440 Объявляет — const FDMUpdateGuard Guard;
441 Вызывает Property->AddDefaultBaseStage(NewLayer)
442 Вызывает Property->AddDefaultMaskStage(NewLayer)
445 Вызывает UpdateOutputConnectorTypes()
447 Вызывает NewLayer->Update(this, EDMUpdateType::Structure)
449 Вызывает OnLayersUpdateDelegate.Broadcast(this)
451 Возвращает NewLayer
```

<a id="sym-877260"></a>

## UDMMaterialSlot::AddLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 454 · function

```
UDMMaterialLayerObject * UDMMaterialSlot::AddLayer(EDMMaterialPropertyType InMaterialProperty,UDMMaterialStage * InNewBase)
```

AST · строки 454–496

```
456 Если (!IsComponentValid())
458   Возвращает nullptr
461 Вызывает check(InNewBase)
462 Вызывает check(InNewBase->GetSource())
463 Вызывает check(InNewBase->GetSource()->GetOutputConnectors().IsEmpty() == false)
465 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = GetMaterialModelEditorOnlyData();
466 Вызывает check(ModelEditorOnlyData)
468 Объявляет — UDMMaterialProperty* Property = ModelEditorOnlyData->GetMaterialProperty(InMaterialProperty);
469 Вызывает check(Property)
471 Если (GUndo)
473   Вызывает InNewBase->Modify()
476 Объявляет — UDMMaterialLayerObject* NewLayer = UDMMaterialLayerObject::CreateLayer(this, InMaterialProperty, {InNewBase});
477 Вызывает LayerObjects.Add(NewLayer)
479 Если (IsComponentAdded())
481   Вызывает NewLayer->SetComponentState(EDMComponentLifetimeState::Added)
485 Объявляет — const FDMUpdateGuard Guard;
486 Вызывает Property->AddDefaultMaskStage(NewLayer)
489 Вызывает UpdateOutputConnectorTypes()
491 Вызывает NewLayer->Update(this, EDMUpdateType::Structure)
493 Вызывает OnLayersUpdateDelegate.Broadcast(this)
495 Возвращает NewLayer
```

<a id="sym-877261"></a>

## UDMMaterialSlot::AddLayerWithMask

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 498 · function

```
UDMMaterialLayerObject * UDMMaterialSlot::AddLayerWithMask(EDMMaterialPropertyType InMaterialProperty,UDMMaterialStage * InNewBase,UDMMaterialStage * InNewMask)
```

AST · строки 498–535

```
501 Если (!IsComponentValid())
503   Возвращает nullptr
506 Вызывает check(InNewBase)
507 Вызывает check(InNewBase->GetSource())
508 Вызывает check(InNewBase->GetSource()->GetOutputConnectors().IsEmpty() == false)
510 Вызывает check(InNewMask)
511 Вызывает check(InNewMask->GetSource())
512 Вызывает check(InNewMask->GetSource()->GetOutputConnectors().IsEmpty() == false)
514 Если (GUndo)
516   Вызывает InNewBase->Modify()
517   Вызывает InNewMask->Modify()
520 Объявляет — UDMMaterialLayerObject* NewLayer = UDMMaterialLayerObject::CreateLayer(this, InMaterialProperty, {InNewBase, InNewMask});
521 Вызывает LayerObjects.Add(NewLayer)
523 Если (IsComponentAdded())
525   Вызывает NewLayer->SetComponentState(EDMComponentLifetimeState::Added)
528 Вызывает UpdateOutputConnectorTypes()
530 Вызывает NewLayer->Update(this, EDMUpdateType::Structure)
532 Вызывает OnLayersUpdateDelegate.Broadcast(this)
534 Возвращает NewLayer
```

<a id="sym-877262"></a>

## UDMMaterialSlot::PasteLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 537 · function

```
bool UDMMaterialSlot::PasteLayer(UDMMaterialLayerObject * InLayer)
```

AST · строки 537–625

```
539 Если (!InLayer)
541   Возвращает false
544 Если (GUndo)
546   Вызывает InLayer->Modify()
549 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = GetMaterialModelEditorOnlyData();
551 Если (!ModelEditorOnlyData)
553   Возвращает false
556 Объявляет — EDMMaterialPropertyType NewPropertyType = EDMMaterialPropertyType::None;
558 Если (!LayerObjects.IsEmpty())
560   Перебор — for (UDMMaterialLayerObject* CurrentLayer : UE::Core::Private::TReverseIterationAdapter(LayerObjects))
562     Если (CurrentLayer->IsEnabled())
564       Записывает в NewPropertyType значение CurrentLayer->GetMaterialProperty()
565       Выходит из ближайшего цикла или switch — break;
569   Если (NewPropertyType == EDMMaterialPropertyType::None)
571     Если (LayerObjects.Num() > 0)
573       Записывает в NewPropertyType значение LayerObjects.Last()->GetMaterialProperty()
578 Если (NewPropertyType == EDMMaterialPropertyType::None)
580   Объявляет — TArray<EDMMaterialPropertyType> SlotProperties = ModelEditorOnlyData->GetMaterialPropertiesForSlot(this);
582   Если (SlotProperties.IsEmpty())
584     Возвращает false
587   Записывает в NewPropertyType значение SlotProperties[0]
591 Объявляет — const FDMUpdateGuard Guard;
592 Вызывает InLayer->SetMaterialProperty(NewPropertyType)
594 Объявляет — UDynamicMaterialModel* MaterialModel = nullptr;
596 Если (UDynamicMaterialModelEditorOnlyData* EditorOnlyData = GetMaterialModelEditorOnlyData())
598   Записывает в MaterialModel значение EditorOnlyData->GetMaterialModel()
601 Вызывает LayerObjects.Add(InLayer)
603 Вызывает InLayer->PostEditorDuplicate(MaterialModel, this)
606 Если (IsComponentAdded())
608   Вызывает InLayer->SetComponentState(EDMComponentLifetimeState::Added)
611 Вызывает UpdateOutputConnectorTypes()
613 Если (UDMMaterialStage* Stage = InLayer->GetFirstEnabledStage(EDMMaterialLayerStage::All))
615   Вызывает Stage->Update(this, EDMUpdateType::Structure)
617 Иначе
619   Вызывает Update(this, EDMUpdateType::Structure)
622 Вызывает OnLayersUpdateDelegate.Broadcast(this)
624 Возвращает true
```

<a id="sym-877263"></a>

## UDMMaterialSlot::CanRemoveLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 627 · function

```
bool UDMMaterialSlot::CanRemoveLayer(UDMMaterialLayerObject * InLayer) const
```

AST · строки 627–654

```
629 Если (!IsComponentValid())
631   Возвращает false
634 Вызывает check(InLayer)
635 Вызывает check(InLayer->GetSlot() == this)
637 Объявляет — const EDMMaterialPropertyType LayerProperty = InLayer->GetMaterialProperty();
638 Объявляет — int32 LayerPropertyCount = 0;
640 Перебор — for (UDMMaterialLayerObject* Layer : LayerObjects)
642   Если (Layer->GetMaterialProperty() == LayerProperty)
644     Операция — ++LayerPropertyCount
648 Если (LayerPropertyCount == 1)
650   Возвращает false
653 Возвращает InLayer->FindIndex() != INDEX_NONE
```

<a id="sym-877264"></a>

## UDMMaterialSlot::RemoveLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 656 · function

```
bool UDMMaterialSlot::RemoveLayer(UDMMaterialLayerObject * InLayer)
```

AST · строки 656–707

```
658 Если (!CanRemoveLayer(InLayer))
660   Возвращает false
663 Объявляет — const int32 LayerIndex = InLayer->FindIndex();
665 Если (LayerIndex == INDEX_NONE)
667   Возвращает false
670 Вызывает LayerObjects.RemoveAt(LayerIndex)
672 Если (LayerIndex == 0 && LayerObjects.IsEmpty() == false)
674   Если (UDMMaterialStage* Stage = LayerObjects[0]->GetStage(EDMMaterialLayerStage::Base))
676     Если (GUndo)
678       Вызывает Stage->Modify()
681     Вызывает Stage->SetEnabled(true)
685 Если (GUndo)
687   Вызывает InLayer->Modify()
690 Вызывает InLayer->SetComponentState(EDMComponentLifetimeState::Removed)
692 Если (!LayerObjects.IsEmpty())
694   Если (UDMMaterialStage* Stage = LayerObjects[0]->GetFirstEnabledStage(EDMMaterialLayerStage::All))
696     Вызывает Stage->Update(this, EDMUpdateType::Structure)
698   Иначе
700     Вызывает Update(this, EDMUpdateType::Structure)
704 Вызывает OnLayersUpdateDelegate.Broadcast(this)
706 Возвращает true
```

<a id="sym-877265"></a>

## UDMMaterialSlot::OnPropertiesUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 709 · function

```
void UDMMaterialSlot::OnPropertiesUpdated()
```

Передаёт управление OnPropertiesUpdateDelegate.Broadcast с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 709–712

```
711 Вызывает OnPropertiesUpdateDelegate.Broadcast(this)
```

<a id="sym-877266"></a>

## UDMMaterialSlot::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 714 · function

```
void UDMMaterialSlot::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

AST · строки 714–756

```
716 Если (!IsComponentValid() || !IsComponentAdded())
718   Завершает вызов без значения
721 Если (InBuildState->HasSlot(this) || LayerObjects.IsEmpty())
723   Завершает вызов без значения
726 Объявляет — TArray<UMaterialExpression*> SlotExpressions;
727 Объявляет — TMap<EDMMaterialPropertyType, TArray<UMaterialExpression*>> SlotPropertyExpressions;
729 Перебор — for (const TObjectPtr<UDMMaterialLayerObject>& Layer : LayerObjects)
731   Если (!Layer->IsEnabled())
733     Переходит к следующей итерации — continue;
736   Вызывает Layer->GenerateExpressions(InBuildState)
738   Объявляет — const TArray<UMaterialExpression*>& LayerExpressions = InBuildState->GetLayerExpressions(Layer);
740   Если (LayerExpressions.IsEmpty())
742     Переходит к следующей итерации — continue;
745   Вызывает SlotExpressions.Append(LayerExpressions)
746   Вызывает SlotPropertyExpressions.FindOrAdd(Layer->GetMaterialProperty()).Append(LayerExpressions)
749 Если (SlotExpressions.IsEmpty())
751   Завершает вызов без значения
754 Вызывает InBuildState->AddSlotExpressions(this, SlotExpressions)
755 Вызывает InBuildState->AddSlotPropertyExpressions(this, SlotPropertyExpressions)
```

<a id="sym-877267"></a>

## UDMMaterialSlot::K2_GetSlotsReferencedBy

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 758 · function

```
TArray<UDMMaterialSlot * > UDMMaterialSlot::K2_GetSlotsReferencedBy() const
```

AST · строки 758–772

```
760 Объявляет — TArray<TWeakObjectPtr<UDMMaterialSlot>> WeakKeys;
761 Вызывает SlotsReferencedBy.GetKeys(WeakKeys)
763 Объявляет — TArray<UDMMaterialSlot*> Keys;
764 Вызывает Keys.SetNum(Keys.Num())
766 Цикл — for (int32 KeyIndex = 0; KeyIndex < WeakKeys.Num(); ++KeyIndex)
768   Записывает в Keys[KeyIndex] значение WeakKeys[KeyIndex].Get()
771 Возвращает Keys
```

<a id="sym-877268"></a>

## UDMMaterialSlot::ReferencedBySlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 774 · function

```
bool UDMMaterialSlot::ReferencedBySlot(UDMMaterialSlot * InOtherSlot)
```

AST · строки 774–795

```
776 Если (!IsComponentValid())
778   Возвращает false
781 Вызывает check(InOtherSlot)
782 Вызывает check(InOtherSlot != this)
784 Если (int32* CountPtr = SlotsReferencedBy.Find(InOtherSlot))
786   Операция — ++(*CountPtr)
787   Возвращает false
789 Иначе
791   Вызывает SlotsReferencedBy.Emplace(InOtherSlot, 1)
792   Вызывает OnPropertiesUpdateDelegate.Broadcast(this)
793   Возвращает true
```

<a id="sym-877269"></a>

## UDMMaterialSlot::UnreferencedBySlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 797 · function

```
bool UDMMaterialSlot::UnreferencedBySlot(UDMMaterialSlot * InOtherSlot)
```

AST · строки 797–822

```
799 Если (!IsComponentValid())
801   Возвращает false
804 Вызывает check(InOtherSlot)
805 Вызывает check(InOtherSlot != this)
807 Объявляет — int32* CountPtr = SlotsReferencedBy.Find(InOtherSlot);
808 Вызывает check(CountPtr)
810 Операция — --(*CountPtr)
812 Если ((*CountPtr) == 0)
814   Вызывает SlotsReferencedBy.Remove(InOtherSlot)
815   Вызывает OnPropertiesUpdateDelegate.Broadcast(this)
816   Возвращает true
818 Иначе
820   Возвращает false
```

<a id="sym-877270"></a>

## UDMMaterialSlot::SetLayerMaterialPropertyAndReplaceOthers

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 824 · function

```
bool UDMMaterialSlot::SetLayerMaterialPropertyAndReplaceOthers(UDMMaterialLayerObject * InLayer,EDMMaterialPropertyType InPropertyFrom,EDMMaterialPropertyType InPropertyTo)
```

AST · строки 824–894

```
827 Если (!IsComponentValid())
829   Возвращает false
832 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = GetMaterialModelEditorOnlyData();
833 Вызывает check(ModelEditorOnlyData)
835 Объявляет — UDMMaterialSlot* CurrentSlot = ModelEditorOnlyData->GetSlotForMaterialProperty(InPropertyFrom);
837 Если (!CurrentSlot || CurrentSlot == this)
839   Если (GUndo)
841     Вызывает InLayer->Modify()
844   Вызывает InLayer->SetMaterialProperty(InPropertyFrom)
845   Возвращает false
849 Объявляет — FDMUpdateGuard Guard;
851 Перебор — for (TObjectPtr<UDMMaterialLayerObject>& Layer : CurrentSlot->LayerObjects)
853   Если (Layer->GetMaterialProperty() == InPropertyFrom)
855     Если (GUndo)
857       Вызывает Layer->Modify()
860     Вызывает Layer->SetMaterialProperty(InPropertyTo)
863   Если (UDMMaterialStage* BaseStage = Layer->GetStage(EDMMaterialLayerStage::Base))
865     Объявляет — TArray<FDMMaterialStageConnection>& CurrentSlotStageInputMap = BaseStage->GetInputConnectionMap();
867     Цикл — for (int32 InputIdx = 0; InputIdx < CurrentSlotStageInputMap.Num(); ++InputIdx)
869       Цикл — for (int32 ChannelIdx = 0; ChannelIdx < CurrentSlotStageInputMap[InputIdx].Channels.Num(); ++ChannelIdx)
871         Объявляет — FDMMaterialStageConnectorChannel& Channel = CurrentSlotStageInputMap[InputIdx].Channels[ChannelIdx];
873         Если (Channel.SourceIndex == FDMMaterialStageConnectorChannel::PREVIOUS_STAGE && Channel.MaterialProperty == InPropertyFrom)
877           Записывает в Channel.MaterialProperty значение InPropertyTo
885 Если (!CurrentSlot->LayerObjects.IsEmpty())
887   Если (UDMMaterialStage* Stage = CurrentSlot->LayerObjects[0]->GetFirstEnabledStage(EDMMaterialLayerStage::All))
889     Вызывает Stage->Update(this, EDMUpdateType::Structure)
893 Возвращает InLayer->SetMaterialProperty(InPropertyFrom)
```

<a id="sym-877271"></a>

## UDMMaterialSlot::ChangeMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 896 · function

```
bool UDMMaterialSlot::ChangeMaterialProperty(EDMMaterialPropertyType InPropertyFrom,EDMMaterialPropertyType InReplaceWithProperty)
```

AST · строки 896–962

```
898 Если (!IsComponentValid())
900   Возвращает false
903 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = GetMaterialModelEditorOnlyData();
904 Вызывает check(ModelEditorOnlyData)
906 Объявляет — FDMUpdateGuard Guard;
907 Объявляет — UDMMaterialLayerObject* FirstLayerObject = nullptr;
909 Перебор — for (TObjectPtr<UDMMaterialLayerObject>& Layer : LayerObjects)
911   Если (Layer->GetMaterialProperty() == InPropertyFrom)
913     Если (GUndo)
915       Вызывает Layer->Modify()
918     Вызывает Layer->SetMaterialProperty(InReplaceWithProperty)
920     Если (!FirstLayerObject)
922       Записывает в FirstLayerObject значение Layer
926   Если (UDMMaterialStage* BaseStage = Layer->GetStage(EDMMaterialLayerStage::Base))
928     Объявляет — TArray<FDMMaterialStageConnection>& CurrentSlotStageInputMap = BaseStage->GetInputConnectionMap();
930     Цикл — for (int32 InputIdx = 0; InputIdx < CurrentSlotStageInputMap.Num(); ++InputIdx)
932       Цикл — for (int32 ChannelIdx = 0; ChannelIdx < CurrentSlotStageInputMap[InputIdx].Channels.Num(); ++ChannelIdx)
934         Объявляет — FDMMaterialStageConnectorChannel& Channel = CurrentSlotStageInputMap[InputIdx].Channels[ChannelIdx];
936         Если (Channel.SourceIndex == FDMMaterialStageConnectorChannel::PREVIOUS_STAGE && Channel.MaterialProperty == InPropertyFrom)
940           Записывает в Channel.MaterialProperty значение InReplaceWithProperty
947 Вызывает ModelEditorOnlyData->UnassignMaterialProperty(InPropertyFrom)
948 Вызывает ModelEditorOnlyData->AssignMaterialPropertyToSlot(InReplaceWithProperty, this)
950 Если (const FDMMaterialSlotOutputConnectorTypes* ConnectorTypes = OutputConnectorTypes.Find(InPropertyFrom))
952   Вызывает OutputConnectorTypes.Emplace(InReplaceWithProperty, *ConnectorTypes)
953   Вызывает OutputConnectorTypes.Remove(InPropertyFrom)
956 Если (FirstLayerObject)
958   Вызывает FirstLayerObject->Update(this, EDMUpdateType::Structure)
961 Возвращает true
```

<a id="sym-877272"></a>

## UDMMaterialSlot::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 964 · function

```
FString UDMMaterialSlot::GetComponentPathComponent() const
```

AST · строки 964–991

```
966 Если (UDynamicMaterialModelEditorOnlyData* EditorOnlyData = GetMaterialModelEditorOnlyData())
968   Объявляет — TArray<EDMMaterialPropertyType> SlotProperties = EditorOnlyData->GetMaterialPropertiesForSlot(this);
970   Если (SlotProperties.Num() == 1)
972     Объявляет — const FText Token = UE::DynamicMaterialEditor::Private::GetMaterialPropertyShortDisplayName(SlotProperties[0]);
974     Возвращает FString::Printf( TEXT("%s%c%s%c"), *UDynamicMaterialModelEditorOnlyData::SlotsPathToken, FDMComponentPath::ParameterOpen, *Token.ToString(), FDMComponentPath::ParameterClose )
984 Возвращает FString::Printf( TEXT("%s%c%i%c"), *UDynamicMaterialModelEditorOnlyData::SlotsPathToken, FDMComponentPath::ParameterOpen, Index, FDMComponentPath::ParameterClose )
```

<a id="sym-877273"></a>

## UDMMaterialSlot::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 993 · function

```
UDMMaterialComponent * UDMMaterialSlot::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

AST · строки 993–1009

```
995 Если (InPathSegment.GetToken() == LayersPathToken)
997   Объявляет — int32 LayerIndex = INDEX_NONE;
999   Если (InPathSegment.GetParameter(LayerIndex))
1001     Если (LayerObjects.IsValidIndex(LayerIndex))
1003       Возвращает LayerObjects[LayerIndex]
1008 Возвращает Super::GetSubComponentByPath(InPath, InPathSegment)
```

<a id="sym-877274"></a>

## UDMMaterialSlot::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 1011 · function

```
void UDMMaterialSlot::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

AST · строки 1011–1026

```
1013 Вызывает Super::PostEditorDuplicate(InMaterialModel, InParent)
1015 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(InMaterialModel);
1017 Если (ModelEditorOnlyData && GetOuter() != ModelEditorOnlyData)
1019   Вызывает Rename(nullptr, ModelEditorOnlyData, UE::DynamicMaterial::RenameFlags)
1022 Перебор — for (const TObjectPtr<UDMMaterialLayerObject>& Layer : LayerObjects)
1024   Вызывает Layer->PostEditorDuplicate(InMaterialModel, this)
```

<a id="sym-877275"></a>

## UDMMaterialSlot::Modify

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 1028 · function

```
bool UDMMaterialSlot::Modify(bool bInAlwaysMarkDirty)
```

AST · строки 1028–1038

```
1030 Объявляет — const bool bSaved = Super::Modify(bInAlwaysMarkDirty);
1032 Перебор — for (const TObjectPtr<UDMMaterialLayerObject>& Layer : LayerObjects)
1034   Вызывает Layer->Modify(bInAlwaysMarkDirty)
1037 Возвращает bSaved
```

<a id="sym-877276"></a>

## UDMMaterialSlot::PostEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 1040 · function

```
void UDMMaterialSlot::PostEditUndo()
```

AST · строки 1040–1074

```
1042 Вызывает Super::PostEditUndo()
1044 Если (!IsComponentValid())
1046   Завершает вызов без значения
1049 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = GetMaterialModelEditorOnlyData();
1050 Вызывает check(ModelEditorOnlyData)
1052 Объявляет — UDynamicMaterialModel* MaterialModel = ModelEditorOnlyData->GetMaterialModel();
1053 Вызывает check(MaterialModel)
1055 Перебор — for (const TObjectPtr<UDMMaterialLayerObject>& Layer : LayerObjects)
1057   Если (GUndo)
1059     Вызывает Layer->Modify()
1062   Вызывает Layer->PostEditorDuplicate(MaterialModel, this)
1065 Вызывает MarkComponentDirty()
1067 Вызывает Update(this, EDMUpdateType::Structure)
1070 Вызывает OnPropertiesUpdateDelegate.Broadcast(this)
1071 Вызывает OnLayersUpdateDelegate.Broadcast(this)
1073 Вызывает UpdateOutputConnectorTypes()
```

<a id="sym-877277"></a>

## UDMMaterialSlot::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 1076 · function

```
void UDMMaterialSlot::PostLoad()
```

AST с фрагментами · строки 1076–1088

```
1078 Вызывает Super::PostLoad()
1080 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!Layers.IsEmpty())
1084 Вызывает ConvertDeprecatedLayers(Layers)
1087 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-877278"></a>

## UDMMaterialSlot::ConvertDeprecatedLayers

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSlot.cpp, строка 1090 · function

```
void UDMMaterialSlot::ConvertDeprecatedLayers(TArray<FDMMaterialLayer> & InLayers)
```

AST · строки 1090–1128

```
1092 Объявляет — FDMUpdateGuard Guard;
1094 Вызывает MarkPackageDirty()
1096 Объявляет — UDynamicMaterialModel* MaterialModel = GetMaterialModelEditorOnlyData()->GetMaterialModel();
1098 Перебор — for (const FDMMaterialLayer& Layer : InLayers)
1100   Объявляет — UDMMaterialLayerObject* NewLayer = AddLayerWithMask(Layer.MaterialProperty, Layer.Base, Layer.Mask);
1101   Вызывает NewLayer->SetLayerName(Layer.LayerName)
1102   Вызывает NewLayer->SetEnabled(Layer.bEnabled)
1103   Вызывает NewLayer->SetTextureUVLinkEnabled(Layer.bLinkedUVs)
1105   Если (Layer.Base)
1107     Вызывает Layer.Base->SetEnabled(Layer.bBaseEnabled)
1110   Если (Layer.Mask)
1112     Вызывает Layer.Mask->SetEnabled(Layer.bMaskEnabled)
1115   Вызывает NewLayer->PostEditorDuplicate(MaterialModel, this)
1118 Вызывает InLayers.Empty()
1120 Если (!LayerObjects.IsEmpty())
1122   Вызывает LayerObjects[0]->Update(this, EDMUpdateType::Structure)
1124 Иначе
1126   Вызывает Update(this, EDMUpdateType::Structure)
```

<a id="sym-877279"></a>

## UDMMaterialStage::CreateMaterialStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 30 · function

```
UDMMaterialStage * UDMMaterialStage::CreateMaterialStage(UDMMaterialLayerObject * InLayer)
```

AST · строки 30–35

```
32 Объявляет — UObject* Outer = IsValid(InLayer) ? (UObject*)InLayer : (UObject*)GetTransientPackage();
34 Возвращает NewObject<UDMMaterialStage>(Outer, NAME_None, RF_Transactional)
```

<a id="sym-877280"></a>

## UDMMaterialStage::UDMMaterialStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 37 · function

```
UDMMaterialStage::UDMMaterialStage()
```

AST · строки 37–44

```
38 Инициализирует — : Source(nullptr) , bEnabled(true) , bCanChangeSource(true)
42 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialStage, Source))
43 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialStage, Inputs))
```

<a id="sym-877281"></a>

## UDMMaterialStage::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 46 · function

```
void UDMMaterialStage::OnComponentAdded()
```

AST · строки 46–71

```
48 Если (!IsComponentValid())
50   Завершает вызов без значения
53 Вызывает Super::OnComponentAdded()
55 Вызывает ResetInputConnectionMap()
57 Перебор — for (UDMMaterialStageInput* Input : Inputs)
59   Вызывает Input->SetComponentState(EDMComponentLifetimeState::Added)
62 Если (Source)
64   Если (GUndo)
66     Вызывает Source->Modify()
69   Вызывает Source->SetComponentState(EDMComponentLifetimeState::Added)
```

<a id="sym-877282"></a>

## UDMMaterialStage::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 73 · function

```
void UDMMaterialStage::OnComponentRemoved()
```

AST · строки 73–91

```
75 Вызывает Super::OnComponentRemoved()
77 Перебор — for (UDMMaterialStageInput* Input : Inputs)
79   Вызывает Input->SetComponentState(EDMComponentLifetimeState::Removed)
82 Если (Source)
84   Если (GUndo)
86     Вызывает Source->Modify()
89   Вызывает Source->SetComponentState(EDMComponentLifetimeState::Removed)
```

<a id="sym-877283"></a>

## UDMMaterialStage::GetParentComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 93 · function

```
UDMMaterialComponent * UDMMaterialStage::GetParentComponent() const
```

Возвращает результат GetLayer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает GetLayer()
```

<a id="sym-877284"></a>

## UDMMaterialStage::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 98 · function

```
void UDMMaterialStage::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

AST · строки 98–124

```
100 Вызывает Super::PostEditorDuplicate(InMaterialModel, InParent)
102 Если (GetOuter() != InParent)
104   Вызывает Rename(nullptr, InParent, UE::DynamicMaterial::RenameFlags)
107 Если (Source)
109   Если (GUndo)
111     Вызывает Source->Modify()
114   Вызывает Source->PostEditorDuplicate(InMaterialModel, this)
117 Перебор — for (const TObjectPtr<UDMMaterialStageInput>& Input : Inputs)
119   Если (Input)
121     Вызывает Input->PostEditorDuplicate(InMaterialModel, this)
```

<a id="sym-877285"></a>

## UDMMaterialStage::Modify

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 126 · function

```
bool UDMMaterialStage::Modify(bool bInAlwaysMarkDirty)
```

AST · строки 126–144

```
128 Объявляет — const bool bSaved = Super::Modify(bInAlwaysMarkDirty);
130 Если (Source)
132   Вызывает Source->Modify(bInAlwaysMarkDirty)
135 Перебор — for (const TObjectPtr<UDMMaterialStageInput>& Input : Inputs)
137   Если (Input)
139     Вызывает Input->Modify(bInAlwaysMarkDirty)
143 Возвращает bSaved
```

<a id="sym-877286"></a>

## UDMMaterialStage::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 146 · function

```
FString UDMMaterialStage::GetComponentPathComponent() const
```

AST · строки 146–177

```
148 Если (UDMMaterialLayerObject* Layer = GetLayer())
150   Объявляет — FString TypeStr = TEXT("?");
152   Выбор ветви — switch (Layer->GetStageType(this))
154     Ветка EDMMaterialLayerStage::Base
155       Записывает в TypeStr значение UDMMaterialLayerObject::BasePathToken
156       Выходит из ближайшего цикла или switch — break;
158     Ветка EDMMaterialLayerStage::Mask
159       Записывает в TypeStr значение UDMMaterialLayerObject::MaskPathToken
160       Выходит из ближайшего цикла или switch — break;
162     Ветка default
163       Записывает в TypeStr значение FString::FromInt(Layer->GetAllStages().IndexOfByKey(this))
164       Выходит из ближайшего цикла или switch — break;
167   Возвращает FString::Printf( TEXT("%s%c%s%c"), *UDMMaterialLayerObject::StagesPathToken, FDMComponentPath::ParameterOpen, *TypeStr, FDMComponentPath::ParameterClose )
176 Возвращает Super::GetComponentPathComponent()
```

<a id="sym-877287"></a>

## UDMMaterialStage::GetComponentPathInternal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 179 · function

```
void UDMMaterialStage::GetComponentPathInternal(TArray<FString> & OutChildComponentPathComponents) const
```

AST · строки 179–191

```
182 Если (OutChildComponentPathComponents.IsEmpty() == false && Source)
184   Если (OutChildComponentPathComponents.Last() == Source->GetComponentPathComponent())
186     Записывает в OutChildComponentPathComponents.Last() значение Source->GetClass()->GetName()
190 Вызывает Super::GetComponentPathInternal(OutChildComponentPathComponents)
```

<a id="sym-877288"></a>

## UDMMaterialStage::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 193 · function

```
UDMMaterialComponent * UDMMaterialStage::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

AST · строки 193–231

```
196 Если (InPathSegment.GetToken() == SourcePathToken)
198   Возвращает Source
201 Если (InPathSegment.GetToken() == InputsPathToken)
203   Объявляет — int32 InputIndex = INDEX_NONE;
204   Объявляет — FString InputType;
206   Если (InPathSegment.GetParameter(InputIndex))
208     Если (Inputs.IsValidIndex(InputIndex))
210       Возвращает Inputs[InputIndex]
213   Иначе
213     Если (InPathSegment.GetParameter(InputType))
215       Перебор — for (UDMMaterialStageInput* Input : Inputs)
217         Если (Input)
219           Объявляет — const FString InputClassName = Input->GetClass()->GetName();
221           Если (InputClassName.Equals(InputType) || InputClassName.Equals(UDMMaterialStageInput::StageInputPrefixStr + InputType))
223             Возвращает Input
230 Возвращает Super::GetSubComponentByPath(InPath, InPathSegment)
```

<a id="sym-877289"></a>

## UDMMaterialStage::GetLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 233 · function

```
UDMMaterialLayerObject * UDMMaterialStage::GetLayer() const
```

AST · строки 233–236

```
235 Возвращает Cast<UDMMaterialLayerObject>(GetOuterSafe())
```

<a id="sym-877290"></a>

## UDMMaterialStage::SetEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 238 · function

```
bool UDMMaterialStage::SetEnabled(bool bInEnabled)
```

AST · строки 238–250

```
240 Если (bEnabled == bInEnabled)
242   Возвращает false
245 Записывает в bEnabled значение bInEnabled
247 Вызывает Update(this, EDMUpdateType::Structure)
249 Возвращает true
```

<a id="sym-877291"></a>

## UDMMaterialStage::SetSource

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 252 · function

```
void UDMMaterialStage::SetSource(UDMMaterialStageSource * InSource)
```

AST · строки 252–289

```
254 Если (!IsComponentValid())
256   Завершает вызов без значения
259 Если (!bCanChangeSource)
261   Завершает вызов без значения
264 Если (Source)
266   Если (GUndo)
268     Вызывает Source->Modify()
271   Вызывает Source->SetComponentState(EDMComponentLifetimeState::Removed)
274 Записывает в Source значение InSource
276 Вызывает ResetInputConnectionMap()
278 Если (IsComponentAdded())
280   Если (GUndo)
282     Вызывает Source->Modify()
285   Вызывает Source->SetComponentState(EDMComponentLifetimeState::Added)
288 Вызывает Update(this, EDMUpdateType::Structure)
```

<a id="sym-877292"></a>

## UDMMaterialStage::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 291 · function

```
FText UDMMaterialStage::GetComponentDescription() const
```

AST · строки 291–302

```
293 Если (Source)
295   Если (Source->IsComponentValid())
297     Возвращает Source->GetStageDescription()
301 Возвращает LOCTEXT("StageDescription", "Material Stage")
```

<a id="sym-877293"></a>

## UDMMaterialStage::GetComponentIcon

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 304 · function

```
FSlateIcon UDMMaterialStage::GetComponentIcon() const
```

AST · строки 304–312

```
306 Если (Source && Source->IsComponentValid())
308   Возвращает Source->GetComponentIcon()
311 Возвращает Super::GetComponentIcon()
```

<a id="sym-877294"></a>

## UDMMaterialStage::GetSourceType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 314 · function

```
EDMValueType UDMMaterialStage::GetSourceType(const FDMMaterialStageConnectorChannel & InChannel) const
```

AST · строки 314–344

```
316 Если (InChannel.SourceIndex == FDMMaterialStageConnectorChannel::PREVIOUS_STAGE)
318   Объявляет — UDMMaterialLayerObject* Layer = GetLayer();
319   Вызывает check(Layer)
321   Объявляет — EDMMaterialPropertyType StageProperty = Layer->GetMaterialProperty();
322   Вызывает check(StageProperty != EDMMaterialPropertyType::None && StageProperty != EDMMaterialPropertyType::Any)
324   Объявляет — UDMMaterialLayerObject* PreviousLayer = Layer->GetPreviousLayer(StageProperty, EDMMaterialLayerStage::Base);
325   Вызывает check(PreviousLayer)
326   Вызывает check(PreviousLayer->GetStage(EDMMaterialLayerStage::Mask))
327   Вызывает check(PreviousLayer->GetStage(EDMMaterialLayerStage::Mask)->GetSource())
329   Объявляет — const TArray<FDMMaterialStageConnector>& OutputConnectors = PreviousLayer->GetStage(EDMMaterialLayerStage::Mask)->GetSource()->GetOutputConnectors();
330   Вызывает check(OutputConnectors.IsValidIndex(InChannel.OutputIndex))
332   Возвращает OutputConnectors[InChannel.OutputIndex].Type
334 Иначе
336   Объявляет — const int32 StageInputIdx = InChannel.SourceIndex - FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT;
337   Вызывает check(Inputs.IsValidIndex(StageInputIdx))
339   Объявляет — const TArray<FDMMaterialStageConnector>& OutputConnectors = Inputs[StageInputIdx]->GetOutputConnectors();
340   Вызывает check(OutputConnectors.IsValidIndex(InChannel.OutputIndex))
342   Возвращает OutputConnectors[InChannel.OutputIndex].Type
```

<a id="sym-877295"></a>

## UDMMaterialStage::IsInputMapped

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 346 · function

```
bool UDMMaterialStage::IsInputMapped(int32 InputIndex) const
```

AST · строки 346–362

```
348 Если (!InputConnectionMap.IsValidIndex(InputIndex))
350   Возвращает false
353 Перебор — for (const FDMMaterialStageConnectorChannel& Channel : InputConnectionMap[InputIndex].Channels)
355   Если (Channel.SourceIndex != FDMMaterialStageConnectorChannel::NO_SOURCE)
357     Возвращает true
361 Возвращает false
```

<a id="sym-877296"></a>

## UDMMaterialStage::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 364 · function

```
void UDMMaterialStage::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

AST · строки 364–397

```
366 Если (!FDMUpdateGuard::CanUpdate())
368   Завершает вызов без значения
371 Если (!IsComponentValid())
373   Завершает вызов без значения
376 Если (HasComponentBeenRemoved())
378   Завершает вызов без значения
381 Если (EnumHasAnyFlags(InUpdateType, EDMUpdateType::Structure))
383   Вызывает MarkComponentDirty()
384   Вызывает VerifyAllInputMaps()
387 Вызывает Super::Update(InSource, InUpdateType)
389 Если (UDMMaterialStage* NextStage = GetNextStage())
391   Вызывает NextStage->Update(InSource, InUpdateType)
393 Иначе
393   Если (UDMMaterialLayerObject* Layer = GetLayer())
395     Вызывает Layer->Update(InSource, InUpdateType)
```

<a id="sym-877297"></a>

## UDMMaterialStage::InputUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 399 · function

```
void UDMMaterialStage::InputUpdated(UDMMaterialStageInput * InInput,EDMUpdateType InUpdateType)
```

AST · строки 399–440

```
401 Если (!IsComponentValid())
403   Завершает вызов без значения
406 Объявляет — UDMMaterialStageThroughput* Throughput = Cast<UDMMaterialStageThroughput>(Source);
408 Если (!Throughput)
410   Завершает вызов без значения
413 Объявляет — int32 InputIdx = Inputs.Find(InInput);
415 Если (InputIdx == INDEX_NONE)
417   Завершает вызов без значения
420 Обновляет InputIdx операцией += с FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT
422 Цикл — for (int32 InputMapIdx = 0; InputMapIdx < Inputs.Num() && InputMapIdx < InputConnectionMap.Num(); ++InputMapIdx)
424   Объявляет — bool bIsUsedInInput = false;
426   Перебор — for (const FDMMaterialStageConnectorChannel& Channel : InputConnectionMap[InputMapIdx].Channels)
428     Если (Channel.SourceIndex == InputIdx)
430       Записывает в bIsUsedInInput значение true
431       Выходит из ближайшего цикла или switch — break;
435   Если (bIsUsedInInput)
437     Вызывает Throughput->OnInputUpdated(InputMapIdx, InUpdateType)
```

<a id="sym-877298"></a>

## UDMMaterialStage::ResetInputConnectionMap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 442 · function

```
void UDMMaterialStage::ResetInputConnectionMap()
```

AST · строки 442–450

```
444 Если (!IsComponentValid())
446   Завершает вызов без значения
449 Вызывает VerifyAllInputMaps()
```

<a id="sym-877299"></a>

## UDMMaterialStage::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 452 · function

```
void UDMMaterialStage::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

AST · строки 452–548

```
454 Если (!IsComponentValid() || !IsComponentAdded())
456   Завершает вызов без значения
459 Если (!IsValid(Source))
461   Вызывает UE_LOGF(LogDynamicMaterialEditor, Warning, "Stage with no source attempted to generate material expressions.")
462   Завершает вызов без значения
465 Если (InBuildState->HasStage(this))
467   Завершает вызов без значения
470 Объявляет — UDMMaterialLayerObject* Layer = GetLayer();
472 Если (!Layer)
474   Завершает вызов без значения
477 Объявляет — TArray<UMaterialExpression*> StageExpressions;
479 Вызывает Source->GenerateExpressions(InBuildState)
480 Объявляет — const TArray<UMaterialExpression*>& StageSourceExpressions = InBuildState->GetStageSourceExpressions(Source);
482 Если (!StageSourceExpressions.IsEmpty())
484   Если (UDMMaterialStageThroughput* Throughput = Cast<UDMMaterialStageThroughput>(Source))
486     Объявляет — const TArray<FDMMaterialStageConnector>& ThroughputInputs = Throughput->GetInputConnectors();
488     Цикл — for (int32 ThroughputInputIdx = 0; ThroughputInputIdx < ThroughputInputs.Num() && ThroughputInputIdx < InputConnectionMap.Num(); ++ThroughputInputIdx)
490       Объявляет — FDMMaterialStageConnectorChannel Channel;
491       Объявляет — TArray<UMaterialExpression*> Expressions;
493       Объявляет — const int32 OutputChannelOverride = Throughput->GetOutputChannelOverride(Channel.OutputIndex);
495       Если (OutputChannelOverride != INDEX_NONE)
497         Записывает в Channel.OutputChannel значение OutputChannelOverride
500       Объявляет — const int32 NodeOutputIndex = Throughput->ResolveInput( InBuildState, ThroughputInputIdx, Channel, Expressions );
507       Если (!Expressions.IsEmpty() && NodeOutputIndex != INDEX_NONE)
509         Вызывает StageExpressions.Append(Expressions)
511         Вызывает Throughput->ConnectOutputToInput( InBuildState, ThroughputInputIdx, ThroughputInputs[ThroughputInputIdx].Index, Expressions.Last(), NodeOutputIndex, Channel.OutputChannel )
523   Вызывает StageExpressions.Append(InBuildState->GetStageSourceExpressions(Source))
526 Если (InBuildState->GetPreviewObject() == this)
528   Объявляет — int32 OutputChannel = FDMMaterialStageConnectorChannel::WHOLE_CHANNEL;
529   Объявляет — int32 OutputIndex = 0;
531   Объявляет — const UDMMaterialStage* Stage = this;
533   Если (const UDMMaterialSubStage* SubStage = Cast<const UDMMaterialSubStage>(Stage))
535     Записывает в Stage значение SubStage->GetParentMostStage()
538   Вызывает Layer->ApplyEffects( InBuildState, Stage, StageExpressions, OutputChannel, OutputIndex )
547 Вызывает InBuildState->AddStageExpressions(this, StageExpressions)
```

<a id="sym-877300"></a>

## UDMMaterialStage::GetPreviousStagesPropertyMap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 550 · function

```
TMap<EDMMaterialPropertyType,UDMMaterialLayerObject * > UDMMaterialStage::GetPreviousStagesPropertyMap()
```

AST · строки 550–576

```
552 Объявляет — UDMMaterialLayerObject* Layer = GetLayer();
554 Если (!Layer)
556   Возвращает {}
559 Объявляет — UDMMaterialSlot* Slot = Layer->GetSlot();
560 Вызывает check(Slot)
562 Объявляет — TMap<EDMMaterialPropertyType, UDMMaterialLayerObject*> PropertyMap;
563 Объявляет — const TArray<TObjectPtr<UDMMaterialLayerObject>> Layers = Slot->GetLayers();
565 Перебор — for (UDMMaterialLayerObject* LayerIter : Layers)
567   Если (LayerIter == Layer)
569     Выходит из ближайшего цикла или switch — break;
572   Записывает в PropertyMap.FindOrAdd(LayerIter->GetMaterialProperty()) значение LayerIter
575 Возвращает PropertyMap
```

<a id="sym-877301"></a>

## UDMMaterialStage::GetPropertyMap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 578 · function

```
TMap<EDMMaterialPropertyType,UDMMaterialLayerObject * > UDMMaterialStage::GetPropertyMap()
```

AST · строки 578–604

```
580 Объявляет — UDMMaterialLayerObject* Layer = GetLayer();
582 Если (!Layer)
584   Возвращает {}
587 Объявляет — UDMMaterialSlot* Slot = Layer->GetSlot();
588 Вызывает check(Slot)
590 Объявляет — TMap<EDMMaterialPropertyType, UDMMaterialLayerObject*> PropertyMap;
591 Объявляет — const TArray<TObjectPtr<UDMMaterialLayerObject>> Layers = Slot->GetLayers();
593 Перебор — for (UDMMaterialLayerObject* LayerIter : Layers)
595   Записывает в PropertyMap.FindOrAdd(LayerIter->GetMaterialProperty()) значение LayerIter
597   Если (Layer->HasValidStage(this))
599     Выходит из ближайшего цикла или switch — break;
603 Возвращает PropertyMap
```

<a id="sym-877302"></a>

## UDMMaterialStage::RemoveUnusedInputs

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 606 · function

```
void UDMMaterialStage::RemoveUnusedInputs()
```

AST · строки 606–670

```
608 Если (!IsComponentValid())
610   Завершает вызов без значения
613 Объявляет — TArray<UDMMaterialStageInput*> UnusedInputs = Inputs;
615 Перебор — for (const FDMMaterialStageConnection& Connection : InputConnectionMap)
617   Перебор — for (const FDMMaterialStageConnectorChannel& Channel : Connection.Channels)
619     Если (Channel.SourceIndex == 0)
621       Переходит к следующей итерации — continue;
624     Объявляет — const int32 InputIdx = Channel.SourceIndex - FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT;
626     Если (!Inputs.IsValidIndex(InputIdx))
628       Переходит к следующей итерации — continue;
631     Вызывает UnusedInputs.Remove(Inputs[InputIdx])
635 Перебор — for (UDMMaterialStageInput* Input : UnusedInputs)
637   Объявляет — int32 InputIdx;
639   Если (!Inputs.Find(Input, InputIdx))
641     Переходит к следующей итерации — continue;
644   Обновляет InputIdx операцией += с FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT
646   Перебор — for (FDMMaterialStageConnection& Connection : InputConnectionMap)
648     Цикл — for (int32 ChannelIdx = 0; ChannelIdx < Connection.Channels.Num(); ++ChannelIdx)
651       Если (Connection.Channels[ChannelIdx].SourceIndex == InputIdx)
653         Вызывает Connection.Channels.RemoveAt(ChannelIdx)
654         Операция — --ChannelIdx
655         Переходит к следующей итерации — continue;
658       Если (Connection.Channels[ChannelIdx].SourceIndex > InputIdx)
660         Обновляет Connection.Channels[ChannelIdx].SourceIndex операцией -= с 1
665   Обновляет InputIdx операцией -= с FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT
666   Вызывает Inputs.RemoveAt(InputIdx)
668   Вызывает Input->SetComponentState(EDMComponentLifetimeState::Removed)
```

<a id="sym-877303"></a>

## UDMMaterialStage::ChangeInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 672 · function

```
UDMMaterialStageInput * UDMMaterialStage::ChangeInput(TSubclassOf<UDMMaterialStageInput> InInputClass,int32 InInputIdx,int32 InInputChannel,int32 InOutputIdx,int32 InOutputChannel,FInputInitFunctionPtr InPreInit)
```

AST · строки 672–716

```
675 Вызывает check(Source)
677 Объявляет — UDMMaterialStageThroughput* Throughput = Cast<UDMMaterialStageThroughput>(Source);
678 Вызывает check(Throughput)
680 Объявляет — const TArray<FDMMaterialStageConnector>& InputConnectors = Throughput->GetInputConnectors();
681 Вызывает check(InputConnectors.IsValidIndex(InInputIdx))
683 Вызывает check(InInputClass.Get())
684 Вызывает check(!InInputClass->HasAnyClassFlags(UE::DynamicMaterial::InvalidClassFlags))
686 Если (UDMMaterialStageThroughput* ThroughputCDO = Cast<UDMMaterialStageThroughput>(InInputClass->GetDefaultObject(true)))
688   Вызывает check(!ThroughputCDO->IsInputRequired() || ThroughputCDO->AllowsNestedInputs())
690   Объявляет — const TArray<FDMMaterialStageConnector>& OutputConnectors = ThroughputCDO->GetOutputConnectors();
691   Вызывает check(Throughput->CanInputConnectTo(InInputIdx, OutputConnectors[InOutputIdx], InOutputChannel))
694 Объявляет — UDMMaterialStageInput* NewInput = NewObject<UDMMaterialStageInput>(this, InInputClass, NAME_None, RF_Transactional);
695 Вызывает check(NewInput)
697 Если (InPreInit)
699   Вызывает InPreInit(this, NewInput)
702 Вызывает AddInput(NewInput)
704 Вызывает UpdateInputMap( InInputIdx, FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT + Inputs.Num() - 1, InInputChannel, InOutputIdx, InOutputChannel, EDMMaterialPropertyType::None )
713 Вызывает Throughput->OnPostInputAdded(InInputIdx)
715 Возвращает NewInput
```

<a id="sym-877304"></a>

## UDMMaterialStage::ChangeInput_PreviousStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 718 · function

```
UDMMaterialStageSource * UDMMaterialStage::ChangeInput_PreviousStage(int32 InInputIdx,int32 InInputChannel,EDMMaterialPropertyType InPreviousStageProperty,int32 InOutputIdx,int32 InOutputChannel)
```

AST · строки 718–768

```
720 Вызывает check(Source)
722 Объявляет — UDMMaterialStageThroughput* Throughput = Cast<UDMMaterialStageThroughput>(Source);
723 Вызывает check(Throughput)
725 Объявляет — const TArray<FDMMaterialStageConnector>& InputConnectors = Throughput->GetInputConnectors();
726 Вызывает check(InputConnectors.IsValidIndex(InInputIdx))
728 Объявляет — UDMMaterialLayerObject* Layer = GetLayer();
729 Вызывает check(Layer)
731 Объявляет — EDMMaterialPropertyType StageProperty = Layer->GetMaterialProperty();
732 Вызывает check(StageProperty != EDMMaterialPropertyType::None)
734 Объявляет — UDMMaterialLayerObject* PreviousLayer = Layer->GetPreviousLayer(StageProperty, EDMMaterialLayerStage::Base);
735 Объявляет — UDMMaterialStageSource* PreviousSource = nullptr;
737 Если (PreviousLayer)
739   Если (UDMMaterialStage* Stage = PreviousLayer->GetLastEnabledStage(EDMMaterialLayerStage::All))
741     Записывает в PreviousSource значение Stage->GetSource()
745 Если (PreviousSource)
747   Объявляет — const TArray<FDMMaterialStageConnector>& PreviousStageOutputs = PreviousSource->GetOutputConnectors();
748   Вызывает check(PreviousStageOutputs.IsValidIndex(InOutputIdx))
749   Вызывает check(Throughput->CanInputConnectTo(InInputIdx, PreviousStageOutputs[InOutputIdx], InOutputChannel))
751 Иначе
753   Вызывает check(InOutputIdx == 0)
754   Вызывает check(Throughput->GetInputConnectors().IsEmpty() == false)
755   Вызывает check(Throughput->GetInputConnectors()[0].IsCompatibleWith(EDMValueType::VT_Float3_RGB))
758 Вызывает UpdateInputMap( InInputIdx, FDMMaterialStageConnectorChannel::PREVIOUS_STAGE, InInputChannel, InOutputIdx, InOutputChannel, InPreviousStageProperty )
767 Возвращает PreviousSource
```

<a id="sym-877305"></a>

## UDMMaterialStage::UpdateInputMap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 770 · function

```
void UDMMaterialStage::UpdateInputMap(int32 InInputIdx,int32 InSourceIndex,int32 InInputChannel,int32 InOutputIdx,int32 InOutputChannel,EDMMaterialPropertyType InStageProperty)
```

AST · строки 770–871

```
773 Если (!IsComponentValid())
775   Завершает вызов без значения
778 Вызывает check(InSourceIndex != FDMMaterialStageConnectorChannel::PREVIOUS_STAGE || InStageProperty != EDMMaterialPropertyType::None)
779 Вызывает check(InSourceIndex >= 0 && InSourceIndex <= Inputs.Num())
781 Объявляет — const bool bMadeChanges = VerifyAllInputMaps();
782 Вызывает check(InputConnectionMap.IsValidIndex(InInputIdx))
784 Вызывает check(Source)
786 Объявляет — UDMMaterialStageThroughput* Throughput = Cast<UDMMaterialStageThroughput>(Source);
787 Вызывает check(Throughput)
789 Объявляет — const TArray<FDMMaterialStageConnector>& InputConnectors = Throughput->GetInputConnectors();
790 Вызывает check(InputConnectors.IsValidIndex(InInputIdx))
794 Если (InSourceIndex == FDMMaterialStageConnectorChannel::PREVIOUS_STAGE)
796   Объявляет — UDMMaterialLayerObject* Layer = GetLayer();
797   Вызывает check(Layer)
799   Объявляет — UDMMaterialLayerObject* PreviousLayer = Layer->GetPreviousLayer(InStageProperty, EDMMaterialLayerStage::Base);
800   Объявляет — UDMMaterialStageSource* PreviousSource = nullptr;
802   Если (PreviousLayer)
804     Если (UDMMaterialStage* Stage = PreviousLayer->GetLastEnabledStage(EDMMaterialLayerStage::All))
806       Записывает в PreviousSource значение Stage->GetSource()
810   Если (PreviousSource)
812     Объявляет — const TArray<FDMMaterialStageConnector>& PreviousStageOutputs = PreviousSource->GetOutputConnectors();
813     Вызывает check(PreviousStageOutputs.IsValidIndex(InOutputIdx))
814     Вызывает check(Throughput->CanInputConnectTo(InInputIdx, PreviousStageOutputs[InOutputIdx], InOutputChannel))
816   Иначе
818     Вызывает check(InOutputIdx == 0)
819     Вызывает check(Throughput->GetInputConnectors().IsEmpty() == false)
820     Вызывает check(Throughput->GetInputConnectors()[0].IsCompatibleWith(EDMValueType::VT_Float3_RGB))
823 Иначе
825   Объявляет — const int32 StageInputIdx = InSourceIndex - FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT;
826   Вызывает check(Inputs.IsValidIndex(StageInputIdx))
828   Объявляет — const TArray<FDMMaterialStageConnector>& StageInputOutputConnectors = Inputs[StageInputIdx]->GetOutputConnectors();
829   Вызывает check(StageInputOutputConnectors.IsValidIndex(InOutputIdx))
830   Вызывает check(Throughput->CanInputConnectTo(InInputIdx, StageInputOutputConnectors[InOutputIdx], InOutputChannel))
833 Объявляет — TArray<FDMMaterialStageConnectorChannel>& Channels = InputConnectionMap[InInputIdx].Channels;
834 Объявляет — const int32 ChannelIndex = UE::DynamicMaterialEditor::Private::ChannelBitToChannelIndex(InInputChannel);
835 Объявляет — const FDMMaterialStageConnectorChannel NewChannel = {InSourceIndex, InStageProperty, InOutputIdx, InOutputChannel};
838 Если (ChannelIndex == 0)
840   Если (!bMadeChanges && Channels.Num() == 1 && Channels[0] == NewChannel)
842     Завершает вызов без значения
845   Записывает в Channels значение {NewChannel}
848 Иначе
850   Если (!bMadeChanges && Channels.IsValidIndex(ChannelIndex) && Channels[ChannelIndex] == NewChannel)
852     Завершает вызов без значения
855   Если (!Channels.IsValidIndex(ChannelIndex))
857     Объявляет — const FDMMaterialStageConnectorChannel BlankChannel = {FDMMaterialStageConnectorChannel::NO_SOURCE, EDMMaterialPropertyType::None, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL};
859     Цикл — for (int32 NewIndex = Channels.Num(); NewIndex <= ChannelIndex; ++NewIndex)
861       Вызывает Channels.Add(BlankChannel)
865   Записывает в Channels[ChannelIndex] значение NewChannel
868 Вызывает RemoveUnusedInputs()
870 Вызывает Source->Update(this, EDMUpdateType::Structure | EDMUpdateType::AllowParentUpdate)
```

<a id="sym-877306"></a>

## UDMMaterialStage::FindIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 873 · function

```
int32 UDMMaterialStage::FindIndex() const
```

AST · строки 873–893

```
875 Объявляет — UDMMaterialLayerObject* Layer = GetLayer();
877 Если (!Layer)
879   Возвращает INDEX_NONE
882 Объявляет — const TArray<TObjectPtr<UDMMaterialStage>>& Stages = Layer->GetAllStages();
884 Цикл — for (int32 StageIndex = 0; StageIndex < Stages.Num(); ++StageIndex)
886   Если (Stages[StageIndex] == this)
888     Возвращает StageIndex
892 Возвращает INDEX_NONE
```

<a id="sym-877307"></a>

## UDMMaterialStage::GetPreviousStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 895 · function

```
UDMMaterialStage * UDMMaterialStage::GetPreviousStage() const
```

AST · строки 895–920

```
897 Объявляет — UDMMaterialLayerObject* Layer = GetLayer();
899 Если (!Layer)
901   Возвращает nullptr
904 Объявляет — TArray<UDMMaterialStage*> Stages = Layer->GetStages(EDMMaterialLayerStage::All);
905 Объявляет — int32 StageIndex = Stages.IndexOfByKey(this);
907 Если (StageIndex == INDEX_NONE)
909   Возвращает nullptr
912 Операция — --StageIndex
914 Если (Stages.IsValidIndex(StageIndex))
916   Возвращает Stages[StageIndex]
919 Возвращает nullptr
```

<a id="sym-877308"></a>

## UDMMaterialStage::GetNextStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 922 · function

```
UDMMaterialStage * UDMMaterialStage::GetNextStage() const
```

AST · строки 922–947

```
924 Объявляет — UDMMaterialLayerObject* Layer = GetLayer();
926 Если (!Layer)
928   Возвращает nullptr
931 Объявляет — TArray<UDMMaterialStage*> Stages = Layer->GetStages(EDMMaterialLayerStage::All);
932 Объявляет — int32 StageIndex = Stages.IndexOfByKey(this);
934 Если (StageIndex == INDEX_NONE)
936   Возвращает nullptr
939 Операция — ++StageIndex
941 Если (Stages.IsValidIndex(StageIndex))
943   Возвращает Stages[StageIndex]
946 Возвращает nullptr
```

<a id="sym-877309"></a>

## UDMMaterialStage::VerifyAllInputMaps

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 949 · function

```
bool UDMMaterialStage::VerifyAllInputMaps()
```

AST · строки 949–1000

```
951 Если (!IsComponentValid())
953   Возвращает false
956 Объявляет — bool bVerified = true;
958 Объявляет — UDMMaterialStageThroughput* Throughput = Cast<UDMMaterialStageThroughput>(Source);
960 Если (!Throughput)
962   Если (InputConnectionMap.Num() > 1)
964     Вызывает InputConnectionMap.Empty()
965     Записывает в bVerified значение false
968   Вызывает Inputs.Empty()
970   Возвращает bVerified
973 Объявляет — const TArray<FDMMaterialStageConnector>& ExpressionInputs = Throughput->GetInputConnectors();
975 Если (ExpressionInputs.IsEmpty())
977   Если (InputConnectionMap.Num() > 1)
979     Вызывает InputConnectionMap.Empty()
980     Записывает в bVerified значение false
983   Вызывает Inputs.Empty()
985   Возвращает bVerified
988 Если (InputConnectionMap.Num() != ExpressionInputs.Num())
990   Вызывает InputConnectionMap.SetNum(ExpressionInputs.Num())
991   Записывает в bVerified значение false
994 Цикл — for (int32 InputIdx = 0; InputIdx < InputConnectionMap.Num(); ++InputIdx)
996   Записывает в bVerified значение bVerified && VerifyInputMap(InputIdx)
999 Возвращает bVerified
```

<a id="sym-877310"></a>

## UDMMaterialStage::VerifyInputMap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 1002 · function

```
bool UDMMaterialStage::VerifyInputMap(int32 InInputIdx)
```

AST · строки 1002–1129

```
1004 Если (!IsComponentValid())
1006   Возвращает false
1009 Объявляет — bool bVerified = true;
1011 Объявляет — UDMMaterialStageThroughput* Throughput = Cast<UDMMaterialStageThroughput>(Source);
1013 Если (!Throughput)
1015   Если (!InputConnectionMap.IsEmpty())
1017     Вызывает InputConnectionMap.Empty()
1018     Записывает в bVerified значение false
1021   Вызывает Inputs.Empty()
1023   Возвращает bVerified
1026 Объявляет — const TArray<FDMMaterialStageConnector>& ExpressionInputs = Throughput->GetInputConnectors();
1028 Если (ExpressionInputs.IsEmpty())
1030   Если (!InputConnectionMap.IsEmpty())
1032     Вызывает InputConnectionMap.Empty()
1033     Записывает в bVerified значение false
1036   Вызывает Inputs.Empty()
1038   Возвращает bVerified
1041 Если (!InputConnectionMap.IsValidIndex(InInputIdx))
1043   Возвращает false
1046 Если (InputConnectionMap[InInputIdx].Channels.IsEmpty())
1048   Возвращает true
1051 Объявляет — UDMMaterialLayerObject* Layer = GetLayer();
1052 Вызывает check(Layer)
1054 Объявляет — EDMMaterialPropertyType StageProperty = Layer->GetMaterialProperty();
1055 Вызывает check(StageProperty != EDMMaterialPropertyType::None)
1057 Перебор — for (FDMMaterialStageConnectorChannel& Channel : InputConnectionMap[InInputIdx].Channels)
1059   Объявляет — bool bValidConnectionMap = false;
1061   Если (Channel.SourceIndex == FDMMaterialStageConnectorChannel::NO_SOURCE)
1063     Переходит к следующей итерации — continue;
1067   Если (Channel.SourceIndex == FDMMaterialStageConnectorChannel::PREVIOUS_STAGE)
1069     Если (UDMMaterialLayerObject* PreviousLayerAndStage = Layer->GetPreviousLayer(StageProperty, EDMMaterialLayerStage::Base))
1071       Вызывает check(PreviousLayerAndStage->GetStage(EDMMaterialLayerStage::Mask))
1073       Если (UDMMaterialStageSource* PreviousStageSource = PreviousLayerAndStage->GetStage(EDMMaterialLayerStage::Mask)->GetSource())
1075         Объявляет — const TArray<FDMMaterialStageConnector>& PreviousStageOutputConnectors = PreviousStageSource->GetOutputConnectors();
1077         Если (PreviousStageOutputConnectors.IsValidIndex(Channel.OutputIndex) && Throughput->CanInputConnectTo(InInputIdx, PreviousStageOutputConnectors[Channel.OutputIndex], Channel.OutputChannel))
1081           Записывает в bValidConnectionMap значение true
1087   Иначе
1089     Объявляет — const int32 StageInputIdx = Channel.SourceIndex - FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT;
1091     Если (Inputs.IsValidIndex(StageInputIdx))
1093       Объявляет — const TArray<FDMMaterialStageConnector>& StageInputOutputConnectors = Inputs[StageInputIdx]->GetOutputConnectors();
1095       Если (StageInputOutputConnectors.IsValidIndex(Channel.OutputIndex) && Throughput->CanInputConnectTo(InInputIdx, StageInputOutputConnectors[Channel.OutputIndex], Channel.OutputChannel))
1098         Записывает в bValidConnectionMap значение true
1104   Если (!bValidConnectionMap)
1106     Записывает в Channel.SourceIndex значение FDMMaterialStageConnectorChannel::NO_SOURCE
1107     Записывает в bVerified значение false
1111 Объявляет — bool bFoundSource = false;
1113 Перебор — for (const FDMMaterialStageConnectorChannel& Channel : InputConnectionMap[InInputIdx].Channels)
1115   Если (Channel.SourceIndex != FDMMaterialStageConnectorChannel::NO_SOURCE)
1117     Записывает в bFoundSource значение true
1118     Выходит из ближайшего цикла или switch — break;
1123 Если (!bFoundSource)
1125   Вызывает InputConnectionMap[InInputIdx].Channels.Empty()
1128 Возвращает bVerified
```

<a id="sym-877311"></a>

## UDMMaterialStage::ChangeSource

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 1131 · function

```
UDMMaterialStageSource * UDMMaterialStage::ChangeSource(TSubclassOf<UDMMaterialStageSource> InSourceClass,FSourceInitFunctionPtr InPreInit)
```

AST · строки 1131–1152

```
1133 Если (!bCanChangeSource)
1135   Возвращает nullptr
1138 Вызывает check(InSourceClass)
1139 Вызывает check(!InSourceClass->HasAnyClassFlags(UE::DynamicMaterial::InvalidClassFlags))
1141 Объявляет — UDMMaterialStageSource* NewSource = NewObject<UDMMaterialStageSource>(this, InSourceClass, NAME_None, RF_Transactional);
1142 Вызывает check(NewSource)
1144 Если (InPreInit)
1146   Вызывает InPreInit(this, NewSource)
1149 Вызывает SetSource(NewSource)
1151 Возвращает NewSource
```

<a id="sym-877312"></a>

## UDMMaterialStage::IsCompatibleWithPreviousStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 1154 · function

```
bool UDMMaterialStage::IsCompatibleWithPreviousStage(const UDMMaterialStage * InPreviousStage) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1154–1157

```
1156 Возвращает true
```

<a id="sym-877313"></a>

## UDMMaterialStage::IsCompatibleWithNextStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 1159 · function

```
bool UDMMaterialStage::IsCompatibleWithNextStage(const UDMMaterialStage * InNextStage) const
```

AST · строки 1159–1167

```
1161 Если (!InNextStage)
1163   Возвращает true
1166 Возвращает InNextStage->IsCompatibleWithPreviousStage(this)
```

<a id="sym-877314"></a>

## UDMMaterialStage::AddInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 1169 · function

```
void UDMMaterialStage::AddInput(UDMMaterialStageInput * InNewInput)
```

AST · строки 1169–1191

```
1171 Если (!IsComponentValid())
1173   Завершает вызов без значения
1176 Вызывает check(InNewInput)
1177 Вызывает check(InNewInput->GetStage() == this)
1179 Вызывает Inputs.Add(InNewInput)
1180 Вызывает InputConnectionMap.Add(FDMMaterialStageConnection())
1182 Если (HasComponentBeenAdded())
1184   Если (GUndo)
1186     Вызывает InNewInput->Modify()
1189   Вызывает InNewInput->SetComponentState(EDMComponentLifetimeState::Added)
```

<a id="sym-877315"></a>

## UDMMaterialStage::RemoveInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 1193 · function

```
void UDMMaterialStage::RemoveInput(UDMMaterialStageInput * InInput)
```

AST · строки 1193–1226

```
1195 Если (!IsComponentValid())
1197   Завершает вызов без значения
1200 Вызывает check(InInput)
1201 Вызывает check(InInput->GetStage() == this)
1203 Объявляет — bool bFound = false;
1205 Цикл — for (int32 InputIdx = 0; InputIdx < Inputs.Num(); ++InputIdx)
1207   Если (Inputs[InputIdx] == InInput)
1209     Вызывает Inputs.RemoveAt(InputIdx)
1210     Вызывает InputConnectionMap.RemoveAt(InputIdx)
1211     Записывает в bFound значение true
1212     Выходит из ближайшего цикла или switch — break;
1216 Вызывает check(bFound)
1218 Если (GUndo)
1220   Вызывает InInput->Modify()
1223 Вызывает InInput->SetComponentState(EDMComponentLifetimeState::Removed)
1225 Вызывает Update(this, EDMUpdateType::Structure)
```

<a id="sym-877316"></a>

## UDMMaterialStage::RemoveAllInputs

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 1228 · function

```
void UDMMaterialStage::RemoveAllInputs()
```

AST · строки 1228–1248

```
1230 Если (Inputs.IsEmpty())
1232   Завершает вызов без значения
1235 Перебор — for (UDMMaterialStageInput* Input : Inputs)
1237   Если (GUndo)
1239     Вызывает Input->Modify()
1242   Вызывает Input->SetComponentState(EDMComponentLifetimeState::Removed)
1245 Вызывает Inputs.Empty()
1247 Вызывает Update(this, EDMUpdateType::Structure)
```

<a id="sym-877317"></a>

## UDMMaterialStage::FindInputChannel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 1250 · function

```
const FDMMaterialStageConnectorChannel * UDMMaterialStage::FindInputChannel(UDMMaterialStageInput * InStageInput)
```

AST · строки 1250–1275

```
1252 Вызывает check(InStageInput)
1254 Объявляет — int32 InputIdx = Inputs.Find(InStageInput);
1256 Если (InputIdx == INDEX_NONE)
1258   Возвращает nullptr
1261 Обновляет InputIdx операцией += с FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT
1263 Перебор — for (const FDMMaterialStageConnection& Connection : InputConnectionMap)
1265   Перебор — for (const FDMMaterialStageConnectorChannel& Channel : Connection.Channels)
1267     Если (Channel.SourceIndex == InputIdx)
1269       Возвращает &Channel
1274 Возвращает nullptr
```

<a id="sym-877318"></a>

## UDMMaterialStage::PostEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 1277 · function

```
void UDMMaterialStage::PostEditUndo()
```

AST · строки 1277–1297

```
1279 Вызывает Super::PostEditUndo()
1281 Если (!IsComponentValid())
1283   Завершает вызов без значения
1286 Объявляет — UDMMaterialLayerObject* Layer = GetLayer();
1288 Если (!Layer)
1290   Вызывает SetComponentState(EDMComponentLifetimeState::Removed)
1291   Завершает вызов без значения
1294 Вызывает MarkComponentDirty()
1296 Вызывает Update(this, EDMUpdateType::Structure)
```

<a id="sym-877319"></a>

## UDMMaterialStage::GeneratePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStage.cpp, строка 1299 · function

```
void UDMMaterialStage::GeneratePreviewMaterial(UMaterial * InPreviewMaterial)
```

AST · строки 1299–1334

```
1301 Если (!IsComponentValid())
1303   Завершает вызов без значения
1306 Если (!Source)
1308   Завершает вызов без значения
1311 Вызывает UE_LOGF(LogDynamicMaterialEditor, Display, "Building Material Designer Stage Preview (%ls)...", *GetName())
1313 Объявляет — UDMMaterialLayerObject* Layer = GetLayer();
1314 Вызывает check(Layer)
1316 Объявляет — UDMMaterialSlot* Slot = Layer->GetSlot();
1317 Вызывает check(Slot)
1319 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = Slot->GetMaterialModelEditorOnlyData();
1320 Вызывает check(ModelEditorOnlyData)
1322 Объявляет — UDynamicMaterialModel* MaterialModel = ModelEditorOnlyData->GetMaterialModel();
1323 Вызывает check(MaterialModel)
1325 Записывает в InPreviewMaterial->GetEditorOnlyData()->EmissiveColor.Expression значение nullptr
1326 Записывает в InPreviewMaterial->GetEditorOnlyData()->EmissiveColor.OutputIndex значение 0
1328 Объявляет — const bool bGenerateSuccess = Source->GenerateStagePreviewMaterial( this, InPreviewMaterial, InPreviewMaterial->GetEditorOnlyData()->EmissiveColor.Expression, InPreviewMaterial->GetEditorOnlyData()->EmissiveColor.OutputIndex );
```

<a id="sym-877320"></a>

## UDMMaterialStageBlend::UDMMaterialStageBlend

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 29 · function

```
UDMMaterialStageBlend::UDMMaterialStageBlend()
```

AST · строки 29–32

```
30 Инициализирует — : UDMMaterialStageBlend(FText::GetEmpty(), FText::GetEmpty())
31 Пустое тело функции.
```

<a id="sym-877321"></a>

## UDMMaterialStageBlend::UDMMaterialStageBlend

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 34 · function

```
UDMMaterialStageBlend::UDMMaterialStageBlend(const FText & InName,const FText & InDescription)
```

AST · строки 34–50

```
35 Инициализирует — : UDMMaterialStageThroughput(InName) , BlendDescription(InDescription)
38 Записывает в bInputRequired значение true
39 Записывает в bAllowNestedInputs значение true
41 Записывает в BaseChannelOverride значение EAvaColorChannel::None
43 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialStageBlend, BaseChannelOverride))
45 Вызывает InputConnectors.Add({InputAlpha, LOCTEXT("Opacity", "Opacity"), EDMValueType::VT_Float1})
46 Вызывает InputConnectors.Add({InputA, LOCTEXT("PreviousStage", "Previous Stage"), EDMValueType::VT_Float3_RGB})
47 Вызывает InputConnectors.Add({InputB, LOCTEXT("Base", "Base"), EDMValueType::VT_Float3_RGB})
49 Вызывает OutputConnectors.Add({0, LOCTEXT("Blend", "Blend"), EDMValueType::VT_Float3_RGB})
```

<a id="sym-877322"></a>

## UDMMaterialStageBlend::CanUseBaseChannelOverride

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 52 · function

```
bool UDMMaterialStageBlend::CanUseBaseChannelOverride() const
```

AST · строки 52–55

```
54 Возвращает GetDefaultBaseChannelOverrideOutputIndex() != INDEX_NONE
```

<a id="sym-877323"></a>

## UDMMaterialStageBlend::GetBaseChannelOverride

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 57 · function

```
EAvaColorChannel UDMMaterialStageBlend::GetBaseChannelOverride() const
```

AST · строки 57–66

```
59 Если (CanUseBaseChannelOverride())
61   Вызывает PullBaseChannelOverride()
62   Возвращает BaseChannelOverride
65 Возвращает EAvaColorChannel::None
```

<a id="sym-877324"></a>

## UDMMaterialStageBlend::SetBaseChannelOverride

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 68 · function

```
void UDMMaterialStageBlend::SetBaseChannelOverride(EAvaColorChannel InMaskChannel)
```

AST · строки 68–84

```
70 Если (!CanUseBaseChannelOverride())
72   Завершает вызов без значения
75 Если (GetBaseChannelOverride() == InMaskChannel)
77   Завершает вызов без значения
80 Записывает в BaseChannelOverride значение InMaskChannel
81 Вызывает PushBaseChannelOverride()
83 Вызывает Update(this, EDMUpdateType::Structure)
```

<a id="sym-877325"></a>

## UDMMaterialStageBlend::GetBlendDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 86 · function

```
const FText & UDMMaterialStageBlend::GetBlendDescription() const
```

Границы Ctags · строки 86–89

```
88 Возвращает BlendDescription
```

<a id="sym-877326"></a>

## UDMMaterialStageBlend::BlendOpacityLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 91 · function

```
void UDMMaterialStageBlend::BlendOpacityLayer(const TSharedRef<FDMMaterialBuildState> & InBuildState,UMaterialExpression * InBaseLayerOpacityExpression,int32 InBaseOutputIndex,int32 InBaseOutputChannel,UMaterialExpression * InMyLayerOpacityExpression,int32 InMyOutputIndex,int32 InMyOutputChannel,TArray<UMaterialExpression * > & OutAddedExpressions,int32 & OutOutputIndex,int32 & OutOutputChannel) const
```

AST · строки 91–98

```
96 Вызывает CreateBlendOpacityLayer<UMaterialExpressionMax>(InBuildState, InBaseLayerOpacityExpression, InBaseOutputIndex, InBaseOutputChannel, InMyLayerOpacityExpression, InMyOutputIndex, InMyOutputChannel, OutAddedExpressions, OutOutputIndex, OutOutputChannel)
```

<a id="sym-877327"></a>

## UDMMaterialStageBlend::GetOpacityValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 100 · function

```
UDMMaterialStageInputValue * UDMMaterialStageBlend::GetOpacityValue(UDMMaterialStage * InStage) const
```

AST · строки 100–123

```
102 Если (!InStage)
104   Возвращает nullptr
107 Объявляет — const TArray<UDMMaterialStageInput*>& StageInputs = InStage->GetInputs();
108 Объявляет — const TArray<FDMMaterialStageConnection>& InputConnectionMap = InStage->GetInputConnectionMap();
110 Объявляет — constexpr int32 OpacityIndex = 0;
112 Если (InputConnectionMap.IsValidIndex(OpacityIndex) && !InputConnectionMap[OpacityIndex].Channels.IsEmpty())
114   Если (InputConnectionMap[OpacityIndex].Channels[0].SourceIndex >= FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT)
116     Объявляет — const int32 StageInputIndex = InputConnectionMap[OpacityIndex].Channels[0].SourceIndex - FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT;
118     Возвращает Cast<UDMMaterialStageInputValue>(StageInputs[StageInputIndex])
122 Возвращает nullptr
```

<a id="sym-877328"></a>

## UDMMaterialStageBlend::GetDefaultBaseChannelOverrideOutputIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 125 · function

```
int32 UDMMaterialStageBlend::GetDefaultBaseChannelOverrideOutputIndex() const
```

AST · строки 125–145

```
127 Объявляет — UDMMaterialStageInput* StageInputB = GetInputB();
129 Если (!StageInputB)
131   Возвращает INDEX_NONE
134 Объявляет — const TArray<FDMMaterialStageConnector>& MaskInputOutputConnectors = StageInputB->GetOutputConnectors();
136 Цикл — for (int32 Index = 0; Index < MaskInputOutputConnectors.Num(); ++Index)
138   Если (UDMValueDefinitionLibrary::GetValueDefinition(MaskInputOutputConnectors[Index].Type).GetFloatCount() > 1)
140     Возвращает Index
144 Возвращает INDEX_NONE
```

<a id="sym-877329"></a>

## UDMMaterialStageBlend::IsValidBaseChannelOverrideOutputIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 147 · function

```
bool UDMMaterialStageBlend::IsValidBaseChannelOverrideOutputIndex(int32 InIndex) const
```

AST · строки 147–164

```
149 Объявляет — UDMMaterialStageInput* StageInputB = GetInputB();
151 Если (!StageInputB)
153   Возвращает false
156 Объявляет — const TArray<FDMMaterialStageConnector>& MaskInputOutputConnectors = StageInputB->GetOutputConnectors();
158 Если (!MaskInputOutputConnectors.IsValidIndex(InIndex))
160   Возвращает false
163 Возвращает UDMValueDefinitionLibrary::GetValueDefinition(MaskInputOutputConnectors[InIndex].Type).GetFloatCount() > 1
```

<a id="sym-877330"></a>

## UDMMaterialStageBlend::PullBaseChannelOverride

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 166 · function

```
void UDMMaterialStageBlend::PullBaseChannelOverride() const
```

AST · строки 166–215

```
168 Записывает в BaseChannelOverride значение EAvaColorChannel::None
170 Если (!CanUseBaseChannelOverride())
172   Завершает вызов без значения
175 Объявляет — UDMMaterialStage* Stage = GetStage();
177 Если (!Stage)
179   Завершает вызов без значения
182 Объявляет — const TArray<FDMMaterialStageConnection>& InputMap = Stage->GetInputConnectionMap();
184 Если (!InputMap.IsValidIndex(UDMMaterialStageBlend::InputB) || !InputMap[UDMMaterialStageBlend::InputB].Channels.IsValidIndex(0))
187   Завершает вызов без значения
190 Объявляет — TArray<UDMMaterialStageInput*> Inputs = Stage->GetInputs();
191 Объявляет — const FDMMaterialStageConnectorChannel& MaskConnectorChannel = InputMap[UDMMaterialStageBlend::InputB].Channels[0];
193 Выбор ветви — switch (MaskConnectorChannel.OutputChannel)
195   Ветка FDMMaterialStageConnectorChannel::FIRST_CHANNEL
196     Записывает в BaseChannelOverride значение EAvaColorChannel::Red
197     Выходит из ближайшего цикла или switch — break;
199   Ветка FDMMaterialStageConnectorChannel::SECOND_CHANNEL
200     Записывает в BaseChannelOverride значение EAvaColorChannel::Green
201     Выходит из ближайшего цикла или switch — break;
203   Ветка FDMMaterialStageConnectorChannel::THIRD_CHANNEL
204     Записывает в BaseChannelOverride значение EAvaColorChannel::Blue
205     Выходит из ближайшего цикла или switch — break;
207   Ветка FDMMaterialStageConnectorChannel::FOURTH_CHANNEL
208     Записывает в BaseChannelOverride значение EAvaColorChannel::Alpha
209     Выходит из ближайшего цикла или switch — break;
211   Ветка default
213     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-877331"></a>

## UDMMaterialStageBlend::PushBaseChannelOverride

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 217 · function

```
void UDMMaterialStageBlend::PushBaseChannelOverride()
```

AST · строки 217–279

```
219 Объявляет — UDMMaterialStage* Stage = GetStage();
221 Если (!Stage)
223   Завершает вызов без значения
226 Если (!CanUseBaseChannelOverride())
228   Завершает вызов без значения
231 Объявляет — const TArray<FDMMaterialStageConnection>& InputMap = Stage->GetInputConnectionMap();
233 Если (!InputMap.IsValidIndex(UDMMaterialStageBlend::InputB) || !InputMap[UDMMaterialStageBlend::InputB].Channels.IsValidIndex(0))
236   Завершает вызов без значения
239 Объявляет — TArray<UDMMaterialStageInput*> Inputs = Stage->GetInputs();
240 Объявляет — const FDMMaterialStageConnectorChannel& MaskConnectorChannel = InputMap[UDMMaterialStageBlend::InputB].Channels[0];
241 Объявляет — const int32 MaskInputIdx = MaskConnectorChannel.SourceIndex - FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT;
243 Если (!Inputs.IsValidIndex(MaskInputIdx))
245   Завершает вызов без значения
248 Объявляет — const int32 OutputIndex = IsValidBaseChannelOverrideOutputIndex(MaskConnectorChannel.OutputIndex) ? MaskConnectorChannel.OutputIndex : GetDefaultBaseChannelOverrideOutputIndex();
252 Объявляет — int32 OutputChannel;
254 Выбор ветви — switch (BaseChannelOverride)
256   Ветка EAvaColorChannel::Red
257     Записывает в OutputChannel значение FDMMaterialStageConnectorChannel::FIRST_CHANNEL
258     Выходит из ближайшего цикла или switch — break;
260   Ветка EAvaColorChannel::Green
261     Записывает в OutputChannel значение FDMMaterialStageConnectorChannel::SECOND_CHANNEL
262     Выходит из ближайшего цикла или switch — break;
264   Ветка EAvaColorChannel::Blue
265     Записывает в OutputChannel значение FDMMaterialStageConnectorChannel::THIRD_CHANNEL
266     Выходит из ближайшего цикла или switch — break;
268   Ветка EAvaColorChannel::Alpha
269     Записывает в OutputChannel значение FDMMaterialStageConnectorChannel::FOURTH_CHANNEL
270     Выходит из ближайшего цикла или switch — break;
272   Ветка default
273     Записывает в OutputChannel значение FDMMaterialStageConnectorChannel::WHOLE_CHANNEL
274     Выходит из ближайшего цикла или switch — break;
277 Вызывает Stage->UpdateInputMap(UDMMaterialStageBlend::InputB, MaskConnectorChannel.SourceIndex, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, OutputIndex, OutputChannel, MaskConnectorChannel.MaterialProperty)
```

<a id="sym-877332"></a>

## UDMMaterialStageBlend::CreateStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 281 · function

```
UDMMaterialStage * UDMMaterialStageBlend::CreateStage(TSubclassOf<UDMMaterialStageBlend> InMaterialStageBlendClass,UDMMaterialLayerObject * InLayer)
```

AST · строки 281–304

```
283 Вызывает check(InMaterialStageBlendClass)
285 Вызывает GetAvailableBlends()
286 Вызывает check(Blends.Contains(TStrongObjectPtr<UClass>(InMaterialStageBlendClass.Get())))
288 Объявляет — const FDMUpdateGuard Guard;
290 Объявляет — UDMMaterialStage* NewStage = UDMMaterialStage::CreateMaterialStage(InLayer);
292 Объявляет — UDMMaterialStageBlend* SourceBlend = NewObject<UDMMaterialStageBlend>( NewStage, InMaterialStageBlendClass.Get(), NAME_None, RF_Transactional );
299 Вызывает check(SourceBlend)
301 Вызывает NewStage->SetSource(SourceBlend)
303 Возвращает NewStage
```

<a id="sym-877333"></a>

## UDMMaterialStageBlend::GetAvailableBlends

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 306 · function

```
const TArray<TStrongObjectPtr<UClass>> & UDMMaterialStageBlend::GetAvailableBlends()
```

Границы Ctags · строки 306–314

```
308 Если (Blends.IsEmpty())
310   Вызывает GenerateBlendList()
313 Возвращает Blends
```

<a id="sym-877334"></a>

## UDMMaterialStageBlend::GenerateBlendList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 316 · function

```
void UDMMaterialStageBlend::GenerateBlendList()
```

AST · строки 316–333

```
318 Вызывает Blends.Empty()
320 Объявляет — const TArray<TStrongObjectPtr<UClass>>& SourceList = UDMMaterialStageSource::GetAvailableSourceClasses();
322 Перебор — for (const TStrongObjectPtr<UClass>& SourceClass : SourceList)
324   Объявляет — UDMMaterialStageBlend* StageBlendCDO = Cast<UDMMaterialStageBlend>(SourceClass->GetDefaultObject(true));
326   Если (!StageBlendCDO)
328     Переходит к следующей итерации — continue;
331   Вызывает Blends.Add(SourceClass)
```

<a id="sym-877335"></a>

## UDMMaterialStageBlend::CanInputAcceptType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 335 · function

```
bool UDMMaterialStageBlend::CanInputAcceptType(int32 InputIndex,EDMValueType ValueType) const
```

AST · строки 335–350

```
337 Вызывает check(InputConnectors.IsValidIndex(InputIndex))
339 Если (InputIndex == InputAlpha)
341   Возвращает InputConnectors[InputIndex].IsCompatibleWith(ValueType)
344 Если (!UDMValueDefinitionLibrary::GetValueDefinition(ValueType).IsFloatType())
346   Возвращает false
349 Возвращает InputConnectors[InputIndex].IsCompatibleWith(ValueType)
```

<a id="sym-877336"></a>

## UDMMaterialStageBlend::GetMaskAlphaBlendNode

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 352 · function

```
void UDMMaterialStageBlend::GetMaskAlphaBlendNode(const TSharedRef<FDMMaterialBuildState> & InBuildState,UMaterialExpression * & OutExpression,int32 & OutOutputIndex,int32 & OutOutputChannel) const
```

AST · строки 352–361

```
355 Объявляет — FDMMaterialStageConnectorChannel Channel;
356 Объявляет — TArray<UMaterialExpression*> Expressions;
358 Записывает в OutOutputIndex значение ResolveInput(InBuildState, 0, Channel, Expressions)
359 Записывает в OutOutputChannel значение Channel.OutputChannel
360 Записывает в OutExpression значение Expressions.Last()
```

<a id="sym-877337"></a>

## UDMMaterialStageBlend::GenerateStagePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 363 · function

```
bool UDMMaterialStageBlend::GenerateStagePreviewMaterial(UDMMaterialStage * InStage,UMaterial * InPreviewMaterial,UMaterialExpression * & OutMaterialExpression,int32 & OutputIndex)
```

AST · строки 363–451

```
366 Вызывает check(InStage)
367 Вызывает check(InPreviewMaterial)
369 Объявляет — UDMMaterialLayerObject* Layer = InStage->GetLayer();
370 Вызывает check(Layer)
372 Объявляет — UDMMaterialSlot* Slot = Layer->GetSlot();
373 Вызывает check(Slot)
375 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = Slot->GetMaterialModelEditorOnlyData();
376 Вызывает check(ModelEditorOnlyData)
378 Объявляет — const TArray<FDMMaterialStageConnection>& InputConnectionMap = InStage->GetInputConnectionMap();
380 Если (!InputConnectionMap.IsValidIndex(InputB) || InputConnectionMap[InputB].Channels.Num() != 1)
383   Возвращает false
386 Объявляет — TSharedRef<FDMMaterialBuildState> BuildState = ModelEditorOnlyData->CreateBuildState(InPreviewMaterial);
387 Вызывает BuildState->SetPreviewObject(InStage)
389 Объявляет — UDMMaterialStageSource* PreviewSource = GetInputB();
391 Вызывает PreviewSource->GenerateExpressions(BuildState)
392 Объявляет — const TArray<UMaterialExpression*>& SourceExpressions = BuildState->GetStageSourceExpressions(PreviewSource);
394 Если (SourceExpressions.IsEmpty())
396   Возвращает false
399 Объявляет — UMaterialExpression* LastExpression = SourceExpressions.Last();
400 Записывает в OutputIndex значение InputConnectionMap[InputB].Channels[0].OutputIndex
403 Объявляет — const UDMMaterialStageSource* Source = nullptr;
405 Перебор — for (const TPair<const UDMMaterialStageSource*, TArray<UMaterialExpression*>>& Pair : BuildState->GetStageSourceMap())
407   Если (Pair.Value.IsEmpty())
409     Переходит к следующей итерации — continue;
412   Если (Pair.Value.Last() == LastExpression)
414     Записывает в Source значение Pair.Key
415     Выходит из ближайшего цикла или switch — break;
419 Если (Source && Source->GetOutputConnectors().IsValidIndex(OutputIndex))
421   Записывает в OutputIndex значение Source->GetOutputConnectors()[OutputIndex].Index
425 Если (InputConnectionMap[InputB].Channels[0].OutputChannel != FDMMaterialStageConnectorChannel::WHOLE_CHANNEL)
427   Объявляет — const int32 MaskedOutput = BuildState->GetBuildUtils().FindOutputForBitmask( LastExpression, InputConnectionMap[InputB].Channels[0].OutputChannel );
432   Если (MaskedOutput == INDEX_NONE)
434     Записывает в LastExpression значение BuildState->GetBuildUtils().CreateExpressionBitMask( LastExpression, OutputIndex, InputConnectionMap[InputB].Channels[0].OutputChannel )
440     Записывает в OutputIndex значение 0
442   Иначе
444     Записывает в OutputIndex значение MaskedOutput
448 Записывает в OutMaterialExpression значение LastExpression
450 Возвращает true
```

<a id="sym-877338"></a>

## UDMMaterialStageBlend::GetComponentIcon

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 453 · function

```
FSlateIcon UDMMaterialStageBlend::GetComponentIcon() const
```

AST · строки 453–461

```
455 Если (UDMMaterialStageInput* InputBValue = GetInputB())
457   Возвращает InputBValue->GetComponentIcon()
460 Возвращает Super::GetComponentIcon()
```

<a id="sym-877339"></a>

## UDMMaterialStageBlend::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 463 · function

```
void UDMMaterialStageBlend::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

AST · строки 463–468

```
465 Вызывает Super::Update(InSource, InUpdateType)
467 Вызывает PullBaseChannelOverride()
```

<a id="sym-877340"></a>

## UDMMaterialStageBlend::PostEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 470 · function

```
void UDMMaterialStageBlend::PostEditUndo()
```

AST · строки 470–475

```
472 Вызывает Super::PostEditUndo()
474 Вызывает PullBaseChannelOverride()
```

<a id="sym-877341"></a>

## UDMMaterialStageBlend::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 477 · function

```
void UDMMaterialStageBlend::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 477–487

```
479 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
481 Объявляет — static const FName BaseChannelOverrideName = GET_MEMBER_NAME_CHECKED(UDMMaterialStageBlend, BaseChannelOverride);
483 Если (InPropertyChangedEvent.GetPropertyName() == BaseChannelOverrideName)
485   Вызывает PushBaseChannelOverride()
```

<a id="sym-877342"></a>

## UDMMaterialStageBlend::NotifyPostChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 489 · function

```
void UDMMaterialStageBlend::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FEditPropertyChain * InPropertyThatChanged)
```

AST · строки 489–508

```
491 Если (!IsComponentValid())
493   Завершает вызов без значения
496 Объявляет — static const FName MaskChannelName = GET_MEMBER_NAME_CHECKED(UDMMaterialStageBlend, BaseChannelOverride);
498 Если (InPropertyChangedEvent.GetPropertyName() == MaskChannelName)
500   Вызывает PushBaseChannelOverride()
502 Иначе
504   Вызывает PullBaseChannelOverride()
507 Вызывает Super::NotifyPostChange(InPropertyChangedEvent, InPropertyThatChanged)
```

<a id="sym-877343"></a>

## UDMMaterialStageBlend::AddDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 510 · function

```
void UDMMaterialStageBlend::AddDefaultInput(int32 InInputIndex) const
```

AST · строки 510–616

```
512 Если (!IsComponentValid())
514   Завершает вызов без значения
517 Объявляет — UDMMaterialStage* Stage = GetStage();
518 Вызывает check(Stage)
520 Выбор ветви — switch (InInputIndex)
522   Ветка InputAlpha
524     Объявляет — UDMMaterialStageInputValue* InputValue = UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( Stage, InInputIndex, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, EDMValueType::VT_Float1, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL );
532     Вызывает check(InputValue)
534     Объявляет — UDMMaterialValueFloat1* Float1Value = Cast<UDMMaterialValueFloat1>(InputValue->GetValue());
535     Вызывает check(Float1Value)
537     Вызывает Float1Value->SetDefaultValue(1.f)
538     Вызывает Float1Value->ApplyDefaultValue()
539     Вызывает Float1Value->SetValueRange(FFloatInterval(0, 1))
540     Выходит из ближайшего цикла или switch — break;
543   Ветка InputA
545     Объявляет — UDMMaterialLayerObject* Layer = Stage->GetLayer();
546     Вызывает check(Layer)
548     Объявляет — EDMMaterialPropertyType StageProperty = Layer->GetMaterialProperty();
549     Вызывает check(StageProperty != EDMMaterialPropertyType::None)
551     Объявляет — UDMMaterialLayerObject* PreviousLayer = Layer->GetPreviousLayer(StageProperty, EDMMaterialLayerStage::Base);
553     Если (PreviousLayer)
555       Вызывает Stage->ChangeInput_PreviousStage( InInputIndex, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, StageProperty, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
563     Иначе
565       Объявляет — EDMMaterialPropertyType DefaultProperty = StageProperty;
567       Если (DefaultProperty == EDMMaterialPropertyType::None)
569         Если (UDMMaterialSlot* Slot = Layer->GetSlot())
571           Если (UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = Slot->GetMaterialModelEditorOnlyData())
573             Если (ModelEditorOnlyData->GetSlotForEnabledMaterialProperty(EDMMaterialPropertyType::BaseColor))
575               Записывает в DefaultProperty значение EDMMaterialPropertyType::BaseColor
577             Иначе
577               Если (ModelEditorOnlyData->GetSlotForEnabledMaterialProperty(EDMMaterialPropertyType::EmissiveColor))
579                 Записывает в DefaultProperty значение EDMMaterialPropertyType::EmissiveColor
585       Вызывает Stage->ChangeInput_PreviousStage( InInputIndex, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, DefaultProperty, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
595     Выходит из ближайшего цикла или switch — break;
598   Ветка InputB
599     Если (CanInputAcceptType(InInputIndex, EDMValueType::VT_Float3_RGB))
601       Вызывает UDMMaterialStageInputExpression::ChangeStageInput_Expression( Stage, UDMMaterialStageExpressionTextureSample::StaticClass(), InInputIndex, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
610     Выходит из ближайшего цикла или switch — break;
612   Ветка default
613     Вызывает checkNoEntry()
614     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-877344"></a>

## UDMMaterialStageBlend::CanChangeInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 618 · function

```
bool UDMMaterialStageBlend::CanChangeInput(int32 InputIndex) const
```

AST · строки 618–621

```
620 Возвращает (InputIndex == InputB)
```

<a id="sym-877345"></a>

## UDMMaterialStageBlend::CanChangeInputType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 623 · function

```
bool UDMMaterialStageBlend::CanChangeInputType(int32 InputIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 623–626

```
625 Возвращает false
```

<a id="sym-877346"></a>

## UDMMaterialStageBlend::IsInputVisible

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 628 · function

```
bool UDMMaterialStageBlend::IsInputVisible(int32 InputIndex) const
```

AST · строки 628–636

```
630 Если (InputIndex == InputA)
632   Возвращает false
635 Возвращает Super::IsInputVisible(InputIndex)
```

<a id="sym-877347"></a>

## UDMMaterialStageBlend::ResolveInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 638 · function

```
int32 UDMMaterialStageBlend::ResolveInput(const TSharedRef<FDMMaterialBuildState> & InBuildState,int32 InputIndex,FDMMaterialStageConnectorChannel & OutChannel,TArray<UMaterialExpression * > & OutExpressions) const
```

AST · строки 638–660

```
640 Объявляет — int32 NodeOutputIndex = Super::ResolveInput(InBuildState, InputIndex, OutChannel, OutExpressions);
642 Если (InputIndex == InputB)
644   Если (UDMMaterialStage* Stage = GetStage())
646     Если (UDMMaterialLayerObject* Layer = Stage->GetLayer())
648       Вызывает Layer->ApplyEffects( InBuildState, Stage, OutExpressions, OutChannel.OutputChannel, NodeOutputIndex )
659 Возвращает NodeOutputIndex
```

<a id="sym-877348"></a>

## UDMMaterialStageBlend::OnPostInputAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 662 · function

```
void UDMMaterialStageBlend::OnPostInputAdded(int32 InInputIdx)
```

AST · строки 662–670

```
664 Вызывает Super::OnPostInputAdded(InInputIdx)
666 Если (BaseChannelOverride != EAvaColorChannel::None)
668   Вызывает PushBaseChannelOverride()
```

<a id="sym-877349"></a>

## UDMMaterialStageBlend::GetStageDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 672 · function

```
FText UDMMaterialStageBlend::GetStageDescription() const
```

AST · строки 672–680

```
674 Если (UDMMaterialStageInput* StageInputB = GetInputB())
676   Возвращает StageInputB->GetComponentDescription()
679 Возвращает Super::GetStageDescription()
```

<a id="sym-877350"></a>

## UDMMaterialStageBlend::SupportsLayerMaskTextureUVLink

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 682 · function

```
bool UDMMaterialStageBlend::SupportsLayerMaskTextureUVLink() const
```

AST · строки 682–706

```
684 Объявляет — UDMMaterialStageInput* StageInputB = GetInputB();
686 Если (!StageInputB)
688   Возвращает false
691 Объявляет — UDMMaterialStageInputThroughput* InputThroughput = Cast<UDMMaterialStageInputThroughput>(StageInputB);
693 Если (!InputThroughput)
695   Возвращает false
698 Объявляет — UDMMaterialStageThroughput* Throughput = InputThroughput->GetMaterialStageThroughput();
700 Если (!Throughput)
702   Возвращает false
705 Возвращает Throughput->SupportsLayerMaskTextureUVLink()
```

<a id="sym-877351"></a>

## UDMMaterialStageBlend::GetLayerMaskLinkTextureUVInputExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 708 · function

```
FDMExpressionInput UDMMaterialStageBlend::GetLayerMaskLinkTextureUVInputExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

AST · строки 708–759

```
710 Объявляет — FDMExpressionInput ExpressionInput = {};
712 Объявляет — UDMMaterialStage* Stage = GetStage();
714 Если (!Stage)
716   Возвращает ExpressionInput
719 Объявляет — UDMMaterialStageInput* StageInputB = GetInputB();
721 Если (!StageInputB)
723   Возвращает ExpressionInput
726 Объявляет — UDMMaterialStageInputThroughput* InputThroughput = Cast<UDMMaterialStageInputThroughput>(StageInputB);
728 Если (!InputThroughput)
730   Возвращает ExpressionInput
733 Объявляет — UDMMaterialStageThroughput* Throughput = InputThroughput->GetMaterialStageThroughput();
735 Если (!Throughput)
737   Возвращает ExpressionInput
740 Объявляет — const TArray<FDMMaterialStageConnection>& InputConnections = Stage->GetInputConnectionMap();
742 Если (!InputConnections.IsValidIndex(InputB) || InputConnections[InputB].Channels.Num() != 1)
744   Возвращает ExpressionInput
747 Объявляет — FDMMaterialStageConnectorChannel Channel = InputConnections[InputB].Channels[0];
749 Записывает в ExpressionInput.OutputIndex значение ResolveLayerMaskTextureUVLinkInputImpl( InBuildState, StageInputB, Channel, ExpressionInput.OutputExpressions )
756 Записывает в ExpressionInput.OutputChannel значение Channel.OutputChannel
758 Возвращает ExpressionInput
```

<a id="sym-877352"></a>

## UDMMaterialStageBlend::GeneratePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 761 · function

```
void UDMMaterialStageBlend::GeneratePreviewMaterial(UMaterial * InPreviewMaterial)
```

AST · строки 761–852

```
763 Если (!IsComponentValid())
765   Завершает вызов без значения
768 Объявляет — UDMMaterialStage* Stage = GetStage();
769 Вызывает check(Stage)
771 Объявляет — UDMMaterialLayerObject* Layer = Stage->GetLayer();
772 Вызывает check(Layer)
774 Объявляет — UDMMaterialSlot* Slot = Layer->GetSlot();
775 Вызывает check(Slot)
777 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = Slot->GetMaterialModelEditorOnlyData();
778 Вызывает check(ModelEditorOnlyData)
780 Объявляет — UDynamicMaterialModel* MaterialModel = ModelEditorOnlyData->GetMaterialModel();
781 Вызывает check(MaterialModel)
783 Объявляет — const TArray<FDMMaterialStageConnection>& InputConnectionMap = Stage->GetInputConnectionMap();
784 Объявляет — const TArray<UDMMaterialStageInput*>& StageInputs = Stage->GetInputs();
785 Объявляет — TArray<UE::DynamicMaterialEditor::Private::FDMInputInputs> Inputs;
786 Объявляет — bool bHasStageInput = false;
788 Цикл — for (int32 InputIdx = 0; InputIdx < InputConnectors.Num(); ++InputIdx)
790   Объявляет — TArray<UDMMaterialStageInput*> ChannelInputs;
792   Если (!InputConnectionMap.IsValidIndex(InputIdx))
794     Переходит к следующей итерации — continue;
797   Вызывает ChannelInputs.SetNum(InputConnectionMap[InputIdx].Channels.Num())
798   Объявляет — bool bNonStageInput = false;
800   Цикл — for (int32 ChannelIdx = 0; ChannelIdx < InputConnectionMap[InputIdx].Channels.Num(); ++ChannelIdx)
802     Если (InputConnectionMap[InputIdx].Channels[ChannelIdx].SourceIndex == FDMMaterialStageConnectorChannel::PREVIOUS_STAGE)
804       Записывает в bHasStageInput значение true
805       Записывает в ChannelInputs[ChannelIdx] значение nullptr
806       Переходит к следующей итерации — continue;
809     Если (InputConnectionMap[InputIdx].Channels[ChannelIdx].SourceIndex >= FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT)
811       Объявляет — int32 StageInputIdx = InputConnectionMap[InputIdx].Channels[ChannelIdx].SourceIndex - FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT;
812       Записывает в ChannelInputs[ChannelIdx] значение StageInputs[StageInputIdx]
813       Записывает в bNonStageInput значение true
814       Переходит к следующей итерации — continue;
818   Если (ChannelInputs.IsEmpty())
820     Переходит к следующей итерации — continue;
823   Если (bNonStageInput)
825     Вызывает Inputs.Add({InputIdx, ChannelInputs})
829 Объявляет — TSharedRef<FDMMaterialBuildState> BuildState = ModelEditorOnlyData->CreateBuildState(InPreviewMaterial);
830 Вызывает BuildState->SetPreviewObject(this)
832 Если (!bHasStageInput || Inputs.IsEmpty())
834   Вызывает Stage->GenerateExpressions(BuildState)
835   Объявляет — UMaterialExpression* StageExpression = BuildState->GetLastStageExpression(Stage);
837   Вызывает BuildState->GetBuildUtils().UpdatePreviewMaterial( StageExpression, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 32 )
844 Иначе
846   Вызывает UE::DynamicMaterialEditor::Private::BuildExpressionInputs( BuildState, InputConnectionMap, Inputs )
```

<a id="sym-877353"></a>

## UDMMaterialStageBlend::GetInputAlpha

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 854 · function

```
UDMMaterialValueFloat1 * UDMMaterialStageBlend::GetInputAlpha() const
```

AST · строки 854–877

```
856 Если (UDMMaterialStage* Stage = GetStage())
858   Объявляет — const TArray<FDMMaterialStageConnection>& InputMap = Stage->GetInputConnectionMap();
860   Если (InputMap.IsValidIndex(InputAlpha) && InputMap[InputAlpha].Channels.IsValidIndex(0))
863     Объявляет — TArray<UDMMaterialStageInput*> Inputs = Stage->GetInputs();
864     Объявляет — int32 StageInputIdx = InputMap[InputAlpha].Channels[0].SourceIndex - FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT;
866     Если (Stage->GetInputs().IsValidIndex(StageInputIdx))
868       Если (UDMMaterialStageInputValue* InputValue = Cast<UDMMaterialStageInputValue>(Stage->GetInputs()[StageInputIdx]))
870         Возвращает Cast<UDMMaterialValueFloat1>(InputValue->GetValue())
876 Возвращает nullptr
```

<a id="sym-877354"></a>

## UDMMaterialStageBlend::GetInputB

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlend.cpp, строка 879 · function

```
UDMMaterialStageInput * UDMMaterialStageBlend::GetInputB() const
```

AST · строки 879–899

```
881 Если (UDMMaterialStage* Stage = GetStage())
883   Объявляет — const TArray<FDMMaterialStageConnection>& InputMap = Stage->GetInputConnectionMap();
885   Если (InputMap.IsValidIndex(InputB) && InputMap[InputB].Channels.IsValidIndex(0))
888     Объявляет — TArray<UDMMaterialStageInput*> Inputs = Stage->GetInputs();
889     Объявляет — int32 StageInputIdx = InputMap[InputB].Channels[0].SourceIndex - FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT;
891     Если (Stage->GetInputs().IsValidIndex(StageInputIdx))
893       Возвращает Stage->GetInputs()[StageInputIdx]
898 Возвращает nullptr
```

<a id="sym-877355"></a>

## UDMMaterialStageBlendFunction::UDMMaterialStageBlendFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlendFunction.cpp, строка 17 · function

```
UDMMaterialStageBlendFunction::UDMMaterialStageBlendFunction()
```

AST · строки 17–20

```
18 Инициализирует — : UDMMaterialStageBlendFunction(LOCTEXT("BlendFunction", "Blend Function"), FText::GetEmpty(), nullptr)
19 Пустое тело функции.
```

<a id="sym-877356"></a>

## UDMMaterialStageBlendFunction::UDMMaterialStageBlendFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlendFunction.cpp, строка 22 · function

```
UDMMaterialStageBlendFunction::UDMMaterialStageBlendFunction(const FText & InName,const FText & InDescription,UMaterialFunctionInterface * InMaterialFunction)
```

AST · строки 22–26

```
23 Инициализирует — : UDMMaterialStageBlend(InName, InDescription) , MaterialFunction(InMaterialFunction)
25 Пустое тело функции.
```

<a id="sym-877357"></a>

## UDMMaterialStageBlendFunction::UDMMaterialStageBlendFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlendFunction.cpp, строка 28 · function

```
UDMMaterialStageBlendFunction::UDMMaterialStageBlendFunction(const FText & InName,const FText & InDescription,const FName & InFunctionName,const FString & InFunctionPath)
```

AST · строки 28–33

```
29 Инициализирует — : UDMMaterialStageBlend(InName, InDescription) , MaterialFunction(FDMMaterialFunctionLibrary::Get().GetFunction(InFunctionName, InFunctionPath))
32 Вызывает check(MaterialFunction)
```

<a id="sym-877358"></a>

## UDMMaterialStageBlendFunction::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlendFunction.cpp, строка 35 · function

```
void UDMMaterialStageBlendFunction::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

AST · строки 35–57

```
37 Если (!IsComponentValid() || !IsComponentAdded())
39   Завершает вызов без значения
42 Если (InBuildState->HasStageSource(this))
44   Завершает вызов без значения
47 Если (!MaterialFunction)
49   Завершает вызов без значения
52 Объявляет — UMaterialExpressionMaterialFunctionCall* FunctionCall = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionMaterialFunctionCall>(UE_DM_NodeComment_Default);
52 Операция — ;
53 Вызывает FunctionCall->SetMaterialFunction(MaterialFunction)
54 Вызывает FunctionCall->UpdateFromFunctionResource()
56 Вызывает InBuildState->AddStageSourceExpressions(this, {FunctionCall})
```

<a id="sym-877359"></a>

## UDMMaterialStageBlendFunction::ConnectOutputToInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageBlendFunction.cpp, строка 59 · function

```
void UDMMaterialStageBlendFunction::ConnectOutputToInput(const TSharedRef<FDMMaterialBuildState> & InBuildState,int32 InInputIdx,int32 InExpressionInputIndex,UMaterialExpression * InSourceExpression,int32 InSourceOutputIndex,int32 InSourceOutputChannel)
```

AST · строки 59–123

```
62 Вызывает check(InSourceExpression)
63 Вызывает check(InSourceExpression->GetOutputs().IsValidIndex(InSourceOutputIndex))
64 Вызывает check(InExpressionInputIndex >= 0 && InExpressionInputIndex <= 2)
66 Объявляет — const TArray<UMaterialExpression*>& StageSourceExpressions = InBuildState->GetStageSourceExpressions(this);
67 Вызывает check(!StageSourceExpressions.IsEmpty())
69 Если (!MaterialFunction)
71   Завершает вызов без значения
74 Объявляет — TArray<FFunctionExpressionInput> Inputs;
75 Объявляет — TArray<FFunctionExpressionOutput> Outputs;
76 Вызывает MaterialFunction->GetInputsAndOutputs(Inputs, Outputs)
78 Объявляет — int32 InputAlphaIndex = INDEX_NONE;
79 Объявляет — int32 InputAIndex = INDEX_NONE;
80 Объявляет — int32 InputBIndex = INDEX_NONE;
83 Цикл — for (int32 InputIdx = 0; InputIdx < Inputs.Num(); ++InputIdx)
85   Если (Inputs[InputIdx].ExpressionInput->InputType == FunctionInput_Vector3)
87     Если (InputAIndex == INDEX_NONE)
89       Записывает в InputAIndex значение InputIdx
91     Иначе
91       Если (InputBIndex == INDEX_NONE)
93         Записывает в InputBIndex значение InputIdx
96   Иначе
96     Если (Inputs[InputIdx].ExpressionInput->InputType == FunctionInput_Scalar)
98       Если (InputAlphaIndex == INDEX_NONE)
100         Записывает в InputAlphaIndex значение InputIdx
105 Выбор ветви — switch (InExpressionInputIndex)
107   Ветка InputA
108     Вызывает ConnectOutputToInput_Internal(InBuildState, StageSourceExpressions[0] /* FunctionCall */, InputAIndex, InSourceExpression, InSourceOutputIndex, InSourceOutputChannel)
109     Выходит из ближайшего цикла или switch — break;
111   Ветка InputB
112     Вызывает ConnectOutputToInput_Internal(InBuildState, StageSourceExpressions[0] /* FunctionCall */, InputBIndex, InSourceExpression, InSourceOutputIndex, InSourceOutputChannel)
113     Выходит из ближайшего цикла или switch — break;
115   Ветка InputAlpha
116     Вызывает ConnectOutputToInput_Internal(InBuildState, StageSourceExpressions[0] /* FunctionCall */, InputAlphaIndex, InSourceExpression, InSourceOutputIndex, InSourceOutputChannel)
117     Выходит из ближайшего цикла или switch — break;
119   Ветка default
120     Вызывает checkNoEntry()
121     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-877360"></a>

## UDMMaterialStageExpression::CreateStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageExpression.cpp, строка 49 · function

```
UDMMaterialStage * UDMMaterialStageExpression::CreateStage(TSubclassOf<UDMMaterialStageExpression> InMaterialStageExpressionClass,UDMMaterialLayerObject * InLayer)
```

AST · строки 49–72

```
51 Вызывает check(InMaterialStageExpressionClass)
53 Вызывает GetAvailableSourceExpressions()
54 Вызывает check(SourceExpressions.Contains(TStrongObjectPtr<UClass>(InMaterialStageExpressionClass.Get())))
56 Объявляет — const FDMUpdateGuard Guard;
58 Объявляет — UDMMaterialStage* NewStage = UDMMaterialStage::CreateMaterialStage(InLayer);
60 Объявляет — UDMMaterialStageExpression* SourceExpression = NewObject<UDMMaterialStageExpression>( NewStage, InMaterialStageExpressionClass.Get(), NAME_None, RF_Transactional );
67 Вызывает check(SourceExpression)
69 Вызывает NewStage->SetSource(SourceExpression)
71 Возвращает NewStage
```

<a id="sym-877361"></a>

## UDMMaterialStageExpression::FindClass

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageExpression.cpp, строка 74 · function

```
TSubclassOf<UMaterialExpression> UDMMaterialStageExpression::FindClass(FString InClassName)
```

Возвращает результат FEditorClassUtils::GetClassFromString с аргументами InClassName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает FEditorClassUtils::GetClassFromString(InClassName)
```

<a id="sym-877362"></a>

## UDMMaterialStageExpression::GetAvailableSourceExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageExpression.cpp, строка 79 · function

```
const TArray<TStrongObjectPtr<UClass>> & UDMMaterialStageExpression::GetAvailableSourceExpressions()
```

Границы Ctags · строки 79–87

```
81 Если (SourceExpressions.IsEmpty())
83   Вызывает GenerateExpressionList()
86 Возвращает SourceExpressions
```

<a id="sym-877363"></a>

## UDMMaterialStageExpression::ChangeStageSource_Expression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageExpression.cpp, строка 89 · function

```
UDMMaterialStageExpression * UDMMaterialStageExpression::ChangeStageSource_Expression(UDMMaterialStage * InStage,TSubclassOf<UDMMaterialStageExpression> InExpressionClass)
```

AST · строки 89–103

```
92 Вызывает check(InStage)
94 Если (!InStage->CanChangeSource())
96   Возвращает nullptr
99 Вызывает check(InExpressionClass)
100 Вызывает check(!InExpressionClass->HasAnyClassFlags(UE::DynamicMaterial::InvalidClassFlags))
102 Возвращает InStage->ChangeSource<UDMMaterialStageExpression>(InExpressionClass)
```

<a id="sym-877364"></a>

## UDMMaterialStageExpression::GenerateExpressionList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageExpression.cpp, строка 105 · function

```
void UDMMaterialStageExpression::GenerateExpressionList()
```

AST · строки 105–157

```
107 Вызывает SourceExpressions.Empty()
109 Объявляет — const TArray<TStrongObjectPtr<UClass>>& SourceList = UDMMaterialStageSource::GetAvailableSourceClasses();
111 Перебор — for (const TStrongObjectPtr<UClass>& SourceClass : SourceList)
113   Объявляет — UDMMaterialStageExpression* StageExpressionCDO = Cast<UDMMaterialStageExpression>(SourceClass->GetDefaultObject(true));
115   Если (!StageExpressionCDO)
117     Переходит к следующей итерации — continue;
120   Объявляет — TSubclassOf<UMaterialExpression> ExpressionClass = StageExpressionCDO->GetMaterialExpressionClass();
122   Если (!ExpressionClass.Get())
124     Переходит к следующей итерации — continue;
127   Если (ExpressionClass->HasAnyClassFlags(UE::DynamicMaterial::InvalidClassFlags))
129     Переходит к следующей итерации — continue;
132   Если (BlockedMaterialExpressionClasses.Contains(ExpressionClass->GetFName()) || ExpressionClass->GetName().EndsWith("Parameter"))
134     Переходит к следующей итерации — continue;
137   Объявляет — UMaterialExpression* ExpressionCDO = CastChecked<UMaterialExpression>(ExpressionClass->GetDefaultObject(true));
138   Объявляет — const TArray<FExpressionOutput> ExpressionOutputs = ExpressionCDO->GetOutputs();
139   Объявляет — bool bValidOutputs = true;
141   Цикл — for (int32 OutputIdx = 0; OutputIdx < ExpressionOutputs.Num(); ++OutputIdx)
143     Если (ExpressionCDO->GetOutputValueType(OutputIdx) == MCT_Unknown)
145       Записывает в bValidOutputs значение false
146       Выходит из ближайшего цикла или switch — break;
150   Если (!bValidOutputs)
152     Переходит к следующей итерации — continue;
155   Вызывает SourceExpressions.Add(SourceClass)
```

<a id="sym-877365"></a>

## UDMMaterialStageExpression::UDMMaterialStageExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageExpression.cpp, строка 159 · function

```
UDMMaterialStageExpression::UDMMaterialStageExpression()
```

AST · строки 159–165

```
160 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("UDMMaterialStageExpression", "UDMMaterialStageExpression"), UMaterialExpression::StaticClass() )
164 Пустое тело функции.
```

<a id="sym-877366"></a>

## UDMMaterialStageExpression::UDMMaterialStageExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageExpression.cpp, строка 167 · function

```
UDMMaterialStageExpression::UDMMaterialStageExpression(const FText & InName,TSubclassOf<UMaterialExpression> InClass)
```

AST · строки 167–176

```
168 Инициализирует — : UDMMaterialStageThroughput(InName) , MaterialExpressionClass(InClass)
171 Записывает в bInputRequired значение false
172 Записывает в bAllowNestedInputs значение false
174 Вызывает ensureAlwaysMsgf(!InName.IsEmpty(), TEXT("MSE Class with invalid Name: %s"), *StaticClass()->GetName())
175 Вызывает ensureAlwaysMsgf(InClass, TEXT("MSE Class with invalid Expression Class: %s"), *StaticClass()->GetName())
```

<a id="sym-877367"></a>

## UDMMaterialStageExpression::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageExpression.cpp, строка 178 · function

```
void UDMMaterialStageExpression::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

AST · строки 178–196

```
180 Если (!IsComponentValid() || !IsComponentAdded())
182   Завершает вызов без значения
185 Вызывает check(MaterialExpressionClass.Get())
187 Если (InBuildState->HasStageSource(this))
189   Завершает вызов без значения
192 Объявляет — UMaterialExpression* NewExpression = InBuildState->GetBuildUtils().CreateExpression(MaterialExpressionClass.Get(), UE_DM_NodeComment_Default);
193 Вызывает AddExpressionProperties({NewExpression})
195 Вызывает InBuildState->AddStageSourceExpressions(this, {NewExpression})
```

<a id="sym-877368"></a>

## UDMMaterialStageFunction::CreateStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageFunction.cpp, строка 36 · function

```
UDMMaterialStage * UDMMaterialStageFunction::CreateStage(UDMMaterialLayerObject * InLayer)
```

AST · строки 36–54

```
38 Объявляет — const FDMUpdateGuard Guard;
40 Объявляет — UDMMaterialStage* NewStage = UDMMaterialStage::CreateMaterialStage(InLayer);
42 Объявляет — UDMMaterialStageFunction* SourceFunction = NewObject<UDMMaterialStageFunction>( NewStage, StaticClass(), NAME_None, RF_Transactional );
49 Вызывает check(SourceFunction)
51 Вызывает NewStage->SetSource(SourceFunction)
53 Возвращает NewStage
```

<a id="sym-877369"></a>

## UDMMaterialStageFunction::ChangeStageSource_Function

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageFunction.cpp, строка 56 · function

```
UDMMaterialStageFunction * UDMMaterialStageFunction::ChangeStageSource_Function(UDMMaterialStage * InStage,UMaterialFunctionInterface * InMaterialFunction)
```

AST · строки 56–75

```
58 Вызывает check(InStage)
60 Если (!InStage->CanChangeSource())
62   Возвращает nullptr
65 Вызывает check(InMaterialFunction)
67 Объявляет — UDMMaterialStageFunction* NewFunction = InStage->ChangeSource<UDMMaterialStageFunction>( [InMaterialFunction](UDMMaterialStage* InStage, UDMMaterialStageSource* InNewSource) { const FDMUpdateGuard Guard; CastChecked<UDMMaterialStageFunction>(InNewSource)->SetMaterialFunction(InMaterialFunction); });
74 Возвращает NewFunction
```

<a id="sym-877370"></a>

## UDMMaterialStageFunction::ChangeStageSource_Function::__anonb380952a0102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageFunction.cpp, строка 69 · function

```
UDMMaterialStageFunction::ChangeStageSource_Function::__anonb380952a0102(UDMMaterialStage* InStage, UDMMaterialStageSource* InNewSource)
```

Лямбда AST · строки 69–72

```
68 Захват лямбды — [InMaterialFunction]
70 Объявляет — const FDMUpdateGuard Guard;
71 Вызывает CastChecked<UDMMaterialStageFunction>(InNewSource)->SetMaterialFunction(InMaterialFunction)
```

<a id="sym-877371"></a>

## UDMMaterialStageFunction::GetNoOpFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageFunction.cpp, строка 77 · function

```
UMaterialFunctionInterface * UDMMaterialStageFunction::GetNoOpFunction()
```

Возвращает результат NoOp.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает NoOp.LoadSynchronous()
```

<a id="sym-877372"></a>

## UDMMaterialStageFunction::SetMaterialFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageFunction.cpp, строка 82 · function

```
void UDMMaterialStageFunction::SetMaterialFunction(UMaterialFunctionInterface * InMaterialFunction)
```

AST · строки 82–92

```
84 Если (MaterialFunction == InMaterialFunction)
86   Завершает вызов без значения
89 Записывает в MaterialFunction значение InMaterialFunction
91 Вызывает OnMaterialFunctionChanged()
```

<a id="sym-877373"></a>

## UDMMaterialStageFunction::GetInputValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageFunction.cpp, строка 94 · function

```
UDMMaterialValue * UDMMaterialStageFunction::GetInputValue(int32 InIndex) const
```

AST · строки 94–104

```
96 Объявляет — TArray<UDMMaterialValue*> Values = GetInputValues();
98 Если (Values.IsValidIndex(InIndex))
100   Возвращает Values[InIndex]
103 Возвращает nullptr
```

<a id="sym-877374"></a>

## UDMMaterialStageFunction::GetInputValues

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageFunction.cpp, строка 106 · function

```
TArray<UDMMaterialValue * > UDMMaterialStageFunction::GetInputValues() const
```

AST · строки 106–129

```
108 Объявляет — UDMMaterialStage* Stage = GetStage();
110 Если (!Stage)
112   Возвращает {}
115 Объявляет — TArray<UDMMaterialValue*> Values;
117 Перебор — for (UDMMaterialStageInput* Input : Stage->GetInputs())
119   Если (UDMMaterialStageInputValue* InputValue = Cast<UDMMaterialStageInputValue>(Input))
121     Если (UDMMaterialValue* Value = InputValue->GetValue())
123       Вызывает Values.Add(Value)
128 Возвращает Values
```

<a id="sym-877375"></a>

## UDMMaterialStageFunction::AddDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageFunction.cpp, строка 131 · function

```
void UDMMaterialStageFunction::AddDefaultInput(int32 InInputIndex) const
```

AST · строки 131–186

```
133 Вызывает check(InInputIndex == 0)
135 Объявляет — UDMMaterialStage* Stage = GetStage();
136 Вызывает check(Stage)
138 Объявляет — UDMMaterialLayerObject* Layer = Stage->GetLayer();
139 Вызывает check(Layer)
141 Объявляет — EDMMaterialPropertyType StageProperty = Layer->GetMaterialProperty();
142 Вызывает check(StageProperty != EDMMaterialPropertyType::None)
144 Объявляет — UDMMaterialLayerObject* PreviousLayer = Layer->GetPreviousLayer(StageProperty, EDMMaterialLayerStage::Base);
146 Если (PreviousLayer)
148   Вызывает Stage->ChangeInput_PreviousStage( InInputIndex, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, StageProperty, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
156 Иначе
158   Объявляет — EDMMaterialPropertyType DefaultProperty = StageProperty;
160   Если (DefaultProperty == EDMMaterialPropertyType::None)
162     Если (UDMMaterialSlot* Slot = Layer->GetSlot())
164       Если (UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = Slot->GetMaterialModelEditorOnlyData())
166         Если (ModelEditorOnlyData->GetSlotForEnabledMaterialProperty(EDMMaterialPropertyType::BaseColor))
168           Записывает в DefaultProperty значение EDMMaterialPropertyType::BaseColor
170         Иначе
170           Если (ModelEditorOnlyData->GetSlotForEnabledMaterialProperty(EDMMaterialPropertyType::EmissiveColor))
172             Записывает в DefaultProperty значение EDMMaterialPropertyType::EmissiveColor
178   Вызывает Stage->ChangeInput_PreviousStage( InInputIndex, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, DefaultProperty, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
```

<a id="sym-877376"></a>

## UDMMaterialStageFunction::CanChangeInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageFunction.cpp, строка 188 · function

```
bool UDMMaterialStageFunction::CanChangeInput(int32 InputIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 188–191

```
190 Возвращает true
```

<a id="sym-877377"></a>

## UDMMaterialStageFunction::CanChangeInputType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageFunction.cpp, строка 193 · function

```
bool UDMMaterialStageFunction::CanChangeInputType(int32 InputIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 193–196

```
195 Возвращает false
```

<a id="sym-877378"></a>

## UDMMaterialStageFunction::IsInputVisible

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageFunction.cpp, строка 198 · function

```
bool UDMMaterialStageFunction::IsInputVisible(int32 InputIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 198–201

```
200 Возвращает true
```

<a id="sym-877379"></a>

## UDMMaterialStageFunction::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageFunction.cpp, строка 203 · function

```
void UDMMaterialStageFunction::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

AST · строки 203–232

```
205 Если (!IsComponentValid() || !IsComponentAdded())
207   Завершает вызов без значения
210 Если (InBuildState->HasStageSource(this))
212   Завершает вызов без значения
215 Объявляет — UMaterialFunctionInterface* ActualMaterialFunction = MaterialFunction;
217 Если (!IsValid(ActualMaterialFunction))
219   Записывает в ActualMaterialFunction значение NoOp.LoadSynchronous()
222 Если (!ActualMaterialFunction)
224   Завершает вызов без значения
227 Объявляет — UMaterialExpressionMaterialFunctionCall* FunctionCall = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionMaterialFunctionCall>(UE_DM_NodeComment_Default);
228 Вызывает FunctionCall->SetMaterialFunction(ActualMaterialFunction)
229 Вызывает FunctionCall->UpdateFromFunctionResource()
231 Вызывает InBuildState->AddStageSourceExpressions(this, {FunctionCall})
```

<a id="sym-877380"></a>

## UDMMaterialStageFunction::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageFunction.cpp, строка 234 · function

```
FText UDMMaterialStageFunction::GetComponentDescription() const
```

AST · строки 234–247

```
236 Если (UMaterialFunctionInterface* MaterialFunctionInterface = MaterialFunction.Get())
238   Объявляет — const FString Caption = MaterialFunctionInterface->GetUserExposedCaption();
240   Если (!Caption.IsEmpty())
242     Возвращает FText::FromString(Caption)
246 Возвращает Super::GetComponentDescription()
```

<a id="sym-877381"></a>

## UDMMaterialStageFunction::PreEditChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageFunction.cpp, строка 249 · function

```
void UDMMaterialStageFunction::PreEditChange(FEditPropertyChain & PropertyAboutToChange)
```

AST · строки 249–254

```
251 Вызывает Super::PreEditChange(PropertyAboutToChange)
253 Записывает в MaterialFunction_PreEdit значение MaterialFunction
```

<a id="sym-877382"></a>

## UDMMaterialStageFunction::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageFunction.cpp, строка 256 · function

```
void UDMMaterialStageFunction::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 256–264

```
258 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
260 Если (MaterialFunction != MaterialFunction_PreEdit)
262   Вызывает OnMaterialFunctionChanged()
```

<a id="sym-877383"></a>

## UDMMaterialStageFunction::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageFunction.cpp, строка 266 · function

```
void UDMMaterialStageFunction::PostLoad()
```

AST · строки 266–274

```
268 Вызывает Super::PostLoad()
270 Если (NeedsFunctionInit())
272   Вызывает InitFunction()
```

<a id="sym-877384"></a>

## UDMMaterialStageFunction::UDMMaterialStageFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageFunction.cpp, строка 276 · function

```
UDMMaterialStageFunction::UDMMaterialStageFunction()
```

AST · строки 276–289

```
277 Инициализирует — : UDMMaterialStageThroughput(LOCTEXT("MaterialFunction", "Material Function"))
279 Записывает в MaterialFunction значение nullptr
281 Записывает в bInputRequired значение false
282 Записывает в bAllowNestedInputs значение true
284 Вызывает InputConnectors.Add({InputPreviousStage, LOCTEXT("PreviousStage", "Previous Stage"), EDMValueType::VT_Float3_RGB})
286 Вызывает OutputConnectors.Add({0, LOCTEXT("Output", "Output"), EDMValueType::VT_Float3_RGB})
288 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialStageFunction, MaterialFunction))
```

<a id="sym-877385"></a>

## UDMMaterialStageFunction::OnMaterialFunctionChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageFunction.cpp, строка 291 · function

```
void UDMMaterialStageFunction::OnMaterialFunctionChanged()
```

AST · строки 291–297

```
293 Вызывает DeinitFunction()
294 Вызывает InitFunction()
296 Вызывает Update(this, EDMUpdateType::Structure)
```

<a id="sym-877386"></a>

## UDMMaterialStageFunction::NeedsFunctionInit

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageFunction.cpp, строка 299 · function

```
bool UDMMaterialStageFunction::NeedsFunctionInit() const
```

AST · строки 299–403

```
301 Объявляет — UMaterialFunctionInterface* MaterialFunctionInterface = MaterialFunction.Get();
303 Объявляет — TArray<UDMMaterialValue*> InputValues = GetInputValues();
305 Если (!IsValid(MaterialFunctionInterface))
308   Возвращает !InputValues.IsEmpty()
311 Объявляет — TArray<FFunctionExpressionInput> Inputs;
312 Объявляет — TArray<FFunctionExpressionOutput> Outputs;
313 Вызывает MaterialFunctionInterface->GetInputsAndOutputs(Inputs, Outputs)
315 Если (Outputs.IsEmpty())
317   Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Function must have at least one output."), true, this)
318   Возвращает false
321 Объявляет — const EMaterialValueType InputType = Inputs[0].ExpressionInput ? Inputs[0].ExpressionInput->GetInputValueType(0) : MCT_Unknown;
322 Объявляет — const bool bInputTypeIsFloat = (InputType & MCT_Float) != 0;
324 Объявляет — const EMaterialValueType OutputType = Outputs[0].ExpressionOutput ? Outputs[0].ExpressionOutput->GetOutputValueType(0) : MCT_Unknown;
325 Объявляет — const bool bOutputTypeIsFloat = (InputType & MCT_Float) != 0;
331 Объявляет — bool bValidThroughput = true;
333 Если (InputType == MCT_Unknown || OutputType == MCT_Unknown)
335   Записывает в bValidThroughput значение false
337 Иначе
337   Если (bInputTypeIsFloat && bOutputTypeIsFloat)
340     Если (InputType != MCT_Float && OutputType != MCT_Float)
342       Записывает в bValidThroughput значение InputType == OutputType
345   Иначе
345     Если (InputType != OutputType)
347       Записывает в bValidThroughput значение false
350 Если (!bValidThroughput)
352   Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Function's first input must match its first output."), true, this)
353   Возвращает false
356 Если (Inputs.Num() != InputValues.Num())
358   Возвращает true
361 Цикл — for (int32 InputIndex = 0; InputIndex < Inputs.Num(); ++InputIndex)
363   Объявляет — UMaterialExpressionFunctionInput* FunctionInput = Inputs[InputIndex].ExpressionInput.Get();
365   Если (!IsValid(FunctionInput))
367     Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Function has missing input object."), true, this)
368     Возвращает false
372   Если (InputIndex == 0)
374     Выбор ветви — switch (FunctionInput->InputType)
376       Ветка EFunctionInputType::FunctionInput_Scalar
377       Ветка EFunctionInputType::FunctionInput_Vector3
378         Выходит из ближайшего цикла или switch — break;
380       Ветка default
381         Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Function has invalid first input - must be a scalar or vector3."), true, this)
382         Возвращает false
385     Переходит к следующей итерации — continue;
388   Объявляет — const EDMValueType ValueType = UDMMaterialFunctionFunctionLibrary::GetInputValueType(FunctionInput);
390   Если (ValueType == EDMValueType::VT_None)
392     Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Function has invalid input type - must be a scalar, vector or texture."), true, this)
393     Возвращает false
396   Если (ValueType != InputValues[InputIndex]->GetType())
398     Возвращает true
402 Возвращает false
```

<a id="sym-877387"></a>

## UDMMaterialStageFunction::InitFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageFunction.cpp, строка 405 · function

```
void UDMMaterialStageFunction::InitFunction()
```

AST · строки 405–550

```
407 Если (!IsValid(MaterialFunction.Get()))
409   Завершает вызов без значения
412 Объявляет — UDMMaterialStage* Stage = GetStage();
414 Если (!Stage)
416   Записывает в MaterialFunction значение nullptr
417   Завершает вызов без значения
420 Объявляет — UDMMaterialSlot* Slot = GetTypedParent<UDMMaterialSlot>(/* bAllowSubclasses */ true);
422 Если (!Slot)
424   Записывает в MaterialFunction значение nullptr
425   Завершает вызов без значения
428 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = Slot->GetMaterialModelEditorOnlyData();
430 Если (!EditorOnlyData)
432   Записывает в MaterialFunction значение nullptr
433   Завершает вызов без значения
436 Объявляет — UDynamicMaterialModel* MaterialModel = EditorOnlyData->GetMaterialModel();
438 Если (!MaterialModel)
440   Записывает в MaterialFunction значение nullptr
441   Завершает вызов без значения
444 Объявляет — TArray<FFunctionExpressionInput> Inputs;
445 Объявляет — TArray<FFunctionExpressionOutput> Outputs;
446 Вызывает MaterialFunction->GetInputsAndOutputs(Inputs, Outputs)
448 Если (Inputs.IsEmpty())
450   Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Function must have at least one input."), true, this)
451   Записывает в MaterialFunction значение nullptr
452   Завершает вызов без значения
455 Если (Outputs.IsEmpty())
457   Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Function must have at least one output."), true, this)
458   Записывает в MaterialFunction значение nullptr
459   Завершает вызов без значения
462 Объявляет — UDMMaterialLayerObject* Layer = Stage->GetLayer();
463 Вызывает check(Layer)
465 Объявляет — const EDMMaterialPropertyType StageProperty = Layer->GetMaterialProperty();
468 Объявляет — FDMMaterialStageConnector PreviousStageConnector = InputConnectors[0];
469 Вызывает InputConnectors.SetNumZeroed(Inputs.Num())
470 Записывает в InputConnectors[0] значение PreviousStageConnector
473 Цикл — for (int32 InputIndex = 0; InputIndex < Inputs.Num(); ++InputIndex)
475   Объявляет — UMaterialExpressionFunctionInput* FunctionInput = Inputs[InputIndex].ExpressionInput.Get();
477   Если (!IsValid(FunctionInput))
479     Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Function has missing input object."), true, this)
480     Вызывает InputConnectors.SetNum(1)
481     Записывает в MaterialFunction значение nullptr
482     Завершает вызов без значения
486   Если (InputIndex == InputPreviousStage)
488     Выбор ветви — switch (FunctionInput->InputType)
490       Ветка EFunctionInputType::FunctionInput_Scalar
491       Ветка EFunctionInputType::FunctionInput_Vector3
492         Выходит из ближайшего цикла или switch — break;
494       Ветка default
495         Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Function has invalid first input - must be a scalar or vector."), true, this)
496         Вызывает InputConnectors.SetNum(1)
497         Записывает в MaterialFunction значение nullptr
498         Завершает вызов без значения
501     Вызывает Stage->ChangeInput_PreviousStage( InputPreviousStage, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, StageProperty, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
509     Переходит к следующей итерации — continue;
512   Объявляет — const EDMValueType ValueType = UDMMaterialFunctionFunctionLibrary::GetInputValueType(FunctionInput);
514   Если (ValueType == EDMValueType::VT_None)
516     Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Function has invalid input type - must be a scalar, vector or texture."), true, this)
517     Вызывает InputConnectors.SetNum(1)
518     Записывает в MaterialFunction значение nullptr
519     Завершает вызов без значения
522   Записывает в InputConnectors[InputIndex].Index значение InputIndex
523   Записывает в InputConnectors[InputIndex].Type значение ValueType
525   Если (Inputs[InputIndex].ExpressionInput->InputName.IsNone())
527     Объявляет — static const FText InputNameFormat = LOCTEXT("InputFormat", "Input {0}");
528     Записывает в InputConnectors[InputIndex].Name значение FText::Format(InputNameFormat, FText::AsNumber(InputIndex + 1))
530   Иначе
532     Записывает в InputConnectors[InputIndex].Name значение FText::FromName(Inputs[InputIndex].ExpressionInput->InputName)
535   Объявляет — UDMMaterialStageInputValue* InputValue = UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( Stage, InputIndex, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, ValueType, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL );
543   Вызывает check(InputValue)
545   Объявляет — UDMMaterialValue* Value = InputValue->GetValue();
546   Вызывает check(Value)
548   Вызывает UDMMaterialFunctionFunctionLibrary::SetInputDefault(FunctionInput, Value)
```

<a id="sym-877388"></a>

## UDMMaterialStageFunction::DeinitFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageFunction.cpp, строка 552 · function

```
void UDMMaterialStageFunction::DeinitFunction()
```

AST · строки 552–565

```
554 Вызывает InputConnectors.SetNum(1)
556 Если (UDMMaterialStage* Stage = GetStage())
558   Если (GUndo)
560     Вызывает Stage->Modify()
563   Вызывает Stage->RemoveAllInputs()
```

<a id="sym-877389"></a>

## UDMMaterialStageFunction::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageFunction.cpp, строка 567 · function

```
void UDMMaterialStageFunction::OnComponentAdded()
```

AST · строки 567–580

```
569 Если (!IsComponentValid())
571   Завершает вызов без значения
574 Если (NeedsFunctionInit())
576   Вызывает InitFunction()
579 Вызывает Super::OnComponentAdded()
```

<a id="sym-877390"></a>

## UDMMaterialStageFunction::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageFunction.cpp, строка 582 · function

```
void UDMMaterialStageFunction::OnComponentRemoved()
```

AST · строки 582–587

```
584 Вызывает DeinitFunction()
586 Вызывает Super::OnComponentRemoved()
```

<a id="sym-877391"></a>

## UDMMaterialStageGradient::UDMMaterialStageGradient

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageGradient.cpp, строка 21 · function

```
UDMMaterialStageGradient::UDMMaterialStageGradient()
```

AST · строки 21–24

```
22 Инициализирует — : UDMMaterialStageGradient(FText::GetEmpty())
23 Пустое тело функции.
```

<a id="sym-877392"></a>

## UDMMaterialStageGradient::UDMMaterialStageGradient

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageGradient.cpp, строка 26 · function

```
UDMMaterialStageGradient::UDMMaterialStageGradient(const FText & InName)
```

AST · строки 26–36

```
27 Инициализирует — : UDMMaterialStageThroughput(InName)
29 Записывает в bAllowNestedInputs значение true
31 Вызывает InputConnectors.Add({InputUV, LOCTEXT("UV", "UV"), EDMValueType::VT_Float2})
32 Вызывает InputConnectors.Add({InputStart, LOCTEXT("Start", "Start"), EDMValueType::VT_Float3_RGB})
33 Вызывает InputConnectors.Add({InputEnd, LOCTEXT("End", "End"), EDMValueType::VT_Float3_RGB})
35 Вызывает OutputConnectors.Add({0, LOCTEXT("Value", "Value"), EDMValueType::VT_Float3_RGB})
```

<a id="sym-877393"></a>

## UDMMaterialStageGradient::SetMaterialFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageGradient.cpp, строка 38 · function

```
bool UDMMaterialStageGradient::SetMaterialFunction(UMaterialFunctionInterface * InMaterialFunction)
```

AST · строки 38–55

```
40 Если (!IsComponentValid())
42   Возвращает false
45 Если (InMaterialFunction == MaterialFunction)
47   Возвращает false
50 Записывает в MaterialFunction значение InMaterialFunction
52 Вызывает Update(this, EDMUpdateType::Structure | EDMUpdateType::AllowParentUpdate)
54 Возвращает true
```

<a id="sym-877394"></a>

## UDMMaterialStageGradient::CreateStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageGradient.cpp, строка 57 · function

```
UDMMaterialStage * UDMMaterialStageGradient::CreateStage(TSubclassOf<UDMMaterialStageGradient> InMaterialStageGradientClass,UDMMaterialLayerObject * InLayer)
```

AST · строки 57–80

```
59 Вызывает check(InMaterialStageGradientClass)
61 Вызывает GetAvailableGradients()
62 Вызывает check(Gradients.Contains(TStrongObjectPtr<UClass>(InMaterialStageGradientClass.Get())))
64 Объявляет — const FDMUpdateGuard Guard;
66 Объявляет — UDMMaterialStage* NewStage = UDMMaterialStage::CreateMaterialStage(InLayer);
68 Объявляет — UDMMaterialStageGradient* SourceGradient = NewObject<UDMMaterialStageGradient>( NewStage, InMaterialStageGradientClass.Get(), NAME_None, RF_Transactional );
75 Вызывает check(SourceGradient)
77 Вызывает NewStage->SetSource(SourceGradient)
79 Возвращает NewStage
```

<a id="sym-877395"></a>

## UDMMaterialStageGradient::GetAvailableGradients

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageGradient.cpp, строка 82 · function

```
const TArray<TStrongObjectPtr<UClass>> & UDMMaterialStageGradient::GetAvailableGradients()
```

Границы Ctags · строки 82–90

```
84 Если (Gradients.IsEmpty())
86   Вызывает GenerateGradientList()
89 Возвращает Gradients
```

<a id="sym-877396"></a>

## UDMMaterialStageGradient::ChangeStageSource_Gradient

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageGradient.cpp, строка 92 · function

```
UDMMaterialStageGradient * UDMMaterialStageGradient::ChangeStageSource_Gradient(UDMMaterialStage * InStage,TSubclassOf<UDMMaterialStageGradient> InGradientClass)
```

AST · строки 92–106

```
95 Вызывает check(InStage)
97 Если (!InStage->CanChangeSource())
99   Возвращает nullptr
102 Вызывает check(InGradientClass)
103 Вызывает check(!InGradientClass->HasAnyClassFlags(UE::DynamicMaterial::InvalidClassFlags))
105 Возвращает InStage->ChangeSource<UDMMaterialStageGradient>(InGradientClass)
```

<a id="sym-877397"></a>

## UDMMaterialStageGradient::CanChangeInputType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageGradient.cpp, строка 108 · function

```
bool UDMMaterialStageGradient::CanChangeInputType(int32 InputIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 108–111

```
110 Возвращает false
```

<a id="sym-877398"></a>

## UDMMaterialStageGradient::AddDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageGradient.cpp, строка 113 · function

```
void UDMMaterialStageGradient::AddDefaultInput(int32 InInputIndex) const
```

AST · строки 113–149

```
115 Вызывает check(InputConnectors.IsValidIndex(InInputIndex))
117 Объявляет — UDMMaterialStage* Stage = GetStage();
118 Вызывает check(Stage)
120 Если (InInputIndex != InputStart && InInputIndex != InputEnd)
122   Вызывает Super::AddDefaultInput(InInputIndex)
123   Завершает вызов без значения
126 Объявляет — UDMMaterialStageInputValue * InputValue = UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( Stage, InInputIndex, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, InputConnectors[InInputIndex].Type, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL );
133 Вызывает check(InputValue)
135 Объявляет — UDMMaterialValueFloat3RGB* Value = Cast<UDMMaterialValueFloat3RGB>(InputValue->GetValue());
137 Выбор ветви — switch (InInputIndex)
139   Ветка InputStart
140     Вызывает Value->SetDefaultValue(FLinearColor::Black)
141     Выходит из ближайшего цикла или switch — break;
143   Ветка InputEnd
144     Вызывает Value->SetDefaultValue(FLinearColor::White)
145     Выходит из ближайшего цикла или switch — break;
148 Вызывает Value->ApplyDefaultValue()
```

<a id="sym-877399"></a>

## UDMMaterialStageGradient::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageGradient.cpp, строка 151 · function

```
void UDMMaterialStageGradient::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

AST · строки 151–180

```
153 Если (!IsComponentValid() || !IsComponentAdded())
155   Завершает вызов без значения
158 Если (InBuildState->HasStageSource(this))
160   Завершает вызов без значения
163 Объявляет — UMaterialFunctionInterface* ActualMaterialFunction = MaterialFunction;
165 Если (!IsValid(ActualMaterialFunction))
167   Записывает в ActualMaterialFunction значение UDMMaterialStageFunction::NoOp.LoadSynchronous()
170 Если (!ActualMaterialFunction)
172   Завершает вызов без значения
175 Объявляет — UMaterialExpressionMaterialFunctionCall* FunctionCall = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionMaterialFunctionCall>(UE_DM_NodeComment_Default);
176 Вызывает FunctionCall->SetMaterialFunction(ActualMaterialFunction)
177 Вызывает FunctionCall->UpdateFromFunctionResource()
179 Вызывает InBuildState->AddStageSourceExpressions(this, {FunctionCall})
```

<a id="sym-877400"></a>

## UDMMaterialStageGradient::GenerateGradientList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageGradient.cpp, строка 182 · function

```
void UDMMaterialStageGradient::GenerateGradientList()
```

AST · строки 182–199

```
184 Вызывает Gradients.Empty()
186 Объявляет — const TArray<TStrongObjectPtr<UClass>>& SourceList = UDMMaterialStageSource::GetAvailableSourceClasses();
188 Перебор — for (const TStrongObjectPtr<UClass>& SourceClass : SourceList)
190   Объявляет — UDMMaterialStageGradient* StageGradientCDO = Cast<UDMMaterialStageGradient>(SourceClass->GetDefaultObject(true));
192   Если (!StageGradientCDO)
194     Переходит к следующей итерации — continue;
197   Вызывает Gradients.Add(SourceClass)
```

<a id="sym-877401"></a>

## UDMMaterialStageInput::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageInput.cpp, строка 17 · function

```
void UDMMaterialStageInput::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

AST · строки 17–53

```
19 Если (!FDMUpdateGuard::CanUpdate())
21   Завершает вызов без значения
24 Если (!IsComponentValid())
26   Завершает вызов без значения
29 Если (HasComponentBeenRemoved())
31   Завершает вызов без значения
34 Если (EnumHasAnyFlags(InUpdateType, EDMUpdateType::Structure))
36   Вызывает MarkComponentDirty()
39 Объявляет — UDMMaterialStage* Stage = GetStage();
40 Вызывает check(Stage)
42 Если (UDMMaterialStageThroughput* Throughput = Cast<UDMMaterialStageThroughput>(Stage->GetSource()))
44   Вызывает Throughput->Update(InSource, InUpdateType)
45   Вызывает Stage->InputUpdated(this, InUpdateType)
47 Иначе
49   Вызывает Stage->Update(InSource, InUpdateType)
52 Вызывает Super::Update(InSource, InUpdateType)
```

<a id="sym-877402"></a>

## UDMMaterialStageInput::GeneratePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageInput.cpp, строка 55 · function

```
void UDMMaterialStageInput::GeneratePreviewMaterial(UMaterial * InPreviewMaterial)
```

AST · строки 55–95

```
57 Если (!IsComponentValid())
59   Завершает вызов без значения
62 Объявляет — UDMMaterialStage* Stage = GetStage();
63 Вызывает check(Stage)
65 Объявляет — UDMMaterialLayerObject* Layer = Stage->GetLayer();
66 Вызывает check(Layer)
68 Объявляет — UDMMaterialSlot* Slot = Layer->GetSlot();
69 Вызывает check(Slot)
71 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = Slot->GetMaterialModelEditorOnlyData();
72 Вызывает check(ModelEditorOnlyData)
74 Объявляет — TSharedRef<FDMMaterialBuildState> BuildState = ModelEditorOnlyData->CreateBuildState(InPreviewMaterial);
75 Вызывает BuildState->SetPreviewObject(this)
77 Вызывает GenerateExpressions(BuildState)
78 Объявляет — UMaterialExpression* StageSourceExpression = BuildState->GetLastStageSourceExpression(this);
80 Объявляет — const FDMMaterialStageConnectorChannel* InputChannel = Stage->FindInputChannel(this);
82 Если (InputChannel && (InputChannel->OutputIndex != 0 || InputChannel->OutputChannel != FDMMaterialStageConnectorChannel::WHOLE_CHANNEL))
86   Вызывает check(OutputConnectors.IsValidIndex(InputChannel->OutputIndex))
87   Объявляет — int32 NodeOutputIndex = OutputConnectors[InputChannel->OutputIndex].Index;
89   Вызывает BuildState->GetBuildUtils().UpdatePreviewMaterial(StageSourceExpression, NodeOutputIndex, InputChannel->OutputChannel, 32)
91 Иначе
93   Вызывает BuildState->GetBuildUtils().UpdatePreviewMaterial(StageSourceExpression, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 32)
```

<a id="sym-877403"></a>

## UDMMaterialStageInput::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageInput.cpp, строка 97 · function

```
FString UDMMaterialStageInput::GetComponentPathComponent() const
```

AST · строки 97–123

```
99 Если (UDMMaterialStage* Stage = GetStage())
101   Объявляет — const TArray<UDMMaterialStageInput*>& Inputs = Stage->GetInputs();
102   Объявляет — int32 Index = INDEX_NONE;
104   Цикл — for (int32 InputIdx = 0; InputIdx < Inputs.Num(); ++InputIdx)
106     Если (Inputs[InputIdx] == this)
108       Записывает в Index значение InputIdx
109       Выходит из ближайшего цикла или switch — break;
113   Возвращает FString::Printf( TEXT("%s%c%i%c"), *UDMMaterialStage::InputsPathToken, FDMComponentPath::ParameterOpen, Index, FDMComponentPath::ParameterClose )
122 Возвращает Super::GetComponentPathComponent()
```

<a id="sym-877404"></a>

## UDMMaterialStageInput::GetComponentPathInternal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageInput.cpp, строка 125 · function

```
void UDMMaterialStageInput::GetComponentPathInternal(TArray<FString> & OutChildComponentPathComponents) const
```

AST · строки 125–139

```
128 Если (OutChildComponentPathComponents.IsEmpty() == false)
130   Объявляет — int32 IndexOfUnderscore = INDEX_NONE;
132   Если (OutChildComponentPathComponents.Last().FindChar('_', IndexOfUnderscore))
134     Вызывает OutChildComponentPathComponents.Last().LeftInline(IndexOfUnderscore)
138 Вызывает Super::GetComponentPathInternal(OutChildComponentPathComponents)
```

<a id="sym-877405"></a>

## UDMMaterialStageSource::GetStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageSource.cpp, строка 22 · function

```
UDMMaterialStage * UDMMaterialStageSource::GetStage() const
```

AST · строки 22–25

```
24 Возвращает Cast<UDMMaterialStage>(GetOuterSafe())
```

<a id="sym-877406"></a>

## UDMMaterialStageSource::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageSource.cpp, строка 27 · function

```
void UDMMaterialStageSource::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

AST · строки 27–55

```
29 Если (!FDMUpdateGuard::CanUpdate())
31   Завершает вызов без значения
34 Если (!IsComponentValid())
36   Завершает вызов без значения
39 Если (HasComponentBeenRemoved())
41   Завершает вызов без значения
44 Если (EnumHasAnyFlags(InUpdateType, EDMUpdateType::Structure))
46   Вызывает MarkComponentDirty()
49 Объявляет — UDMMaterialStage* Stage = GetStage();
50 Вызывает check(Stage)
52 Вызывает Stage->Update(InSource, InUpdateType)
54 Вызывает Super::Update(InSource, InUpdateType)
```

<a id="sym-877407"></a>

## UDMMaterialStageSource::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageSource.cpp, строка 57 · function

```
void UDMMaterialStageSource::OnComponentAdded()
```

AST · строки 57–67

```
59 Если (!IsComponentValid())
61   Завершает вызов без значения
64 Вызывает Super::OnComponentAdded()
66 Вызывает Update(this, EDMUpdateType::Structure)
```

<a id="sym-877408"></a>

## UDMMaterialStageSource::GetMaskAlphaBlendNode

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageSource.cpp, строка 69 · function

```
void UDMMaterialStageSource::GetMaskAlphaBlendNode(const TSharedRef<FDMMaterialBuildState> & InBuildState,UMaterialExpression * & OutExpression,int32 & OutOutputIndex,int32 & OutOutputChannel) const
```

Выполняет присваивание OutExpression из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–72

```
71 Записывает в OutExpression значение nullptr
```

<a id="sym-877409"></a>

## UDMMaterialStageSource::GetAvailableSourceClasses

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageSource.cpp, строка 74 · function

```
const TArray<TStrongObjectPtr<UClass>> & UDMMaterialStageSource::GetAvailableSourceClasses()
```

Границы Ctags · строки 74–82

```
76 Если (SourceClasses.IsEmpty())
78   Вызывает GenerateClassList()
81 Возвращает SourceClasses
```

<a id="sym-877410"></a>

## UDMMaterialStageSource::GenerateClassList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageSource.cpp, строка 84 · function

```
void UDMMaterialStageSource::GenerateClassList()
```

AST · строки 84–104

```
86 Вызывает SourceClasses.Empty()
88 Цикл — for (TObjectIterator<UClass> ClassIT; ClassIT; ++ClassIT)
90   Объявляет — TSubclassOf<UDMMaterialStageSource> MSEClass = *ClassIT;
92   Если (!MSEClass.Get())
94     Переходит к следующей итерации — continue;
97   Если (MSEClass->HasAnyClassFlags(UE::DynamicMaterial::InvalidClassFlags))
99     Переходит к следующей итерации — continue;
102   Вызывает SourceClasses.Add(TStrongObjectPtr<UClass>(MSEClass))
```

<a id="sym-877411"></a>

## UDMMaterialStageSource::GeneratePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageSource.cpp, строка 106 · function

```
void UDMMaterialStageSource::GeneratePreviewMaterial(UMaterial * InPreviewMaterial)
```

AST · строки 106–134

```
108 Если (!IsComponentValid())
110   Завершает вызов без значения
113 Вызывает UE_LOGF(LogDynamicMaterialEditor, Display, "Building Material Designer Source Preview (%ls)...", *GetName())
115 Объявляет — UDMMaterialStage* Stage = GetStage();
116 Вызывает check(Stage)
118 Объявляет — UDMMaterialLayerObject* Layer = Stage->GetLayer();
119 Вызывает check(Layer)
121 Объявляет — UDMMaterialSlot* Slot = Layer->GetSlot();
122 Вызывает check(Slot)
124 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = Slot->GetMaterialModelEditorOnlyData();
125 Вызывает check(ModelEditorOnlyData)
127 Объявляет — TSharedRef<FDMMaterialBuildState> BuildState = ModelEditorOnlyData->CreateBuildState(InPreviewMaterial);
128 Вызывает BuildState->SetPreviewObject(this)
130 Вызывает GenerateExpressions(BuildState)
131 Объявляет — UMaterialExpression* StageSourceExpression = BuildState->GetLastStageSourceExpression(this);
133 Вызывает BuildState->GetBuildUtils().UpdatePreviewMaterial(StageSourceExpression, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 32)
```

<a id="sym-877412"></a>

## UDMMaterialStageSource::GetInnateMaskOutput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageSource.cpp, строка 136 · function

```
int32 UDMMaterialStageSource::GetInnateMaskOutput(int32 OutputIndex,int32 OutputChannels) const
```

AST · строки 136–139

```
138 Возвращает INDEX_NONE
```

<a id="sym-877413"></a>

## UDMMaterialStageSource::GenerateStagePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageSource.cpp, строка 141 · function

```
bool UDMMaterialStageSource::GenerateStagePreviewMaterial(UDMMaterialStage * InStage,UMaterial * InPreviewMaterial,UMaterialExpression * & OutMaterialExpression,int32 & OutputIndex)
```

AST · строки 141–235

```
144 Вызывает check(InStage)
145 Вызывает check(InPreviewMaterial)
147 Объявляет — UDMMaterialLayerObject* Layer = InStage->GetLayer();
148 Вызывает check(Layer)
150 Объявляет — UDMMaterialSlot* Slot = Layer->GetSlot();
151 Вызывает check(Slot)
153 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = Slot->GetMaterialModelEditorOnlyData();
154 Вызывает check(ModelEditorOnlyData)
156 Объявляет — TSharedRef<FDMMaterialBuildState> BuildState = ModelEditorOnlyData->CreateBuildState(InPreviewMaterial);
157 Вызывает BuildState->SetPreviewObject(InStage)
159 Объявляет — UDMMaterialStageSource* PreviewSource = InStage->GetSource();
161 Если (!PreviewSource)
163   Возвращает false
166 Вызывает PreviewSource->GenerateExpressions(BuildState)
167 Объявляет — const TArray<UMaterialExpression*>& SourceExpressions = BuildState->GetStageSourceExpressions(PreviewSource);
169 Если (SourceExpressions.IsEmpty())
171   Возвращает false
174 Объявляет — UMaterialExpression* LastExpression = SourceExpressions.Last();
176 Объявляет — bool bIsMaskStage = false;
178 Если (Layer->GetStageType(InStage) == EDMMaterialLayerStage::Mask)
180   Записывает в bIsMaskStage значение true
183 Объявляет — int32 BestMatch = INDEX_NONE;
184 Объявляет — int32 OutputCount = 0;
185 Объявляет — const int32 FloatsForPropertyType = bIsMaskStage ? 1 : 3;
187 Цикл — for (int32 OutputIdx = 0; OutputIdx < LastExpression->GetOutputs().Num(); ++OutputIdx)
189   Объявляет — EMaterialValueType CurrentOutputType = LastExpression->GetOutputValueType(OutputIdx);
190   Объявляет — int32 CurrentOutputCount = 0;
192   Выбор ветви — switch (CurrentOutputType)
194     Ветка MCT_Float
195     Ветка MCT_Float1
196       Записывает в CurrentOutputCount значение 1
197       Выходит из ближайшего цикла или switch — break;
199     Ветка MCT_Float2
200       Записывает в CurrentOutputCount значение 2
201       Выходит из ближайшего цикла или switch — break;
203     Ветка MCT_Float3
204       Записывает в CurrentOutputCount значение 3
205       Выходит из ближайшего цикла или switch — break;
207     Ветка MCT_Float4
208       Записывает в CurrentOutputCount значение 4
209       Выходит из ближайшего цикла или switch — break;
211     Ветка default
212       Переходит к следующей итерации — continue;
215   Если (CurrentOutputCount > OutputCount)
217     Записывает в BestMatch значение OutputIdx
218     Записывает в OutputCount значение CurrentOutputCount
220     Если (CurrentOutputCount >= FloatsForPropertyType)
222       Выходит из ближайшего цикла или switch — break;
227 Если (BestMatch != INDEX_NONE)
229   Записывает в OutMaterialExpression значение LastExpression
230   Записывает в OutputIndex значение BestMatch
231   Возвращает true
234 Возвращает false
```

<a id="sym-877414"></a>

## UDMMaterialStageSource::NotifyPostChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageSource.cpp, строка 237 · function

```
void UDMMaterialStageSource::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,class FEditPropertyChain * InPropertyThatChanged)
```

AST · строки 237–239

```
238 Пустое тело функции.
```

<a id="sym-877415"></a>

## UDMMaterialStageSource::PostEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageSource.cpp, строка 241 · function

```
void UDMMaterialStageSource::PostEditUndo()
```

AST · строки 241–252

```
243 Вызывает Super::PostEditUndo()
245 Если (!IsComponentValid())
247   Завершает вызов без значения
250 Вызывает MarkComponentDirty()
251 Вызывает Update(this, EDMUpdateType::Structure)
```

<a id="sym-877416"></a>

## UDMMaterialStageSource::GetParentComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageSource.cpp, строка 254 · function

```
UDMMaterialComponent * UDMMaterialStageSource::GetParentComponent() const
```

Возвращает результат GetStage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает GetStage()
```

<a id="sym-877417"></a>

## UDMMaterialStageThroughput::GetAvailableThroughputs

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughput.cpp, строка 39 · function

```
const TArray<TStrongObjectPtr<UClass>> & UDMMaterialStageThroughput::GetAvailableThroughputs()
```

Границы Ctags · строки 39–47

```
41 Если (Throughputs.IsEmpty())
43   Вызывает GenerateThroughputList()
46 Возвращает Throughputs
```

<a id="sym-877418"></a>

## UDMMaterialStageThroughput::CanInputAcceptType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughput.cpp, строка 49 · function

```
bool UDMMaterialStageThroughput::CanInputAcceptType(int32 InThroughputInputIndex,EDMValueType InValueType) const
```

AST · строки 49–54

```
51 Вызывает check(InputConnectors.IsValidIndex(InThroughputInputIndex))
53 Возвращает InputConnectors[InThroughputInputIndex].IsCompatibleWith(InValueType)
```

<a id="sym-877419"></a>

## UDMMaterialStageThroughput::CanInputConnectTo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughput.cpp, строка 56 · function

```
bool UDMMaterialStageThroughput::CanInputConnectTo(int32 InThroughputInputIndex,const FDMMaterialStageConnector & InOutputConnector,int32 InOutputChannel,bool bInCheckSingleFloat)
```

AST · строки 56–82

```
59 Если (InOutputChannel == FDMMaterialStageConnectorChannel::WHOLE_CHANNEL)
61   Если (CanInputAcceptType(InThroughputInputIndex, InOutputConnector.Type))
63     Возвращает true
66   Если (UDMValueDefinitionLibrary::GetValueDefinition(InOutputConnector.Type).IsFloatType() && bInCheckSingleFloat)
68     Возвращает CanInputAcceptType(InThroughputInputIndex, EDMValueType::VT_Float1)
71   Возвращает false
74 Если (UDMValueDefinitionLibrary::GetValueDefinition(InOutputConnector.Type).IsFloatType())
76   Возвращает CanInputAcceptType(InThroughputInputIndex, EDMValueType::VT_Float1)
80 Вызывает checkNoEntry()
81 Возвращает false
```

<a id="sym-877420"></a>

## UDMMaterialStageThroughput::CanChangeInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughput.cpp, строка 84 · function

```
bool UDMMaterialStageThroughput::CanChangeInput(int32 InThroughputInputIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 84–87

```
86 Возвращает true
```

<a id="sym-877421"></a>

## UDMMaterialStageThroughput::CanChangeInputType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughput.cpp, строка 89 · function

```
bool UDMMaterialStageThroughput::CanChangeInputType(int32 InThroughputInputIndex) const
```

AST · строки 89–94

```
91 Вызывает check(InputConnectors.IsValidIndex(InThroughputInputIndex))
93 Возвращает InputConnectors[InThroughputInputIndex].Type != EDMValueType::VT_Texture
```

<a id="sym-877422"></a>

## UDMMaterialStageThroughput::IsInputVisible

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughput.cpp, строка 96 · function

```
bool UDMMaterialStageThroughput::IsInputVisible(int32 InThroughputInputIndex) const
```

AST · строки 96–131

```
98 Объявляет — UDMMaterialStage* Stage = GetStage();
99 Вызывает check(Stage)
101 Если (UDMMaterialSubStage* SubStage = Cast<UDMMaterialSubStage>(Stage))
103   Записывает в Stage значение SubStage->GetParentMostStage()
106 Объявляет — UDMMaterialLayerObject* Layer = Stage->GetLayer();
107 Вызывает check(Layer)
109 Объявляет — bool bSupportsUVLink = false;
111 Если (SupportsLayerMaskTextureUVLink())
113   Если (UDMMaterialStage* BaseStage = Layer->GetStage(EDMMaterialLayerStage::Base))
115     Если (BaseStage->IsEnabled())
117       Если (UDMMaterialStageThroughput* BaseThroughput = Cast<UDMMaterialStageThroughput>(BaseStage->GetSource()))
119         Записывает в bSupportsUVLink значение BaseThroughput->SupportsLayerMaskTextureUVLink()
125 Если (bSupportsUVLink && InThroughputInputIndex == GetLayerMaskTextureUVLinkInputIndex())
127   Возвращает !Layer->IsTextureUVLinkEnabled() || Layer->GetStageType(Stage) != EDMMaterialLayerStage::Mask
130 Возвращает true
```

<a id="sym-877423"></a>

## UDMMaterialStageThroughput::ShouldKeepInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughput.cpp, строка 133 · function

```
bool UDMMaterialStageThroughput::ShouldKeepInput(int32 InThroughputInputIndex)
```

AST · строки 133–265

```
135 Объявляет — UDMMaterialStage* Stage = GetStage();
136 Вызывает check(Stage)
138 Если (!CanChangeInput(InThroughputInputIndex) || !Stage->IsInputMapped(InThroughputInputIndex))
140   Возвращает false
143 Объявляет — UDMMaterialLayerObject* Layer = Stage->GetLayer();
144 Вызывает check(Layer)
146 Объявляет — const EDMMaterialPropertyType StageProperty = Layer->GetMaterialProperty();
147 Объявляет — const TArray<FDMMaterialStageConnection>& InputConnectionMap = Stage->GetInputConnectionMap();
149 Если (!InputConnectionMap.IsValidIndex(InThroughputInputIndex))
151   Возвращает false
154 Если (InputConnectors[InThroughputInputIndex].Type == EDMValueType::VT_Float_Any || InputConnectors[InThroughputInputIndex].Type == EDMValueType::VT_Texture)
156   Возвращает false
159 Объявляет — const int32 RequiredInputCount = UDMValueDefinitionLibrary::GetValueDefinition(InputConnectors[InThroughputInputIndex].Type).GetFloatCount();
161 Объявляет — int32 ActualInputCount = 0;
163 Перебор — for (const FDMMaterialStageConnectorChannel& Channel : InputConnectionMap[InThroughputInputIndex].Channels)
165   Объявляет — int32 ThisInputCount = 0;
167   Выбор ветви — switch (Channel.SourceIndex)
169     Ветка FDMMaterialStageConnectorChannel::NO_SOURCE
170       Возвращает false
172     Ветка FDMMaterialStageConnectorChannel::PREVIOUS_STAGE
174       Если (UDMMaterialLayerObject* PreviousLayer = Layer->GetPreviousLayer(StageProperty, EDMMaterialLayerStage::Base))
176         Если (UDMMaterialStage* MaskStage = PreviousLayer->GetStage(EDMMaterialLayerStage::Mask))
178           Вызывает check(MaskStage->GetSource())
180           Объявляет — const TArray<FDMMaterialStageConnector>& PreviousStageOutputConnectors = MaskStage->GetSource()->GetOutputConnectors();
181           Вызывает check(PreviousStageOutputConnectors.IsValidIndex(Channel.OutputIndex))
183           Если (UDMValueDefinitionLibrary::GetValueDefinition(PreviousStageOutputConnectors[Channel.OutputIndex].Type).IsFloatType() == false)
185             Вызывает check(InputConnectionMap[InThroughputInputIndex].Channels.Num() == 1)
187             Возвращает InputConnectors[InThroughputInputIndex].IsCompatibleWith(PreviousStageOutputConnectors[Channel.OutputIndex])
189           Иначе
191             Вызывает check(RequiredInputCount > 0)
194           Если (Channel.OutputChannel == FDMMaterialStageConnectorChannel::WHOLE_CHANNEL)
196             Записывает в ThisInputCount значение UDMValueDefinitionLibrary::GetValueDefinition(PreviousStageOutputConnectors[Channel.OutputIndex].Type).GetFloatCount()
198           Иначе
200             Записывает в ThisInputCount значение !!(Channel.OutputChannel & FDMMaterialStageConnectorChannel::FIRST_CHANNEL) + !!(Channel.OutputChannel & FDMMaterialStageConnectorChannel::SECOND_CHANNEL) + !!(Channel.OutputChannel & FDMMaterialStageConnectorChannel::THIRD_CHANNEL) + !!(Channel.OutputChannel & FDMMaterialStageConnectorChannel::FOURTH_CHANNEL)
206             Записывает в ThisInputCount значение FMath::Min( ThisInputCount, static_cast<int32>(UDMValueDefinitionLibrary::GetValueDefinition(PreviousStageOutputConnectors[Channel.OutputIndex].Type).GetFloatCount()) )
214       Выходит из ближайшего цикла или switch — break;
218     Ветка default
220       Объявляет — const int32 InputObjectIdx = Channel.SourceIndex - FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT;
221       Объявляет — const TArray<UDMMaterialStageInput*>& StageInputs = Stage->GetInputs();
222       Вызывает check(StageInputs.IsValidIndex(InputObjectIdx))
224       Объявляет — const TArray<FDMMaterialStageConnector>& InputOutputConnectors = StageInputs[InputObjectIdx]->GetOutputConnectors();
225       Вызывает check(InputOutputConnectors.IsValidIndex(Channel.OutputIndex))
227       Если (UDMValueDefinitionLibrary::GetValueDefinition(InputOutputConnectors[Channel.OutputIndex].Type).IsFloatType() == false)
229         Вызывает check(InputConnectionMap[InThroughputInputIndex].Channels.Num() == 1)
231         Возвращает InputConnectors[InThroughputInputIndex].IsCompatibleWith(InputOutputConnectors[Channel.OutputIndex])
233       Иначе
235         Вызывает check(RequiredInputCount > 0)
238       Если (Channel.OutputChannel == FDMMaterialStageConnectorChannel::WHOLE_CHANNEL)
240         Записывает в ThisInputCount значение UDMValueDefinitionLibrary::GetValueDefinition(InputOutputConnectors[Channel.OutputIndex].Type).GetFloatCount()
242       Иначе
244         Записывает в ThisInputCount значение !!(Channel.OutputChannel & FDMMaterialStageConnectorChannel::FIRST_CHANNEL) + !!(Channel.OutputChannel & FDMMaterialStageConnectorChannel::SECOND_CHANNEL) + !!(Channel.OutputChannel & FDMMaterialStageConnectorChannel::THIRD_CHANNEL) + !!(Channel.OutputChannel & FDMMaterialStageConnectorChannel::FOURTH_CHANNEL)
250         Записывает в ThisInputCount значение FMath::Min( ThisInputCount, static_cast<int32>(UDMValueDefinitionLibrary::GetValueDefinition(InputOutputConnectors[Channel.OutputIndex].Type).GetFloatCount()) )
256       Выходит из ближайшего цикла или switch — break;
260   Обновляет ActualInputCount операцией += с ThisInputCount
264 Возвращает (ActualInputCount == 1) || (ActualInputCount == RequiredInputCount)
```

<a id="sym-877424"></a>

## UDMMaterialStageThroughput::ConnectOutputToInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughput.cpp, строка 267 · function

```
void UDMMaterialStageThroughput::ConnectOutputToInput(const TSharedRef<FDMMaterialBuildState> & InBuildState,int32 InThroughputInputIndex,int32 InExpressionInputIndex,UMaterialExpression * InSourceExpression,int32 InSourceOutputIndex,int32 InSourceOutputChannel)
```

AST · строки 267–287

```
270 Вызывает check(InSourceExpression)
271 Вызывает check(InSourceExpression->GetOutputs().IsValidIndex(InSourceOutputIndex))
273 Объявляет — const TArray<UMaterialExpression*>& TargetExpressions = InBuildState->GetStageSourceExpressions(this);
274 Вызывает check(!TargetExpressions.IsEmpty())
276 Объявляет — UMaterialExpression* TargetExpression = GetExpressionForInput(TargetExpressions, InThroughputInputIndex, InExpressionInputIndex);
277 Вызывает check(TargetExpression->GetInput(InExpressionInputIndex))
279 Вызывает ConnectOutputToInput_Internal( InBuildState, TargetExpression, InExpressionInputIndex, InSourceExpression, InSourceOutputIndex, InSourceOutputChannel )
```

<a id="sym-877425"></a>

## UDMMaterialStageThroughput::ConnectOutputToInput_Internal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughput.cpp, строка 289 · function

```
void UDMMaterialStageThroughput::ConnectOutputToInput_Internal(const TSharedRef<FDMMaterialBuildState> & InBuildState,UMaterialExpression * InTargetExpression,int32 InExpressionInputIndex,UMaterialExpression * InSourceExpression,int32 InSourceOutputIndex,int32 InSourceOutputChannel) const
```

AST · строки 289–350

```
292 Вызывает check(InTargetExpression != InSourceExpression)
294 Объявляет — FExpressionInput* ExpressionInput = InTargetExpression->GetInput(InExpressionInputIndex);
296 Если (InSourceOutputChannel == FDMMaterialStageConnectorChannel::WHOLE_CHANNEL)
298   Вызывает InSourceExpression->ConnectExpression(ExpressionInput, InSourceOutputIndex)
300 Иначе
300   Если (InSourceExpression->IsA<UMaterialExpressionTextureBase>() && (InSourceOutputChannel == FDMMaterialStageConnectorChannel::FIRST_CHANNEL || InSourceOutputChannel == FDMMaterialStageConnectorChannel::SECOND_CHANNEL || InSourceOutputChannel == FDMMaterialStageConnectorChannel::THIRD_CHANNEL || InSourceOutputChannel == FDMMaterialStageConnectorChannel::FOURTH_CHANNEL))
306     Выбор ветви — switch (InSourceOutputChannel)
308       Ветка FDMMaterialStageConnectorChannel::FIRST_CHANNEL
309         Вызывает InSourceExpression->ConnectExpression(ExpressionInput, 1)
310         Выходит из ближайшего цикла или switch — break;
312       Ветка FDMMaterialStageConnectorChannel::SECOND_CHANNEL
313         Вызывает InSourceExpression->ConnectExpression(ExpressionInput, 2)
314         Выходит из ближайшего цикла или switch — break;
316       Ветка FDMMaterialStageConnectorChannel::THIRD_CHANNEL
317         Вызывает InSourceExpression->ConnectExpression(ExpressionInput, 3)
318         Выходит из ближайшего цикла или switch — break;
320       Ветка FDMMaterialStageConnectorChannel::FOURTH_CHANNEL
321         Вызывает InSourceExpression->ConnectExpression(ExpressionInput, 4)
322         Выходит из ближайшего цикла или switch — break;
324       Ветка default
325         Вызывает checkNoEntry()
328   Иначе
330     Объявляет — const int32 MaskedOutput = InBuildState->GetBuildUtils().FindOutputForBitmask( InSourceExpression, InSourceOutputChannel );
335     Если (MaskedOutput == INDEX_NONE)
337       Объявляет — UMaterialExpression* MaskExpression = InBuildState->GetBuildUtils().CreateExpressionBitMask( InSourceExpression, InSourceOutputIndex, InSourceOutputChannel );
343       Вызывает MaskExpression->ConnectExpression(ExpressionInput, 0)
345     Иначе
347       Вызывает InSourceExpression->ConnectExpression(ExpressionInput, MaskedOutput)
```

<a id="sym-877426"></a>

## UDMMaterialStageThroughput::GetLayerMaskTextureUVLinkInputIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughput.cpp, строка 352 · function

```
int32 UDMMaterialStageThroughput::GetLayerMaskTextureUVLinkInputIndex() const
```

AST · строки 352–355

```
354 Возвращает INDEX_NONE
```

<a id="sym-877427"></a>

## UDMMaterialStageThroughput::GetLayerMaskLinkTextureUVInputExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughput.cpp, строка 357 · function

```
FDMExpressionInput UDMMaterialStageThroughput::GetLayerMaskLinkTextureUVInputExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

AST · строки 357–377

```
359 Вызывает check(SupportsLayerMaskTextureUVLink())
361 Объявляет — int32 TextureUVInputIdx = GetLayerMaskTextureUVLinkInputIndex();
362 Вызывает check(TextureUVInputIdx != INDEX_NONE)
364 Объявляет — FDMMaterialStageConnectorChannel Channel;
365 Объявляет — FDMExpressionInput ExpressionInput;
367 Записывает в ExpressionInput.OutputIndex значение ResolveInput( InBuildState, TextureUVInputIdx, Channel, ExpressionInput.OutputExpressions )
374 Записывает в ExpressionInput.OutputChannel значение Channel.OutputChannel
376 Возвращает ExpressionInput
```

<a id="sym-877428"></a>

## UDMMaterialStageThroughput::GetExpressionForInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughput.cpp, строка 379 · function

```
UMaterialExpression * UDMMaterialStageThroughput::GetExpressionForInput(const TArray<UMaterialExpression * > & InStageSourceExpressions,int32 InThroughputInputIndex,int32 InExpressionInputIndex)
```

AST · строки 379–385

```
382 Вызывает check(!InStageSourceExpressions.IsEmpty())
384 Возвращает InStageSourceExpressions[0]
```

<a id="sym-877429"></a>

## UDMMaterialStageThroughput::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughput.cpp, строка 387 · function

```
void UDMMaterialStageThroughput::OnComponentAdded()
```

AST · строки 387–410

```
389 Если (!IsComponentValid())
391   Завершает вызов без значения
394 Вызывает Super::OnComponentAdded()
396 Если (IsComponentValid())
398   Объявляет — const FDMUpdateGuard Guard;
400   Цикл — for (int32 InputIdx = 0; InputIdx < InputConnectors.Num(); ++InputIdx)
402     Если (ShouldKeepInput(InputIdx))
404       Переходит к следующей итерации — continue;
407     Вызывает AddDefaultInput(InputIdx)
```

<a id="sym-877430"></a>

## UDMMaterialStageThroughput::AddDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughput.cpp, строка 412 · function

```
void UDMMaterialStageThroughput::AddDefaultInput(int32 InInputIndex) const
```

AST · строки 412–520

```
414 Если (!IsComponentValid())
416   Завершает вызов без значения
419 Объявляет — static const FText UVName = LOCTEXT("UV", "UV");
421 Вызывает check(InputConnectors.IsValidIndex(InInputIndex))
423 Объявляет — UDMMaterialStage* Stage = GetStage();
424 Вызывает check(Stage)
426 Выбор ветви — switch (InputConnectors[InInputIndex].Type)
428   Ветка default
429     Вызывает checkNoEntry()
430     Выходит из ближайшего цикла или switch — break;
432   Ветка EDMValueType::VT_None
433   Ветка EDMValueType::VT_Float_Any
434     Выходит из ближайшего цикла или switch — break;
436   Ветка EDMValueType::VT_Float2
437     Если (InputConnectors[InInputIndex].Name.EqualTo(UVName))
439       Вызывает UDMMaterialStageInputTextureUV::ChangeStageInput_UV( Stage, InInputIndex, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
446     Иначе
448       Вызывает UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( Stage, InInputIndex, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, EDMValueType::VT_Float2, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
456     Выходит из ближайшего цикла или switch — break;
458   Ветка EDMValueType::VT_Float3_RGB
459     Вызывает UDMMaterialStageInputExpression::ChangeStageInput_Expression( Stage, UDMMaterialStageExpressionTextureSample::StaticClass(), InInputIndex, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
467     Выходит из ближайшего цикла или switch — break;
469   Ветка EDMValueType::VT_Float4_RGBA
470     Вызывает UDMMaterialStageInputExpression::ChangeStageInput_Expression( Stage, UDMMaterialStageExpressionTextureSample::StaticClass(), InInputIndex, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 5, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
478     Выходит из ближайшего цикла или switch — break;
480   Ветка EDMValueType::VT_Float1
481   Ветка EDMValueType::VT_Float3_RPY
482   Ветка EDMValueType::VT_Float3_XYZ
483   Ветка EDMValueType::VT_Texture
484     Вызывает UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( Stage, InInputIndex, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, InputConnectors[InInputIndex].Type, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
491     Выходит из ближайшего цикла или switch — break;
493   Ветка EDMValueType::VT_ColorAtlas
495     Если (UDMMaterialLayerObject* Layer = Stage->GetLayer())
497       Если (Layer->GetStageType(Stage) == EDMMaterialLayerStage::Mask)
499         Вызывает UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( Stage, InInputIndex, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, EDMValueType::VT_ColorAtlas, FDMMaterialStageConnectorChannel::FOURTH_CHANNEL )
506         Выходит из ближайшего цикла или switch — break;
510     Вызывает UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( Stage, InInputIndex, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, EDMValueType::VT_ColorAtlas, FDMMaterialStageConnectorChannel::THREE_CHANNELS )
517     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-877431"></a>

## UDMMaterialStageThroughput::ResolveInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughput.cpp, строка 522 · function

```
int32 UDMMaterialStageThroughput::ResolveInput(const TSharedRef<FDMMaterialBuildState> & InBuildState,int32 InThroughputInputIndex,FDMMaterialStageConnectorChannel & OutChannel,TArray<UMaterialExpression * > & OutExpressions) const
```

AST · строки 522–641

```
525 Объявляет — UDMMaterialStage* Stage = GetStage();
526 Вызывает check(Stage)
528 Объявляет — UDMMaterialStage* ParentMostStage = Stage;
530 Если (UDMMaterialSubStage* SubStage = Cast<UDMMaterialSubStage>(Stage))
532   Записывает в ParentMostStage значение SubStage->GetParentMostStage()
535 Объявляет — UDMMaterialLayerObject* Layer = ParentMostStage->GetLayer();
536 Вызывает check(Layer)
538 Если (Layer->IsTextureUVLinkEnabled() && Layer->GetStage(EDMMaterialLayerStage::Base, /* Enabled Only */ true) && Layer->GetStageType(ParentMostStage) == EDMMaterialLayerStage::Mask && SupportsLayerMaskTextureUVLink() && (GetLayerMaskTextureUVLinkInputIndex() == INDEX_NONE || GetLayerMaskTextureUVLinkInputIndex() == InThroughputInputIndex))
544   Объявляет — const int32 OutputIndex = ResolveLayerMaskTextureUVLinkInput( InBuildState, InThroughputInputIndex, OutChannel, OutExpressions );
551   Если (OutputIndex != INDEX_NONE)
553     Возвращает OutChannel.OutputIndex
557 Объявляет — const TArray<FDMMaterialStageConnection>& InputConnectionMap = Stage->GetInputConnectionMap();
559 Если (!InputConnectionMap.IsValidIndex(InThroughputInputIndex))
561   Возвращает INDEX_NONE
564 Если (InputConnectionMap[InThroughputInputIndex].Channels.IsEmpty())
566   Возвращает INDEX_NONE
569 Если (InputConnectionMap[InThroughputInputIndex].Channels.Num() == 1)
572   Записывает в OutChannel значение InputConnectionMap[InThroughputInputIndex].Channels[0]
574   Возвращает ResolveInputChannel( InBuildState, InThroughputInputIndex, 0, OutChannel, OutExpressions )
584 Вызывает check(UDMValueDefinitionLibrary::GetValueDefinition(InputConnectors[InThroughputInputIndex].Type).IsFloatType())
587 Вызывает check(InputConnectionMap[InThroughputInputIndex].Channels.Num() <= 4)
589 Перебор — for (const FDMMaterialStageConnectorChannel& Channel : InputConnectionMap[InThroughputInputIndex].Channels)
591   Вызывает check(Channel.OutputChannel != FDMMaterialStageConnectorChannel::WHOLE_CHANNEL)
594 Записывает в OutChannel.OutputIndex значение 0
595 Записывает в OutChannel.OutputChannel значение FDMMaterialStageConnectorChannel::WHOLE_CHANNEL
597 Объявляет — UMaterialExpression* MakeFloat = nullptr;
599 Выбор ветви — switch (InputConnectionMap[InThroughputInputIndex].Channels.Num())
601   Ветка 2
602     Записывает в MakeFloat значение FDMMaterialFunctionLibrary::Get().GetMakeFloat2(InBuildState->GetDynamicMaterial(), UE_DM_NodeComment_Default)
603     Выходит из ближайшего цикла или switch — break;
605   Ветка 3
606     Записывает в MakeFloat значение FDMMaterialFunctionLibrary::Get().GetMakeFloat3(InBuildState->GetDynamicMaterial(), UE_DM_NodeComment_Default)
607     Выходит из ближайшего цикла или switch — break;
609   Ветка 4
610     Записывает в MakeFloat значение FDMMaterialFunctionLibrary::Get().GetMakeFloat3(InBuildState->GetDynamicMaterial(), UE_DM_NodeComment_Default)
611     Выходит из ближайшего цикла или switch — break;
613   Ветка default
614     Вызывает checkNoEntry()
615     Возвращает INDEX_NONE
618 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < InputConnectionMap[InThroughputInputIndex].Channels.Num(); ++ChannelIdx)
620   Объявляет — FDMMaterialStageConnectorChannel ChannelTemp = InputConnectionMap[InThroughputInputIndex].Channels[ChannelIdx];
621   Объявляет — TArray<UMaterialExpression*> ChannelExpressions;
623   Вызывает ResolveInputChannel( InBuildState, InThroughputInputIndex, ChannelIdx, ChannelTemp, ChannelExpressions )
631   Вызывает check(ChannelExpressions.IsEmpty() == false)
633   Вызывает OutExpressions.Append(ChannelExpressions)
635   Вызывает ChannelExpressions.Last()->ConnectExpression(MakeFloat->GetInput(ChannelIdx), ChannelTemp.OutputIndex)
638 Вызывает OutExpressions.Add(MakeFloat)
640 Возвращает 0
```

<a id="sym-877432"></a>

## UDMMaterialStageThroughput::ResolveLayerMaskTextureUVLinkInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughput.cpp, строка 643 · function

```
int32 UDMMaterialStageThroughput::ResolveLayerMaskTextureUVLinkInput(const TSharedRef<FDMMaterialBuildState> & InBuildState,int32 InThroughputInputIndex,FDMMaterialStageConnectorChannel & OutChannel,TArray<UMaterialExpression * > & OutExpressions) const
```

AST · строки 643–659

```
646 Объявляет — UDMMaterialStage* Stage = GetStage();
647 Вызывает check(Stage)
649 Объявляет — UDMMaterialLayerObject* Layer = Stage->GetLayer();
650 Вызывает check(Layer)
651 Вызывает check(Layer->GetStage(EDMMaterialLayerStage::Base))
653 Возвращает ResolveLayerMaskTextureUVLinkInputImpl( InBuildState, Layer->GetStage(EDMMaterialLayerStage::Base)->GetSource(), OutChannel, OutExpressions )
```

<a id="sym-877433"></a>

## UDMMaterialStageThroughput::ResolveLayerMaskTextureUVLinkInputImpl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughput.cpp, строка 661 · function

```
int32 UDMMaterialStageThroughput::ResolveLayerMaskTextureUVLinkInputImpl(const TSharedRef<FDMMaterialBuildState> & InBuildState,const UDMMaterialStageSource * InStageSource,FDMMaterialStageConnectorChannel & OutChannel,TArray<UMaterialExpression * > & OutExpressions)
```

AST · строки 661–708

```
664 Объявляет — FDMExpressionInput ConnectedInputExpressions;
666 Если (const UDMMaterialStageInputTextureUV* InputTextureUV = Cast<const UDMMaterialStageInputTextureUV>(InStageSource))
668   Вызывает InputTextureUV->GenerateExpressions(InBuildState)
669   Записывает в OutExpressions значение InBuildState->GetStageSourceExpressions(InputTextureUV)
670   Записывает в OutChannel.OutputIndex значение 0
671   Записывает в OutChannel.OutputChannel значение FDMMaterialStageConnectorChannel::WHOLE_CHANNEL
673   Возвращает 0
676 Иначе
676   Если (const UDMMaterialStageThroughput* Throughput = Cast<const UDMMaterialStageThroughput>(InStageSource))
678     Если (Throughput->SupportsLayerMaskTextureUVLink())
680       Записывает в ConnectedInputExpressions значение Throughput->GetLayerMaskLinkTextureUVInputExpressions(InBuildState)
684   Иначе
684     Если (const UDMMaterialStageInputThroughput* InputThroughput = Cast<const UDMMaterialStageInputThroughput>(InStageSource))
686       Если (InputThroughput->GetMaterialStageThroughput())
688         Объявляет — UDMMaterialStageThroughput* InputThroughputActual = InputThroughput->GetMaterialStageThroughput();
689         Вызывает check(InputThroughputActual)
691         Если (InputThroughputActual->SupportsLayerMaskTextureUVLink())
693           Записывает в ConnectedInputExpressions значение InputThroughputActual->GetLayerMaskLinkTextureUVInputExpressions(InBuildState)
698 Если (ConnectedInputExpressions.IsValid())
700   Записывает в OutChannel.OutputIndex значение ConnectedInputExpressions.OutputIndex
701   Записывает в OutChannel.OutputChannel значение ConnectedInputExpressions.OutputChannel
702   Записывает в OutExpressions значение ConnectedInputExpressions.OutputExpressions
704   Возвращает ConnectedInputExpressions.OutputIndex
707 Возвращает INDEX_NONE
```

<a id="sym-877434"></a>

## UDMMaterialStageThroughput::ResolveInputChannel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughput.cpp, строка 710 · function

```
int32 UDMMaterialStageThroughput::ResolveInputChannel(const TSharedRef<FDMMaterialBuildState> & InBuildState,int32 InThroughputInputIndex,int32 InChannelIndex,FDMMaterialStageConnectorChannel & OutChannel,TArray<UMaterialExpression * > & OutExpressions) const
```

AST · строки 710–888

```
713 Если (OutChannel.SourceIndex == FDMMaterialStageConnectorChannel::NO_SOURCE)
715   Возвращает INDEX_NONE
718 Вызывает check(InputConnectors.IsValidIndex(InThroughputInputIndex))
720 Объявляет — UDMMaterialStage* Stage = GetStage();
721 Вызывает check(Stage)
723 Объявляет — const TArray<FDMMaterialStageConnector>* InputSourceOutputConnectors = nullptr;
724 Объявляет — int32 InnateMaskOutput = INDEX_NONE;
725 Объявляет — int32 NodeOutputIndex = INDEX_NONE;
726 Объявляет — int32 OutputChannelOverride = INDEX_NONE;
727 Объявляет — UMaterialExpression* LastExpression = nullptr;
729 Если (OutChannel.SourceIndex == FDMMaterialStageConnectorChannel::PREVIOUS_STAGE)
731   Объявляет — UDMMaterialLayerObject* Layer = Stage->GetLayer();
732   Вызывает check(Layer)
734   Если (UDMMaterialLayerObject* PreviousLayer = Layer->GetPreviousLayer(OutChannel.MaterialProperty, EDMMaterialLayerStage::Base))
736     Вызывает PreviousLayer->GenerateExpressions(InBuildState)
738     Объявляет — const TArray<UMaterialExpression*>& PreviousLayerExpressions = InBuildState->GetLayerExpressions(PreviousLayer);
739     Вызывает check(!PreviousLayerExpressions.IsEmpty())
740     Записывает в LastExpression значение PreviousLayerExpressions.Last()
741     Вызывает OutExpressions.Add(LastExpression)
743     Объявляет — UDMMaterialStage* PreviousStage = PreviousLayer->GetLastValidStage(EDMMaterialLayerStage::All);
744     Вызывает check(PreviousStage)
746     Объявляет — UDMMaterialStageSource* PreviousStageSource = PreviousStage->GetSource();
747     Вызывает check(PreviousStageSource)
749     Записывает в InputSourceOutputConnectors значение &(PreviousStageSource->GetOutputConnectors())
750     Вызывает check(InputSourceOutputConnectors->IsValidIndex(OutChannel.OutputIndex))
752     Записывает в NodeOutputIndex значение (*InputSourceOutputConnectors)[OutChannel.OutputIndex].Index
753     Записывает в InnateMaskOutput значение PreviousStageSource->GetInnateMaskOutput(NodeOutputIndex, OutChannel.OutputChannel)
755   Иначе
757     Объявляет — UMaterialExpressionConstant3Vector* Black = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionConstant3Vector>(UE_DM_NodeComment_Default);
758     Записывает в Black->Constant значение FLinearColor(0, 0, 0, 1)
760     Записывает в LastExpression значение Black
761     Вызывает OutExpressions.Add(Black)
763     Записывает в NodeOutputIndex значение 0
764     Записывает в InnateMaskOutput значение INDEX_NONE
767 Иначе
769   Объявляет — const TArray<UDMMaterialStageInput*> StageInputs = Stage->GetInputs();
771   Объявляет — const int32 StageInputIdx = OutChannel.SourceIndex - FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT;
772   Вызывает check(StageInputs.IsValidIndex(StageInputIdx))
774   Объявляет — UDMMaterialStageInput* InputValue = StageInputs[StageInputIdx];
775   Вызывает InputValue->GenerateExpressions(InBuildState)
777   Вызывает OutExpressions.Append(InBuildState->GetStageSourceExpressions(InputValue))
779   Если (OutExpressions.IsEmpty())
781     Вызывает UE_LOGF(LogDynamicMaterialEditor, Error, "No expressions generated!")
783     Объявляет — UMaterialExpressionScalarParameter* NewExpression = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionScalarParameter>( UE_DM_NodeComment_Default );
787     Записывает в NewExpression->DefaultValue значение 0.f
788     Записывает в LastExpression значение NewExpression
790   Иначе
792     Записывает в LastExpression значение OutExpressions.Last()
795   Записывает в InputSourceOutputConnectors значение &(InputValue->GetOutputConnectors())
796   Вызывает check(InputSourceOutputConnectors->IsValidIndex(OutChannel.OutputIndex))
799   Записывает в NodeOutputIndex значение (*InputSourceOutputConnectors)[OutChannel.OutputIndex].Index
800   Записывает в InnateMaskOutput значение InputValue->GetInnateMaskOutput(NodeOutputIndex, OutChannel.OutputChannel)
801   Записывает в OutputChannelOverride значение InputValue->GetOutputChannelOverride(OutChannel.OutputIndex)
805 Объявляет — const int32 OutputFloatCount = InputSourceOutputConnectors ? UDMValueDefinitionLibrary::GetValueDefinition((*InputSourceOutputConnectors)[OutChannel.OutputIndex].Type).GetFloatCount() : 3;
806 Объявляет — const bool bOutputIsFloatType = InputSourceOutputConnectors ? UDMValueDefinitionLibrary::GetValueDefinition((*InputSourceOutputConnectors)[OutChannel.OutputIndex].Type).IsFloatType() : true;
807 Объявляет — const int32 InputFloatCount = UDMValueDefinitionLibrary::GetValueDefinition(InputConnectors[InThroughputInputIndex].Type).GetFloatCount();
809 Если (OutChannel.OutputChannel == FDMMaterialStageConnectorChannel::WHOLE_CHANNEL && bOutputIsFloatType && OutputFloatCount > 0 && InputFloatCount > 0)
812   Если (OutputFloatCount > InputFloatCount)
814     Объявляет — int32 ComponentMask = 0;
816     Цикл — for (int32 FloatIdx = 1; FloatIdx <= InputFloatCount; ++FloatIdx)
818       Обновляет ComponentMask операцией += с UE::DynamicMaterialEditor::Private::ChannelIndexToChannelBit(FloatIdx)
821     Записывает в OutChannel.OutputChannel значение ComponentMask
825 Если (OutputChannelOverride != INDEX_NONE)
827   Записывает в OutChannel.OutputChannel значение OutputChannelOverride
830 Если (InnateMaskOutput != INDEX_NONE)
832   Записывает в OutChannel.OutputChannel значение FDMMaterialStageConnectorChannel::WHOLE_CHANNEL
834   Возвращает InnateMaskOutput
837 Если (OutChannel.OutputChannel == FDMMaterialStageConnectorChannel::WHOLE_CHANNEL && bOutputIsFloatType && OutputFloatCount > 0 && InputFloatCount > 0 && OutputFloatCount < InputFloatCount)
840   Объявляет — UMaterialExpressionAppendVector* Append = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionAppendVector>(UE_DM_NodeComment_Default);
841   Записывает в Append->A.Expression значение LastExpression
842   Записывает в Append->A.OutputIndex значение NodeOutputIndex
844   Выбор ветви — switch (InputFloatCount - OutputFloatCount)
846     Ветка 1
848       Объявляет — UMaterialExpressionConstant* Constant = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionConstant>(UE_DM_NodeComment_Default);
849       Вызывает OutExpressions.Add(Constant)
850       Записывает в Constant->R значение 0.f
851       Записывает в Append->B.Expression значение Constant
852       Выходит из ближайшего цикла или switch — break;
855     Ветка 2
857       Объявляет — UMaterialExpressionConstant2Vector* Constant2 = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionConstant2Vector>(UE_DM_NodeComment_Default);
858       Вызывает OutExpressions.Add(Constant2)
859       Записывает в Constant2->R значение 0.f
860       Записывает в Constant2->G значение 0.f
861       Записывает в Append->B.Expression значение Constant2
862       Выходит из ближайшего цикла или switch — break;
865     Ветка 3
867       Объявляет — UMaterialExpressionConstant3Vector* Constant3 = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionConstant3Vector>(UE_DM_NodeComment_Default);
868       Вызывает OutExpressions.Add(Constant3)
869       Записывает в Constant3->Constant значение FLinearColor::Black
870       Записывает в Append->B.Expression значение Constant3
871       Выходит из ближайшего цикла или switch — break;
874     Ветка default
875       Вызывает checkNoEntry()
876       Выходит из ближайшего цикла или switch — break;
879   Записывает в Append->B.OutputIndex значение 0
880   Вызывает OutExpressions.Add(Append)
882   Записывает в OutChannel.OutputChannel значение FDMMaterialStageConnectorChannel::WHOLE_CHANNEL
884   Возвращает 0
887 Возвращает NodeOutputIndex
```

<a id="sym-877435"></a>

## UDMMaterialStageThroughput::GeneratePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughput.cpp, строка 890 · function

```
void UDMMaterialStageThroughput::GeneratePreviewMaterial(UMaterial * InPreviewMaterial)
```

AST · строки 890–978

```
892 Если (!IsComponentValid())
894   Завершает вызов без значения
897 Объявляет — UDMMaterialStage* Stage = GetStage();
898 Вызывает check(Stage)
900 Объявляет — UDMMaterialLayerObject* Layer = Stage->GetLayer();
901 Вызывает check(Layer)
903 Объявляет — UDMMaterialSlot* Slot = Layer->GetSlot();
904 Вызывает check(Slot)
906 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = Slot->GetMaterialModelEditorOnlyData();
907 Вызывает check(ModelEditorOnlyData)
909 Объявляет — const TArray<FDMMaterialStageConnection>& InputConnectionMap = Stage->GetInputConnectionMap();
910 Объявляет — const TArray<UDMMaterialStageInput*>& StageInputs = Stage->GetInputs();
911 Объявляет — TArray<UE::DynamicMaterialEditor::Private::FDMInputInputs> Inputs;
912 Объявляет — bool bHasStageInput = false;
914 Цикл — for (int32 InputIdx = 0; InputIdx < InputConnectors.Num(); ++InputIdx)
916   Объявляет — TArray<UDMMaterialStageInput*> ChannelInputs;
918   Если (!InputConnectionMap.IsValidIndex(InputIdx))
920     Переходит к следующей итерации — continue;
923   Вызывает ChannelInputs.SetNum(InputConnectionMap[InputIdx].Channels.Num())
924   Объявляет — bool bNonStageInput = false;
926   Цикл — for (int32 ChannelIdx = 0; ChannelIdx < InputConnectionMap[InputIdx].Channels.Num(); ++ChannelIdx)
928     Если (InputConnectionMap[InputIdx].Channels[ChannelIdx].SourceIndex == FDMMaterialStageConnectorChannel::PREVIOUS_STAGE)
930       Записывает в bHasStageInput значение true
931       Записывает в ChannelInputs[ChannelIdx] значение nullptr
932       Переходит к следующей итерации — continue;
935     Если (InputConnectionMap[InputIdx].Channels[ChannelIdx].SourceIndex >= FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT)
937       Объявляет — int32 StageInputIdx = InputConnectionMap[InputIdx].Channels[ChannelIdx].SourceIndex - FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT;
938       Записывает в ChannelInputs[ChannelIdx] значение StageInputs[StageInputIdx]
939       Записывает в bNonStageInput значение true
940       Переходит к следующей итерации — continue;
944   Если (ChannelInputs.IsEmpty())
946     Переходит к следующей итерации — continue;
949   Если (bNonStageInput)
951     Вызывает Inputs.Add({InputIdx, ChannelInputs})
955 Объявляет — TSharedRef<FDMMaterialBuildState> BuildState = ModelEditorOnlyData->CreateBuildState(InPreviewMaterial);
956 Вызывает BuildState->SetPreviewObject(this)
958 Если (!bHasStageInput || Inputs.IsEmpty())
960   Вызывает Stage->GenerateExpressions(BuildState)
961   Объявляет — UMaterialExpression* StageExpression = BuildState->GetLastStageExpression(Stage);
963   Вызывает BuildState->GetBuildUtils().UpdatePreviewMaterial( StageExpression, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 32 )
970 Иначе
972   Вызывает UE::DynamicMaterialEditor::Private::BuildExpressionInputs( BuildState, InputConnectionMap, Inputs )
```

<a id="sym-877436"></a>

## UDMMaterialStageThroughput::GenerateThroughputList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughput.cpp, строка 980 · function

```
void UDMMaterialStageThroughput::GenerateThroughputList()
```

AST · строки 980–997

```
982 Вызывает Throughputs.Empty()
984 Объявляет — const TArray<TStrongObjectPtr<UClass>>& SourceList = UDMMaterialStageSource::GetAvailableSourceClasses();
986 Перебор — for (const TStrongObjectPtr<UClass>& SourceClass : SourceList)
988   Объявляет — UDMMaterialStageThroughput* StageThroughputCDO = Cast<UDMMaterialStageThroughput>(SourceClass->GetDefaultObject(true));
990   Если (!StageThroughputCDO)
992     Переходит к следующей итерации — continue;
995   Вызывает Throughputs.Add(SourceClass)
```

<a id="sym-877437"></a>

## UDMMaterialStageThroughput::UDMMaterialStageThroughput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughput.cpp, строка 999 · function

```
UDMMaterialStageThroughput::UDMMaterialStageThroughput()
```

AST · строки 999–1002

```
1000 Инициализирует — : UDMMaterialStageThroughput(FText::GetEmpty())
1001 Пустое тело функции.
```

<a id="sym-877438"></a>

## UDMMaterialStageThroughput::UDMMaterialStageThroughput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughput.cpp, строка 1004 · function

```
UDMMaterialStageThroughput::UDMMaterialStageThroughput(const FText & InName)
```

AST · строки 1004–1007

```
1005 Инициализирует — : Name(InName)
1006 Пустое тело функции.
```

<a id="sym-877439"></a>

## UE::DynamicMaterialEditor::Private::GetAlphaBlend

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 38 · function

```
UMaterialFunctionInterface * UE::DynamicMaterialEditor::Private::GetAlphaBlend()
```

AST · строки 38–46

```
40 Объявляет — static UMaterialFunctionInterface* AlphaBlend = FDMMaterialFunctionLibrary::Get().GetFunction( "DM_AlphaBlend", TEXT("/Script/Engine.MaterialFunction'/DynamicMaterial/MaterialFunctions/MF_DM_AlphaBlend.MF_DM_AlphaBlend'") );
45 Возвращает AlphaBlend
```

<a id="sym-877440"></a>

## UDMMaterialStageThroughputLayerBlend::CreateStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 49 · function

```
UDMMaterialStage * UDMMaterialStageThroughputLayerBlend::CreateStage(UDMMaterialLayerObject * InLayer)
```

AST · строки 49–62

```
51 Объявляет — const FDMUpdateGuard Guard;
53 Объявляет — UDMMaterialStage* NewStage = UDMMaterialStage::CreateMaterialStage(InLayer);
55 Объявляет — UDMMaterialStageThroughputLayerBlend* NewLayerBlend = NewObject<UDMMaterialStageThroughputLayerBlend>(NewStage, NAME_None, RF_Transactional);
56 Вызывает check(NewLayerBlend)
58 Вызывает NewStage->SetSource(NewLayerBlend)
59 Вызывает NewStage->SetCanChangeSource(false)
61 Возвращает NewStage
```

<a id="sym-877441"></a>

## UDMMaterialStageThroughputLayerBlend::UDMMaterialStageThroughputLayerBlend

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 64 · function

```
UDMMaterialStageThroughputLayerBlend::UDMMaterialStageThroughputLayerBlend()
```

AST · строки 64–85

```
65 Инициализирует — : UDMMaterialStageThroughput( LOCTEXT("LayerBlend", "Layer Blend") )
69 Вызывает InputConnectors.Add({InputPreviousLayer, LOCTEXT("PreviousLayer", "Previous Layer"), EDMValueType::VT_Float_Any})
70 Вызывает InputConnectors.Add({InputBaseStage, LOCTEXT("BaseStage", "Base Stage"), EDMValueType::VT_Float_Any})
71 Вызывает InputConnectors.Add({InputMaskSource, LOCTEXT("MaskSource", "Mask Source"), EDMValueType::VT_Float1})
73 Вызывает OutputConnectors.Add({0, LOCTEXT("Blend", "Blend"), EDMValueType::VT_Float_Any})
75 Записывает в bInputRequired значение true
76 Записывает в bAllowNestedInputs значение true
77 Записывает в bPremultiplyAlpha значение true
78 Записывает в MaskChannelOverride значение EAvaColorChannel::None
80 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialStageThroughputLayerBlend, MaskChannelOverride))
81 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialStageThroughputLayerBlend, bPremultiplyAlpha))
83 Записывает в bBlockUpdate значение false
84 Записывает в bIsAlphaOnlyBlend значение false
```

<a id="sym-877442"></a>

## UDMMaterialStageThroughputLayerBlend::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 87 · function

```
void UDMMaterialStageThroughputLayerBlend::OnComponentAdded()
```

AST · строки 87–106

```
89 Вызывает Super::OnComponentAdded()
91 Если (!IsComponentValid())
93   Завершает вызов без значения
96 Вызывает InitBlendStage()
98 Вызывает UpdateAlphaOnlyMaskStatus()
100 Если (bIsAlphaOnlyBlend)
102   Вызывает UpdateAlphaOnlyMasks(EDMUpdateType::Structure)
105 Вызывает PushMaskChannelOverride()
```

<a id="sym-877443"></a>

## UDMMaterialStageThroughputLayerBlend::AddDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 108 · function

```
void UDMMaterialStageThroughputLayerBlend::AddDefaultInput(int32 InInputIndex) const
```

AST · строки 108–151

```
110 Если (!IsComponentValid())
112   Завершает вызов без значения
115 Объявляет — UDMMaterialStage* Stage = GetStage();
116 Вызывает check(Stage)
118 Объявляет — UDMMaterialLayerObject* Layer = Stage->GetLayer();
119 Вызывает check(Layer)
121 Выбор ветви — switch (InInputIndex)
123   Ветка InputPreviousLayer
124   Ветка InputBaseStage
126     Выходит из ближайшего цикла или switch — break;
128   Ветка InputMaskSource
130     Объявляет — UDMMaterialStageInputValue* InputValue = UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( Stage, InInputIndex, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, EDMValueType::VT_Float3_RGB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL );
137     Вызывает check(InputValue)
139     Объявляет — UDMMaterialValueFloat3RGB* InputColor = Cast<UDMMaterialValueFloat3RGB>(InputValue->GetValue());
140     Вызывает check(InputColor)
142     Вызывает InputColor->SetDefaultValue(FLinearColor::White)
143     Вызывает InputColor->ApplyDefaultValue()
144     Выходит из ближайшего цикла или switch — break;
147   Ветка default
148     Вызывает checkNoEntry()
149     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-877444"></a>

## UDMMaterialStageThroughputLayerBlend::CanChangeInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 153 · function

```
bool UDMMaterialStageThroughputLayerBlend::CanChangeInput(int32 InputIndex) const
```

AST · строки 153–156

```
155 Возвращает (InputIndex == InputMaskSource)
```

<a id="sym-877445"></a>

## UDMMaterialStageThroughputLayerBlend::IsInputVisible

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 158 · function

```
bool UDMMaterialStageThroughputLayerBlend::IsInputVisible(int32 InputIndex) const
```

AST · строки 158–166

```
160 Если (!Super::IsInputVisible(InputIndex))
162   Возвращает false
165 Возвращает (InputIndex == InputMaskSource)
```

<a id="sym-877446"></a>

## UDMMaterialStageThroughputLayerBlend::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 168 · function

```
void UDMMaterialStageThroughputLayerBlend::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

AST · строки 168–218

```
170 Если (bBlockUpdate)
172   Завершает вызов без значения
175 Если (!FDMUpdateGuard::CanUpdate())
177   Завершает вызов без значения
180 Если (!IsComponentValid())
182   Завершает вызов без значения
185 Если (HasComponentBeenRemoved())
187   Завершает вызов без значения
190 Если (EnumHasAnyFlags(InUpdateType, EDMUpdateType::Structure))
192   Объявляет — UDMMaterialStage* Stage = GetStage();
193   Вызывает check(Stage)
195   Записывает в InputConnectors[1].Type значение EDMValueType::VT_Float_Any
196   Записывает в OutputConnectors[0].Type значение EDMValueType::VT_Float_Any
198   Если (UDMMaterialLayerObject* Layer = Stage->GetLayer())
200     Если (const UDMMaterialStageSource* LayerSource = Layer->GetStage(EDMMaterialLayerStage::Base)->GetSource())
202       Объявляет — const TArray<FDMMaterialStageConnector>& LayerSourceOutputConnectors = LayerSource->GetOutputConnectors();
203       Вызывает check(LayerSourceOutputConnectors.IsValidIndex(0))
205       Записывает в InputConnectors[InputBaseStage].Type значение LayerSourceOutputConnectors[0].Type
206       Записывает в OutputConnectors[0].Type значение LayerSourceOutputConnectors[0].Type
211 Вызывает UpdateLinkedInputStage(InUpdateType)
213 Вызывает UpdateAlphaOnlyMasks(InUpdateType)
215 Вызывает Super::Update(InSource, InUpdateType)
217 Вызывает PullMaskChannelOverride()
```

<a id="sym-877447"></a>

## UDMMaterialStageThroughputLayerBlend::ResolveInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 220 · function

```
int32 UDMMaterialStageThroughputLayerBlend::ResolveInput(const TSharedRef<FDMMaterialBuildState> & InBuildState,int32 InputIndex,FDMMaterialStageConnectorChannel & OutChannel,TArray<UMaterialExpression * > & OutExpressions) const
```

AST · строки 220–282

```
222 Выбор ветви — switch (InputIndex)
224   Ветка InputPreviousLayer
226     Объявляет — const UDMMaterialStage* Stage = GetStage();
227     Вызывает check(Stage)
229     Объявляет — UDMMaterialLayerObject* Layer = Stage->GetLayer();
230     Вызывает check(Layer)
232     Объявляет — EDMMaterialPropertyType StageProperty = Layer->GetMaterialProperty();
233     Вызывает check(StageProperty != EDMMaterialPropertyType::None)
235     Если (UDMMaterialLayerObject* PreviousLayer = Layer->GetPreviousLayer(StageProperty, EDMMaterialLayerStage::Base))
237       Вызывает PreviousLayer->GenerateExpressions(InBuildState)
239       Объявляет — const TArray<UMaterialExpression*>& PreviousLayerExpressions = InBuildState->GetLayerExpressions(PreviousLayer);
240       Вызывает check(!PreviousLayerExpressions.IsEmpty())
242       Вызывает OutExpressions.Add(PreviousLayerExpressions.Last())
243       Возвращает 0
246     Объявляет — UMaterialExpressionConstant3Vector* Constant3Vector = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionConstant3Vector>(UE_DM_NodeComment_Default);
247     Вызывает check(Constant3Vector)
249     Записывает в Constant3Vector->Constant значение FLinearColor::Black
251     Вызывает OutExpressions.Add(Constant3Vector)
253     Возвращает 0
256   Ветка InputBaseStage
258     Объявляет — const UDMMaterialStage* Stage = GetStage();
259     Вызывает check(Stage)
261     Объявляет — UDMMaterialLayerObject* Layer = Stage->GetLayer();
262     Вызывает check(Layer)
264     Объявляет — UDMMaterialStage* BaseStage = Layer->GetStage(EDMMaterialLayerStage::Base, /* Enabled Only */ true);
265     Вызывает check(BaseStage)
267     Вызывает BaseStage->GenerateExpressions(InBuildState)
269     Объявляет — const TArray<UMaterialExpression*>& BaseStageExpressions = InBuildState->GetStageExpressions(BaseStage);
270     Вызывает OutExpressions.Add(BaseStageExpressions.Last())
272     Возвращает OutChannel.OutputIndex
275   Ветка InputMaskSource
276     Возвращает ResolveMaskInput(InBuildState, InputIndex, OutChannel, OutExpressions)
278   Ветка default
279     Вызывает checkNoEntry()
280     Возвращает OutChannel.OutputIndex
```

<a id="sym-877448"></a>

## UDMMaterialStageThroughputLayerBlend::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 284 · function

```
void UDMMaterialStageThroughputLayerBlend::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

AST · строки 284–306

```
286 Если (!IsComponentValid() || !IsComponentAdded())
288   Завершает вызов без значения
291 Если (InBuildState->HasStageSource(this))
293   Завершает вызов без значения
296 Объявляет — UObject* PreviewObject = InBuildState->GetPreviewObject();
298 Если (PreviewObject == this || PreviewObject == GetStage())
300   Вызывает GeneratePreviewExpressions(InBuildState)
302 Иначе
304   Вызывает GenerateMainExpressions(InBuildState)
```

<a id="sym-877449"></a>

## UDMMaterialStageThroughputLayerBlend::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 308 · function

```
void UDMMaterialStageThroughputLayerBlend::PostLoad()
```

AST · строки 308–315

```
310 Вызывает Super::PostLoad()
312 Вызывает InitBlendStage()
314 Вызывает PullMaskChannelOverride()
```

<a id="sym-877450"></a>

## UDMMaterialStageThroughputLayerBlend::PostEditImport

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 317 · function

```
void UDMMaterialStageThroughputLayerBlend::PostEditImport()
```

AST · строки 317–322

```
319 Вызывает Super::PostEditImport()
321 Вызывает InitBlendStage()
```

<a id="sym-877451"></a>

## UDMMaterialStageThroughputLayerBlend::PostEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 324 · function

```
void UDMMaterialStageThroughputLayerBlend::PostEditUndo()
```

AST · строки 324–329

```
326 Вызывает Super::PostEditUndo()
328 Вызывает PullMaskChannelOverride()
```

<a id="sym-877452"></a>

## UDMMaterialStageThroughputLayerBlend::InitBlendStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 331 · function

```
void UDMMaterialStageThroughputLayerBlend::InitBlendStage()
```

AST · строки 331–337

```
333 Объявляет — UDMMaterialStage* Stage = GetStage();
334 Вызывает check(Stage)
336 Вызывает Stage->GetOnUpdate().AddUObject(this, &UDMMaterialStageThroughputLayerBlend::OnStageUpdated)
```

<a id="sym-877453"></a>

## UDMMaterialStageThroughputLayerBlend::GenerateMainExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 339 · function

```
void UDMMaterialStageThroughputLayerBlend::GenerateMainExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

AST · строки 339–421

```
341 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
343 Вызывает check(GetAlphaBlend())
345 Объявляет — UMaterialExpressionMaterialFunctionCall* FunctionCall = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionMaterialFunctionCall>(UE_DM_NodeComment_Default);
346 Вызывает FunctionCall->SetMaterialFunction(GetAlphaBlend())
347 Вызывает FunctionCall->UpdateFromFunctionResource()
349 Объявляет — TArray<UMaterialExpression*> Expressions = {FunctionCall};
351 Объявляет — bool bIsOpacitySlot = false;
352 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = nullptr;
353 Объявляет — UDMMaterialSlot* RGBSlot = nullptr;
354 Объявляет — EDMMaterialPropertyType RGBProperty = EDMMaterialPropertyType::None;
356 Если (UDMMaterialStage* Stage = GetStage())
358   Если (UDMMaterialLayerObject* Layer = Stage->GetLayer())
360     Выбор ветви — switch (Layer->GetMaterialProperty())
362       Ветка EDMMaterialPropertyType::Opacity
363       Ветка EDMMaterialPropertyType::OpacityMask
364         Записывает в bIsOpacitySlot значение true
365         Выходит из ближайшего цикла или switch — break;
367       Ветка default
368         Записывает в bIsOpacitySlot значение false
369         Выходит из ближайшего цикла или switch — break;
372     Если (bIsOpacitySlot)
374       Если (UDMMaterialSlot* Slot = Layer->GetSlot())
376         Записывает в ModelEditorOnlyData значение Slot->GetMaterialModelEditorOnlyData()
378         Если (ModelEditorOnlyData)
380           Если (UDMMaterialSlot* BaseColorSlot = ModelEditorOnlyData->GetSlotForEnabledMaterialProperty(EDMMaterialPropertyType::BaseColor))
382             Записывает в RGBProperty значение EDMMaterialPropertyType::BaseColor
383             Записывает в RGBSlot значение BaseColorSlot
385           Иначе
385             Если (UDMMaterialSlot* EmissiveColorSlot = ModelEditorOnlyData->GetSlotForEnabledMaterialProperty(EDMMaterialPropertyType::EmissiveColor))
387               Записывает в RGBProperty значение EDMMaterialPropertyType::EmissiveColor
388               Записывает в RGBSlot значение EmissiveColorSlot
396 Если (bIsOpacitySlot && ModelEditorOnlyData && RGBSlot && RGBProperty != EDMMaterialPropertyType::None)
398   Объявляет — UMaterialExpression* LastExpression = nullptr;
399   Объявляет — int32 OutputIndex;
400   Объявляет — int32 OutputChannel;
401   Вызывает UDMMaterialProperty::GenerateOpacityExpressions(InBuildState, RGBSlot, RGBProperty, LastExpression, OutputIndex, OutputChannel)
403   Если (LastExpression)
405     Вызывает Expressions.Add(LastExpression)
407     Объявляет — UMaterialExpressionMultiply* Multiply = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionMultiply>(UE_DM_NodeComment_Default);
408     Записывает в Multiply->A.Expression значение LastExpression
409     Записывает в Multiply->A.OutputIndex значение OutputIndex
410     Вызывает SetMask(Multiply->A, LastExpression->GetOutputs()[OutputIndex], OutputChannel)
412     Записывает в Multiply->B.Expression значение FunctionCall
413     Записывает в Multiply->B.OutputIndex значение 0
414     Вызывает SetMask(Multiply->B, FunctionCall->GetOutputs()[0], FDMMaterialStageConnectorChannel::WHOLE_CHANNEL)
416     Вызывает Expressions.Add(Multiply)
420 Вызывает InBuildState->AddStageSourceExpressions(this, Expressions)
```

<a id="sym-877454"></a>

## UDMMaterialStageThroughputLayerBlend::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 423 · function

```
void UDMMaterialStageThroughputLayerBlend::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

AST · строки 423–428

```
425 Вызывает Super::PostEditorDuplicate(InMaterialModel, InParent)
427 Вызывает InitBlendStage()
```

<a id="sym-877455"></a>

## UDMMaterialStageThroughputLayerBlend::IsPropertyVisible

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 430 · function

```
bool UDMMaterialStageThroughputLayerBlend::IsPropertyVisible(FName InProperty) const
```

AST · строки 430–440

```
432 Объявляет — static const FName MaskChannelName = GET_MEMBER_NAME_CHECKED(UDMMaterialStageThroughputLayerBlend, MaskChannelOverride);
434 Если (InProperty == MaskChannelName)
436   Возвращает CanUseMaskChannelOverride()
439 Возвращает Super::IsPropertyVisible(InProperty)
```

<a id="sym-877456"></a>

## UDMMaterialStageThroughputLayerBlend::GeneratePreviewExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 442 · function

```
void UDMMaterialStageThroughputLayerBlend::GeneratePreviewExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

AST · строки 442–470

```
444 Объявляет — UDMMaterialStage* Stage = GetStage();
445 Вызывает check(Stage)
447 Объявляет — const TArray<UDMMaterialStageInput*>& StageInputs = Stage->GetInputs();
448 Объявляет — const TArray<FDMMaterialStageConnection>& StageConnections = Stage->GetInputConnectionMap();
450 Если (StageConnections.IsValidIndex(InputMaskSource) && StageConnections[InputMaskSource].Channels.IsEmpty() == false)
452   Объявляет — int32 StageInputIdx = StageConnections[InputMaskSource].Channels[0].SourceIndex - FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT;
454   Если (StageInputs.IsValidIndex(StageInputIdx))
456     Вызывает StageInputs[StageInputIdx]->GenerateExpressions(InBuildState)
457     Объявляет — TArray<UMaterialExpression*> MaskInputExpressions = InBuildState->GetStageSourceExpressions(StageInputs[StageInputIdx]);
458     Вызывает check(!MaskInputExpressions.IsEmpty())
460     Если (UDMMaterialLayerObject* Layer = Stage->GetLayer())
462       Объявляет — int32 Channel = FDMMaterialStageConnectorChannel::WHOLE_CHANNEL;
463       Объявляет — int32 OutputIndex = 0;
464       Вызывает Layer->ApplyEffects(InBuildState, Stage, MaskInputExpressions, Channel, OutputIndex)
467     Вызывает InBuildState->AddStageSourceExpressions(this, MaskInputExpressions)
```

<a id="sym-877457"></a>

## UDMMaterialStageThroughputLayerBlend::UpdateLinkedInputStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 472 · function

```
void UDMMaterialStageThroughputLayerBlend::UpdateLinkedInputStage(EDMUpdateType InUpdateType)
```

AST · строки 472–542

```
474 Объявляет — UDMMaterialStage* MaskStage = GetTypedParent<UDMMaterialStage>(/* bInAllowSubclasses */ true);
476 Если (!MaskStage)
478   Завершает вызов без значения
481 Если (UDMMaterialSubStage* SubStage = Cast<UDMMaterialSubStage>(MaskStage))
483   Записывает в MaskStage значение SubStage->GetParentMostStage()
486 Объявляет — UDMMaterialLayerObject* Layer = MaskStage->GetLayer();
488 Если (!Layer)
490   Завершает вызов без значения
493 Если (Layer->GetStageType(MaskStage) != EDMMaterialLayerStage::Mask)
495   Завершает вызов без значения
498 Объявляет — UDMMaterialStage* BaseStage = Layer->GetStage(EDMMaterialLayerStage::Base);
500 Если (!BaseStage)
502   Завершает вызов без значения
505 Объявляет — bool bInputInCommon = false;
507 Перебор — for (UDMMaterialStageInput* MaskInput : MaskStage->GetInputs())
509   Перебор — for (UDMMaterialStageInput* BaseInput : BaseStage->GetInputs())
511     Если (MaskInput == BaseInput)
513       Записывает в bInputInCommon значение true
514       Выходит из ближайшего цикла или switch — break;
517     Если (UDMMaterialStageInputValue* MaskInputValue = Cast<UDMMaterialStageInputValue>(MaskInput))
519       Если (UDMMaterialStageInputValue* BaseInputValue = Cast<UDMMaterialStageInputValue>(BaseInput))
521         Если (MaskInputValue->GetValue() && MaskInputValue->GetValue() == BaseInputValue->GetValue())
523           Записывает в bInputInCommon значение true
524           Выходит из ближайшего цикла или switch — break;
530   Если (bInputInCommon)
532     Выходит из ближайшего цикла или switch — break;
536 Если (bInputInCommon)
538   Записывает в bBlockUpdate значение true
539   Вызывает BaseStage->Update(this, InUpdateType)
540   Записывает в bBlockUpdate значение false
```

<a id="sym-877458"></a>

## UDMMaterialStageThroughputLayerBlend::GetStageDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 544 · function

```
FText UDMMaterialStageThroughputLayerBlend::GetStageDescription() const
```

AST · строки 544–564

```
546 Если (UDMMaterialStage* Stage = GetStage())
548   Объявляет — const TArray<FDMMaterialStageConnection>& InputMap = Stage->GetInputConnectionMap();
550   Если (InputMap.IsValidIndex(UDMMaterialStageThroughputLayerBlend::InputMaskSource) && InputMap[UDMMaterialStageThroughputLayerBlend::InputMaskSource].Channels.IsValidIndex(0))
553     Объявляет — TArray<UDMMaterialStageInput*> Inputs = Stage->GetInputs();
554     Объявляет — const int32 StageInputIdx = InputMap[UDMMaterialStageThroughputLayerBlend::InputMaskSource].Channels[0].SourceIndex - FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT;
556     Если (Inputs.IsValidIndex(StageInputIdx))
558       Возвращает Inputs[StageInputIdx]->GetComponentDescription()
563 Возвращает Super::GetComponentDescription()
```

<a id="sym-877459"></a>

## UDMMaterialStageThroughputLayerBlend::GenerateStagePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 566 · function

```
bool UDMMaterialStageThroughputLayerBlend::GenerateStagePreviewMaterial(UDMMaterialStage * InStage,UMaterial * InPreviewMaterial,UMaterialExpression * & OutMaterialExpression,int32 & OutputIndex)
```

AST · строки 566–731

```
569 Вызывает check(InStage)
570 Вызывает check(InPreviewMaterial)
572 Объявляет — UDMMaterialLayerObject* Layer = InStage->GetLayer();
573 Вызывает check(Layer)
575 Объявляет — UDMMaterialStage* StageActual = InStage;
576 Объявляет — UDMMaterialStageSource* PreviewSource = nullptr;
578 Если (UDMMaterialStageInputExpression* InputExpression = Cast<UDMMaterialStageInputExpression>(GetInputMask()))
580   Если (UDMMaterialStageExpressionTextureSample* TextureSample = Cast<UDMMaterialStageExpressionTextureSample>(InputExpression->GetMaterialStageExpression()))
582     Если (TextureSample->GetUseBaseTexture())
584       Если (const UDMMaterialStageExpressionTextureSample* BaseTextureSample = TextureSample->GetBaseTextureSample())
586         Объявляет — UDMMaterialStage* BaseStage = BaseTextureSample->GetStage();
588         Если (UDMMaterialSubStage* SubStage = Cast<UDMMaterialSubStage>(BaseStage))
590           Записывает в BaseStage значение SubStage->GetParentMostStage()
593         Если (BaseStage)
595           Если (UDMMaterialStageBlend* Blend = Cast<UDMMaterialStageBlend>(BaseStage->GetSource()))
597             Если (UDMMaterialStageInput* BaseInputExpression = Blend->GetInputB())
599               Записывает в StageActual значение BaseStage
600               Записывает в PreviewSource значение BaseInputExpression
609 Объявляет — UDMMaterialLayerObject* LayerActual = StageActual->GetLayer();
610 Вызывает check(LayerActual)
612 Объявляет — UDMMaterialSlot* Slot = LayerActual->GetSlot();
613 Вызывает check(Slot)
615 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = Slot->GetMaterialModelEditorOnlyData();
616 Вызывает check(ModelEditorOnlyData)
618 Объявляет — const TArray<FDMMaterialStageConnection>& InputConnectionMap = InStage->GetInputConnectionMap();
620 Если (!InputConnectionMap.IsValidIndex(InputMaskSource) || InputConnectionMap[InputMaskSource].Channels.Num() != 1)
623   Возвращает false
626 Объявляет — TSharedRef<FDMMaterialBuildState> BuildState = ModelEditorOnlyData->CreateBuildState(InPreviewMaterial);
627 Вызывает BuildState->SetPreviewObject(StageActual)
629 Если (!PreviewSource)
631   Записывает в PreviewSource значение GetInputMask()
634 Вызывает PreviewSource->GenerateExpressions(BuildState)
635 Объявляет — TArray<UMaterialExpression*> SourceExpressions = BuildState->GetStageSourceExpressions(PreviewSource);
637 Если (SourceExpressions.IsEmpty())
639   Возвращает false
642 Объявляет — UMaterialExpression* ComponentMask = SourceExpressions.Last();
643 Записывает в OutputIndex значение InputConnectionMap[InputMaskSource].Channels[0].OutputIndex
644 Объявляет — int32 Channel;
645 Объявляет — bool bGenerateBitmask = true;
648 Объявляет — const UDMMaterialStageSource* Source = nullptr;
650 Перебор — for (const TPair<const UDMMaterialStageSource*, TArray<UMaterialExpression*>>& Pair : BuildState->GetStageSourceMap())
652   Если (Pair.Value.IsEmpty())
654     Переходит к следующей итерации — continue;
657   Если (Pair.Value.Last() == ComponentMask)
659     Записывает в Source значение Pair.Key
660     Выходит из ближайшего цикла или switch — break;
664 Если (Source && Source->GetOutputConnectors().IsValidIndex(OutputIndex))
666   Записывает в OutputIndex значение Source->GetOutputConnectors()[OutputIndex].Index
668   Объявляет — const int32 InnateOutputIndex = Source->GetInnateMaskOutput(OutputIndex, InputConnectionMap[InputMaskSource].Channels[0].OutputChannel);
670   Если (InnateOutputIndex != INDEX_NONE)
672     Записывает в OutputIndex значение InnateOutputIndex
673     Записывает в bGenerateBitmask значение false
678 Если (bGenerateBitmask)
681   Если (InputConnectionMap[InputMaskSource].Channels[0].OutputChannel & FDMMaterialStageConnectorChannel::FIRST_CHANNEL)
683     Записывает в Channel значение FDMMaterialStageConnectorChannel::FIRST_CHANNEL
685   Иначе
685     Если (InputConnectionMap[InputMaskSource].Channels[0].OutputChannel & FDMMaterialStageConnectorChannel::SECOND_CHANNEL)
687       Записывает в Channel значение FDMMaterialStageConnectorChannel::SECOND_CHANNEL
689     Иначе
689       Если (InputConnectionMap[InputMaskSource].Channels[0].OutputChannel & FDMMaterialStageConnectorChannel::THIRD_CHANNEL)
691         Записывает в Channel значение FDMMaterialStageConnectorChannel::THIRD_CHANNEL
693       Иначе
693         Если (InputConnectionMap[InputMaskSource].Channels[0].OutputChannel & FDMMaterialStageConnectorChannel::FOURTH_CHANNEL)
695           Записывает в Channel значение FDMMaterialStageConnectorChannel::FOURTH_CHANNEL
697         Иначе
699           Записывает в Channel значение FDMMaterialStageConnectorChannel::FIRST_CHANNEL
702   Объявляет — const int32 MaskedOutput = BuildState->GetBuildUtils().FindOutputForBitmask( ComponentMask, Channel );
707   Если (MaskedOutput == INDEX_NONE)
709     Записывает в ComponentMask значение BuildState->GetBuildUtils().CreateExpressionBitMask( ComponentMask, OutputIndex, Channel )
715     Вызывает SourceExpressions.Add(ComponentMask)
717     Записывает в OutputIndex значение 0
718     Записывает в Channel значение FDMMaterialStageConnectorChannel::WHOLE_CHANNEL
720   Иначе
722     Записывает в OutputIndex значение MaskedOutput
726 Вызывает Layer->ApplyEffects(BuildState, InStage, SourceExpressions, Channel, OutputIndex)
728 Записывает в OutMaterialExpression значение SourceExpressions.Last()
730 Возвращает true
```

<a id="sym-877460"></a>

## UDMMaterialStageThroughputLayerBlend::NotifyPostChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 733 · function

```
void UDMMaterialStageThroughputLayerBlend::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FEditPropertyChain * InPropertyThatChanged)
```

AST · строки 733–752

```
735 Если (!IsComponentValid())
737   Завершает вызов без значения
740 Объявляет — static const FName MaskChannelName = GET_MEMBER_NAME_CHECKED(UDMMaterialStageThroughputLayerBlend, MaskChannelOverride);
742 Если (InPropertyChangedEvent.GetPropertyName() == MaskChannelName)
744   Вызывает PushMaskChannelOverride()
746 Иначе
748   Вызывает PullMaskChannelOverride()
751 Вызывает Super::NotifyPostChange(InPropertyChangedEvent, InPropertyThatChanged)
```

<a id="sym-877461"></a>

## UDMMaterialStageThroughputLayerBlend::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 754 · function

```
void UDMMaterialStageThroughputLayerBlend::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 754–764

```
756 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
758 Объявляет — static const FName MaskChannelOverrideName = GET_MEMBER_NAME_CHECKED(UDMMaterialStageThroughputLayerBlend, MaskChannelOverride);
760 Если (InPropertyChangedEvent.GetPropertyName() == MaskChannelOverrideName)
762   Вызывает PushMaskChannelOverride()
```

<a id="sym-877462"></a>

## UDMMaterialStageThroughputLayerBlend::ConnectOutputToInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 766 · function

```
void UDMMaterialStageThroughputLayerBlend::ConnectOutputToInput(const TSharedRef<FDMMaterialBuildState> & InBuildState,int32 InInputIdx,int32 InExpressionInputIndex,UMaterialExpression * InSourceExpression,int32 InSourceOutputIndex,int32 InSourceOutputChannel)
```

AST · строки 766–850

```
769 Вызывает check(InSourceExpression)
770 Вызывает check(InSourceExpression->GetOutputs().IsValidIndex(InSourceOutputIndex))
771 Вызывает check(InExpressionInputIndex >= InputPreviousLayer && InExpressionInputIndex <= InputMaskSource)
773 Объявляет — const TArray<UMaterialExpression*>& StageSourceExpressions = InBuildState->GetStageSourceExpressions(this);
774 Вызывает check(!StageSourceExpressions.IsEmpty())
776 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
778 Вызывает check(GetAlphaBlend())
780 Объявляет — TArray<FFunctionExpressionInput> Inputs;
781 Объявляет — TArray<FFunctionExpressionOutput> Outputs;
782 Вызывает GetAlphaBlend()->GetInputsAndOutputs(Inputs, Outputs)
784 Объявляет — int32 InputPreviousIndex = INDEX_NONE;
785 Объявляет — int32 InputLayerIndex = INDEX_NONE;
786 Объявляет — int32 InputMaskIndex = INDEX_NONE;
789 Цикл — for (int32 InputIdx = 0; InputIdx < Inputs.Num(); ++InputIdx)
791   Если (Inputs[InputIdx].ExpressionInput->InputType == FunctionInput_Vector3)
793     Если (InputPreviousIndex == INDEX_NONE)
795       Записывает в InputPreviousIndex значение InputIdx
797     Иначе
797       Если (InputLayerIndex == INDEX_NONE)
799         Записывает в InputLayerIndex значение InputIdx
802   Иначе
802     Если (Inputs[InputIdx].ExpressionInput->InputType == FunctionInput_Scalar)
804       Если (InputMaskIndex == INDEX_NONE)
806         Записывает в InputMaskIndex значение InputIdx
811 Выбор ветви — switch (InExpressionInputIndex)
813   Ветка InputPreviousLayer
814     Вызывает ConnectOutputToInput_Internal( InBuildState, StageSourceExpressions[0] /* FunctionCall */, InputPreviousIndex, InSourceExpression, InSourceOutputIndex, InSourceOutputChannel )
822     Выходит из ближайшего цикла или switch — break;
824   Ветка InputBaseStage
825     Вызывает ConnectOutputToInput_Internal( InBuildState, StageSourceExpressions[0] /* FunctionCall */, InputLayerIndex, InSourceExpression, InSourceOutputIndex, InSourceOutputChannel )
833     Выходит из ближайшего цикла или switch — break;
835   Ветка InputMaskSource
836     Вызывает ConnectOutputToInput_Internal( InBuildState, StageSourceExpressions[0] /* FunctionCall */, InputMaskIndex, InSourceExpression, InSourceOutputIndex, InSourceOutputChannel )
844     Выходит из ближайшего цикла или switch — break;
846   Ветка default
847     Вызывает checkNoEntry()
848     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-877463"></a>

## UDMMaterialStageThroughputLayerBlend::OnPostInputAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 852 · function

```
void UDMMaterialStageThroughputLayerBlend::OnPostInputAdded(int32 InInputIdx)
```

AST · строки 852–860

```
854 Вызывает Super::OnPostInputAdded(InInputIdx)
856 Если (MaskChannelOverride != EAvaColorChannel::None)
858   Вызывает PushMaskChannelOverride()
```

<a id="sym-877464"></a>

## UDMMaterialStageThroughputLayerBlend::GetMaskOutput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 862 · function

```
void UDMMaterialStageThroughputLayerBlend::GetMaskOutput(const TSharedRef<FDMMaterialBuildState> & InBuildState,UMaterialExpression * & OutExpression,int32 & OutOutputIndex,int32 & OutOutputChannel) const
```

AST · строки 862–871

```
865 Объявляет — FDMMaterialStageConnectorChannel Channel;
866 Объявляет — TArray<UMaterialExpression*> Expressions;
868 Записывает в OutOutputIndex значение ResolveInput(InBuildState, 2, Channel, Expressions)
869 Записывает в OutOutputChannel значение Channel.OutputChannel
870 Записывает в OutExpression значение Expressions.Last()
```

<a id="sym-877465"></a>

## UDMMaterialStageThroughputLayerBlend::SetPremultiplyAlpha

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 873 · function

```
void UDMMaterialStageThroughputLayerBlend::SetPremultiplyAlpha(bool bInValue)
```

AST · строки 873–888

```
875 Если (!IsComponentValid())
877   Завершает вызов без значения
880 Если (bPremultiplyAlpha == bInValue)
882   Завершает вызов без значения
885 Записывает в bPremultiplyAlpha значение bInValue
887 Вызывает Update(this, EDMUpdateType::Structure)
```

<a id="sym-877466"></a>

## UDMMaterialStageThroughputLayerBlend::ResolveMaskInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 890 · function

```
int32 UDMMaterialStageThroughputLayerBlend::ResolveMaskInput(const TSharedRef<FDMMaterialBuildState> & InBuildState,int32 InputIndex,FDMMaterialStageConnectorChannel & OutChannel,TArray<UMaterialExpression * > & OutExpressions) const
```

AST · строки 890–1026

```
893 Объявляет — bool bIsSharedBaseTextureSample = false;
895 Если (UDMMaterialStageInputExpression* InputExpression = Cast<UDMMaterialStageInputExpression>(GetInputMask()))
897   Если (UDMMaterialStageExpressionTextureSample* TextureSample = Cast<UDMMaterialStageExpressionTextureSample>(InputExpression->GetMaterialStageExpression()))
899     Если (TextureSample->GetUseBaseTexture())
901       Если (const UDMMaterialStageExpressionTextureSample* BaseTextureSample = TextureSample->GetBaseTextureSample())
903         Вызывает BaseTextureSample->GenerateExpressions(InBuildState)
904         Записывает в OutExpressions значение InBuildState->GetStageSourceExpressions(BaseTextureSample)
906         Выбор ветви — switch (MaskChannelOverride)
908           Ветка default
909           Ветка EAvaColorChannel::Red
910             Записывает в OutChannel.OutputIndex значение 1
911             Выходит из ближайшего цикла или switch — break;
913           Ветка EAvaColorChannel::Green
914             Записывает в OutChannel.OutputIndex значение 2
915             Выходит из ближайшего цикла или switch — break;
917           Ветка EAvaColorChannel::Blue
918             Записывает в OutChannel.OutputIndex значение 3
919             Выходит из ближайшего цикла или switch — break;
921           Ветка EAvaColorChannel::Alpha
922             Записывает в OutChannel.OutputIndex значение 4
923             Выходит из ближайшего цикла или switch — break;
926         Записывает в bIsSharedBaseTextureSample значение true
932 Если (!bIsSharedBaseTextureSample)
935   Записывает в OutChannel.OutputIndex значение Super::ResolveInput(InBuildState, InputIndex, OutChannel, OutExpressions)
938 Объявляет — UDMMaterialStage* ThisStage = GetStage();
939 Вызывает check(ThisStage)
941 Объявляет — UDMMaterialLayerObject* ThisLayer = ThisStage->GetLayer();
942 Вызывает check(ThisLayer)
943 Вызывает check(ThisLayer->GetStage(EDMMaterialLayerStage::Mask))
945 Вызывает ThisLayer->ApplyEffects( InBuildState, ThisStage, OutExpressions, OutChannel.OutputChannel, OutChannel.OutputIndex )
953 Цикл с условием — while (UDMMaterialLayerObject* NextLayer = ThisLayer->GetNextLayer(ThisLayer->GetMaterialProperty(), EDMMaterialLayerStage::Mask))
955   Объявляет — UDMMaterialStage* NextMaskStage = NextLayer->GetStage(EDMMaterialLayerStage::Mask, /* Enabled Only */ true);
959   Если (!NextMaskStage || NextLayer->GetStage(EDMMaterialLayerStage::Base, /* Enabled Only */ true))
961     Выходит из ближайшего цикла или switch — break;
965   Объявляет — UDMMaterialStageThroughputLayerBlend* NextMaskBlend = Cast<UDMMaterialStageThroughputLayerBlend>(NextMaskStage->GetSource());
967   Если (!NextMaskBlend)
969     Выходит из ближайшего цикла или switch — break;
973   Объявляет — FDMMaterialStageConnectorChannel NextOutChannel;
974   Объявляет — TArray<UMaterialExpression*> NextOutExpressions;
976   Вызывает NextMaskBlend->ResolveInput( InBuildState, InputIndex, NextOutChannel, NextOutExpressions )
983   Если (NextOutExpressions.IsEmpty())
985     Выходит из ближайшего цикла или switch — break;
988   Вызывает NextLayer->ApplyEffects( InBuildState, NextMaskStage, NextOutExpressions, NextOutChannel.OutputChannel, NextOutChannel.OutputIndex )
996   Объявляет — UMaterialExpressionMultiply* AlphaMultiply = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionMultiply>(UE_DM_NodeComment_Default);
998   Вызывает ConnectOutputToInput_Internal( InBuildState, AlphaMultiply, 0, OutExpressions.Last(), OutChannel.OutputIndex, OutChannel.OutputChannel )
1007   Вызывает ConnectOutputToInput_Internal( InBuildState, AlphaMultiply, 1, NextOutExpressions.Last(), NextOutChannel.OutputIndex, NextOutChannel.OutputChannel )
1016   Вызывает OutExpressions.Append(NextOutExpressions)
1017   Вызывает OutExpressions.Add(AlphaMultiply)
1019   Записывает в OutChannel.OutputIndex значение 0
1020   Записывает в OutChannel.OutputChannel значение FDMMaterialStageConnectorChannel::WHOLE_CHANNEL
1022   Записывает в ThisLayer значение NextLayer
1025 Возвращает OutChannel.OutputIndex
```

<a id="sym-877467"></a>

## UDMMaterialStageThroughputLayerBlend::GeneratePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 1028 · function

```
void UDMMaterialStageThroughputLayerBlend::GeneratePreviewMaterial(UMaterial * InPreviewMaterial)
```

AST · строки 1028–1094

```
1030 Если (!IsComponentValid())
1032   Завершает вызов без значения
1035 Объявляет — UDMMaterialStage* Stage = GetStage();
1036 Вызывает check(Stage)
1038 Объявляет — UDMMaterialLayerObject* Layer = Stage->GetLayer();
1039 Вызывает check(Layer)
1041 Объявляет — UDMMaterialSlot* Slot = Layer->GetSlot();
1042 Вызывает check(Slot)
1044 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = Slot->GetMaterialModelEditorOnlyData();
1045 Вызывает check(ModelEditorOnlyData)
1047 Объявляет — const TArray<FDMMaterialStageConnection>& InputConnectionMap = Stage->GetInputConnectionMap();
1048 Объявляет — const TArray<UDMMaterialStageInput*>& StageInputs = Stage->GetInputs();
1050 Объявляет — TArray<UDMMaterialStageInput*> ChannelInputs;
1052 Если (!InputConnectionMap.IsValidIndex(2))
1054   Завершает вызов без значения
1057 Вызывает ChannelInputs.SetNum(InputConnectionMap[2].Channels.Num())
1059 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < InputConnectionMap[2].Channels.Num(); ++ChannelIdx)
1061   Если (InputConnectionMap[2].Channels[ChannelIdx].SourceIndex == FDMMaterialStageConnectorChannel::PREVIOUS_STAGE)
1063     Записывает в ChannelInputs[ChannelIdx] значение nullptr
1064     Переходит к следующей итерации — continue;
1067   Если (InputConnectionMap[2].Channels[ChannelIdx].SourceIndex >= FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT)
1069     Объявляет — int32 StageInputIdx = InputConnectionMap[2].Channels[ChannelIdx].SourceIndex - FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT;
1070     Записывает в ChannelInputs[ChannelIdx] значение StageInputs[StageInputIdx]
1071     Переходит к следующей итерации — continue;
1075 Если (ChannelInputs.IsEmpty())
1077   Завершает вызов без значения
1080 Объявляет — TSharedRef<FDMMaterialBuildState> BuildState = ModelEditorOnlyData->CreateBuildState(InPreviewMaterial);
1081 Вызывает BuildState->SetPreviewObject(this)
1083 Если (ChannelInputs.IsEmpty())
1085   Вызывает Stage->GenerateExpressions(BuildState)
1086   Объявляет — UMaterialExpression* StageExpression = BuildState->GetLastStageExpression(Stage);
1088   Вызывает BuildState->GetBuildUtils().UpdatePreviewMaterial(StageExpression, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 32)
1090 Иначе
1092   Вызывает UE::DynamicMaterialEditor::Private::BuildExpressionInputs(BuildState, InputConnectionMap, {{2, ChannelInputs}})
```

<a id="sym-877468"></a>

## UDMMaterialStageThroughputLayerBlend::UpdateAlphaOnlyMaskStatus

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 1096 · function

```
void UDMMaterialStageThroughputLayerBlend::UpdateAlphaOnlyMaskStatus()
```

AST · строки 1096–1118

```
1098 Если (!IsComponentValid())
1100   Завершает вызов без значения
1103 Объявляет — UDMMaterialStage* Stage = GetStage();
1105 Если (!Stage)
1107   Завершает вызов без значения
1110 Объявляет — UDMMaterialLayerObject* Layer = Stage->GetLayer();
1112 Если (!Layer)
1114   Завершает вызов без значения
1117 Записывает в bIsAlphaOnlyBlend значение (Layer->IsStageEnabled(EDMMaterialLayerStage::Base) == false && Layer->IsStageEnabled(EDMMaterialLayerStage::Mask) == true)
```

<a id="sym-877469"></a>

## UDMMaterialStageThroughputLayerBlend::OnStageUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 1120 · function

```
void UDMMaterialStageThroughputLayerBlend::OnStageUpdated(UDMMaterialComponent * InComponent,UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

AST · строки 1120–1142

```
1122 Если (bBlockUpdate)
1124   Завершает вызов без значения
1127 Если (!IsComponentValid())
1129   Завершает вызов без значения
1132 Если (EnumHasAnyFlags(InUpdateType, EDMUpdateType::Structure))
1134   Объявляет — const bool bIsAlphaOnlyBlendNow = bIsAlphaOnlyBlend;
1135   Вызывает UpdateAlphaOnlyMaskStatus()
1137   Если (bIsAlphaOnlyBlendNow || bIsAlphaOnlyBlend)
1139     Вызывает UpdateAlphaOnlyMasks(InUpdateType)
```

<a id="sym-877470"></a>

## UDMMaterialStageThroughputLayerBlend::UpdateAlphaOnlyMasks

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 1144 · function

```
void UDMMaterialStageThroughputLayerBlend::UpdateAlphaOnlyMasks(EDMUpdateType InUpdateType)
```

AST · строки 1144–1208

```
1146 Если (!IsComponentValid())
1148   Завершает вызов без значения
1151 Объявляет — UDMMaterialStage* Stage = GetStage();
1153 Если (!Stage)
1155   Завершает вызов без значения
1158 Объявляет — UDMMaterialLayerObject* CurrentLayer = Stage->GetLayer();
1160 Если (!CurrentLayer)
1162   Завершает вызов без значения
1165 Объявляет — UDMMaterialStage* MaskStage = CurrentLayer->GetStage(EDMMaterialLayerStage::Mask, /* Enabled Only */ true);
1167 Если (CurrentLayer->GetStage(EDMMaterialLayerStage::Base, /* Enabled Only */ true) || !MaskStage)
1169   Завершает вызов без значения
1172 Объявляет — UDMMaterialLayerObject* PreviousLayer = nullptr;
1174 Цикл с условием — while (true)
1176   Записывает в PreviousLayer значение CurrentLayer->GetPreviousLayer(CurrentLayer->GetMaterialProperty(), EDMMaterialLayerStage::None)
1178   Если (!PreviousLayer)
1180     Выходит из ближайшего цикла или switch — break;
1183   Записывает в MaskStage значение PreviousLayer->GetStage(EDMMaterialLayerStage::Mask, /* Enabled Only */ true)
1187   Если (!PreviousLayer->GetStage(EDMMaterialLayerStage::Base) || !MaskStage)
1189     Выходит из ближайшего цикла или switch — break;
1192   Записывает в CurrentLayer значение PreviousLayer
1194   Если (PreviousLayer->IsStageEnabled(EDMMaterialLayerStage::Base))
1196     Выходит из ближайшего цикла или switch — break;
1200 Если (PreviousLayer)
1204   Записывает в bBlockUpdate значение true
1205   Вызывает PreviousLayer->GetStage(EDMMaterialLayerStage::Mask)->Update(this, InUpdateType)
1206   Записывает в bBlockUpdate значение false
```

<a id="sym-877471"></a>

## UDMMaterialStageThroughputLayerBlend::GetInputMask

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 1210 · function

```
UDMMaterialStageInput * UDMMaterialStageThroughputLayerBlend::GetInputMask() const
```

AST · строки 1210–1230

```
1212 Если (UDMMaterialStage* Stage = GetStage())
1214   Объявляет — const TArray<FDMMaterialStageConnection>& InputMap = Stage->GetInputConnectionMap();
1216   Если (InputMap.IsValidIndex(InputMaskSource) && InputMap[InputMaskSource].Channels.IsValidIndex(0))
1219     Объявляет — TArray<UDMMaterialStageInput*> Inputs = Stage->GetInputs();
1220     Объявляет — int32 StageInputIdx = InputMap[InputMaskSource].Channels[0].SourceIndex - FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT;
1222     Если (Stage->GetInputs().IsValidIndex(StageInputIdx))
1224       Возвращает Stage->GetInputs()[StageInputIdx]
1229 Возвращает nullptr
```

<a id="sym-877472"></a>

## UDMMaterialStageThroughputLayerBlend::GetMaskChannelOverride

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 1232 · function

```
EAvaColorChannel UDMMaterialStageThroughputLayerBlend::GetMaskChannelOverride() const
```

AST · строки 1232–1241

```
1234 Если (CanUseMaskChannelOverride())
1236   Вызывает PullMaskChannelOverride()
1237   Возвращает MaskChannelOverride
1240 Возвращает EAvaColorChannel::None
```

<a id="sym-877473"></a>

## UDMMaterialStageThroughputLayerBlend::SetMaskChannelOverride

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 1243 · function

```
void UDMMaterialStageThroughputLayerBlend::SetMaskChannelOverride(EAvaColorChannel InMaskChannel)
```

AST · строки 1243–1259

```
1245 Если (!CanUseMaskChannelOverride())
1247   Завершает вызов без значения
1250 Если (GetMaskChannelOverride() == InMaskChannel)
1252   Завершает вызов без значения
1255 Записывает в MaskChannelOverride значение InMaskChannel
1256 Вызывает PushMaskChannelOverride()
1258 Вызывает Update(this, EDMUpdateType::Structure)
```

<a id="sym-877474"></a>

## UDMMaterialStageThroughputLayerBlend::GetComponentIcon

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 1261 · function

```
FSlateIcon UDMMaterialStageThroughputLayerBlend::GetComponentIcon() const
```

AST · строки 1261–1269

```
1263 Если (UDMMaterialStageInput* InputMaskValue = GetInputMask())
1265   Возвращает InputMaskValue->GetComponentIcon()
1268 Возвращает Super::GetComponentIcon()
```

<a id="sym-877475"></a>

## UDMMaterialStageThroughputLayerBlend::CanUseMaskChannelOverride

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 1271 · function

```
bool UDMMaterialStageThroughputLayerBlend::CanUseMaskChannelOverride() const
```

AST · строки 1271–1274

```
1273 Возвращает GetDefaultMaskChannelOverrideOutputIndex() != INDEX_NONE
```

<a id="sym-877476"></a>

## UDMMaterialStageThroughputLayerBlend::GetDefaultMaskChannelOverrideOutputIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 1276 · function

```
int32 UDMMaterialStageThroughputLayerBlend::GetDefaultMaskChannelOverrideOutputIndex() const
```

AST · строки 1276–1296

```
1278 Объявляет — UDMMaterialStageInput* MaskInput = GetInputMask();
1280 Если (!MaskInput)
1282   Возвращает INDEX_NONE
1285 Объявляет — const TArray<FDMMaterialStageConnector>& MaskInputOutputConnectors = MaskInput->GetOutputConnectors();
1287 Цикл — for (int32 Index = 0; Index < MaskInputOutputConnectors.Num(); ++Index)
1289   Если (UDMValueDefinitionLibrary::GetValueDefinition(MaskInputOutputConnectors[Index].Type).GetFloatCount() > 1)
1291     Возвращает Index
1295 Возвращает INDEX_NONE
```

<a id="sym-877477"></a>

## UDMMaterialStageThroughputLayerBlend::IsValidMaskChannelOverrideOutputIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 1298 · function

```
bool UDMMaterialStageThroughputLayerBlend::IsValidMaskChannelOverrideOutputIndex(int32 InIndex) const
```

AST · строки 1298–1315

```
1300 Объявляет — UDMMaterialStageInput* MaskInput = GetInputMask();
1302 Если (!MaskInput)
1304   Возвращает false
1307 Объявляет — const TArray<FDMMaterialStageConnector>& MaskInputOutputConnectors = MaskInput->GetOutputConnectors();
1309 Если (!MaskInputOutputConnectors.IsValidIndex(InIndex))
1311   Возвращает false
1314 Возвращает UDMValueDefinitionLibrary::GetValueDefinition(MaskInputOutputConnectors[InIndex].Type).GetFloatCount() > 1
```

<a id="sym-877478"></a>

## UDMMaterialStageThroughputLayerBlend::PullMaskChannelOverride

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 1317 · function

```
void UDMMaterialStageThroughputLayerBlend::PullMaskChannelOverride() const
```

AST · строки 1317–1366

```
1319 Записывает в MaskChannelOverride значение EAvaColorChannel::None
1321 Если (!CanUseMaskChannelOverride())
1323   Завершает вызов без значения
1326 Объявляет — UDMMaterialStage* Stage = GetStage();
1328 Если (!Stage)
1330   Завершает вызов без значения
1333 Объявляет — const TArray<FDMMaterialStageConnection>& InputMap = Stage->GetInputConnectionMap();
1335 Если (!InputMap.IsValidIndex(UDMMaterialStageThroughputLayerBlend::InputMaskSource) || !InputMap[UDMMaterialStageThroughputLayerBlend::InputMaskSource].Channels.IsValidIndex(0))
1338   Завершает вызов без значения
1341 Объявляет — TArray<UDMMaterialStageInput*> Inputs = Stage->GetInputs();
1342 Объявляет — const FDMMaterialStageConnectorChannel& MaskConnectorChannel = InputMap[UDMMaterialStageThroughputLayerBlend::InputMaskSource].Channels[0];
1344 Выбор ветви — switch (MaskConnectorChannel.OutputChannel)
1346   Ветка FDMMaterialStageConnectorChannel::FIRST_CHANNEL
1347     Записывает в MaskChannelOverride значение EAvaColorChannel::Red
1348     Выходит из ближайшего цикла или switch — break;
1350   Ветка FDMMaterialStageConnectorChannel::SECOND_CHANNEL
1351     Записывает в MaskChannelOverride значение EAvaColorChannel::Green
1352     Выходит из ближайшего цикла или switch — break;
1354   Ветка FDMMaterialStageConnectorChannel::THIRD_CHANNEL
1355     Записывает в MaskChannelOverride значение EAvaColorChannel::Blue
1356     Выходит из ближайшего цикла или switch — break;
1358   Ветка FDMMaterialStageConnectorChannel::FOURTH_CHANNEL
1359     Записывает в MaskChannelOverride значение EAvaColorChannel::Alpha
1360     Выходит из ближайшего цикла или switch — break;
1362   Ветка default
1364     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-877479"></a>

## UDMMaterialStageThroughputLayerBlend::PushMaskChannelOverride

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialStageThroughputLayerBlend.cpp, строка 1368 · function

```
void UDMMaterialStageThroughputLayerBlend::PushMaskChannelOverride()
```

AST · строки 1368–1431

```
1370 Объявляет — UDMMaterialStage* Stage = GetStage();
1372 Если (!Stage)
1374   Завершает вызов без значения
1377 Если (!CanUseMaskChannelOverride())
1379   Завершает вызов без значения
1382 Объявляет — const TArray<FDMMaterialStageConnection>& InputMap = Stage->GetInputConnectionMap();
1384 Если (!InputMap.IsValidIndex(UDMMaterialStageThroughputLayerBlend::InputMaskSource) || !InputMap[UDMMaterialStageThroughputLayerBlend::InputMaskSource].Channels.IsValidIndex(0))
1387   Завершает вызов без значения
1390 Объявляет — TArray<UDMMaterialStageInput*> Inputs = Stage->GetInputs();
1391 Объявляет — const FDMMaterialStageConnectorChannel& MaskConnectorChannel = InputMap[UDMMaterialStageThroughputLayerBlend::InputMaskSource].Channels[0];
1392 Объявляет — const int32 MaskInputIdx = MaskConnectorChannel.SourceIndex - FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT;
1394 Если (!Inputs.IsValidIndex(MaskInputIdx))
1396   Завершает вызов без значения
1399 Объявляет — const int32 OutputIndex = IsValidMaskChannelOverrideOutputIndex(MaskConnectorChannel.OutputIndex) ? MaskConnectorChannel.OutputIndex : GetDefaultMaskChannelOverrideOutputIndex();
1403 Объявляет — int32 OutputChannel;
1405 Выбор ветви — switch (MaskChannelOverride)
1407   Ветка EAvaColorChannel::Red
1408     Записывает в OutputChannel значение FDMMaterialStageConnectorChannel::FIRST_CHANNEL
1409     Выходит из ближайшего цикла или switch — break;
1411   Ветка EAvaColorChannel::Green
1412     Записывает в OutputChannel значение FDMMaterialStageConnectorChannel::SECOND_CHANNEL
1413     Выходит из ближайшего цикла или switch — break;
1415   Ветка EAvaColorChannel::Blue
1416     Записывает в OutputChannel значение FDMMaterialStageConnectorChannel::THIRD_CHANNEL
1417     Выходит из ближайшего цикла или switch — break;
1419   Ветка EAvaColorChannel::Alpha
1420     Записывает в OutputChannel значение FDMMaterialStageConnectorChannel::FOURTH_CHANNEL
1421     Выходит из ближайшего цикла или switch — break;
1423   Ветка default
1424     Записывает в OutputChannel значение FDMMaterialStageConnectorChannel::WHOLE_CHANNEL
1425     Выходит из ближайшего цикла или switch — break;
1428 Вызывает Stage->UpdateInputMap(UDMMaterialStageThroughputLayerBlend::InputMaskSource, MaskConnectorChannel.SourceIndex, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, OutputIndex, OutputChannel, MaskConnectorChannel.MaterialProperty)
```

<a id="sym-877480"></a>

## UDMMaterialSubStage::CreateMaterialSubStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSubStage.cpp, строка 11 · function

```
UDMMaterialSubStage * UDMMaterialSubStage::CreateMaterialSubStage(UDMMaterialStage * InParentStage)
```

AST · строки 11–22

```
13 Объявляет — UDMMaterialLayerObject* Layer = InParentStage->GetLayer();
14 Вызывает check(Layer)
16 Объявляет — UDMMaterialSubStage* SubStage = NewObject<UDMMaterialSubStage>(Layer, NAME_None, RF_Transactional);
17 Вызывает check(SubStage)
19 Записывает в SubStage->ParentStage значение InParentStage
21 Возвращает SubStage
```

<a id="sym-877481"></a>

## UDMMaterialSubStage::GetParentStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSubStage.cpp, строка 24 · function

```
UDMMaterialStage * UDMMaterialSubStage::GetParentStage() const
```

AST · строки 24–27

```
26 Возвращает ParentStage
```

<a id="sym-877482"></a>

## UDMMaterialSubStage::GetParentMostStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSubStage.cpp, строка 29 · function

```
UDMMaterialStage * UDMMaterialSubStage::GetParentMostStage() const
```

AST · строки 29–42

```
31 Если (!ParentStage)
33   Возвращает nullptr
36 Если (UDMMaterialSubStage* ParentSubStage = Cast<UDMMaterialSubStage>(ParentStage))
38   Возвращает ParentSubStage->GetParentMostStage()
41 Возвращает ParentStage
```

<a id="sym-877483"></a>

## UDMMaterialSubStage::GetParentComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSubStage.cpp, строка 44 · function

```
UDMMaterialComponent * UDMMaterialSubStage::GetParentComponent() const
```

Возвращает результат ParentComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает ParentComponent.Get()
```

<a id="sym-877484"></a>

## UDMMaterialSubStage::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSubStage.cpp, строка 49 · function

```
void UDMMaterialSubStage::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

AST · строки 49–66

```
51 Если (UDMMaterialStageInputThroughput* InputThroughput = Cast<UDMMaterialStageInputThroughput>(InParent))
53   Записывает в ParentStage значение InputThroughput->GetStage()
54   Записывает в ParentComponent значение InputThroughput
55   Вызывает Super::PostEditorDuplicate(InMaterialModel, ParentStage->GetLayer())
56   Записывает в ParentComponent значение InputThroughput
58 Иначе
60   Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Wrong parent component passed to substage."), true, this)
61   Записывает в ParentStage значение nullptr
62   Записывает в ParentComponent значение nullptr
63   Вызывает Super::PostEditorDuplicate(InMaterialModel, InParent)
64   Записывает в ParentComponent значение nullptr
```

<a id="sym-877485"></a>

## UDMMaterialSubStage::SetParentComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSubStage.cpp, строка 68 · function

```
void UDMMaterialSubStage::SetParentComponent(UDMMaterialComponent * InParentComponent)
```

Выполняет присваивание ParentComponent из InParentComponent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–71

```
70 Записывает в ParentComponent значение InParentComponent
```

<a id="sym-877486"></a>

## UDMMaterialSubStage::IsCompatibleWithPreviousStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSubStage.cpp, строка 73 · function

```
bool UDMMaterialSubStage::IsCompatibleWithPreviousStage(const UDMMaterialStage * PreviousStage) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 73–76

```
75 Возвращает false
```

<a id="sym-877487"></a>

## UDMMaterialSubStage::IsCompatibleWithNextStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSubStage.cpp, строка 78 · function

```
bool UDMMaterialSubStage::IsCompatibleWithNextStage(const UDMMaterialStage * NextStage) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 78–81

```
80 Возвращает false
```

<a id="sym-877488"></a>

## UDMMaterialSubStage::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSubStage.cpp, строка 83 · function

```
void UDMMaterialSubStage::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

AST · строки 83–117

```
85 Если (!FDMUpdateGuard::CanUpdate())
87   Завершает вызов без значения
90 Если (!IsComponentValid())
92   Завершает вызов без значения
95 Если (HasComponentBeenRemoved())
97   Завершает вызов без значения
100 Если (EnumHasAnyFlags(InUpdateType, EDMUpdateType::Structure))
102   Вызывает MarkComponentDirty()
103   Вызывает VerifyAllInputMaps()
107 Вызывает Super::Super::Update(InSource, InUpdateType)
109 Если (IsValid(ParentComponent))
111   Вызывает ParentComponent->Update(InSource, InUpdateType)
113 Иначе
113   Если (IsValid(ParentStage))
115     Вызывает ParentStage->Update(InSource, InUpdateType)
```

<a id="sym-877489"></a>

## UDMMaterialSubStage::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/DMMaterialSubStage.cpp, строка 119 · function

```
FString UDMMaterialSubStage::GetComponentPathComponent() const
```

Возвращает результат Super::Super::GetComponentPathComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–123

```
122 Возвращает Super::Super::GetComponentPathComponent()
```

<a id="sym-877490"></a>

## UDMMaterialPropertyAmbientOcclusion::UDMMaterialPropertyAmbientOcclusion

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPAmbientOcclusion.cpp, строка 8 · function

```
UDMMaterialPropertyAmbientOcclusion::UDMMaterialPropertyAmbientOcclusion()
```

AST · строки 8–13

```
9 Инициализирует — : UDMMaterialProperty( EDMMaterialPropertyType(EDMMaterialPropertyType::AmbientOcclusion), EDMValueType::VT_Float1)
12 Пустое тело функции.
```

<a id="sym-877491"></a>

## UDMMaterialPropertyAmbientOcclusion::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPAmbientOcclusion.cpp, строка 15 · function

```
UMaterialExpression * UDMMaterialPropertyAmbientOcclusion::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

Возвращает результат CreateConstant с аргументами InBuildState, FVector::ZeroVector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–19

```
18 Возвращает CreateConstant(InBuildState, FVector::ZeroVector)
```

<a id="sym-877492"></a>

## UDMMaterialPropertyAmbientOcclusion::UDMMaterialPropertyAmbientOcclusion

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPAmbientOcclusion.h, строка 16 · prototype

```
UDMMaterialPropertyAmbientOcclusion::UDMMaterialPropertyAmbientOcclusion()
```

[Разбор связанной реализации](symbols-0878.md#sym-877490)

<a id="sym-877493"></a>

## UDMMaterialPropertyAmbientOcclusion::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPAmbientOcclusion.h, строка 19 · prototype

```
UMaterialExpression * UDMMaterialPropertyAmbientOcclusion::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877491)

Комментарий исходника

```
~ Begin UDMMaterialProperty
```

<a id="sym-877494"></a>

## UDMMaterialPropertyAnisotropy::UDMMaterialPropertyAnisotropy

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPAnisotropy.cpp, строка 8 · function

```
UDMMaterialPropertyAnisotropy::UDMMaterialPropertyAnisotropy()
```

AST · строки 8–13

```
9 Инициализирует — : UDMMaterialProperty( EDMMaterialPropertyType(EDMMaterialPropertyType::Anisotropy), EDMValueType::VT_Float1)
12 Пустое тело функции.
```

<a id="sym-877495"></a>

## UDMMaterialPropertyAnisotropy::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPAnisotropy.cpp, строка 15 · function

```
UMaterialExpression * UDMMaterialPropertyAnisotropy::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

Возвращает результат CreateConstant с аргументами InBuildState, 1.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает CreateConstant(InBuildState, 1.f)
```

<a id="sym-877496"></a>

## UDMMaterialPropertyAnisotropy::UDMMaterialPropertyAnisotropy

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPAnisotropy.h, строка 16 · prototype

```
UDMMaterialPropertyAnisotropy::UDMMaterialPropertyAnisotropy()
```

[Разбор связанной реализации](symbols-0878.md#sym-877494)

<a id="sym-877497"></a>

## UDMMaterialPropertyAnisotropy::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPAnisotropy.h, строка 19 · prototype

```
UMaterialExpression * UDMMaterialPropertyAnisotropy::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877495)

Комментарий исходника

```
~ Begin UDMMaterialProperty
```

<a id="sym-877498"></a>

## UDMMaterialPropertyBaseColor::UDMMaterialPropertyBaseColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPBaseColor.cpp, строка 9 · function

```
UDMMaterialPropertyBaseColor::UDMMaterialPropertyBaseColor()
```

AST · строки 9–14

```
10 Инициализирует — : UDMMaterialProperty( EDMMaterialPropertyType(EDMMaterialPropertyType::BaseColor), EDMValueType::VT_Float3_RGB)
13 Пустое тело функции.
```

<a id="sym-877499"></a>

## UDMMaterialPropertyBaseColor::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPBaseColor.cpp, строка 16 · function

```
UMaterialExpression * UDMMaterialPropertyBaseColor::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

Возвращает результат CreateConstant с аргументами InBuildState, FVector::OneVector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает CreateConstant(InBuildState, FVector::OneVector)
```

<a id="sym-877500"></a>

## UDMMaterialPropertyBaseColor::GetTextureSamplerType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPBaseColor.cpp, строка 21 · function

```
TEnumAsByte<EMaterialSamplerType> UDMMaterialPropertyBaseColor::GetTextureSamplerType() const
```

AST · строки 21–24

```
23 Возвращает EMaterialSamplerType::SAMPLERTYPE_Color
```

<a id="sym-877501"></a>

## UDMMaterialPropertyBaseColor::UDMMaterialPropertyBaseColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPBaseColor.h, строка 16 · prototype

```
UDMMaterialPropertyBaseColor::UDMMaterialPropertyBaseColor()
```

[Разбор связанной реализации](symbols-0878.md#sym-877498)

<a id="sym-877502"></a>

## UDMMaterialPropertyBaseColor::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPBaseColor.h, строка 19 · prototype

```
UMaterialExpression * UDMMaterialPropertyBaseColor::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877499)

Комментарий исходника

```
~ Begin UDMMaterialProperty
```

<a id="sym-877503"></a>

## UDMMaterialPropertyBaseColor::GetTextureSamplerType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPBaseColor.h, строка 20 · prototype

```
TEnumAsByte<EMaterialSamplerType> UDMMaterialPropertyBaseColor::GetTextureSamplerType() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877500)

<a id="sym-877504"></a>

## UE::DynamicMaterialEditor::Private::GetDisplacementAlpha

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPDisplacement.cpp, строка 17 · function

```
UMaterialFunctionInterface * UE::DynamicMaterialEditor::Private::GetDisplacementAlpha()
```

AST · строки 17–25

```
19 Объявляет — static UMaterialFunctionInterface* DisplacementAlpha = FDMMaterialFunctionLibrary::Get().GetFunction( "DisplacementAlpha", TEXT("/Script/Engine.MaterialFunction'/DynamicMaterial/MaterialFunctions/MF_DM_DisplacementAlpha.MF_DM_DisplacementAlpha'") );
24 Возвращает DisplacementAlpha
```

<a id="sym-877505"></a>

## UDMMaterialPropertyDisplacement::UDMMaterialPropertyDisplacement

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPDisplacement.cpp, строка 28 · function

```
UDMMaterialPropertyDisplacement::UDMMaterialPropertyDisplacement()
```

AST · строки 28–33

```
29 Инициализирует — : UDMMaterialProperty( EDMMaterialPropertyType(EDMMaterialPropertyType::Displacement), EDMValueType::VT_Float3_XYZ)
32 Пустое тело функции.
```

<a id="sym-877506"></a>

## UDMMaterialPropertyDisplacement::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPDisplacement.cpp, строка 35 · function

```
UMaterialExpression * UDMMaterialPropertyDisplacement::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

Возвращает результат CreateConstant с аргументами InBuildState, FVector::ZeroVector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–39

```
38 Возвращает CreateConstant(InBuildState, FVector::ZeroVector)
```

<a id="sym-877507"></a>

## UDMMaterialPropertyDisplacement::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPDisplacement.cpp, строка 41 · function

```
void UDMMaterialPropertyDisplacement::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

AST · строки 41–52

```
43 Вызывает Super::GenerateExpressions(InBuildState)
45 Если (!InBuildState->GetPreviewObject())
47   Если (UMaterial* GeneratedMaterial = InBuildState->GetDynamicMaterial())
49     Вызывает GeneratedMaterial->SetUsageByFlag(MATUSAGE_Nanite, true)
```

<a id="sym-877508"></a>

## UDMMaterialPropertyDisplacement::AddAlphaMultiplier

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPDisplacement.cpp, строка 54 · function

```
void UDMMaterialPropertyDisplacement::AddAlphaMultiplier(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

AST · строки 54–107

```
56 Объявляет — UDMMaterialValueFloat1* AlphaValue = GetTypedComponent<UDMMaterialValueFloat1>(UDynamicMaterialModelEditorOnlyData::AlphaValueName);
58 Если (!AlphaValue)
60   Завершает вызов без значения
63 Объявляет — FExpressionInput* PropertyInputExpression = InBuildState->GetMaterialProperty(MaterialProperty);
65 Если (!PropertyInputExpression || !PropertyInputExpression->Expression)
67   Завершает вызов без значения
70 Вызывает AlphaValue->GenerateExpression(InBuildState)
72 Объявляет — UMaterialExpression* GlobalOpacityExpression = InBuildState->GetLastValueExpression(AlphaValue);
74 Если (!GlobalOpacityExpression)
76   Завершает вызов без значения
79 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
81 Объявляет — UMaterialFunctionInterface* DisplacementAlphaFunction = GetDisplacementAlpha();
83 Если (!DisplacementAlphaFunction)
85   Завершает вызов без значения
88 Объявляет — UMaterialExpressionMaterialFunctionCall* DisplacementAlphaExpression = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionMaterialFunctionCall>(UE_DM_NodeComment_Default);
89 Вызывает DisplacementAlphaExpression->SetMaterialFunction(DisplacementAlphaFunction)
90 Вызывает DisplacementAlphaExpression->UpdateFromFunctionResource()
92 Объявляет — FExpressionInput& ValueInput = DisplacementAlphaExpression->FunctionInputs[0].Input;
93 Записывает в ValueInput.Expression значение PropertyInputExpression->Expression
94 Записывает в ValueInput.Mask значение PropertyInputExpression->Mask
95 Записывает в ValueInput.MaskR значение PropertyInputExpression->MaskR
96 Записывает в ValueInput.MaskG значение PropertyInputExpression->MaskG
97 Записывает в ValueInput.MaskB значение PropertyInputExpression->MaskB
98 Записывает в ValueInput.MaskA значение PropertyInputExpression->MaskA
99 Записывает в ValueInput.OutputIndex значение PropertyInputExpression->OutputIndex
101 Объявляет — FExpressionInput& AlphaInput = DisplacementAlphaExpression->FunctionInputs[1].Input;
102 Записывает в AlphaInput.Expression значение GlobalOpacityExpression
103 Вызывает AlphaInput.SetMask(1, 1, 0, 0, 0)
104 Записывает в AlphaInput.OutputIndex значение 0
106 Записывает в PropertyInputExpression->Expression значение DisplacementAlphaExpression
```

<a id="sym-877509"></a>

## UDMMaterialPropertyDisplacement::UDMMaterialPropertyDisplacement

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPDisplacement.h, строка 16 · prototype

```
UDMMaterialPropertyDisplacement::UDMMaterialPropertyDisplacement()
```

[Разбор связанной реализации](symbols-0878.md#sym-877505)

<a id="sym-877510"></a>

## UDMMaterialPropertyDisplacement::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPDisplacement.h, строка 19 · prototype

```
UMaterialExpression * UDMMaterialPropertyDisplacement::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877506)

Комментарий исходника

```
~ Begin UDMMaterialProperty
```

<a id="sym-877511"></a>

## UDMMaterialPropertyDisplacement::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPDisplacement.h, строка 20 · prototype

```
void UDMMaterialPropertyDisplacement::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877507)

<a id="sym-877512"></a>

## UDMMaterialPropertyDisplacement::AddAlphaMultiplier

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPDisplacement.h, строка 21 · prototype

```
void UDMMaterialPropertyDisplacement::AddAlphaMultiplier(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877508)

<a id="sym-877513"></a>

## UDMMaterialPropertyEmissiveColor::UDMMaterialPropertyEmissiveColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPEmissiveColor.cpp, строка 10 · function

```
UDMMaterialPropertyEmissiveColor::UDMMaterialPropertyEmissiveColor()
```

AST · строки 10–15

```
11 Инициализирует — : UDMMaterialProperty( EDMMaterialPropertyType(EDMMaterialPropertyType::EmissiveColor), EDMValueType::VT_Float3_RGB)
14 Пустое тело функции.
```

<a id="sym-877514"></a>

## UDMMaterialPropertyEmissiveColor::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPEmissiveColor.cpp, строка 17 · function

```
UMaterialExpression * UDMMaterialPropertyEmissiveColor::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

Возвращает результат CreateConstant с аргументами InBuildState, FVector::OneVector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–21

```
20 Возвращает CreateConstant(InBuildState, FVector::OneVector)
```

<a id="sym-877515"></a>

## UDMMaterialPropertyEmissiveColor::GetTextureSamplerType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPEmissiveColor.cpp, строка 23 · function

```
TEnumAsByte<EMaterialSamplerType> UDMMaterialPropertyEmissiveColor::GetTextureSamplerType() const
```

AST · строки 23–26

```
25 Возвращает EMaterialSamplerType::SAMPLERTYPE_Color
```

<a id="sym-877516"></a>

## UDMMaterialPropertyEmissiveColor::UDMMaterialPropertyEmissiveColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPEmissiveColor.h, строка 16 · prototype

```
UDMMaterialPropertyEmissiveColor::UDMMaterialPropertyEmissiveColor()
```

[Разбор связанной реализации](symbols-0878.md#sym-877513)

<a id="sym-877517"></a>

## UDMMaterialPropertyEmissiveColor::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPEmissiveColor.h, строка 19 · prototype

```
UMaterialExpression * UDMMaterialPropertyEmissiveColor::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877514)

Комментарий исходника

```
~ Begin UDMMaterialProperty
```

<a id="sym-877518"></a>

## UDMMaterialPropertyEmissiveColor::GetTextureSamplerType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPEmissiveColor.h, строка 20 · prototype

```
TEnumAsByte<EMaterialSamplerType> UDMMaterialPropertyEmissiveColor::GetTextureSamplerType() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877515)

<a id="sym-877519"></a>

## UDMMaterialPropertyMetallic::UDMMaterialPropertyMetallic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPMetallic.cpp, строка 8 · function

```
UDMMaterialPropertyMetallic::UDMMaterialPropertyMetallic()
```

AST · строки 8–13

```
9 Инициализирует — : UDMMaterialProperty( EDMMaterialPropertyType(EDMMaterialPropertyType::Metallic), EDMValueType::VT_Float1)
12 Пустое тело функции.
```

<a id="sym-877520"></a>

## UDMMaterialPropertyMetallic::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPMetallic.cpp, строка 15 · function

```
UMaterialExpression * UDMMaterialPropertyMetallic::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

Возвращает результат CreateConstant с аргументами InBuildState, 0.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает CreateConstant(InBuildState, 0.f)
```

<a id="sym-877521"></a>

## UDMMaterialPropertyMetallic::UDMMaterialPropertyMetallic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPMetallic.h, строка 16 · prototype

```
UDMMaterialPropertyMetallic::UDMMaterialPropertyMetallic()
```

[Разбор связанной реализации](symbols-0878.md#sym-877519)

<a id="sym-877522"></a>

## UDMMaterialPropertyMetallic::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPMetallic.h, строка 19 · prototype

```
UMaterialExpression * UDMMaterialPropertyMetallic::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877520)

Комментарий исходника

```
~ Begin UDMMaterialProperty
```

<a id="sym-877523"></a>

## UE::DynamicMaterialEditor::Private::GetSafeNormalize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPNormal.cpp, строка 16 · function

```
UMaterialFunctionInterface * UE::DynamicMaterialEditor::Private::GetSafeNormalize()
```

AST · строки 16–24

```
18 Объявляет — static UMaterialFunctionInterface* NormalizeBlend = FDMMaterialFunctionLibrary::Get().GetFunction( "SafeNormalize", TEXT("/Script/Engine.MaterialFunction'/Engine/Functions/Engine_MaterialFunctions02/SafeNormalize.SafeNormalize'") );
23 Возвращает NormalizeBlend
```

<a id="sym-877524"></a>

## UE::DynamicMaterialEditor::Private::GetNormalsStrength

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPNormal.cpp, строка 26 · function

```
UMaterialFunctionInterface * UE::DynamicMaterialEditor::Private::GetNormalsStrength()
```

AST · строки 26–34

```
28 Объявляет — static UMaterialFunctionInterface* NormalsStrength = FDMMaterialFunctionLibrary::Get().GetFunction( "MF_DM_Normals_Strength", TEXT("/Script/Engine.MaterialFunction'/DynamicMaterial/MaterialFunctions/Effects/Normals/MF_DM_Normals_Strength.MF_DM_Normals_Strength'") );
33 Возвращает NormalsStrength
```

<a id="sym-877525"></a>

## UDMMaterialPropertyNormal::UDMMaterialPropertyNormal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPNormal.cpp, строка 37 · function

```
UDMMaterialPropertyNormal::UDMMaterialPropertyNormal()
```

AST · строки 37–42

```
38 Инициализирует — : UDMMaterialProperty( EDMMaterialPropertyType(EDMMaterialPropertyType::Normal), EDMValueType::VT_Float3_XYZ)
41 Пустое тело функции.
```

<a id="sym-877526"></a>

## UDMMaterialPropertyNormal::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPNormal.cpp, строка 44 · function

```
UMaterialExpression * UDMMaterialPropertyNormal::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

Возвращает результат CreateConstant с аргументами InBuildState, FVector::OneVector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает CreateConstant(InBuildState, FVector::OneVector)
```

<a id="sym-877527"></a>

## UDMMaterialPropertyNormal::GetTextureSamplerType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPNormal.cpp, строка 49 · function

```
TEnumAsByte<EMaterialSamplerType> UDMMaterialPropertyNormal::GetTextureSamplerType() const
```

AST · строки 49–52

```
51 Возвращает EMaterialSamplerType::SAMPLERTYPE_Normal
```

<a id="sym-877528"></a>

## UDMMaterialPropertyNormal::AddOutputProcessor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPNormal.cpp, строка 54 · function

```
void UDMMaterialPropertyNormal::AddOutputProcessor(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

AST · строки 54–88

```
56 Вызывает Super::AddOutputProcessor(InBuildState)
58 Объявляет — FExpressionInput* MaterialPropertyPtr = InBuildState->GetMaterialProperty(MaterialProperty);
60 Если (!MaterialPropertyPtr)
62   Завершает вызов без значения
65 Объявляет — UMaterialExpression* LastPropertyExpression = MaterialPropertyPtr->Expression;
67 Если (!LastPropertyExpression)
69   Завершает вызов без значения
72 Объявляет — UMaterialExpressionMaterialFunctionCall* MaterialFunctionCall = FDMMaterialFunctionLibrary::Get().MakeExpression( InBuildState->GetDynamicMaterial(), UE::DynamicMaterialEditor::Private::GetSafeNormalize(), UE_DM_NodeComment_Default );
78 Объявляет — FExpressionInput* FirstInput = MaterialFunctionCall->GetInput(0);
79 Если (!FirstInput)
81   Завершает вызов без значения
84 Вызывает LastPropertyExpression->ConnectExpression(FirstInput, MaterialPropertyPtr->OutputIndex)
85 Вызывает MaterialFunctionCall->ConnectExpression(MaterialPropertyPtr, 0)
87 Записывает в MaterialPropertyPtr->OutputIndex значение 0
```

<a id="sym-877529"></a>

## UDMMaterialPropertyNormal::AddAlphaMultiplier

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPNormal.cpp, строка 90 · function

```
void UDMMaterialPropertyNormal::AddAlphaMultiplier(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

AST · строки 90–147

```
92 Объявляет — UDMMaterialValueFloat1* AlphaValue = GetTypedComponent<UDMMaterialValueFloat1>(UDynamicMaterialModelEditorOnlyData::AlphaValueName);
94 Если (!AlphaValue)
96   Завершает вызов без значения
99 Объявляет — FExpressionInput* MaterialPropertyPtr = InBuildState->GetMaterialProperty(MaterialProperty);
101 Если (!MaterialPropertyPtr)
103   Завершает вызов без значения
106 Объявляет — UMaterialExpression* LastPropertyExpression = MaterialPropertyPtr->Expression;
108 Если (!LastPropertyExpression)
110   Завершает вызов без значения
113 Вызывает AlphaValue->GenerateExpression(InBuildState)
115 Объявляет — UMaterialExpression* GlobalOpacityExpression = InBuildState->GetLastValueExpression(AlphaValue);
117 Если (!GlobalOpacityExpression)
119   Завершает вызов без значения
122 Объявляет — UMaterialExpressionMaterialFunctionCall* MaterialFunctionCall = FDMMaterialFunctionLibrary::Get().MakeExpression( InBuildState->GetDynamicMaterial(), UE::DynamicMaterialEditor::Private::GetNormalsStrength(), UE_DM_NodeComment_Default );
128 Объявляет — FExpressionInput* FirstInput = MaterialFunctionCall->GetInput(0);
130 Если (!FirstInput)
132   Завершает вызов без значения
135 Объявляет — FExpressionInput* SecondInput = MaterialFunctionCall->GetInput(1);
137 Если (!SecondInput)
139   Завершает вызов без значения
142 Вызывает LastPropertyExpression->ConnectExpression(FirstInput, MaterialPropertyPtr->OutputIndex)
143 Вызывает GlobalOpacityExpression->ConnectExpression(SecondInput, 0)
144 Вызывает MaterialFunctionCall->ConnectExpression(MaterialPropertyPtr, 0)
146 Записывает в MaterialPropertyPtr->OutputIndex значение 0
```

<a id="sym-877530"></a>

## UDMMaterialPropertyNormal::UDMMaterialPropertyNormal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPNormal.h, строка 16 · prototype

```
UDMMaterialPropertyNormal::UDMMaterialPropertyNormal()
```

[Разбор связанной реализации](symbols-0878.md#sym-877525)

<a id="sym-877531"></a>

## UDMMaterialPropertyNormal::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPNormal.h, строка 19 · prototype

```
UMaterialExpression * UDMMaterialPropertyNormal::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877526)

Комментарий исходника

```
~ Begin UDMMaterialProperty
```

<a id="sym-877532"></a>

## UDMMaterialPropertyNormal::GetTextureSamplerType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPNormal.h, строка 20 · prototype

```
TEnumAsByte<EMaterialSamplerType> UDMMaterialPropertyNormal::GetTextureSamplerType() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877527)

<a id="sym-877533"></a>

## UDMMaterialPropertyNormal::AddOutputProcessor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPNormal.h, строка 25 · prototype

```
void UDMMaterialPropertyNormal::AddOutputProcessor(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877528)

Комментарий исходника

```
Adds the SafeNormalize function as an extra output processor.
```

<a id="sym-877534"></a>

## UDMMaterialPropertyNormal::AddAlphaMultiplier

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPNormal.h, строка 30 · prototype

```
void UDMMaterialPropertyNormal::AddAlphaMultiplier(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877529)

Комментарий исходника

```
Replaces the regular multiply node with a custom one that doesn't affect the Z axis.
```

<a id="sym-877535"></a>

## UDMMaterialPropertyOpacity::UDMMaterialPropertyOpacity

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPOpacity.cpp, строка 9 · function

```
UDMMaterialPropertyOpacity::UDMMaterialPropertyOpacity()
```

AST · строки 9–14

```
10 Инициализирует — : UDMMaterialProperty( EDMMaterialPropertyType(EDMMaterialPropertyType::Opacity), EDMValueType::VT_Float1)
13 Пустое тело функции.
```

<a id="sym-877536"></a>

## UDMMaterialPropertyOpacity::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPOpacity.cpp, строка 16 · function

```
UMaterialExpression * UDMMaterialPropertyOpacity::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

Возвращает результат CreateConstant с аргументами InBuildState, 1.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает CreateConstant(InBuildState, 1.f)
```

<a id="sym-877537"></a>

## UDMMaterialPropertyOpacity::UDMMaterialPropertyOpacity

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPOpacity.h, строка 16 · prototype

```
UDMMaterialPropertyOpacity::UDMMaterialPropertyOpacity()
```

[Разбор связанной реализации](symbols-0878.md#sym-877535)

<a id="sym-877538"></a>

## UDMMaterialPropertyOpacity::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPOpacity.h, строка 19 · prototype

```
UMaterialExpression * UDMMaterialPropertyOpacity::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877536)

Комментарий исходника

```
~ Begin UDMMaterialProperty
```

<a id="sym-877539"></a>

## UDMMaterialPropertyOpacityMask::UDMMaterialPropertyOpacityMask

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPOpacityMask.cpp, строка 10 · function

```
UDMMaterialPropertyOpacityMask::UDMMaterialPropertyOpacityMask()
```

AST · строки 10–15

```
11 Инициализирует — : UDMMaterialProperty( EDMMaterialPropertyType(EDMMaterialPropertyType::OpacityMask), EDMValueType::VT_Float1)
14 Пустое тело функции.
```

<a id="sym-877540"></a>

## UDMMaterialPropertyOpacityMask::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPOpacityMask.cpp, строка 17 · function

```
UMaterialExpression * UDMMaterialPropertyOpacityMask::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

Возвращает результат CreateConstant с аргументами InBuildState, 1.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–21

```
20 Возвращает CreateConstant(InBuildState, 1.f)
```

<a id="sym-877541"></a>

## UDMMaterialPropertyOpacityMask::GetTextureSamplerType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPOpacityMask.cpp, строка 23 · function

```
TEnumAsByte<EMaterialSamplerType> UDMMaterialPropertyOpacityMask::GetTextureSamplerType() const
```

AST · строки 23–26

```
25 Возвращает EMaterialSamplerType::SAMPLERTYPE_Masks
```

<a id="sym-877542"></a>

## UDMMaterialPropertyOpacityMask::UDMMaterialPropertyOpacityMask

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPOpacityMask.h, строка 16 · prototype

```
UDMMaterialPropertyOpacityMask::UDMMaterialPropertyOpacityMask()
```

[Разбор связанной реализации](symbols-0878.md#sym-877539)

<a id="sym-877543"></a>

## UDMMaterialPropertyOpacityMask::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPOpacityMask.h, строка 19 · prototype

```
UMaterialExpression * UDMMaterialPropertyOpacityMask::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877540)

Комментарий исходника

```
~ Begin UDMMaterialProperty
```

<a id="sym-877544"></a>

## UDMMaterialPropertyOpacityMask::GetTextureSamplerType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPOpacityMask.h, строка 20 · prototype

```
TEnumAsByte<EMaterialSamplerType> UDMMaterialPropertyOpacityMask::GetTextureSamplerType() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877541)

<a id="sym-877545"></a>

## UDMMaterialPropertyPixelDepthOffset::UDMMaterialPropertyPixelDepthOffset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPPixelDepthOffset.cpp, строка 8 · function

```
UDMMaterialPropertyPixelDepthOffset::UDMMaterialPropertyPixelDepthOffset()
```

AST · строки 8–13

```
9 Инициализирует — : UDMMaterialProperty( EDMMaterialPropertyType(EDMMaterialPropertyType::PixelDepthOffset), EDMValueType::VT_Float1)
12 Пустое тело функции.
```

<a id="sym-877546"></a>

## UDMMaterialPropertyPixelDepthOffset::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPPixelDepthOffset.cpp, строка 15 · function

```
UMaterialExpression * UDMMaterialPropertyPixelDepthOffset::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

Возвращает результат CreateConstant с аргументами InBuildState, 0.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–19

```
18 Возвращает CreateConstant(InBuildState, 0.f)
```

<a id="sym-877547"></a>

## UDMMaterialPropertyPixelDepthOffset::UDMMaterialPropertyPixelDepthOffset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPPixelDepthOffset.h, строка 16 · prototype

```
UDMMaterialPropertyPixelDepthOffset::UDMMaterialPropertyPixelDepthOffset()
```

[Разбор связанной реализации](symbols-0878.md#sym-877545)

<a id="sym-877548"></a>

## UDMMaterialPropertyPixelDepthOffset::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPPixelDepthOffset.h, строка 19 · prototype

```
UMaterialExpression * UDMMaterialPropertyPixelDepthOffset::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877546)

Комментарий исходника

```
~ Begin UDMMaterialProperty
```

<a id="sym-877549"></a>

## UDMMaterialPropertyRefraction::UDMMaterialPropertyRefraction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPRefraction.cpp, строка 8 · function

```
UDMMaterialPropertyRefraction::UDMMaterialPropertyRefraction()
```

AST · строки 8–13

```
9 Инициализирует — : UDMMaterialProperty( EDMMaterialPropertyType(EDMMaterialPropertyType::Refraction), EDMValueType::VT_Float1)
12 Пустое тело функции.
```

<a id="sym-877550"></a>

## UDMMaterialPropertyRefraction::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPRefraction.cpp, строка 15 · function

```
UMaterialExpression * UDMMaterialPropertyRefraction::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

Возвращает результат CreateConstant с аргументами InBuildState, 0.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–19

```
18 Возвращает CreateConstant(InBuildState, 0.f)
```

<a id="sym-877551"></a>

## UDMMaterialPropertyRefraction::UDMMaterialPropertyRefraction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPRefraction.h, строка 16 · prototype

```
UDMMaterialPropertyRefraction::UDMMaterialPropertyRefraction()
```

[Разбор связанной реализации](symbols-0878.md#sym-877549)

<a id="sym-877552"></a>

## UDMMaterialPropertyRefraction::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPRefraction.h, строка 19 · prototype

```
UMaterialExpression * UDMMaterialPropertyRefraction::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877550)

Комментарий исходника

```
~ Begin UDMMaterialProperty
```

<a id="sym-877553"></a>

## UDMMaterialPropertyRoughness::UDMMaterialPropertyRoughness

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPRoughness.cpp, строка 8 · function

```
UDMMaterialPropertyRoughness::UDMMaterialPropertyRoughness()
```

AST · строки 8–13

```
9 Инициализирует — : UDMMaterialProperty( EDMMaterialPropertyType(EDMMaterialPropertyType::Roughness), EDMValueType::VT_Float1)
12 Пустое тело функции.
```

<a id="sym-877554"></a>

## UDMMaterialPropertyRoughness::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPRoughness.cpp, строка 15 · function

```
UMaterialExpression * UDMMaterialPropertyRoughness::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

Возвращает результат CreateConstant с аргументами InBuildState, 0.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает CreateConstant(InBuildState, 0.f)
```

<a id="sym-877555"></a>

## UDMMaterialPropertyRoughness::UDMMaterialPropertyRoughness

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPRoughness.h, строка 16 · prototype

```
UDMMaterialPropertyRoughness::UDMMaterialPropertyRoughness()
```

[Разбор связанной реализации](symbols-0878.md#sym-877553)

<a id="sym-877556"></a>

## UDMMaterialPropertyRoughness::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPRoughness.h, строка 19 · prototype

```
UMaterialExpression * UDMMaterialPropertyRoughness::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877554)

Комментарий исходника

```
~ Begin UDMMaterialProperty
```

<a id="sym-877557"></a>

## UDMMaterialPropertySpecular::UDMMaterialPropertySpecular

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPSpecular.cpp, строка 8 · function

```
UDMMaterialPropertySpecular::UDMMaterialPropertySpecular()
```

AST · строки 8–13

```
9 Инициализирует — : UDMMaterialProperty( EDMMaterialPropertyType(EDMMaterialPropertyType::Specular), EDMValueType::VT_Float3_RGB)
12 Пустое тело функции.
```

<a id="sym-877558"></a>

## UDMMaterialPropertySpecular::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPSpecular.cpp, строка 15 · function

```
UMaterialExpression * UDMMaterialPropertySpecular::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

Возвращает результат CreateConstant с аргументами InBuildState, FVector::OneVector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает CreateConstant(InBuildState, FVector::OneVector)
```

<a id="sym-877559"></a>

## UDMMaterialPropertySpecular::UDMMaterialPropertySpecular

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPSpecular.h, строка 16 · prototype

```
UDMMaterialPropertySpecular::UDMMaterialPropertySpecular()
```

[Разбор связанной реализации](symbols-0878.md#sym-877557)

<a id="sym-877560"></a>

## UDMMaterialPropertySpecular::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPSpecular.h, строка 19 · prototype

```
UMaterialExpression * UDMMaterialPropertySpecular::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877558)

Комментарий исходника

```
~ Begin UDMMaterialProperty
```

<a id="sym-877561"></a>

## UDMMaterialPropertySubsurfaceColor::UDMMaterialPropertySubsurfaceColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPSubsurfaceColor.cpp, строка 8 · function

```
UDMMaterialPropertySubsurfaceColor::UDMMaterialPropertySubsurfaceColor()
```

AST · строки 8–13

```
9 Инициализирует — : UDMMaterialProperty( EDMMaterialPropertyType(EDMMaterialPropertyType::SubsurfaceColor), EDMValueType::VT_Float3_RGB)
12 Пустое тело функции.
```

<a id="sym-877562"></a>

## UDMMaterialPropertySubsurfaceColor::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPSubsurfaceColor.cpp, строка 15 · function

```
UMaterialExpression * UDMMaterialPropertySubsurfaceColor::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

Возвращает результат CreateConstant с аргументами InBuildState, FVector::OneVector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–19

```
18 Возвращает CreateConstant(InBuildState, FVector::OneVector)
```

<a id="sym-877563"></a>

## UDMMaterialPropertySubsurfaceColor::GetTextureSamplerType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPSubsurfaceColor.cpp, строка 21 · function

```
TEnumAsByte<EMaterialSamplerType> UDMMaterialPropertySubsurfaceColor::GetTextureSamplerType() const
```

AST · строки 21–24

```
23 Возвращает EMaterialSamplerType::SAMPLERTYPE_Color
```

<a id="sym-877564"></a>

## UDMMaterialPropertySubsurfaceColor::UDMMaterialPropertySubsurfaceColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPSubsurfaceColor.h, строка 16 · prototype

```
UDMMaterialPropertySubsurfaceColor::UDMMaterialPropertySubsurfaceColor()
```

[Разбор связанной реализации](symbols-0878.md#sym-877561)

<a id="sym-877565"></a>

## UDMMaterialPropertySubsurfaceColor::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPSubsurfaceColor.h, строка 19 · prototype

```
UMaterialExpression * UDMMaterialPropertySubsurfaceColor::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877562)

Комментарий исходника

```
~ Begin UDMMaterialProperty
```

<a id="sym-877566"></a>

## UDMMaterialPropertySubsurfaceColor::GetTextureSamplerType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPSubsurfaceColor.h, строка 20 · prototype

```
TEnumAsByte<EMaterialSamplerType> UDMMaterialPropertySubsurfaceColor::GetTextureSamplerType() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877563)

<a id="sym-877567"></a>

## UDMMaterialPropertySurfaceThickness::UDMMaterialPropertySurfaceThickness

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPSurfaceThickness.cpp, строка 8 · function

```
UDMMaterialPropertySurfaceThickness::UDMMaterialPropertySurfaceThickness()
```

AST · строки 8–13

```
9 Инициализирует — : UDMMaterialProperty( EDMMaterialPropertyType(EDMMaterialPropertyType::SurfaceThickness), EDMValueType::VT_Float1)
12 Пустое тело функции.
```

<a id="sym-877568"></a>

## UDMMaterialPropertySurfaceThickness::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPSurfaceThickness.cpp, строка 15 · function

```
UMaterialExpression * UDMMaterialPropertySurfaceThickness::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

Возвращает результат CreateConstant с аргументами InBuildState, 0.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает CreateConstant(InBuildState, 0.f)
```

<a id="sym-877569"></a>

## UDMMaterialPropertySurfaceThickness::UDMMaterialPropertySurfaceThickness

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPSurfaceThickness.h, строка 16 · prototype

```
UDMMaterialPropertySurfaceThickness::UDMMaterialPropertySurfaceThickness()
```

[Разбор связанной реализации](symbols-0878.md#sym-877567)

<a id="sym-877570"></a>

## UDMMaterialPropertySurfaceThickness::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPSurfaceThickness.h, строка 19 · prototype

```
UMaterialExpression * UDMMaterialPropertySurfaceThickness::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877568)

Комментарий исходника

```
~ Begin UDMMaterialProperty
```

<a id="sym-877571"></a>

## UDMMaterialPropertyTangent::UDMMaterialPropertyTangent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPTangent.cpp, строка 8 · function

```
UDMMaterialPropertyTangent::UDMMaterialPropertyTangent()
```

AST · строки 8–13

```
9 Инициализирует — : UDMMaterialProperty( EDMMaterialPropertyType(EDMMaterialPropertyType::Tangent), EDMValueType::VT_Float3_XYZ)
12 Пустое тело функции.
```

<a id="sym-877572"></a>

## UDMMaterialPropertyTangent::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPTangent.cpp, строка 15 · function

```
UMaterialExpression * UDMMaterialPropertyTangent::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

Возвращает результат CreateConstant с аргументами InBuildState, FVector::OneVector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает CreateConstant(InBuildState, FVector::OneVector)
```

<a id="sym-877573"></a>

## UDMMaterialPropertyTangent::UDMMaterialPropertyTangent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPTangent.h, строка 16 · prototype

```
UDMMaterialPropertyTangent::UDMMaterialPropertyTangent()
```

[Разбор связанной реализации](symbols-0878.md#sym-877571)

<a id="sym-877574"></a>

## UDMMaterialPropertyTangent::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPTangent.h, строка 19 · prototype

```
UMaterialExpression * UDMMaterialPropertyTangent::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877572)

Комментарий исходника

```
~ Begin UDMMaterialProperty
```

<a id="sym-877575"></a>

## UDMMaterialPropertyWorldPositionOffset::UDMMaterialPropertyWorldPositionOffset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPWorldPositionOffset.cpp, строка 8 · function

```
UDMMaterialPropertyWorldPositionOffset::UDMMaterialPropertyWorldPositionOffset()
```

AST · строки 8–13

```
9 Инициализирует — : UDMMaterialProperty( EDMMaterialPropertyType(EDMMaterialPropertyType::WorldPositionOffset), EDMValueType::VT_Float3_XYZ)
12 Пустое тело функции.
```

<a id="sym-877576"></a>

## UDMMaterialPropertyWorldPositionOffset::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPWorldPositionOffset.cpp, строка 15 · function

```
UMaterialExpression * UDMMaterialPropertyWorldPositionOffset::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

Возвращает результат CreateConstant с аргументами InBuildState, FVector::ZeroVector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–19

```
18 Возвращает CreateConstant(InBuildState, FVector::ZeroVector)
```

<a id="sym-877577"></a>

## UDMMaterialPropertyWorldPositionOffset::UDMMaterialPropertyWorldPositionOffset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPWorldPositionOffset.h, строка 16 · prototype

```
UDMMaterialPropertyWorldPositionOffset::UDMMaterialPropertyWorldPositionOffset()
```

[Разбор связанной реализации](symbols-0878.md#sym-877575)

<a id="sym-877578"></a>

## UDMMaterialPropertyWorldPositionOffset::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialProperties/DMMPWorldPositionOffset.h, строка 19 · prototype

```
UMaterialExpression * UDMMaterialPropertyWorldPositionOffset::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877576)

Комментарий исходника

```
~ Begin UDMMaterialProperty
```

<a id="sym-877579"></a>

## UDMMaterialStageBlendAdd::UDMMaterialStageBlendAdd

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBAdd.cpp, строка 11 · function

```
UDMMaterialStageBlendAdd::UDMMaterialStageBlendAdd()
```

AST · строки 11–19

```
12 Инициализирует — : UDMMaterialStageBlendFunction( LOCTEXT("BlendAdd", "Add"), LOCTEXT("BlendAddDescription", "Add increases the brightness of the base layer based on the blend layer on a per channel basis."), "DM_Blend_Add", TEXT("/Script/Engine.MaterialFunction'/DynamicMaterial/MaterialFunctions/Blends/MF_DM_Blend_Add.MF_DM_Blend_Add'") )
18 Пустое тело функции.
```

<a id="sym-877580"></a>

## UDMMaterialStageBlendAdd::BlendOpacityLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBAdd.cpp, строка 21 · function

```
void UDMMaterialStageBlendAdd::BlendOpacityLayer(const TSharedRef<FDMMaterialBuildState> & InBuildState,UMaterialExpression * InBaseLayerOpacityExpression,int32 InBaseOutputIndex,int32 InBaseOutputChannel,UMaterialExpression * InMyLayerOpacityExpression,int32 InMyOutputIndex,int32 InMyOutputChannel,TArray<UMaterialExpression * > & OutAddedExpressions,int32 & OutOutputIndex,int32 & OutOutputChannel) const
```

AST · строки 21–28

```
26 Вызывает CreateBlendOpacityLayer<UMaterialExpressionAdd>(InBuildState, InBaseLayerOpacityExpression, InBaseOutputIndex, InBaseOutputChannel, InMyLayerOpacityExpression, InMyOutputIndex, InMyOutputChannel, OutAddedExpressions, OutOutputIndex, OutOutputChannel)
```

<a id="sym-877581"></a>

## UDMMaterialStageBlendColor::UDMMaterialStageBlendColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBColor.cpp, строка 9 · function

```
UDMMaterialStageBlendColor::UDMMaterialStageBlendColor()
```

AST · строки 9–17

```
10 Инициализирует — : UDMMaterialStageBlendFunction( LOCTEXT("BlendColor", "Color"), LOCTEXT("BlendColorDescription", "Color combines the blend layer's hue and saturation with the base layer's luminosity."), "DM_Blend_Color", TEXT("/Script/Engine.MaterialFunction'/DynamicMaterial/MaterialFunctions/Blends/MF_DM_Blend_Color.MF_DM_Blend_Color'") )
16 Пустое тело функции.
```

<a id="sym-877582"></a>

## UDMMaterialStageBlendColorBurn::UDMMaterialStageBlendColorBurn

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBColorBurn.cpp, строка 9 · function

```
UDMMaterialStageBlendColorBurn::UDMMaterialStageBlendColorBurn()
```

AST · строки 9–17

```
10 Инициализирует — : UDMMaterialStageBlendFunction( LOCTEXT("BlendColorBurn", "ColorBurn"), LOCTEXT("BlendColorBurnDescription", "Color Burn is similar to Multiply, but increases the contrast between the base and the blend layers, resulting in more highly saturated mid-tones and reduced highlights."), "DM_Blend_ColorBurn", TEXT("/Script/Engine.MaterialFunction'/DynamicMaterial/MaterialFunctions/Blends/MF_DM_Blend_ColorBurn.MF_DM_Blend_ColorBurn'") )
16 Пустое тело функции.
```

<a id="sym-877583"></a>

## UDMMaterialStageBlendColorDodge::UDMMaterialStageBlendColorDodge

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBColorDodge.cpp, строка 9 · function

```
UDMMaterialStageBlendColorDodge::UDMMaterialStageBlendColorDodge()
```

AST · строки 9–17

```
10 Инициализирует — : UDMMaterialStageBlendFunction( LOCTEXT("BlendColorDodge", "ColorDodge"), LOCTEXT("BlendColorDodgeDescription", "Color Dodge is similar to Screen, but decreases contrast between the base and blend layer, resulting in saturated mid-tones and blown highlights."), "DM_Blend_ColorDodge", TEXT("/Script/Engine.MaterialFunction'/DynamicMaterial/MaterialFunctions/Blends/MF_DM_Blend_ColorDodge.MF_DM_Blend_ColorDodge'") )
16 Пустое тело функции.
```

<a id="sym-877584"></a>

## UDMMaterialStageBlendContrastBase::UDMMaterialStageBlendContrastBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBContrastBase.cpp, строка 9 · function

```
UDMMaterialStageBlendContrastBase::UDMMaterialStageBlendContrastBase()
```

AST · строки 9–12

```
10 Инициализирует — : UDMMaterialStageBlendContrastBase(LOCTEXT("BlendContrastBase", "Contrast Base"), FText::GetEmpty())
11 Пустое тело функции.
```

<a id="sym-877585"></a>

## UDMMaterialStageBlendContrastBase::UDMMaterialStageBlendContrastBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBContrastBase.cpp, строка 14 · function

```
UDMMaterialStageBlendContrastBase::UDMMaterialStageBlendContrastBase(const FText & InName,const FText & InDescription)
```

AST · строки 14–17

```
15 Инициализирует — : UDMMaterialStageBlend(InName, InDescription)
16 Пустое тело функции.
```

<a id="sym-877586"></a>

## UDMMaterialStageBlendDarken::UDMMaterialStageBlendDarken

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBDarken.cpp, строка 9 · function

```
UDMMaterialStageBlendDarken::UDMMaterialStageBlendDarken()
```

AST · строки 9–17

```
10 Инициализирует — : UDMMaterialStageBlendFunction( LOCTEXT("BlendDarken", "Darken"), LOCTEXT("BlendDarkenDescription", "Darken chooses the color with the lowest luminance between the base and blend layer."), "DM_Blend_Darken", TEXT("/Script/Engine.MaterialFunction'/DynamicMaterial/MaterialFunctions/Blends/MF_DM_Blend_Darken.MF_DM_Blend_Darken'") )
16 Пустое тело функции.
```

<a id="sym-877587"></a>

## UDMMaterialStageBlendDarkenColor::UDMMaterialStageBlendDarkenColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBDarkenColor.cpp, строка 9 · function

```
UDMMaterialStageBlendDarkenColor::UDMMaterialStageBlendDarkenColor()
```

AST · строки 9–17

```
10 Инициализирует — : UDMMaterialStageBlendFunction( LOCTEXT("BlendDarkenColor", "DarkenColor"), LOCTEXT("BlendDarkenColorDescription", "Darken Color chooses the lowest value in each color channel between the base and blend layer."), "DM_Blend_DarkenColor", TEXT("/Script/Engine.MaterialFunction'/DynamicMaterial/MaterialFunctions/Blends/MF_DM_Blend_DarkenColor.MF_DM_Blend_DarkenColor'") )
16 Пустое тело функции.
```

<a id="sym-877588"></a>

## UDMMaterialStageBlendDifference::UDMMaterialStageBlendDifference

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBDifference.cpp, строка 9 · function

```
UDMMaterialStageBlendDifference::UDMMaterialStageBlendDifference()
```

AST · строки 9–17

```
10 Инициализирует — : UDMMaterialStageBlendFunction( LOCTEXT("BlendDifference", "Difference"), LOCTEXT("BlendDifferenceDescription", "Difference outputs the difference in color between the base and blend layers."), "DM_Blend_Difference", TEXT("/Script/Engine.MaterialFunction'/DynamicMaterial/MaterialFunctions/Blends/MF_DM_Blend_Difference.MF_DM_Blend_Difference'") )
16 Пустое тело функции.
```

<a id="sym-877589"></a>

## UDMMaterialStageBlendDivide::UDMMaterialStageBlendDivide

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBDivide.cpp, строка 11 · function

```
UDMMaterialStageBlendDivide::UDMMaterialStageBlendDivide()
```

AST · строки 11–19

```
12 Инициализирует — : UDMMaterialStageBlendFunction( LOCTEXT("BlendDivide", "Divide"), LOCTEXT("BlendDivideDescription", "Divide increases the brightness of the base layer as the blend layer gets darker. Black and white both produce no change."), "DM_Blend_Divide", TEXT("/Script/Engine.MaterialFunction'/DynamicMaterial/MaterialFunctions/Blends/MF_DM_Blend_Divide.MF_DM_Blend_Divide'") )
18 Пустое тело функции.
```

<a id="sym-877590"></a>

## UDMMaterialStageBlendDivide::BlendOpacityLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBDivide.cpp, строка 21 · function

```
void UDMMaterialStageBlendDivide::BlendOpacityLayer(const TSharedRef<FDMMaterialBuildState> & InBuildState,UMaterialExpression * InBaseLayerOpacityExpression,int32 InBaseOutputIndex,int32 InBaseOutputChannel,UMaterialExpression * InMyLayerOpacityExpression,int32 InMyOutputIndex,int32 InMyOutputChannel,TArray<UMaterialExpression * > & OutAddedExpressions,int32 & OutOutputIndex,int32 & OutOutputChannel) const
```

AST · строки 21–28

```
26 Вызывает CreateBlendOpacityLayer<UMaterialExpressionDivide>(InBuildState, InBaseLayerOpacityExpression, InBaseOutputIndex, InBaseOutputChannel, InMyLayerOpacityExpression, InMyOutputIndex, InMyOutputChannel, OutAddedExpressions, OutOutputIndex, OutOutputChannel)
```

<a id="sym-877591"></a>

## UDMMaterialStageBlendExclusion::UDMMaterialStageBlendExclusion

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBExclusion.cpp, строка 9 · function

```
UDMMaterialStageBlendExclusion::UDMMaterialStageBlendExclusion()
```

AST · строки 9–17

```
10 Инициализирует — : UDMMaterialStageBlendFunction( LOCTEXT("BlendExclusion", "Exclusion"), LOCTEXT("BlendExclusionDescription", "Exclusion inverts the base layer colors based on the strength of the blend layer."), "DM_Blend_Exclusion", TEXT("/Script/Engine.MaterialFunction'/DynamicMaterial/MaterialFunctions/Blends/MF_DM_Blend_Exclusion.MF_DM_Blend_Exclusion'") )
16 Пустое тело функции.
```

<a id="sym-877592"></a>

## UDMMaterialStageBlendHardLight::UDMMaterialStageBlendHardLight

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBHardLight.cpp, строка 9 · function

```
UDMMaterialStageBlendHardLight::UDMMaterialStageBlendHardLight()
```

AST · строки 9–17

```
10 Инициализирует — : UDMMaterialStageBlendFunction( LOCTEXT("BlendHardLight", "HardLight"), LOCTEXT("BlendHardLightDescription", "Hard Light is a combination of Multiply and Screen using the brightness of the blend layer."), "DM_Blend_HardLight", TEXT("/Script/Engine.MaterialFunction'/DynamicMaterial/MaterialFunctions/Blends/MF_DM_Blend_HardLight.MF_DM_Blend_HardLight'") )
16 Пустое тело функции.
```

<a id="sym-877593"></a>

## UDMMaterialStageBlendHardMix::UDMMaterialStageBlendHardMix

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBHardMix.cpp, строка 9 · function

```
UDMMaterialStageBlendHardMix::UDMMaterialStageBlendHardMix()
```

AST · строки 9–17

```
10 Инициализирует — : UDMMaterialStageBlendFunction( LOCTEXT("BlendHardMix", "HardMix"), LOCTEXT("BlendHardMixDescription", "Hard Mix adds the individual color channels together and rounds them, producing one of eight colors: black, red, green, blue, cyan, magenta, yellow, or white."), "DM_Blend_HardMix", TEXT("/Script/Engine.MaterialFunction'/DynamicMaterial/MaterialFunctions/Blends/MF_DM_Blend_HardMix.MF_DM_Blend_HardMix'") )
16 Пустое тело функции.
```

<a id="sym-877594"></a>

## UDMMaterialStageBlendHue::UDMMaterialStageBlendHue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBHue.cpp, строка 9 · function

```
UDMMaterialStageBlendHue::UDMMaterialStageBlendHue()
```

AST · строки 9–17

```
10 Инициализирует — : UDMMaterialStageBlendFunction( LOCTEXT("BlendHue", "Hue"), LOCTEXT("BlendHueDescription", "Hue combines the blend layer's hue with the base layer's luminosity and saturation."), "DM_Blend_Hue", TEXT("/Script/Engine.MaterialFunction'/DynamicMaterial/MaterialFunctions/Blends/MF_DM_Blend_Hue.MF_DM_Blend_Hue'") )
16 Пустое тело функции.
```

<a id="sym-877595"></a>

## UDMMaterialStageBlendLighten::UDMMaterialStageBlendLighten

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBLighten.cpp, строка 9 · function

```
UDMMaterialStageBlendLighten::UDMMaterialStageBlendLighten()
```

AST · строки 9–17

```
10 Инициализирует — : UDMMaterialStageBlendFunction( LOCTEXT("BlendLighten", "Lighten"), LOCTEXT("BlendLightenDescription", "Lighten chooses the color with the highest luminance between the base and blend layer."), "DM_Blend_Lighten", TEXT("/Script/Engine.MaterialFunction'/DynamicMaterial/MaterialFunctions/Blends/MF_DM_Blend_Lighten.MF_DM_Blend_Lighten'") )
16 Пустое тело функции.
```

<a id="sym-877596"></a>

## UDMMaterialStageBlendLightenColor::UDMMaterialStageBlendLightenColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBLightenColor.cpp, строка 9 · function

```
UDMMaterialStageBlendLightenColor::UDMMaterialStageBlendLightenColor()
```

AST · строки 9–17

```
10 Инициализирует — : UDMMaterialStageBlendFunction( LOCTEXT("BlendLightenColor", "LightenColor"), LOCTEXT("BlendLightenColorDescription", "Lighten Color chooses the highest value in each color channel between the base and blend layer."), "DM_Blend_LightenColor", TEXT("/Script/Engine.MaterialFunction'/DynamicMaterial/MaterialFunctions/Blends/MF_DM_Blend_LightenColor.MF_DM_Blend_LightenColor'") )
16 Пустое тело функции.
```

<a id="sym-877597"></a>

## UDMMaterialStageBlendLinearBurn::UDMMaterialStageBlendLinearBurn

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBLinearBurn.cpp, строка 9 · function

```
UDMMaterialStageBlendLinearBurn::UDMMaterialStageBlendLinearBurn()
```

AST · строки 9–17

```
10 Инициализирует — : UDMMaterialStageBlendFunction( LOCTEXT("BlendLinearBurn", "LinearBurn"), LOCTEXT("BlendLinearBurnDescription", "Linear Burn decreases the brightness of the base layer based on the value of the blend layer."), "DM_Blend_LinearBurn", TEXT("/Script/Engine.MaterialFunction'/DynamicMaterial/MaterialFunctions/Blends/MF_DM_Blend_LinearBurn.MF_DM_Blend_LinearBurn'") )
16 Пустое тело функции.
```

<a id="sym-877598"></a>

## UDMMaterialStageBlendLinearDodge::UDMMaterialStageBlendLinearDodge

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBLinearDodge.cpp, строка 9 · function

```
UDMMaterialStageBlendLinearDodge::UDMMaterialStageBlendLinearDodge()
```

AST · строки 9–17

```
10 Инициализирует — : UDMMaterialStageBlendFunction( LOCTEXT("BlendLinearDodge", "LinearDodge"), LOCTEXT("BlendLinearDodgeDescription", "Linear Dodge increases the brightness of the base layer based on the blend layer on a per channel basis."), "DM_Blend_LinearDodge", TEXT("/Script/Engine.MaterialFunction'/DynamicMaterial/MaterialFunctions/Blends/MF_DM_Blend_LinearDodge.MF_DM_Blend_LinearDodge'") )
16 Пустое тело функции.
```

<a id="sym-877599"></a>

## UDMMaterialStageBlendLinearLight::UDMMaterialStageBlendLinearLight

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBLinearLight.cpp, строка 9 · function

```
UDMMaterialStageBlendLinearLight::UDMMaterialStageBlendLinearLight()
```

AST · строки 9–17

```
10 Инициализирует — : UDMMaterialStageBlendFunction( LOCTEXT("BlendLinearLight", "LinearLight"), LOCTEXT("BlendLinearLightDescription", "Linear Light applies Linear Burn below 50% gray and Linear Dodge above 50% gray."), "DM_Blend_LinearLight", TEXT("/Script/Engine.MaterialFunction'/DynamicMaterial/MaterialFunctions/Blends/MF_DM_Blend_LinearLight.MF_DM_Blend_LinearLight'") )
16 Пустое тело функции.
```

<a id="sym-877600"></a>

## UDMMaterialStageBlendLuminosity::UDMMaterialStageBlendLuminosity

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBLuminosity.cpp, строка 9 · function

```
UDMMaterialStageBlendLuminosity::UDMMaterialStageBlendLuminosity()
```

AST · строки 9–17

```
10 Инициализирует — : UDMMaterialStageBlendFunction( LOCTEXT("BlendLuminosity", "Luminosity"), LOCTEXT("BlendLuminosityDescription", "Luminosity combines the blend layer's luminosity with the base layer's hue and saturation."), "DM_Blend_Luminosity", TEXT("/Script/Engine.MaterialFunction'/DynamicMaterial/MaterialFunctions/Blends/MF_DM_Blend_Luminosity.MF_DM_Blend_Luminosity'") )
16 Пустое тело функции.
```

<a id="sym-877601"></a>

## UDMMaterialStageBlendMultiply::UDMMaterialStageBlendMultiply

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBMultiply.cpp, строка 11 · function

```
UDMMaterialStageBlendMultiply::UDMMaterialStageBlendMultiply()
```

AST · строки 11–19

```
12 Инициализирует — : UDMMaterialStageBlendFunction( LOCTEXT("BlendMultiply", "Multiply"), LOCTEXT("BlendMultiplyDescription", "Multiply multiplies the luminosity of the base and blend layers."), "DM_Blend_Multiply", TEXT("/Script/Engine.MaterialFunction'/DynamicMaterial/MaterialFunctions/Blends/MF_DM_Blend_Multiply.MF_DM_Blend_Multiply'") )
18 Пустое тело функции.
```

<a id="sym-877602"></a>

## UDMMaterialStageBlendMultiply::BlendOpacityLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBMultiply.cpp, строка 21 · function

```
void UDMMaterialStageBlendMultiply::BlendOpacityLayer(const TSharedRef<FDMMaterialBuildState> & InBuildState,UMaterialExpression * InBaseLayerOpacityExpression,int32 InBaseOutputIndex,int32 InBaseOutputChannel,UMaterialExpression * InMyLayerOpacityExpression,int32 InMyOutputIndex,int32 InMyOutputChannel,TArray<UMaterialExpression * > & OutAddedExpressions,int32 & OutOutputIndex,int32 & OutOutputChannel) const
```

AST · строки 21–28

```
26 Вызывает CreateBlendOpacityLayer<UMaterialExpressionMultiply>(InBuildState, InBaseLayerOpacityExpression, InBaseOutputIndex, InBaseOutputChannel, InMyLayerOpacityExpression, InMyOutputIndex, InMyOutputChannel, OutAddedExpressions, OutOutputIndex, OutOutputChannel)
```

<a id="sym-877603"></a>

## UDMMaterialStageBlendNormal::UDMMaterialStageBlendNormal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBNormal.cpp, строка 9 · function

```
UDMMaterialStageBlendNormal::UDMMaterialStageBlendNormal()
```

AST · строки 9–17

```
10 Инициализирует — : UDMMaterialStageBlendFunction( LOCTEXT("BlendNormal", "Normal"), LOCTEXT("BlendNormalDescription", "Normal blends replace the pixels below them without any blending unless the layer opacity is below 100%."), "DM_Blend_Normal", TEXT("/Script/Engine.MaterialFunction'/DynamicMaterial/MaterialFunctions/Blends/MF_DM_Blend_Normal.MF_DM_Blend_Normal'") )
16 Пустое тело функции.
```

<a id="sym-877604"></a>

## UDMMaterialStageBlendOverlay::UDMMaterialStageBlendOverlay

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBOverlay.cpp, строка 9 · function

```
UDMMaterialStageBlendOverlay::UDMMaterialStageBlendOverlay()
```

AST · строки 9–17

```
10 Инициализирует — : UDMMaterialStageBlendFunction( LOCTEXT("BlendOverlay", "Overlay"), LOCTEXT("BlendOverlayDescription", "Overlay blends the base and blend layer with Multiply (at half strength) below 50% gray and Screen (at half strength) above 50% gray."), "DM_Blend_Overlay", TEXT("/Script/Engine.MaterialFunction'/DynamicMaterial/MaterialFunctions/Blends/MF_DM_Blend_Overlay.MF_DM_Blend_Overlay'") )
16 Пустое тело функции.
```

<a id="sym-877605"></a>

## UDMMaterialStageBlendPinLight::UDMMaterialStageBlendPinLight

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBPinLight.cpp, строка 9 · function

```
UDMMaterialStageBlendPinLight::UDMMaterialStageBlendPinLight()
```

AST · строки 9–17

```
10 Инициализирует — : UDMMaterialStageBlendFunction( LOCTEXT("BlendPinLight", "PinLight"), LOCTEXT("BlendPinLightDescription", "Pin Light uses both Darken and Lighten simultaneously."), "DM_Blend_PinLight", TEXT("/Script/Engine.MaterialFunction'/DynamicMaterial/MaterialFunctions/Blends/MF_DM_Blend_PinLight.MF_DM_Blend_PinLight'") )
16 Пустое тело функции.
```

<a id="sym-877606"></a>

## UDMMaterialStageBlendSaturation::UDMMaterialStageBlendSaturation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBSaturation.cpp, строка 9 · function

```
UDMMaterialStageBlendSaturation::UDMMaterialStageBlendSaturation()
```

AST · строки 9–17

```
10 Инициализирует — : UDMMaterialStageBlendFunction( LOCTEXT("BlendSaturation", "Saturation"), LOCTEXT("BlendSaturationDescription", "Saturation combines the blend layer's saturation with the base layer's luminosity and hue."), "DM_Blend_Saturation", TEXT("/Script/Engine.MaterialFunction'/DynamicMaterial/MaterialFunctions/Blends/MF_DM_Blend_Saturation.MF_DM_Blend_Saturation'") )
16 Пустое тело функции.
```

<a id="sym-877607"></a>

## UDMMaterialStageBlendScreen::UDMMaterialStageBlendScreen

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBScreen.cpp, строка 9 · function

```
UDMMaterialStageBlendScreen::UDMMaterialStageBlendScreen()
```

AST · строки 9–17

```
10 Инициализирует — : UDMMaterialStageBlendFunction( LOCTEXT("BlendScreen", "Screen"), LOCTEXT("BlendScreenDescription", "Screen increases the brightness of the base layer based on the blend layer."), "DM_Blend_Screen", TEXT("/Script/Engine.MaterialFunction'/DynamicMaterial/MaterialFunctions/Blends/MF_DM_Blend_Screen.MF_DM_Blend_Screen'") )
16 Пустое тело функции.
```

<a id="sym-877608"></a>

## UDMMaterialStageBlendSoftLight::UDMMaterialStageBlendSoftLight

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBSoftLight.cpp, строка 9 · function

```
UDMMaterialStageBlendSoftLight::UDMMaterialStageBlendSoftLight()
```

AST · строки 9–17

```
10 Инициализирует — : UDMMaterialStageBlendFunction( LOCTEXT("BlendSoftLight", "SoftLight"), LOCTEXT("BlendSoftLightDescription", "Soft Light is similar to Overlay, but much more subtle."), "DM_Blend_SoftLight", TEXT("/Script/Engine.MaterialFunction'/DynamicMaterial/MaterialFunctions/Blends/MF_DM_Blend_SoftLight.MF_DM_Blend_SoftLight'") )
16 Пустое тело функции.
```

<a id="sym-877609"></a>

## UDMMaterialStageBlendSubtract::UDMMaterialStageBlendSubtract

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBSubtract.cpp, строка 11 · function

```
UDMMaterialStageBlendSubtract::UDMMaterialStageBlendSubtract()
```

AST · строки 11–19

```
12 Инициализирует — : UDMMaterialStageBlendFunction( LOCTEXT("BlendSubtract", "Subtract"), LOCTEXT("BlendSubtractDescription", "Subtract subtracts the blend layer's color from the base layer. As the blend layer gets brighter, the base layer gets darker."), "DM_Blend_Subtract", TEXT("/Script/Engine.MaterialFunction'/DynamicMaterial/MaterialFunctions/Blends/MF_DM_Blend_Subtract.MF_DM_Blend_Subtract'") )
18 Пустое тело функции.
```

<a id="sym-877610"></a>

## UDMMaterialStageBlendSubtract::BlendOpacityLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBSubtract.cpp, строка 21 · function

```
void UDMMaterialStageBlendSubtract::BlendOpacityLayer(const TSharedRef<FDMMaterialBuildState> & InBuildState,UMaterialExpression * InBaseLayerOpacityExpression,int32 InBaseOutputIndex,int32 InBaseOutputChannel,UMaterialExpression * InMyLayerOpacityExpression,int32 InMyOutputIndex,int32 InMyOutputChannel,TArray<UMaterialExpression * > & OutAddedExpressions,int32 & OutOutputIndex,int32 & OutOutputChannel) const
```

AST · строки 21–28

```
26 Вызывает CreateBlendOpacityLayer<UMaterialExpressionSubtract>(InBuildState, InBaseLayerOpacityExpression, InBaseOutputIndex, InBaseOutputChannel, InMyLayerOpacityExpression, InMyOutputIndex, InMyOutputChannel, OutAddedExpressions, OutOutputIndex, OutOutputChannel)
```

<a id="sym-877611"></a>

## UDMMaterialStageBlendVividLight::UDMMaterialStageBlendVividLight

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageBlends/DMMSBVividLight.cpp, строка 9 · function

```
UDMMaterialStageBlendVividLight::UDMMaterialStageBlendVividLight()
```

AST · строки 9–17

```
10 Инициализирует — : UDMMaterialStageBlendFunction( LOCTEXT("BlendVividLight", "VividLight"), LOCTEXT("BlendVividLightDescription", "Vivid Light darkens colors below 50% gray and lightens colors above 50% gray."), "DM_Blend_VividLight", TEXT("/Script/Engine.MaterialFunction'/DynamicMaterial/MaterialFunctions/Blends/MF_DM_Blend_VividLight.MF_DM_Blend_VividLight'") )
16 Пустое тело функции.
```

<a id="sym-877612"></a>

## UDMMaterialStageExpressionAbs::UDMMaterialStageExpressionAbs

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEAbs.cpp, строка 10 · function

```
UDMMaterialStageExpressionAbs::UDMMaterialStageExpressionAbs()
```

AST · строки 10–17

```
11 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("Abs", "Abs"), UMaterialExpressionAbs::StaticClass() )
16 Вызывает SetupInputs(1)
```

<a id="sym-877613"></a>

## UDMMaterialStageExpressionAbs::UDMMaterialStageExpressionAbs

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEAbs.h, строка 14 · prototype

```
UDMMaterialStageExpressionAbs::UDMMaterialStageExpressionAbs()
```

[Разбор связанной реализации](symbols-0878.md#sym-877612)

<a id="sym-877614"></a>

## UDMMaterialStageExpressionActorPositionWS::UDMMaterialStageExpressionActorPositionWS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEActorPositionWS.cpp, строка 10 · function

```
UDMMaterialStageExpressionActorPositionWS::UDMMaterialStageExpressionActorPositionWS()
```

AST · строки 10–20

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("ActorPositionWS", "Actor Position (WS)"), UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionActorPositionWS")) )
16 Вызывает Menus.Add(EDMExpressionMenu::Object)
17 Вызывает Menus.Add(EDMExpressionMenu::WorldSpace)
19 Вызывает OutputConnectors.Add({0, LOCTEXT("Position", "Position"), EDMValueType::VT_Float3_XYZ})
```

<a id="sym-877615"></a>

## UDMMaterialStageExpressionActorPositionWS::UDMMaterialStageExpressionActorPositionWS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEActorPositionWS.h, строка 14 · prototype

```
UDMMaterialStageExpressionActorPositionWS::UDMMaterialStageExpressionActorPositionWS()
```

[Разбор связанной реализации](symbols-0878.md#sym-877614)

<a id="sym-877616"></a>

## UDMMaterialStageExpressionAdd::UDMMaterialStageExpressionAdd

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEAdd.cpp, строка 10 · function

```
UDMMaterialStageExpressionAdd::UDMMaterialStageExpressionAdd()
```

AST · строки 10–17

```
11 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("Add", "Add"), UMaterialExpressionAdd::StaticClass() )
16 Вызывает SetupInputs(2)
```

<a id="sym-877617"></a>

## UDMMaterialStageExpressionAdd::UDMMaterialStageExpressionAdd

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEAdd.h, строка 14 · prototype

```
UDMMaterialStageExpressionAdd::UDMMaterialStageExpressionAdd()
```

[Разбор связанной реализации](symbols-0878.md#sym-877616)

<a id="sym-877618"></a>

## UDMMaterialStageExpressionArccosine::UDMMaterialStageExpressionArccosine

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEArcCosine.cpp, строка 11 · function

```
UDMMaterialStageExpressionArccosine::UDMMaterialStageExpressionArccosine()
```

AST · строки 11–23

```
12 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("Arccosine", "Arccosine"), UMaterialExpressionArccosine::StaticClass() )
17 Вызывает SetupInputs(1)
19 Записывает в bSingleChannelOnly значение true
21 Записывает в InputConnectors[0].Name значение LOCTEXT("A/H", "A/H")
22 Записывает в OutputConnectors[0].Name значение LOCTEXT("Angle", "Angle")
```

<a id="sym-877619"></a>

## UDMMaterialStageExpressionArccosine::UDMMaterialStageExpressionArccosine

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEArcCosine.h, строка 15 · prototype

```
UDMMaterialStageExpressionArccosine::UDMMaterialStageExpressionArccosine()
```

[Разбор связанной реализации](symbols-0878.md#sym-877618)

<a id="sym-877620"></a>

## UDMMaterialStageExpressionArccosineFast::UDMMaterialStageExpressionArccosineFast

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEArcCosineFast.cpp, строка 11 · function

```
UDMMaterialStageExpressionArccosineFast::UDMMaterialStageExpressionArccosineFast()
```

AST · строки 11–23

```
12 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("ArccosineFast", "Arccosine (Fast)"), UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionArccosineFast")) )
17 Вызывает SetupInputs(1)
19 Записывает в bSingleChannelOnly значение true
21 Записывает в InputConnectors[0].Name значение LOCTEXT("A/H", "A/H")
22 Записывает в OutputConnectors[0].Name значение LOCTEXT("Angle", "Angle")
```

<a id="sym-877621"></a>

## UDMMaterialStageExpressionArccosineFast::UDMMaterialStageExpressionArccosineFast

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEArcCosineFast.h, строка 15 · prototype

```
UDMMaterialStageExpressionArccosineFast::UDMMaterialStageExpressionArccosineFast()
```

[Разбор связанной реализации](symbols-0878.md#sym-877620)

<a id="sym-877622"></a>

## UDMMaterialStageExpressionArcsine::UDMMaterialStageExpressionArcsine

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEArcSine.cpp, строка 11 · function

```
UDMMaterialStageExpressionArcsine::UDMMaterialStageExpressionArcsine()
```

AST · строки 11–23

```
12 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("Arcsine", "Arcsine"), UMaterialExpressionArcsine::StaticClass() )
17 Вызывает SetupInputs(1)
19 Записывает в bSingleChannelOnly значение true
21 Записывает в InputConnectors[0].Name значение LOCTEXT("O/H", "O/H")
22 Записывает в OutputConnectors[0].Name значение LOCTEXT("Angle", "Angle")
```

<a id="sym-877623"></a>

## UDMMaterialStageExpressionArcsine::UDMMaterialStageExpressionArcsine

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEArcSine.h, строка 15 · prototype

```
UDMMaterialStageExpressionArcsine::UDMMaterialStageExpressionArcsine()
```

[Разбор связанной реализации](symbols-0878.md#sym-877622)

<a id="sym-877624"></a>

## UDMMaterialStageExpressionArcsineFast::UDMMaterialStageExpressionArcsineFast

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEArcSineFast.cpp, строка 11 · function

```
UDMMaterialStageExpressionArcsineFast::UDMMaterialStageExpressionArcsineFast()
```

AST · строки 11–23

```
12 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("ArcsineFast", "Arcsine (Fast)"), UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionArcsineFast")) )
17 Вызывает SetupInputs(1)
19 Записывает в bSingleChannelOnly значение true
21 Записывает в InputConnectors[0].Name значение LOCTEXT("O/H", "O/H")
22 Записывает в OutputConnectors[0].Name значение LOCTEXT("Angle", "Angle")
```

<a id="sym-877625"></a>

## UDMMaterialStageExpressionArcsineFast::UDMMaterialStageExpressionArcsineFast

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEArcSineFast.h, строка 15 · prototype

```
UDMMaterialStageExpressionArcsineFast::UDMMaterialStageExpressionArcsineFast()
```

[Разбор связанной реализации](symbols-0878.md#sym-877624)

<a id="sym-877626"></a>

## UDMMaterialStageExpressionArctangent::UDMMaterialStageExpressionArctangent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEArctangent.cpp, строка 10 · function

```
UDMMaterialStageExpressionArctangent::UDMMaterialStageExpressionArctangent()
```

AST · строки 10–22

```
11 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("Arctangent", "Arctangent"), UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionArctangent")) )
16 Вызывает SetupInputs(1)
18 Записывает в bSingleChannelOnly значение true
20 Записывает в InputConnectors[0].Name значение LOCTEXT("O/A", "O/A")
21 Записывает в OutputConnectors[0].Name значение LOCTEXT("Angle", "Angle")
```

<a id="sym-877627"></a>

## UDMMaterialStageExpressionArctangent::UDMMaterialStageExpressionArctangent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEArctangent.h, строка 14 · prototype

```
UDMMaterialStageExpressionArctangent::UDMMaterialStageExpressionArctangent()
```

[Разбор связанной реализации](symbols-0878.md#sym-877626)

<a id="sym-877628"></a>

## UDMMaterialStageExpressionArctangent2::UDMMaterialStageExpressionArctangent2

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEArctangent2.cpp, строка 10 · function

```
UDMMaterialStageExpressionArctangent2::UDMMaterialStageExpressionArctangent2()
```

AST · строки 10–23

```
11 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("Arctangent2", "Arctangent2"), UMaterialExpressionArctangent2::StaticClass() )
16 Вызывает SetupInputs(2)
18 Записывает в bSingleChannelOnly значение true
20 Записывает в InputConnectors[0].Name значение LOCTEXT("O", "O")
21 Записывает в InputConnectors[1].Name значение LOCTEXT("H", "H")
22 Записывает в OutputConnectors[0].Name значение LOCTEXT("Angle", "Angle")
```

<a id="sym-877629"></a>

## UDMMaterialStageExpressionArctangent2::UDMMaterialStageExpressionArctangent2

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEArctangent2.h, строка 14 · prototype

```
UDMMaterialStageExpressionArctangent2::UDMMaterialStageExpressionArctangent2()
```

[Разбор связанной реализации](symbols-0878.md#sym-877628)

<a id="sym-877630"></a>

## UDMMaterialStageExpressionArctangent2Fast::UDMMaterialStageExpressionArctangent2Fast

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEArctangent2Fast.cpp, строка 10 · function

```
UDMMaterialStageExpressionArctangent2Fast::UDMMaterialStageExpressionArctangent2Fast()
```

AST · строки 10–21

```
11 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("Arctangent2Fast", "Arctangent2 (Fast)"), UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionArctangent2Fast")) )
16 Вызывает SetupInputs(2)
18 Записывает в InputConnectors[0].Name значение LOCTEXT("O", "O")
19 Записывает в InputConnectors[1].Name значение LOCTEXT("H", "H")
20 Записывает в OutputConnectors[0].Name значение LOCTEXT("Angle", "Angle")
```

<a id="sym-877631"></a>

## UDMMaterialStageExpressionArctangent2Fast::UDMMaterialStageExpressionArctangent2Fast

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEArctangent2Fast.h, строка 14 · prototype

```
UDMMaterialStageExpressionArctangent2Fast::UDMMaterialStageExpressionArctangent2Fast()
```

[Разбор связанной реализации](symbols-0878.md#sym-877630)

<a id="sym-877632"></a>

## UDMMaterialStageExpressionArctangentFast::UDMMaterialStageExpressionArctangentFast

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEArctangentFast.cpp, строка 10 · function

```
UDMMaterialStageExpressionArctangentFast::UDMMaterialStageExpressionArctangentFast()
```

AST · строки 10–22

```
11 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("ArctangentFast", "Arctangent (Fast)"), UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionArctangentFast")) )
16 Вызывает SetupInputs(1)
18 Записывает в bSingleChannelOnly значение true
20 Записывает в InputConnectors[0].Name значение LOCTEXT("O/A", "O/A")
21 Записывает в OutputConnectors[0].Name значение LOCTEXT("Angle", "Angle")
```

<a id="sym-877633"></a>

## UDMMaterialStageExpressionArctangentFast::UDMMaterialStageExpressionArctangentFast

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEArctangentFast.h, строка 14 · prototype

```
UDMMaterialStageExpressionArctangentFast::UDMMaterialStageExpressionArctangentFast()
```

[Разбор связанной реализации](symbols-0878.md#sym-877632)

<a id="sym-877634"></a>

## UDMMaterialStageExpressionCameraPositionWS::UDMMaterialStageExpressionCameraPositionWS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSECameraPositionWS.cpp, строка 10 · function

```
UDMMaterialStageExpressionCameraPositionWS::UDMMaterialStageExpressionCameraPositionWS()
```

AST · строки 10–20

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("CameraPositionWS", "Camera Position (WS)"), UMaterialExpressionCameraPositionWS::StaticClass() )
16 Вызывает Menus.Add(EDMExpressionMenu::Camera)
17 Вызывает Menus.Add(EDMExpressionMenu::WorldSpace)
19 Вызывает OutputConnectors.Add({0, LOCTEXT("Position", "Position"), EDMValueType::VT_Float3_XYZ})
```

<a id="sym-877635"></a>

## UDMMaterialStageExpressionCameraPositionWS::UDMMaterialStageExpressionCameraPositionWS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSECameraPositionWS.h, строка 14 · prototype

```
UDMMaterialStageExpressionCameraPositionWS::UDMMaterialStageExpressionCameraPositionWS()
```

[Разбор связанной реализации](symbols-0878.md#sym-877634)

<a id="sym-877636"></a>

## UDMMaterialStageExpressionCameraVectorWS::UDMMaterialStageExpressionCameraVectorWS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSECameraVectorWS.cpp, строка 10 · function

```
UDMMaterialStageExpressionCameraVectorWS::UDMMaterialStageExpressionCameraVectorWS()
```

AST · строки 10–20

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("CameraVectorWS", "Camera Vector (WS)"), UMaterialExpressionCameraVectorWS::StaticClass() )
16 Вызывает Menus.Add(EDMExpressionMenu::Camera)
17 Вызывает Menus.Add(EDMExpressionMenu::WorldSpace)
19 Вызывает OutputConnectors.Add({0, LOCTEXT("Vector", "Vector"), EDMValueType::VT_Float3_XYZ})
```

<a id="sym-877637"></a>

## UDMMaterialStageExpressionCameraVectorWS::UDMMaterialStageExpressionCameraVectorWS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSECameraVectorWS.h, строка 14 · prototype

```
UDMMaterialStageExpressionCameraVectorWS::UDMMaterialStageExpressionCameraVectorWS()
```

[Разбор связанной реализации](symbols-0878.md#sym-877636)

<a id="sym-877638"></a>

## UDMMaterialStageExpressionCeil::UDMMaterialStageExpressionCeil

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSECeil.cpp, строка 10 · function

```
UDMMaterialStageExpressionCeil::UDMMaterialStageExpressionCeil()
```

AST · строки 10–17

```
11 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("Ceil", "Ceil"), UMaterialExpressionCeil::StaticClass() )
16 Вызывает SetupInputs(1)
```

<a id="sym-877639"></a>

## UDMMaterialStageExpressionCeil::UDMMaterialStageExpressionCeil

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSECeil.h, строка 14 · prototype

```
UDMMaterialStageExpressionCeil::UDMMaterialStageExpressionCeil()
```

[Разбор связанной реализации](symbols-0878.md#sym-877638)

<a id="sym-877640"></a>

## UDMMaterialStageExpressionClamp::UDMMaterialStageExpressionClamp

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEClamp.cpp, строка 13 · function

```
UDMMaterialStageExpressionClamp::UDMMaterialStageExpressionClamp()
```

AST · строки 13–25

```
14 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("Clamp", "Clamp"), UMaterialExpressionClamp::StaticClass() )
19 Вызывает SetupInputs(1)
21 Записывает в InputConnectors[0].Name значение LOCTEXT("Input", "Input")
23 Вызывает InputConnectors.Add({1, LOCTEXT("Min", "Min"), EDMValueType::VT_Float1})
24 Вызывает InputConnectors.Add({2, LOCTEXT("Max", "Max"), EDMValueType::VT_Float1})
```

<a id="sym-877641"></a>

## UDMMaterialStageExpressionClamp::AddDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEClamp.cpp, строка 27 · function

```
void UDMMaterialStageExpressionClamp::AddDefaultInput(int32 InInputIndex) const
```

AST · строки 27–65

```
29 Вызывает UDMMaterialStageExpressionMathBase::AddDefaultInput(InInputIndex)
31 Объявляет — UDMMaterialStage* Stage = GetStage();
32 Вызывает check(Stage)
34 Выбор ветви — switch (InInputIndex)
36   Ветка 1
38     Объявляет — UDMMaterialStageInputValue* InputValue = Cast<UDMMaterialStageInputValue>(Stage->GetInputs().Last());
39     Вызывает check(InputValue)
41     Объявляет — UDMMaterialValueFloat1* Float1Value = Cast<UDMMaterialValueFloat1>(InputValue->GetValue());
42     Вызывает check(Float1Value)
44     Вызывает Float1Value->SetValue(0.f)
45     Выходит из ближайшего цикла или switch — break;
48   Ветка 2
50     Объявляет — UDMMaterialStageInputValue* InputValue = Cast<UDMMaterialStageInputValue>(Stage->GetInputs().Last());
51     Вызывает check(InputValue)
53     Объявляет — UDMMaterialValueFloat1* Float1Value = Cast<UDMMaterialValueFloat1>(InputValue->GetValue());
54     Вызывает check(Float1Value)
56     Вызывает Float1Value->SetDefaultValue(1.f)
57     Вызывает Float1Value->ApplyDefaultValue()
58     Выходит из ближайшего цикла или switch — break;
61   Ветка default
63     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-877642"></a>

## UDMMaterialStageExpressionClamp::UDMMaterialStageExpressionClamp

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEClamp.h, строка 14 · prototype

```
UDMMaterialStageExpressionClamp::UDMMaterialStageExpressionClamp()
```

[Разбор связанной реализации](symbols-0878.md#sym-877640)

<a id="sym-877643"></a>

## UDMMaterialStageExpressionClamp::AddDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEClamp.h, строка 16 · prototype

```
void UDMMaterialStageExpressionClamp::AddDefaultInput(int32 InInputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877641)

<a id="sym-877644"></a>

## UDMMaterialStageExpressionCosine::UDMMaterialStageExpressionCosine

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSECosine.cpp, строка 10 · function

```
UDMMaterialStageExpressionCosine::UDMMaterialStageExpressionCosine()
```

AST · строки 10–20

```
11 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("Cosine", "Cosine"), UMaterialExpressionCosine::StaticClass() )
16 Вызывает SetupInputs(1)
18 Записывает в InputConnectors[0].Name значение LOCTEXT("Angle", "Angle")
19 Записывает в OutputConnectors[0].Name значение LOCTEXT("A/H", "A/H")
```

<a id="sym-877645"></a>

## UDMMaterialStageExpressionCosine::UDMMaterialStageExpressionCosine

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSECosine.h, строка 14 · prototype

```
UDMMaterialStageExpressionCosine::UDMMaterialStageExpressionCosine()
```

[Разбор связанной реализации](symbols-0878.md#sym-877644)

<a id="sym-877646"></a>

## UDMMaterialStageExpressionCrossProduct::UDMMaterialStageExpressionCrossProduct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSECrossProduct.cpp, строка 10 · function

```
UDMMaterialStageExpressionCrossProduct::UDMMaterialStageExpressionCrossProduct()
```

AST · строки 10–19

```
11 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("CrossProduct", "Cross Product"), UMaterialExpressionCrossProduct::StaticClass() )
16 Вызывает SetupInputs(2)
18 Записывает в bAllowSingleFloatMatch значение false
```

<a id="sym-877647"></a>

## UDMMaterialStageExpressionCrossProduct::UDMMaterialStageExpressionCrossProduct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSECrossProduct.h, строка 14 · prototype

```
UDMMaterialStageExpressionCrossProduct::UDMMaterialStageExpressionCrossProduct()
```

[Разбор связанной реализации](symbols-0878.md#sym-877646)

<a id="sym-877648"></a>

## UDMMaterialStageExpressionDeltaTime::UDMMaterialStageExpressionDeltaTime

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEDeltaTime.cpp, строка 10 · function

```
UDMMaterialStageExpressionDeltaTime::UDMMaterialStageExpressionDeltaTime()
```

AST · строки 10–19

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("DeltaTime", "DeltaTime"), UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionDeltaTime")) )
16 Вызывает Menus.Add(EDMExpressionMenu::Time)
18 Вызывает OutputConnectors.Add({0, LOCTEXT("DeltaTimeLabel", "Delta Time"), EDMValueType::VT_Float1})
```

<a id="sym-877649"></a>

## UDMMaterialStageExpressionDeltaTime::UDMMaterialStageExpressionDeltaTime

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEDeltaTime.h, строка 14 · prototype

```
UDMMaterialStageExpressionDeltaTime::UDMMaterialStageExpressionDeltaTime()
```

[Разбор связанной реализации](symbols-0878.md#sym-877648)

<a id="sym-877650"></a>

## UDMMaterialStageExpressionDivide::UDMMaterialStageExpressionDivide

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEDivide.cpp, строка 13 · function

```
UDMMaterialStageExpressionDivide::UDMMaterialStageExpressionDivide()
```

AST · строки 13–20

```
14 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("Divide", "Divide"), UMaterialExpressionDivide::StaticClass() )
19 Вызывает SetupInputs(2)
```

<a id="sym-877651"></a>

## UDMMaterialStageExpressionDivide::AddDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEDivide.cpp, строка 22 · function

```
void UDMMaterialStageExpressionDivide::AddDefaultInput(int32 InInputIndex) const
```

AST · строки 22–49

```
24 Если (InInputIndex != 1)
26   Вызывает UDMMaterialStageExpressionMathBase::AddDefaultInput(InInputIndex)
27   Завершает вызов без значения
30 Объявляет — UDMMaterialStage* Stage = GetStage();
31 Вызывает check(Stage)
33 Вызывает UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( Stage, InInputIndex, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, EDMValueType::VT_Float1, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
41 Объявляет — UDMMaterialStageInputValue* InputValue = Cast<UDMMaterialStageInputValue>(Stage->GetInputs().Last());
42 Вызывает check(InputValue)
44 Объявляет — UDMMaterialValueFloat1* Float1Value = Cast<UDMMaterialValueFloat1>(InputValue->GetValue());
45 Вызывает check(Float1Value)
47 Вызывает Float1Value->SetDefaultValue(2.f)
48 Вызывает Float1Value->ApplyDefaultValue()
```

<a id="sym-877652"></a>

## UDMMaterialStageExpressionDivide::UDMMaterialStageExpressionDivide

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEDivide.h, строка 14 · prototype

```
UDMMaterialStageExpressionDivide::UDMMaterialStageExpressionDivide()
```

[Разбор связанной реализации](symbols-0878.md#sym-877650)

<a id="sym-877653"></a>

## UDMMaterialStageExpressionDivide::AddDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEDivide.h, строка 16 · prototype

```
void UDMMaterialStageExpressionDivide::AddDefaultInput(int32 InInputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877651)

<a id="sym-877654"></a>

## UDMMaterialStageExpressionDotProduct::UDMMaterialStageExpressionDotProduct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEDotProduct.cpp, строка 10 · function

```
UDMMaterialStageExpressionDotProduct::UDMMaterialStageExpressionDotProduct()
```

AST · строки 10–17

```
11 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("DotProduct", "Dot Product"), UMaterialExpressionDotProduct::StaticClass() )
16 Вызывает SetupInputs(2)
```

<a id="sym-877655"></a>

## UDMMaterialStageExpressionDotProduct::UDMMaterialStageExpressionDotProduct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEDotProduct.h, строка 14 · prototype

```
UDMMaterialStageExpressionDotProduct::UDMMaterialStageExpressionDotProduct()
```

[Разбор связанной реализации](symbols-0878.md#sym-877654)

<a id="sym-877656"></a>

## UDMMaterialStageExpressionFloatModulo::UDMMaterialStageExpressionFloatModulo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEFloatModulo.cpp, строка 13 · function

```
UDMMaterialStageExpressionFloatModulo::UDMMaterialStageExpressionFloatModulo()
```

AST · строки 13–22

```
14 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("FloatModulo", "Modulo (Float)"), UMaterialExpressionFmod::StaticClass() )
19 Вызывает SetupInputs(1)
21 Вызывает InputConnectors.Add({1, LOCTEXT("Divisor", "Divisor"), EDMValueType::VT_Float1})
```

<a id="sym-877657"></a>

## UDMMaterialStageExpressionFloatModulo::AddDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEFloatModulo.cpp, строка 24 · function

```
void UDMMaterialStageExpressionFloatModulo::AddDefaultInput(int32 InInputIndex) const
```

AST · строки 24–50

```
26 Вызывает UDMMaterialStageExpressionMathBase::AddDefaultInput(InInputIndex)
28 Объявляет — UDMMaterialStage* Stage = GetStage();
29 Вызывает check(Stage)
31 Выбор ветви — switch (InInputIndex)
33   Ветка 1
35     Объявляет — UDMMaterialStageInputValue* InputValue = Cast<UDMMaterialStageInputValue>(Stage->GetInputs().Last());
36     Вызывает check(InputValue)
38     Объявляет — UDMMaterialValueFloat1* Float1Value = Cast<UDMMaterialValueFloat1>(InputValue->GetValue());
39     Вызывает check(Float1Value)
41     Вызывает Float1Value->SetDefaultValue(1.f)
42     Вызывает Float1Value->ApplyDefaultValue()
43     Выходит из ближайшего цикла или switch — break;
46   Ветка default
48     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-877658"></a>

## UDMMaterialStageExpressionFloatModulo::UDMMaterialStageExpressionFloatModulo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEFloatModulo.h, строка 14 · prototype

```
UDMMaterialStageExpressionFloatModulo::UDMMaterialStageExpressionFloatModulo()
```

[Разбор связанной реализации](symbols-0878.md#sym-877656)

<a id="sym-877659"></a>

## UDMMaterialStageExpressionFloatModulo::AddDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEFloatModulo.h, строка 16 · prototype

```
void UDMMaterialStageExpressionFloatModulo::AddDefaultInput(int32 InInputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877657)

<a id="sym-877660"></a>

## UDMMaterialStageExpressionFloor::UDMMaterialStageExpressionFloor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEFloor.cpp, строка 10 · function

```
UDMMaterialStageExpressionFloor::UDMMaterialStageExpressionFloor()
```

AST · строки 10–17

```
11 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("Floor", "Floor"), UMaterialExpressionFloor::StaticClass() )
16 Вызывает SetupInputs(1)
```

<a id="sym-877661"></a>

## UDMMaterialStageExpressionFloor::UDMMaterialStageExpressionFloor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEFloor.h, строка 14 · prototype

```
UDMMaterialStageExpressionFloor::UDMMaterialStageExpressionFloor()
```

[Разбор связанной реализации](symbols-0878.md#sym-877660)

<a id="sym-877662"></a>

## UDMMaterialStageExpressionInverseLinearInterpolate::UDMMaterialStageExpressionInverseLinearInterpolate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEInverseLinearInterpolate.cpp, строка 10 · function

```
UDMMaterialStageExpressionInverseLinearInterpolate::UDMMaterialStageExpressionInverseLinearInterpolate()
```

AST · строки 10–26

```
11 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("InverseLinearInterpolate", "Inverse Linear Interpolate"), UMaterialExpressionInverseLinearInterpolate::StaticClass() )
16 Вызывает SetupInputs(2)
18 Записывает в bAllowSingleFloatMatch значение false
20 Записывает в InputConnectors[0].Name значение LOCTEXT("Min", "Min")
21 Записывает в InputConnectors[1].Name значение LOCTEXT("Max", "Max")
23 Вызывает InputConnectors.Add({2, LOCTEXT("Value", "Value"), EDMValueType::VT_Float1})
25 Записывает в OutputConnectors[0].Name значение LOCTEXT("Alpha", "Alpha")
```

<a id="sym-877663"></a>

## UDMMaterialStageExpressionInverseLinearInterpolate::UDMMaterialStageExpressionInverseLinearInterpolate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEInverseLinearInterpolate.h, строка 14 · prototype

```
UDMMaterialStageExpressionInverseLinearInterpolate::UDMMaterialStageExpressionInverseLinearInterpolate()
```

[Разбор связанной реализации](symbols-0878.md#sym-877662)

<a id="sym-877664"></a>

## UDMMaterialStageExpressionLightVector::UDMMaterialStageExpressionLightVector

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSELightVector.cpp, строка 10 · function

```
UDMMaterialStageExpressionLightVector::UDMMaterialStageExpressionLightVector()
```

AST · строки 10–19

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("LightVector", "Light Vector"), UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionLightVector")) )
16 Вызывает Menus.Add(EDMExpressionMenu::WorldSpace)
18 Вызывает OutputConnectors.Add({0, LOCTEXT("Vector", "Vector"), EDMValueType::VT_Float3_XYZ})
```

<a id="sym-877665"></a>

## UDMMaterialStageExpressionLightVector::UDMMaterialStageExpressionLightVector

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSELightVector.h, строка 14 · prototype

```
UDMMaterialStageExpressionLightVector::UDMMaterialStageExpressionLightVector()
```

[Разбор связанной реализации](symbols-0878.md#sym-877664)

<a id="sym-877666"></a>

## UDMMaterialStageExpressionLightmapUVs::UDMMaterialStageExpressionLightmapUVs

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSELightmapUVs.cpp, строка 10 · function

```
UDMMaterialStageExpressionLightmapUVs::UDMMaterialStageExpressionLightmapUVs()
```

AST · строки 10–19

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("LightmapUVs", "Lightmap UVs"), UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionLightmapUVs")) )
16 Вызывает Menus.Add(EDMExpressionMenu::Texture)
18 Вызывает OutputConnectors.Add({0, LOCTEXT("UV", "UV"), EDMValueType::VT_Float2})
```

<a id="sym-877667"></a>

## UDMMaterialStageExpressionLightmapUVs::UDMMaterialStageExpressionLightmapUVs

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSELightmapUVs.h, строка 14 · prototype

```
UDMMaterialStageExpressionLightmapUVs::UDMMaterialStageExpressionLightmapUVs()
```

[Разбор связанной реализации](symbols-0878.md#sym-877666)

<a id="sym-877668"></a>

## UDMMaterialStageExpressionLinearInterpolate::UDMMaterialStageExpressionLinearInterpolate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSELinearInterpolate.cpp, строка 13 · function

```
UDMMaterialStageExpressionLinearInterpolate::UDMMaterialStageExpressionLinearInterpolate()
```

AST · строки 13–29

```
14 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("LinearInterpolate", "Linear Interpolate"), UMaterialExpressionLinearInterpolate::StaticClass() )
19 Вызывает SetupInputs(2)
21 Записывает в bAllowSingleFloatMatch значение false
23 Записывает в InputConnectors[0].Name значение LOCTEXT("Min", "Min")
24 Записывает в InputConnectors[1].Name значение LOCTEXT("Max", "Max")
26 Вызывает InputConnectors.Add({2, LOCTEXT("Alpha", "Alpha"), EDMValueType::VT_Float1})
28 Записывает в OutputConnectors[0].Name значение LOCTEXT("Value", "Value")
```

<a id="sym-877669"></a>

## UDMMaterialStageExpressionLinearInterpolate::AddDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSELinearInterpolate.cpp, строка 31 · function

```
void UDMMaterialStageExpressionLinearInterpolate::AddDefaultInput(int32 InInputIndex) const
```

AST · строки 31–55

```
33 Если (InInputIndex != 2)
35   Вызывает UDMMaterialStageExpressionMathBase::AddDefaultInput(InInputIndex)
36   Завершает вызов без значения
39 Объявляет — UDMMaterialStage* Stage = GetStage();
40 Вызывает check(Stage)
42 Вызывает UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue(Stage, InInputIndex, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, EDMValueType::VT_Float1, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL)
46 Объявляет — UDMMaterialStageInputValue* InputValue = Cast<UDMMaterialStageInputValue>(Stage->GetInputs().Last());
47 Вызывает check(InputValue)
49 Объявляет — UDMMaterialValueFloat1* Float1Value = Cast<UDMMaterialValueFloat1>(InputValue->GetValue());
50 Вызывает check(Float1Value)
52 Вызывает Float1Value->SetDefaultValue(0.5f)
53 Вызывает Float1Value->ApplyDefaultValue()
54 Вызывает Float1Value->SetValueRange(FFloatInterval(0, 1))
```

<a id="sym-877670"></a>

## UDMMaterialStageExpressionLinearInterpolate::UDMMaterialStageExpressionLinearInterpolate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSELinearInterpolate.h, строка 14 · prototype

```
UDMMaterialStageExpressionLinearInterpolate::UDMMaterialStageExpressionLinearInterpolate()
```

[Разбор связанной реализации](symbols-0878.md#sym-877668)

<a id="sym-877671"></a>

## UDMMaterialStageExpressionLinearInterpolate::AddDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSELinearInterpolate.h, строка 16 · prototype

```
void UDMMaterialStageExpressionLinearInterpolate::AddDefaultInput(int32 InInputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877669)

<a id="sym-877672"></a>

## UDMMaterialStageExpressionLogarithm10::UDMMaterialStageExpressionLogarithm10

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSELogarithm10.cpp, строка 10 · function

```
UDMMaterialStageExpressionLogarithm10::UDMMaterialStageExpressionLogarithm10()
```

AST · строки 10–17

```
11 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("Logarithm10", "Log (Base 10)"), UMaterialExpressionLogarithm10::StaticClass() )
16 Вызывает SetupInputs(1)
```

<a id="sym-877673"></a>

## UDMMaterialStageExpressionLogarithm10::UDMMaterialStageExpressionLogarithm10

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSELogarithm10.h, строка 14 · prototype

```
UDMMaterialStageExpressionLogarithm10::UDMMaterialStageExpressionLogarithm10()
```

[Разбор связанной реализации](symbols-0878.md#sym-877672)

<a id="sym-877674"></a>

## UDMMaterialStageExpressionLogarithm2::UDMMaterialStageExpressionLogarithm2

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSELogarithm2.cpp, строка 10 · function

```
UDMMaterialStageExpressionLogarithm2::UDMMaterialStageExpressionLogarithm2()
```

AST · строки 10–17

```
11 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("Logarithm2", "Log (Base 2)"), UMaterialExpressionLogarithm2::StaticClass() )
16 Вызывает SetupInputs(1)
```

<a id="sym-877675"></a>

## UDMMaterialStageExpressionLogarithm2::UDMMaterialStageExpressionLogarithm2

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSELogarithm2.h, строка 14 · prototype

```
UDMMaterialStageExpressionLogarithm2::UDMMaterialStageExpressionLogarithm2()
```

[Разбор связанной реализации](symbols-0878.md#sym-877674)

<a id="sym-877676"></a>

## UDMMaterialStageExpressionMathBase::UDMMaterialStageExpressionMathBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEMathBase.cpp, строка 20 · function

```
UDMMaterialStageExpressionMathBase::UDMMaterialStageExpressionMathBase()
```

AST · строки 20–26

```
21 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("MathBase", "Math Base"), UMaterialExpression::StaticClass() )
25 Пустое тело функции.
```

<a id="sym-877677"></a>

## UDMMaterialStageExpressionMathBase::UDMMaterialStageExpressionMathBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEMathBase.cpp, строка 28 · function

```
UDMMaterialStageExpressionMathBase::UDMMaterialStageExpressionMathBase(const FText & InName,TSubclassOf<UMaterialExpression> InClass)
```

AST · строки 28–39

```
29 Инициализирует — : UDMMaterialStageExpression(InName, InClass) , bSingleChannelOnly(false) , VariadicInputCount(255) , bAllowSingleFloatMatch(true)
34 Записывает в bInputRequired значение true
36 Вызывает Menus.Add(EDMExpressionMenu::Math)
38 Вызывает OutputConnectors.Add({0, LOCTEXT("Output", "Output"), EDMValueType::VT_Float_Any})
```

<a id="sym-877678"></a>

## UDMMaterialStageExpressionMathBase::CanInputAcceptType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEMathBase.cpp, строка 41 · function

```
bool UDMMaterialStageExpressionMathBase::CanInputAcceptType(int32 InInputIndex,EDMValueType InValueType) const
```

AST · строки 41–207

```
43 Вызывает check(InputConnectors.IsValidIndex(InInputIndex))
45 Если (!UDMValueDefinitionLibrary::GetValueDefinition(InValueType).IsFloatType())
47   Возвращает false
50 Если (InInputIndex == 0)
52   Возвращает true
55 Если (InInputIndex < VariadicInputCount)
57   Объявляет — UDMMaterialStage* Stage = GetStage();
58   Вызывает check(Stage)
60   Объявляет — TArray<FDMMaterialStageConnection>& InputConnections = Stage->GetInputConnectionMap();
63   Объявляет — EDMValueType InputType = EDMValueType::VT_None;
65   Перебор — for (const FDMMaterialStageConnectorChannel& Channel : InputConnections[0].Channels)
67     Выбор ветви — switch (Channel.SourceIndex)
69       Ветка FDMMaterialStageConnectorChannel::NO_SOURCE
70         Переходит к следующей итерации — continue;
72       Ветка FDMMaterialStageConnectorChannel::PREVIOUS_STAGE
74         Объявляет — UDMMaterialLayerObject* Layer = Stage->GetLayer();
75         Вызывает check(Layer)
77         Если (UDMMaterialLayerObject* PreviousLayer = Layer->GetPreviousLayer(Channel.MaterialProperty, EDMMaterialLayerStage::Base))
79           Объявляет — UDMMaterialStage* PreviousStage = PreviousLayer->GetLastEnabledStage(EDMMaterialLayerStage::All);
80           Вызывает check(PreviousStage)
82           Если (UDMMaterialStageSource* PreviousStageSource = PreviousStage->GetSource())
84             Объявляет — const TArray<FDMMaterialStageConnector>& PreviousStageOutputs = PreviousStageSource->GetOutputConnectors();
86             Если (Channel.OutputChannel == FDMMaterialStageConnectorChannel::WHOLE_CHANNEL)
88               Если (PreviousStageOutputs.IsValidIndex(Channel.OutputIndex))
90                 Записывает в InputType значение PreviousStageOutputs[Channel.OutputIndex].Type
93               Переходит к метке — goto FoundInputType;
95             Иначе
97               Выбор ветви — switch (InputType)
99                 Ветка EDMValueType::VT_None
100                   Записывает в InputType значение EDMValueType::VT_Float1
101                   Выходит из ближайшего цикла или switch — break;
103                 Ветка EDMValueType::VT_Float1
104                   Записывает в InputType значение EDMValueType::VT_Float2
105                   Выходит из ближайшего цикла или switch — break;
107                 Ветка EDMValueType::VT_Float2
108                   Записывает в InputType значение EDMValueType::VT_Float3_XYZ
109                   Выходит из ближайшего цикла или switch — break;
111                 Ветка EDMValueType::VT_Float3_RGB
112                 Ветка EDMValueType::VT_Float3_RPY
113                 Ветка EDMValueType::VT_Float3_XYZ
114                   Записывает в InputType значение EDMValueType::VT_Float4_RGBA
115                   Выходит из ближайшего цикла или switch — break;
118                 Ветка default
119                 Ветка EDMValueType::VT_Float4_RGBA
120                   Возвращает false
126         Выходит из ближайшего цикла или switch — break;
130       Ветка default
132         Объявляет — const int32 StageInputIdx = Channel.SourceIndex - FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT;
133         Объявляет — const TArray<UDMMaterialStageInput*>& StageInputs = Stage->GetInputs();
135         Если (StageInputs.IsValidIndex(StageInputIdx))
137           Объявляет — const TArray<FDMMaterialStageConnector>& StageInputOutputs = StageInputs[StageInputIdx]->GetOutputConnectors();
139           Если (StageInputOutputs.IsValidIndex(Channel.OutputIndex))
141             Если (Channel.OutputChannel == FDMMaterialStageConnectorChannel::WHOLE_CHANNEL)
143               Записывает в InputType значение StageInputOutputs[Channel.OutputIndex].Type
144               Переходит к метке — goto FoundInputType;
146             Иначе
148               Выбор ветви — switch (InputType)
150                 Ветка EDMValueType::VT_None
151                   Записывает в InputType значение EDMValueType::VT_Float1
152                   Выходит из ближайшего цикла или switch — break;
154                 Ветка EDMValueType::VT_Float1
155                   Записывает в InputType значение EDMValueType::VT_Float2
156                   Выходит из ближайшего цикла или switch — break;
158                 Ветка EDMValueType::VT_Float2
159                   Записывает в InputType значение EDMValueType::VT_Float3_XYZ
160                   Выходит из ближайшего цикла или switch — break;
162                 Ветка EDMValueType::VT_Float3_RGB
163                 Ветка EDMValueType::VT_Float3_RPY
164                 Ветка EDMValueType::VT_Float3_XYZ
165                   Записывает в InputType значение EDMValueType::VT_Float4_RGBA
166                   Выходит из ближайшего цикла или switch — break;
169                 Ветка default
170                 Ветка EDMValueType::VT_Float4_RGBA
171                   Возвращает false
177         Выходит из ближайшего цикла или switch — break;
182   Операция — FoundInputType: // We don't have a primary type set, so return false. if (InputType == EDMValueType::VT_None || InputType == EDMValueType::VT_Float_Any) { return false; }
190   Если (bAllowSingleFloatMatch)
192     Если (InputType == EDMValueType::VT_Float1 || InValueType == EDMValueType::VT_Float1)
194       Возвращает true
198   Если (UDMValueDefinitionLibrary::GetValueDefinition(InputType).IsFloat3Type() && UDMValueDefinitionLibrary::GetValueDefinition(InValueType).IsFloat3Type())
200     Возвращает true
203   Возвращает (InputType == InValueType)
206 Возвращает true
```

<a id="sym-877679"></a>

## UDMMaterialStageExpressionMathBase::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEMathBase.cpp, строка 209 · function

```
void UDMMaterialStageExpressionMathBase::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

AST · строки 209–287

```
211 Если (!FDMUpdateGuard::CanUpdate())
213   Завершает вызов без значения
216 Если (HasComponentBeenRemoved())
218   Завершает вызов без значения
221 Если (EnumHasAnyFlags(InUpdateType, EDMUpdateType::Structure))
223   Вызывает check(InputConnectors.IsEmpty() == false)
224   Вызывает check(OutputConnectors.Num() == 1)
226   Объявляет — UDMMaterialStage* Stage = GetStage();
227   Вызывает check(Stage)
229   Цикл — for (int32 InputIdx = 0; InputIdx < InputConnectors.Num() && InputIdx < VariadicInputCount; ++InputIdx)
231     Записывает в InputConnectors[InputIdx].Type значение EDMValueType::VT_Float_Any
234   Записывает в OutputConnectors[0].Type значение EDMValueType::VT_Float_Any
236   Объявляет — TArray<FDMMaterialStageConnection>& InputConnections = Stage->GetInputConnectionMap();
237   Объявляет — int32 MaxFloatCount = 0;
240   Цикл — for (int32 InputIdx = 0; InputIdx < InputConnections.Num() && InputIdx < VariadicInputCount; ++InputIdx)
243     Если (!InputConnectors.IsValidIndex(InputIdx))
245       Вызывает InputConnections.SetNum(InputIdx)
246       Выходит из ближайшего цикла или switch — break;
250     Если (InputConnections[InputIdx].Channels.IsEmpty())
252       Переходит к следующей итерации — continue;
255     Объявляет — int FloatCount = 0;
256     Объявляет — EDMValueType ConnectorType = EDMValueType::VT_None;
258     Перебор — for (const FDMMaterialStageConnectorChannel& Channel : InputConnections[InputIdx].Channels)
260       Объявляет — EDMValueType ChannelConnectorType = Stage->GetSourceType(Channel);
264       Объявляет — int32 ChannelFloatCount = UDMValueDefinitionLibrary::GetValueDefinition(ChannelConnectorType).GetFloatCount();
265       Вызывает check(ChannelFloatCount > 0)
267       Обновляет FloatCount операцией += с ChannelFloatCount
270     Если (FloatCount > 0)
272       Записывает в ConnectorType значение UDMValueDefinitionLibrary::GetTypeForFloatCount(FloatCount).GetType()
275     Записывает в InputConnectors[InputIdx].Type значение ConnectorType
277     Записывает в MaxFloatCount значение FMath::Max(MaxFloatCount, FloatCount)
280   Если (MaxFloatCount > 0)
282     Записывает в OutputConnectors[0].Type значение UDMValueDefinitionLibrary::GetTypeForFloatCount(MaxFloatCount).GetType()
286 Вызывает Super::Update(InSource, InUpdateType)
```

<a id="sym-877680"></a>

## UDMMaterialStageExpressionMathBase::AddDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEMathBase.cpp, строка 289 · function

```
void UDMMaterialStageExpressionMathBase::AddDefaultInput(int32 InInputIndex) const
```

AST · строки 289–297

```
291 Если (InInputIndex < VariadicInputCount)
293   Завершает вызов без значения
296 Вызывает Super::AddDefaultInput(InInputIndex)
```

<a id="sym-877681"></a>

## UDMMaterialStageExpressionMathBase::GenerateStagePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEMathBase.cpp, строка 299 · function

```
bool UDMMaterialStageExpressionMathBase::GenerateStagePreviewMaterial(UDMMaterialStage * InStage,UMaterial * InPreviewMaterial,UMaterialExpression * & OutMaterialExpression,int32 & OutputIndex)
```

AST · строки 299–304

```
302 Вызывает GeneratePreviewMaterial(InPreviewMaterial)
303 Возвращает true
```

<a id="sym-877682"></a>

## UDMMaterialStageExpressionMathBase::SetupInputs

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEMathBase.cpp, строка 306 · function

```
void UDMMaterialStageExpressionMathBase::SetupInputs(int32 InCount)
```

AST · строки 306–336

```
308 Вызывает check(InCount <= 15)
310 Записывает в VariadicInputCount значение InCount
312 Объявляет — static const TArray<FText> ConnectorNames = { LOCTEXT("A", "A"), LOCTEXT("B", "B"), LOCTEXT("C", "C"), LOCTEXT("D", "D"), LOCTEXT("E", "E"), LOCTEXT("F", "F"), LOCTEXT("G", "G"), LOCTEXT("H", "H"), LOCTEXT("I", "I"), LOCTEXT("J", "J"), LOCTEXT("K", "K"), LOCTEXT("L", "L"), LOCTEXT("M", "M"), LOCTEXT("N", "N"), LOCTEXT("O", "O") };
330 Вызывает InputConnectors.Empty()
332 Цикл — for (int32 Index = 0; Index < InCount; ++Index)
334   Вызывает InputConnectors.Add({Index, ConnectorNames[Index], EDMValueType::VT_Float_Any})
```

<a id="sym-877683"></a>

## UDMMaterialStageExpressionMathBase::GeneratePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEMathBase.cpp, строка 338 · function

```
void UDMMaterialStageExpressionMathBase::GeneratePreviewMaterial(UMaterial * InPreviewMaterial)
```

AST · строки 338–412

```
340 Объявляет — UDMMaterialStage* Stage = GetStage();
341 Вызывает check(Stage)
343 Объявляет — UDMMaterialLayerObject* Layer = Stage->GetLayer();
344 Вызывает check(Layer)
346 Объявляет — UDMMaterialSlot* Slot = Layer->GetSlot();
347 Вызывает check(Slot)
349 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = Slot->GetMaterialModelEditorOnlyData();
350 Вызывает check(ModelEditorOnlyData)
352 Объявляет — const TArray<FDMMaterialStageConnection>& InputConnectionMap = Stage->GetInputConnectionMap();
353 Объявляет — const TArray<UDMMaterialStageInput*>& StageInputs = Stage->GetInputs();
354 Объявляет — TArray<UE::DynamicMaterialEditor::Private::FDMInputInputs> Inputs;
355 Объявляет — bool bHasStageInput = false;
357 Цикл — for (int32 InputIdx = 0; InputIdx < InputConnectors.Num(); ++InputIdx)
359   Объявляет — TArray<UDMMaterialStageInput*> ChannelInputs;
361   Если (!InputConnectionMap.IsValidIndex(InputIdx))
363     Переходит к следующей итерации — continue;
366   Вызывает ChannelInputs.SetNum(InputConnectionMap[InputIdx].Channels.Num())
367   Объявляет — bool bNonStageInput = false;
369   Цикл — for (int32 ChannelIdx = 0; ChannelIdx < InputConnectionMap[InputIdx].Channels.Num(); ++ChannelIdx)
371     Если (InputConnectionMap[InputIdx].Channels[ChannelIdx].SourceIndex == FDMMaterialStageConnectorChannel::PREVIOUS_STAGE)
373       Записывает в bHasStageInput значение true
374       Записывает в ChannelInputs[ChannelIdx] значение nullptr
375       Переходит к следующей итерации — continue;
378     Если (InputConnectionMap[InputIdx].Channels[ChannelIdx].SourceIndex >= FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT)
380       Объявляет — int32 StageInputIdx = InputConnectionMap[InputIdx].Channels[ChannelIdx].SourceIndex - FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT;
381       Записывает в ChannelInputs[ChannelIdx] значение StageInputs[StageInputIdx]
382       Записывает в bNonStageInput значение true
383       Переходит к следующей итерации — continue;
387   Если (ChannelInputs.IsEmpty())
389     Переходит к следующей итерации — continue;
392   Если (bNonStageInput)
394     Вызывает Inputs.Add({InputIdx, ChannelInputs})
398 Объявляет — TSharedRef<FDMMaterialBuildState> BuildState = ModelEditorOnlyData->CreateBuildState(InPreviewMaterial);
399 Вызывает BuildState->SetPreviewObject(this)
401 Если (!bHasStageInput || Inputs.IsEmpty())
403   Вызывает Stage->GenerateExpressions(BuildState)
404   Объявляет — UMaterialExpression* StageExpression = BuildState->GetLastStageExpression(Stage);
406   Вызывает BuildState->GetBuildUtils().UpdatePreviewMaterial(StageExpression, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 32)
408 Иначе
410   Вызывает UE::DynamicMaterialEditor::Private::BuildExpressionInputs(BuildState, InputConnectionMap, Inputs)
```

<a id="sym-877684"></a>

## UDMMaterialStageExpressionMax::UDMMaterialStageExpressionMax

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEMax.cpp, строка 10 · function

```
UDMMaterialStageExpressionMax::UDMMaterialStageExpressionMax()
```

AST · строки 10–19

```
11 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("Max", "Max"), UMaterialExpressionMax::StaticClass() )
16 Вызывает SetupInputs(2)
18 Записывает в bAllowSingleFloatMatch значение false
```

<a id="sym-877685"></a>

## UDMMaterialStageExpressionMax::UDMMaterialStageExpressionMax

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEMax.h, строка 14 · prototype

```
UDMMaterialStageExpressionMax::UDMMaterialStageExpressionMax()
```

[Разбор связанной реализации](symbols-0878.md#sym-877684)

<a id="sym-877686"></a>

## UDMMaterialStageExpressionMin::UDMMaterialStageExpressionMin

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEMin.cpp, строка 10 · function

```
UDMMaterialStageExpressionMin::UDMMaterialStageExpressionMin()
```

AST · строки 10–19

```
11 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("Min", "Min"), UMaterialExpressionMin::StaticClass() )
16 Вызывает SetupInputs(2)
18 Записывает в bAllowSingleFloatMatch значение false
```

<a id="sym-877687"></a>

## UDMMaterialStageExpressionMin::UDMMaterialStageExpressionMin

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEMin.h, строка 14 · prototype

```
UDMMaterialStageExpressionMin::UDMMaterialStageExpressionMin()
```

[Разбор связанной реализации](symbols-0878.md#sym-877686)

<a id="sym-877688"></a>

## UDMMaterialStageExpressionMultiply::UDMMaterialStageExpressionMultiply

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEMultiply.cpp, строка 10 · function

```
UDMMaterialStageExpressionMultiply::UDMMaterialStageExpressionMultiply()
```

AST · строки 10–17

```
11 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("Multiply", "Multiply"), UMaterialExpressionMultiply::StaticClass() )
16 Вызывает SetupInputs(2)
```

<a id="sym-877689"></a>

## UDMMaterialStageExpressionMultiply::UDMMaterialStageExpressionMultiply

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEMultiply.h, строка 14 · prototype

```
UDMMaterialStageExpressionMultiply::UDMMaterialStageExpressionMultiply()
```

[Разбор связанной реализации](symbols-0878.md#sym-877688)

<a id="sym-877690"></a>

## UDMMaterialStageExpressionObjectBounds::UDMMaterialStageExpressionObjectBounds

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEObjectBounds.cpp, строка 10 · function

```
UDMMaterialStageExpressionObjectBounds::UDMMaterialStageExpressionObjectBounds()
```

AST · строки 10–21

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("ObjectLocalBounds", "Object Local Bounds"), UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionObjectBounds")) )
16 Вызывает Menus.Add(EDMExpressionMenu::Object)
18 Вызывает OutputConnectors.Add({0, LOCTEXT("Min", "Min"), EDMValueType::VT_Float3_XYZ})
19 Вызывает OutputConnectors.Add({1, LOCTEXT("Max", "Max"), EDMValueType::VT_Float3_XYZ})
20 Вызывает OutputConnectors.Add({1, LOCTEXT("Size", "Size"), EDMValueType::VT_Float3_XYZ})
```

<a id="sym-877691"></a>

## UDMMaterialStageExpressionObjectBounds::UDMMaterialStageExpressionObjectBounds

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEObjectBounds.h, строка 14 · prototype

```
UDMMaterialStageExpressionObjectBounds::UDMMaterialStageExpressionObjectBounds()
```

[Разбор связанной реализации](symbols-0878.md#sym-877690)

<a id="sym-877692"></a>

## UDMMaterialStageExpressionObjectOrientation::UDMMaterialStageExpressionObjectOrientation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEObjectOrientation.cpp, строка 10 · function

```
UDMMaterialStageExpressionObjectOrientation::UDMMaterialStageExpressionObjectOrientation()
```

AST · строки 10–19

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("ObjectOrientation", "Object Orientation"), UMaterialExpressionObjectOrientation::StaticClass() )
16 Вызывает Menus.Add(EDMExpressionMenu::Object)
18 Вызывает OutputConnectors.Add({0, LOCTEXT("Orientation", "Orientation"), EDMValueType::VT_Float3_RPY})
```

<a id="sym-877693"></a>

## UDMMaterialStageExpressionObjectOrientation::UDMMaterialStageExpressionObjectOrientation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEObjectOrientation.h, строка 14 · prototype

```
UDMMaterialStageExpressionObjectOrientation::UDMMaterialStageExpressionObjectOrientation()
```

[Разбор связанной реализации](symbols-0878.md#sym-877692)

<a id="sym-877694"></a>

## UDMMaterialStageExpressionObjectPositionWS::UDMMaterialStageExpressionObjectPositionWS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEObjectPositionWS.cpp, строка 10 · function

```
UDMMaterialStageExpressionObjectPositionWS::UDMMaterialStageExpressionObjectPositionWS()
```

AST · строки 10–20

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("ObjectPositionWS", "Object Position (WS)"), UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionObjectPositionWS")) )
16 Вызывает Menus.Add(EDMExpressionMenu::Object)
17 Вызывает Menus.Add(EDMExpressionMenu::WorldSpace)
19 Вызывает OutputConnectors.Add({0, LOCTEXT("Position", "Position"), EDMValueType::VT_Float3_XYZ})
```

<a id="sym-877695"></a>

## UDMMaterialStageExpressionObjectPositionWS::UDMMaterialStageExpressionObjectPositionWS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEObjectPositionWS.h, строка 14 · prototype

```
UDMMaterialStageExpressionObjectPositionWS::UDMMaterialStageExpressionObjectPositionWS()
```

[Разбор связанной реализации](symbols-0878.md#sym-877694)

<a id="sym-877696"></a>

## UDMMaterialStageExpressionObjectRadius::UDMMaterialStageExpressionObjectRadius

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEObjectRadius.cpp, строка 10 · function

```
UDMMaterialStageExpressionObjectRadius::UDMMaterialStageExpressionObjectRadius()
```

AST · строки 10–19

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("ObjectRadius", "Object Radius"), UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionObjectRadius")) )
16 Вызывает Menus.Add(EDMExpressionMenu::Object)
18 Вызывает OutputConnectors.Add({0, LOCTEXT("Radius", "Radius"), EDMValueType::VT_Float1})
```

<a id="sym-877697"></a>

## UDMMaterialStageExpressionObjectRadius::UDMMaterialStageExpressionObjectRadius

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEObjectRadius.h, строка 14 · prototype

```
UDMMaterialStageExpressionObjectRadius::UDMMaterialStageExpressionObjectRadius()
```

[Разбор связанной реализации](symbols-0878.md#sym-877696)

<a id="sym-877698"></a>

## UDMMaterialStageExpressionOneMinus::UDMMaterialStageExpressionOneMinus

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEOneMinus.cpp, строка 10 · function

```
UDMMaterialStageExpressionOneMinus::UDMMaterialStageExpressionOneMinus()
```

AST · строки 10–17

```
11 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("OneMinus", "One Minus"), UMaterialExpressionOneMinus::StaticClass() )
16 Вызывает SetupInputs(1)
```

<a id="sym-877699"></a>

## UDMMaterialStageExpressionOneMinus::UDMMaterialStageExpressionOneMinus

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEOneMinus.h, строка 14 · prototype

```
UDMMaterialStageExpressionOneMinus::UDMMaterialStageExpressionOneMinus()
```

[Разбор связанной реализации](symbols-0878.md#sym-877698)

<a id="sym-877700"></a>

## UDMMaterialStageExpressionPanner::UDMMaterialStageExpressionPanner

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEPanner.cpp, строка 10 · function

```
UDMMaterialStageExpressionPanner::UDMMaterialStageExpressionPanner()
```

AST · строки 10–26

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("UV Panner", "UV Panner"), UMaterialExpressionPanner::StaticClass() )
16 Записывает в bInputRequired значение true
18 Вызывает InputConnectors.Add({0, LOCTEXT("UV Index", "UV Index"), EDMValueType::VT_Float1})
19 Вызывает InputConnectors.Add({1, LOCTEXT("Time", "Time"), EDMValueType::VT_Float1})
20 Вызывает InputConnectors.Add({2, LOCTEXT("Speed", "Speed"), EDMValueType::VT_Float2})
22 Вызывает Menus.Add(EDMExpressionMenu::Texture)
23 Вызывает Menus.Add(EDMExpressionMenu::Time)
25 Вызывает OutputConnectors.Add({0, LOCTEXT("UV", "UV"), EDMValueType::VT_Float2})
```

<a id="sym-877701"></a>

## UDMMaterialStageExpressionPanner::AddDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEPanner.cpp, строка 28 · function

```
void UDMMaterialStageExpressionPanner::AddDefaultInput(int32 InInputIndex) const
```

AST · строки 28–31

```
30 Завершает вызов без значения
```

<a id="sym-877702"></a>

## UDMMaterialStageExpressionPanner::UDMMaterialStageExpressionPanner

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEPanner.h, строка 14 · prototype

```
UDMMaterialStageExpressionPanner::UDMMaterialStageExpressionPanner()
```

[Разбор связанной реализации](symbols-0878.md#sym-877700)

<a id="sym-877703"></a>

## UDMMaterialStageExpressionPanner::AddDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEPanner.h, строка 17 · prototype

```
void UDMMaterialStageExpressionPanner::AddDefaultInput(int32 InInputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877701)

Комментарий исходника

```
~ Begin UDMMaterialStageThroughput
```

<a id="sym-877704"></a>

## UDMMaterialStageExpressionParticleColor::UDMMaterialStageExpressionParticleColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEParticleColor.cpp, строка 10 · function

```
UDMMaterialStageExpressionParticleColor::UDMMaterialStageExpressionParticleColor()
```

AST · строки 10–19

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("ParticleColor", "Particle Color"), UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionParticleColor")) )
16 Вызывает Menus.Add(EDMExpressionMenu::Particle)
18 Вызывает OutputConnectors.Add({0, LOCTEXT("Color", "Color"), EDMValueType::VT_Float4_RGBA})
```

<a id="sym-877705"></a>

## UDMMaterialStageExpressionParticleColor::UDMMaterialStageExpressionParticleColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEParticleColor.h, строка 14 · prototype

```
UDMMaterialStageExpressionParticleColor::UDMMaterialStageExpressionParticleColor()
```

[Разбор связанной реализации](symbols-0878.md#sym-877704)

<a id="sym-877706"></a>

## UDMMaterialStageExpressionParticleDirection::UDMMaterialStageExpressionParticleDirection

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEParticleDirection.cpp, строка 10 · function

```
UDMMaterialStageExpressionParticleDirection::UDMMaterialStageExpressionParticleDirection()
```

AST · строки 10–20

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("ParticleDirection", "Particle Direction"), UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionParticleDirection")) )
16 Вызывает Menus.Add(EDMExpressionMenu::Particle)
17 Вызывает Menus.Add(EDMExpressionMenu::WorldSpace)
19 Вызывает OutputConnectors.Add({0, LOCTEXT("Direction", "Direction"), EDMValueType::VT_Float3_XYZ})
```

<a id="sym-877707"></a>

## UDMMaterialStageExpressionParticleDirection::UDMMaterialStageExpressionParticleDirection

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEParticleDirection.h, строка 14 · prototype

```
UDMMaterialStageExpressionParticleDirection::UDMMaterialStageExpressionParticleDirection()
```

[Разбор связанной реализации](symbols-0878.md#sym-877706)

<a id="sym-877708"></a>

## UDMMaterialStageExpressionParticleMacroUV::UDMMaterialStageExpressionParticleMacroUV

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEParticleMacroUV.cpp, строка 10 · function

```
UDMMaterialStageExpressionParticleMacroUV::UDMMaterialStageExpressionParticleMacroUV()
```

AST · строки 10–20

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("ParticleMacroUV", "Particle Macro UV"), UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionParticleMacroUV")) )
16 Вызывает Menus.Add(EDMExpressionMenu::Particle)
17 Вызывает Menus.Add(EDMExpressionMenu::Texture)
19 Вызывает OutputConnectors.Add({0, LOCTEXT("Macro UV", "Macro UV"), EDMValueType::VT_Float2})
```

<a id="sym-877709"></a>

## UDMMaterialStageExpressionParticleMacroUV::UDMMaterialStageExpressionParticleMacroUV

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEParticleMacroUV.h, строка 14 · prototype

```
UDMMaterialStageExpressionParticleMacroUV::UDMMaterialStageExpressionParticleMacroUV()
```

[Разбор связанной реализации](symbols-0878.md#sym-877708)

<a id="sym-877710"></a>

## UDMMaterialStageExpressionParticleMotionBlurFade::UDMMaterialStageExpressionParticleMotionBlurFade

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEParticleMotionBlurFade.cpp, строка 10 · function

```
UDMMaterialStageExpressionParticleMotionBlurFade::UDMMaterialStageExpressionParticleMotionBlurFade()
```

AST · строки 10–19

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("ParticleMotionBlurFade", "Particle Motion Blur Fade"), UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionParticleMotionBlurFade")) )
16 Вызывает Menus.Add(EDMExpressionMenu::Particle)
18 Вызывает OutputConnectors.Add({0, LOCTEXT("Motion Blur Fade", "Motion Blur Fade"), EDMValueType::VT_Float1})
```

<a id="sym-877711"></a>

## UDMMaterialStageExpressionParticleMotionBlurFade::UDMMaterialStageExpressionParticleMotionBlurFade

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEParticleMotionBlurFade.h, строка 14 · prototype

```
UDMMaterialStageExpressionParticleMotionBlurFade::UDMMaterialStageExpressionParticleMotionBlurFade()
```

[Разбор связанной реализации](symbols-0878.md#sym-877710)

<a id="sym-877712"></a>

## UDMMaterialStageExpressionParticlePositionWS::UDMMaterialStageExpressionParticlePositionWS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEParticlePositionWS.cpp, строка 10 · function

```
UDMMaterialStageExpressionParticlePositionWS::UDMMaterialStageExpressionParticlePositionWS()
```

AST · строки 10–20

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("ParticlePositionWS", "Particle Position (WS)"), UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionParticlePositionWS")) )
16 Вызывает Menus.Add(EDMExpressionMenu::Particle)
17 Вызывает Menus.Add(EDMExpressionMenu::WorldSpace)
19 Вызывает OutputConnectors.Add({0, LOCTEXT("Position", "Position"), EDMValueType::VT_Float3_XYZ})
```

<a id="sym-877713"></a>

## UDMMaterialStageExpressionParticlePositionWS::UDMMaterialStageExpressionParticlePositionWS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEParticlePositionWS.h, строка 14 · prototype

```
UDMMaterialStageExpressionParticlePositionWS::UDMMaterialStageExpressionParticlePositionWS()
```

[Разбор связанной реализации](symbols-0878.md#sym-877712)

<a id="sym-877714"></a>

## UDMMaterialStageExpressionParticleRadius::UDMMaterialStageExpressionParticleRadius

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEParticleRadius.cpp, строка 10 · function

```
UDMMaterialStageExpressionParticleRadius::UDMMaterialStageExpressionParticleRadius()
```

AST · строки 10–20

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("ParticleRadius", "Particle Radius"), UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionParticleRadius")) )
16 Вызывает Menus.Add(EDMExpressionMenu::Geometry)
17 Вызывает Menus.Add(EDMExpressionMenu::Particle)
19 Вызывает OutputConnectors.Add({0, LOCTEXT("Radius", "Radius"), EDMValueType::VT_Float1})
```

<a id="sym-877715"></a>

## UDMMaterialStageExpressionParticleRadius::UDMMaterialStageExpressionParticleRadius

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEParticleRadius.h, строка 14 · prototype

```
UDMMaterialStageExpressionParticleRadius::UDMMaterialStageExpressionParticleRadius()
```

[Разбор связанной реализации](symbols-0878.md#sym-877714)

<a id="sym-877716"></a>

## UDMMaterialStageExpressionParticleRandom::UDMMaterialStageExpressionParticleRandom

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEParticleRandom.cpp, строка 10 · function

```
UDMMaterialStageExpressionParticleRandom::UDMMaterialStageExpressionParticleRandom()
```

AST · строки 10–19

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("ParticleRandomFloat", "Particle Random Float"), UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionParticleRandom")) )
16 Вызывает Menus.Add(EDMExpressionMenu::Particle)
18 Вызывает OutputConnectors.Add({0, LOCTEXT("Random Float", "Random Float"), EDMValueType::VT_Float1})
```

<a id="sym-877717"></a>

## UDMMaterialStageExpressionParticleRandom::UDMMaterialStageExpressionParticleRandom

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEParticleRandom.h, строка 14 · prototype

```
UDMMaterialStageExpressionParticleRandom::UDMMaterialStageExpressionParticleRandom()
```

[Разбор связанной реализации](symbols-0878.md#sym-877716)

<a id="sym-877718"></a>

## UDMMaterialStageExpressionParticleRelativeTime::UDMMaterialStageExpressionParticleRelativeTime

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEParticleRelativeTime.cpp, строка 10 · function

```
UDMMaterialStageExpressionParticleRelativeTime::UDMMaterialStageExpressionParticleRelativeTime()
```

AST · строки 10–20

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("ParticleRelativeTime", "Particle Relative Time"), UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionParticleRelativeTime")) )
16 Вызывает Menus.Add(EDMExpressionMenu::Particle)
17 Вызывает Menus.Add(EDMExpressionMenu::Time)
19 Вызывает OutputConnectors.Add({0, LOCTEXT("RelativeTime", "Relative Time"), EDMValueType::VT_Float1})
```

<a id="sym-877719"></a>

## UDMMaterialStageExpressionParticleRelativeTime::UDMMaterialStageExpressionParticleRelativeTime

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEParticleRelativeTime.h, строка 14 · prototype

```
UDMMaterialStageExpressionParticleRelativeTime::UDMMaterialStageExpressionParticleRelativeTime()
```

[Разбор связанной реализации](symbols-0878.md#sym-877718)

<a id="sym-877720"></a>

## UDMMaterialStageExpressionParticleSize::UDMMaterialStageExpressionParticleSize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEParticleSize.cpp, строка 10 · function

```
UDMMaterialStageExpressionParticleSize::UDMMaterialStageExpressionParticleSize()
```

AST · строки 10–20

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("ParticleSize", "Particle Size"), UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionParticleSize")) )
16 Вызывает Menus.Add(EDMExpressionMenu::Geometry)
17 Вызывает Menus.Add(EDMExpressionMenu::Particle)
19 Вызывает OutputConnectors.Add({0, LOCTEXT("Size", "Size"), EDMValueType::VT_Float3_XYZ})
```

<a id="sym-877721"></a>

## UDMMaterialStageExpressionParticleSize::UDMMaterialStageExpressionParticleSize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEParticleSize.h, строка 14 · prototype

```
UDMMaterialStageExpressionParticleSize::UDMMaterialStageExpressionParticleSize()
```

[Разбор связанной реализации](symbols-0878.md#sym-877720)

<a id="sym-877722"></a>

## UDMMaterialStageExpressionParticleSpeed::UDMMaterialStageExpressionParticleSpeed

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEParticleSpeed.cpp, строка 10 · function

```
UDMMaterialStageExpressionParticleSpeed::UDMMaterialStageExpressionParticleSpeed()
```

AST · строки 10–20

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("ParticleSpeed", "Particle Speed"), UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionParticleSpeed")) )
16 Вызывает Menus.Add(EDMExpressionMenu::Particle)
17 Вызывает Menus.Add(EDMExpressionMenu::Object)
19 Вызывает OutputConnectors.Add({0, LOCTEXT("Speed", "Speed"), EDMValueType::VT_Float1})
```

<a id="sym-877723"></a>

## UDMMaterialStageExpressionParticleSpeed::UDMMaterialStageExpressionParticleSpeed

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEParticleSpeed.h, строка 14 · prototype

```
UDMMaterialStageExpressionParticleSpeed::UDMMaterialStageExpressionParticleSpeed()
```

[Разбор связанной реализации](symbols-0878.md#sym-877722)

<a id="sym-877724"></a>

## UDMMaterialStageExpressionParticleSubUV::UDMMaterialStageExpressionParticleSubUV

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEParticleSubUV.cpp, строка 10 · function

```
UDMMaterialStageExpressionParticleSubUV::UDMMaterialStageExpressionParticleSubUV()
```

AST · строки 10–18

```
11 Инициализирует — : UDMMaterialStageExpressionTextureSampleBase( LOCTEXT("ParticleSubUV", "Particle Sub UV"), UMaterialExpressionParticleSubUV::StaticClass() )
16 Вызывает Menus.Add(EDMExpressionMenu::Particle)
17 Вызывает Menus.Add(EDMExpressionMenu::Texture)
```

<a id="sym-877725"></a>

## UDMMaterialStageExpressionParticleSubUV::UDMMaterialStageExpressionParticleSubUV

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEParticleSubUV.h, строка 14 · prototype

```
UDMMaterialStageExpressionParticleSubUV::UDMMaterialStageExpressionParticleSubUV()
```

[Разбор связанной реализации](symbols-0878.md#sym-877724)

<a id="sym-877726"></a>

## UDMMaterialStageExpressionParticleSubUVProperties::UDMMaterialStageExpressionParticleSubUVProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEParticleSubUVProperties.cpp, строка 10 · function

```
UDMMaterialStageExpressionParticleSubUVProperties::UDMMaterialStageExpressionParticleSubUVProperties()
```

AST · строки 10–23

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("ParticleSubUVProperties", "Particle Sub UV Properties"), UMaterialExpressionParticleSubUVProperties::StaticClass() )
16 Записывает в bInputRequired значение true
18 Вызывает Menus.Add(EDMExpressionMenu::Particle)
20 Вызывает OutputConnectors.Add({0, LOCTEXT("UV1", "UV 1"), EDMValueType::VT_Float2})
21 Вызывает OutputConnectors.Add({1, LOCTEXT("UV2", "UV 2"), EDMValueType::VT_Float2})
22 Вызывает OutputConnectors.Add({2, LOCTEXT("Blend", "Blend"), EDMValueType::VT_Float1})
```

<a id="sym-877727"></a>

## UDMMaterialStageExpressionParticleSubUVProperties::UDMMaterialStageExpressionParticleSubUVProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEParticleSubUVProperties.h, строка 14 · prototype

```
UDMMaterialStageExpressionParticleSubUVProperties::UDMMaterialStageExpressionParticleSubUVProperties()
```

[Разбор связанной реализации](symbols-0878.md#sym-877726)

<a id="sym-877728"></a>

## UDMMaterialStageExpressionPixelDepth::UDMMaterialStageExpressionPixelDepth

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEPixelDepth.cpp, строка 10 · function

```
UDMMaterialStageExpressionPixelDepth::UDMMaterialStageExpressionPixelDepth()
```

AST · строки 10–19

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("PixelDepth", "PixelDepth"), UMaterialExpressionPixelDepth::StaticClass() )
16 Вызывает Menus.Add(EDMExpressionMenu::Other)
18 Вызывает OutputConnectors.Add({0, LOCTEXT("Depth", "Depth"), EDMValueType::VT_Float1})
```

<a id="sym-877729"></a>

## UDMMaterialStageExpressionPixelDepth::UDMMaterialStageExpressionPixelDepth

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEPixelDepth.h, строка 14 · prototype

```
UDMMaterialStageExpressionPixelDepth::UDMMaterialStageExpressionPixelDepth()
```

[Разбор связанной реализации](symbols-0878.md#sym-877728)

<a id="sym-877730"></a>

## UDMMaterialStageExpressionPixelNormalWS::UDMMaterialStageExpressionPixelNormalWS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEPixelNormalWS.cpp, строка 10 · function

```
UDMMaterialStageExpressionPixelNormalWS::UDMMaterialStageExpressionPixelNormalWS()
```

AST · строки 10–20

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("PixelNormalWS", "Pixel Normal (WS)"), UMaterialExpressionPixelNormalWS::StaticClass() )
16 Вызывает Menus.Add(EDMExpressionMenu::WorldSpace)
17 Вызывает Menus.Add(EDMExpressionMenu::Geometry)
19 Вызывает OutputConnectors.Add({0, LOCTEXT("Normal", "Normal"), EDMValueType::VT_Float3_XYZ})
```

<a id="sym-877731"></a>

## UDMMaterialStageExpressionPixelNormalWS::UDMMaterialStageExpressionPixelNormalWS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEPixelNormalWS.h, строка 14 · prototype

```
UDMMaterialStageExpressionPixelNormalWS::UDMMaterialStageExpressionPixelNormalWS()
```

[Разбор связанной реализации](symbols-0878.md#sym-877730)

<a id="sym-877732"></a>

## UDMMaterialStageExpressionPower::UDMMaterialStageExpressionPower

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEPower.cpp, строка 10 · function

```
UDMMaterialStageExpressionPower::UDMMaterialStageExpressionPower()
```

AST · строки 10–22

```
11 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("Power", "Power"), UMaterialExpressionPower::StaticClass() )
16 Вызывает SetupInputs(2)
18 Записывает в bSingleChannelOnly значение true
20 Записывает в InputConnectors[0].Name значение LOCTEXT("Mantissa", "Mantissa")
21 Записывает в InputConnectors[1].Name значение LOCTEXT("Exponent", "Exponent")
```

<a id="sym-877733"></a>

## UDMMaterialStageExpressionPower::UDMMaterialStageExpressionPower

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEPower.h, строка 14 · prototype

```
UDMMaterialStageExpressionPower::UDMMaterialStageExpressionPower()
```

[Разбор связанной реализации](symbols-0878.md#sym-877732)

<a id="sym-877734"></a>

## UDMMaterialStageExpressionReflectionVectorWS::UDMMaterialStageExpressionReflectionVectorWS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEReflectionVectorWS.cpp, строка 10 · function

```
UDMMaterialStageExpressionReflectionVectorWS::UDMMaterialStageExpressionReflectionVectorWS()
```

AST · строки 10–20

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("ReflectionVectorWS", "Reflection Vector (WS)"), UMaterialExpressionReflectionVectorWS::StaticClass() )
16 Вызывает Menus.Add(EDMExpressionMenu::Geometry)
17 Вызывает Menus.Add(EDMExpressionMenu::WorldSpace)
19 Вызывает OutputConnectors.Add({0, LOCTEXT("Vector", "Vector"), EDMValueType::VT_Float3_XYZ})
```

<a id="sym-877735"></a>

## UDMMaterialStageExpressionReflectionVectorWS::UDMMaterialStageExpressionReflectionVectorWS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEReflectionVectorWS.h, строка 14 · prototype

```
UDMMaterialStageExpressionReflectionVectorWS::UDMMaterialStageExpressionReflectionVectorWS()
```

[Разбор связанной реализации](symbols-0878.md#sym-877734)

<a id="sym-877736"></a>

## UDMMaterialStageExpressionRotateAboutAxis::UDMMaterialStageExpressionRotateAboutAxis

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSERotateAboutAxis.cpp, строка 10 · function

```
UDMMaterialStageExpressionRotateAboutAxis::UDMMaterialStageExpressionRotateAboutAxis()
```

AST · строки 10–27

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("RotateAboutAxis", "Rotate About Axis"), UMaterialExpressionRotateAboutAxis::StaticClass() )
16 Записывает в bInputRequired значение true
18 Вызывает InputConnectors.Add({0, LOCTEXT("Axis", "Axis"), EDMValueType::VT_Float3_XYZ})
19 Вызывает InputConnectors.Add({1, LOCTEXT("Angle", "Angle"), EDMValueType::VT_Float1})
20 Вызывает InputConnectors.Add({2, LOCTEXT("Pivot", "Pivot"), EDMValueType::VT_Float3_XYZ})
21 Вызывает InputConnectors.Add({3, LOCTEXT("Position", "Position"), EDMValueType::VT_Float3_XYZ})
23 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionRotateAboutAxis, Period))
24 Записывает в Period значение 1.f
26 Вызывает OutputConnectors.Add({0, LOCTEXT("RotatedPosition", "Rotated Position"), EDMValueType::VT_Float3_XYZ})
```

<a id="sym-877737"></a>

## UDMMaterialStageExpressionRotateAboutAxis::AddExpressionProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSERotateAboutAxis.cpp, строка 29 · function

```
void UDMMaterialStageExpressionRotateAboutAxis::AddExpressionProperties(const TArray<UMaterialExpression * > & InExpressions) const
```

AST · строки 29–35

```
31 Вызывает check(InExpressions.Num() == 1)
33 Объявляет — UMaterialExpressionRotateAboutAxis* RotateExpression = Cast<UMaterialExpressionRotateAboutAxis>(InExpressions[0]);
34 Записывает в RotateExpression->Period значение Period
```

<a id="sym-877738"></a>

## UDMMaterialStageExpressionRotateAboutAxis::UDMMaterialStageExpressionRotateAboutAxis

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSERotateAboutAxis.h, строка 14 · prototype

```
UDMMaterialStageExpressionRotateAboutAxis::UDMMaterialStageExpressionRotateAboutAxis()
```

[Разбор связанной реализации](symbols-0878.md#sym-877736)

<a id="sym-877739"></a>

## UDMMaterialStageExpressionRotateAboutAxis::AddExpressionProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSERotateAboutAxis.h, строка 16 · prototype

```
void UDMMaterialStageExpressionRotateAboutAxis::AddExpressionProperties(const TArray<UMaterialExpression * > & InExpressions) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877737)

<a id="sym-877740"></a>

## UDMMaterialStageExpressionRound::UDMMaterialStageExpressionRound

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSERound.cpp, строка 10 · function

```
UDMMaterialStageExpressionRound::UDMMaterialStageExpressionRound()
```

AST · строки 10–19

```
11 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("Round", "Round"), UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionRound")) )
16 Вызывает SetupInputs(1)
18 Записывает в OutputConnectors[0].Name значение LOCTEXT("Whole Number", "Whole Number")
```

<a id="sym-877741"></a>

## UDMMaterialStageExpressionRound::UDMMaterialStageExpressionRound

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSERound.h, строка 14 · prototype

```
UDMMaterialStageExpressionRound::UDMMaterialStageExpressionRound()
```

[Разбор связанной реализации](symbols-0878.md#sym-877740)

<a id="sym-877742"></a>

## UDMMaterialStageExpressionSceneColor::UDMMaterialStageExpressionSceneColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSESceneColor.cpp, строка 10 · function

```
UDMMaterialStageExpressionSceneColor::UDMMaterialStageExpressionSceneColor()
```

AST · строки 10–24

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("SceneColor", "Scene Color"), UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionSceneColor")) )
16 Вызывает InputConnectors.Add({0, LOCTEXT("UV", "UV"), EDMValueType::VT_Float2})
18 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionSceneColor, InputMode))
19 Записывает в InputMode значение EMaterialSceneAttributeInputMode::Coordinates
21 Вызывает Menus.Add(EDMExpressionMenu::Other)
23 Вызывает OutputConnectors.Add({0, LOCTEXT("Color", "Color"), EDMValueType::VT_Float3_RGB})
```

<a id="sym-877743"></a>

## UDMMaterialStageExpressionSceneColor::AddExpressionProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSESceneColor.cpp, строка 26 · function

```
void UDMMaterialStageExpressionSceneColor::AddExpressionProperties(const TArray<UMaterialExpression * > & InExpressions) const
```

AST · строки 26–32

```
28 Вызывает check(InExpressions.Num() == 1)
30 Объявляет — UMaterialExpressionSceneColor* SceneColorExpression = static_cast<UMaterialExpressionSceneColor*>(InExpressions[0]);
31 Записывает в SceneColorExpression->InputMode значение InputMode
```

<a id="sym-877744"></a>

## UDMMaterialStageExpressionSceneColor::UDMMaterialStageExpressionSceneColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSESceneColor.h, строка 15 · prototype

```
UDMMaterialStageExpressionSceneColor::UDMMaterialStageExpressionSceneColor()
```

[Разбор связанной реализации](symbols-0878.md#sym-877742)

<a id="sym-877745"></a>

## UDMMaterialStageExpressionSceneColor::AddExpressionProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSESceneColor.h, строка 18 · prototype

```
void UDMMaterialStageExpressionSceneColor::AddExpressionProperties(const TArray<UMaterialExpression * > & InExpressions) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877743)

Комментарий исходника

```
~ Begin UDMMaterialStageSource
```

<a id="sym-877746"></a>

## UDMMaterialStageExpressionSceneColor::SupportsLayerMaskTextureUVLink

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSESceneColor.h, строка 22 · function

```
bool UDMMaterialStageExpressionSceneColor::SupportsLayerMaskTextureUVLink() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-877747"></a>

## UDMMaterialStageExpressionSceneColor::GetLayerMaskTextureUVLinkInputIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSESceneColor.h, строка 23 · function

```
int32 UDMMaterialStageExpressionSceneColor::GetLayerMaskTextureUVLinkInputIndex() const
```

AST · строки 23–23

```
23 Возвращает 0
```

<a id="sym-877748"></a>

## UDMMaterialStageExpressionSceneDepth::UDMMaterialStageExpressionSceneDepth

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSESceneDepth.cpp, строка 10 · function

```
UDMMaterialStageExpressionSceneDepth::UDMMaterialStageExpressionSceneDepth()
```

AST · строки 10–22

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("SceneDepth", "Scene Depth"), UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionSceneDepth")) )
16 Вызывает InputConnectors.Add({0, LOCTEXT("UV", "UV"), EDMValueType::VT_Float2})
18 Вызывает Menus.Add(EDMExpressionMenu::Geometry)
19 Вызывает Menus.Add(EDMExpressionMenu::Other)
21 Вызывает OutputConnectors.Add({0, LOCTEXT("Depth", "Depth"), EDMValueType::VT_Float1})
```

<a id="sym-877749"></a>

## UDMMaterialStageExpressionSceneDepth::UDMMaterialStageExpressionSceneDepth

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSESceneDepth.h, строка 14 · prototype

```
UDMMaterialStageExpressionSceneDepth::UDMMaterialStageExpressionSceneDepth()
```

[Разбор связанной реализации](symbols-0878.md#sym-877748)

<a id="sym-877750"></a>

## UDMMaterialStageExpressionSceneDepth::SupportsLayerMaskTextureUVLink

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSESceneDepth.h, строка 17 · function

```
bool UDMMaterialStageExpressionSceneDepth::SupportsLayerMaskTextureUVLink() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–17

```
17 Возвращает true
```

<a id="sym-877751"></a>

## UDMMaterialStageExpressionSceneDepth::GetLayerMaskTextureUVLinkInputIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSESceneDepth.h, строка 18 · function

```
int32 UDMMaterialStageExpressionSceneDepth::GetLayerMaskTextureUVLinkInputIndex() const
```

AST · строки 18–18

```
18 Возвращает 0
```

<a id="sym-877752"></a>

## UDMMaterialStageExpressionSceneTexture::UDMMaterialStageExpressionSceneTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSESceneTexture.cpp, строка 10 · function

```
UDMMaterialStageExpressionSceneTexture::UDMMaterialStageExpressionSceneTexture()
```

AST · строки 10–24

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("SceneTexture", "Post Process"), UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionSceneTexture")) )
16 Вызывает InputConnectors.Add({0, LOCTEXT("UV", "UV"), EDMValueType::VT_Float2})
18 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionSceneTexture, SceneTextureId))
19 Записывает в SceneTextureId значение ESceneTextureId::PPI_PostProcessInput0
21 Вызывает Menus.Add(EDMExpressionMenu::Texture)
23 Вызывает OutputConnectors.Add({0, LOCTEXT("Scene", "Scene"), EDMValueType::VT_Float4_RGBA})
```

<a id="sym-877753"></a>

## UDMMaterialStageExpressionSceneTexture::AddExpressionProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSESceneTexture.cpp, строка 26 · function

```
void UDMMaterialStageExpressionSceneTexture::AddExpressionProperties(const TArray<UMaterialExpression * > & InExpressions) const
```

AST · строки 26–32

```
28 Вызывает check(InExpressions.Num() == 1)
30 Объявляет — UMaterialExpressionSceneTexture* SceneTextureExpression = Cast<UMaterialExpressionSceneTexture>(InExpressions[0]);
31 Записывает в SceneTextureExpression->SceneTextureId значение SceneTextureId
```

<a id="sym-877754"></a>

## UDMMaterialStageExpressionSceneTexture::UDMMaterialStageExpressionSceneTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSESceneTexture.h, строка 15 · prototype

```
UDMMaterialStageExpressionSceneTexture::UDMMaterialStageExpressionSceneTexture()
```

[Разбор связанной реализации](symbols-0878.md#sym-877752)

<a id="sym-877755"></a>

## UDMMaterialStageExpressionSceneTexture::AddExpressionProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSESceneTexture.h, строка 18 · prototype

```
void UDMMaterialStageExpressionSceneTexture::AddExpressionProperties(const TArray<UMaterialExpression * > & InExpressions) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877753)

Комментарий исходника

```
~ Begin UDMMaterialStageSource
```

<a id="sym-877756"></a>

## UDMMaterialStageExpressionSceneTexture::SupportsLayerMaskTextureUVLink

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSESceneTexture.h, строка 22 · function

```
bool UDMMaterialStageExpressionSceneTexture::SupportsLayerMaskTextureUVLink() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-877757"></a>

## UDMMaterialStageExpressionSceneTexture::GetLayerMaskTextureUVLinkInputIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSESceneTexture.h, строка 23 · function

```
int32 UDMMaterialStageExpressionSceneTexture::GetLayerMaskTextureUVLinkInputIndex() const
```

AST · строки 23–23

```
23 Возвращает 0
```

<a id="sym-877758"></a>

## UDMMaterialStageExpressionScreenPosition::UDMMaterialStageExpressionScreenPosition

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEScreenPosition.cpp, строка 10 · function

```
UDMMaterialStageExpressionScreenPosition::UDMMaterialStageExpressionScreenPosition()
```

AST · строки 10–20

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("ScreenPositionUV", "Screen Position UV"), UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionScreenPosition")) )
16 Вызывает Menus.Add(EDMExpressionMenu::Texture)
18 Вызывает OutputConnectors.Add({0, LOCTEXT("UV", "UV"), EDMValueType::VT_Float2})
19 Вызывает OutputConnectors.Add({0, LOCTEXT("Position", "Position"), EDMValueType::VT_Float2})
```

<a id="sym-877759"></a>

## UDMMaterialStageExpressionScreenPosition::UDMMaterialStageExpressionScreenPosition

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEScreenPosition.h, строка 14 · prototype

```
UDMMaterialStageExpressionScreenPosition::UDMMaterialStageExpressionScreenPosition()
```

[Разбор связанной реализации](symbols-0878.md#sym-877758)

<a id="sym-877760"></a>

## UDMMaterialStageExpressionScreenPosition::SupportsLayerMaskTextureUVLink

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEScreenPosition.h, строка 17 · function

```
bool UDMMaterialStageExpressionScreenPosition::SupportsLayerMaskTextureUVLink() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–17

```
17 Возвращает true
```

<a id="sym-877761"></a>

## UDMMaterialStageExpressionScreenPosition::GetLayerMaskTextureUVLinkInputIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEScreenPosition.h, строка 18 · function

```
int32 UDMMaterialStageExpressionScreenPosition::GetLayerMaskTextureUVLinkInputIndex() const
```

AST · строки 18–18

```
18 Возвращает 0
```

<a id="sym-877762"></a>

## UDMMaterialStageExpressionSign::UDMMaterialStageExpressionSign

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSESign.cpp, строка 10 · function

```
UDMMaterialStageExpressionSign::UDMMaterialStageExpressionSign()
```

AST · строки 10–19

```
11 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("Sign", "Sign"), UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionSign")) )
16 Вызывает SetupInputs(1)
18 Записывает в bSingleChannelOnly значение true
```

<a id="sym-877763"></a>

## UDMMaterialStageExpressionSign::UDMMaterialStageExpressionSign

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSESign.h, строка 14 · prototype

```
UDMMaterialStageExpressionSign::UDMMaterialStageExpressionSign()
```

[Разбор связанной реализации](symbols-0878.md#sym-877762)

<a id="sym-877764"></a>

## UDMMaterialStageExpressionSine::UDMMaterialStageExpressionSine

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSESine.cpp, строка 10 · function

```
UDMMaterialStageExpressionSine::UDMMaterialStageExpressionSine()
```

AST · строки 10–22

```
11 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("Sine", "Sine"), UMaterialExpressionSine::StaticClass() )
16 Вызывает SetupInputs(1)
18 Записывает в bSingleChannelOnly значение true
20 Записывает в InputConnectors[0].Name значение LOCTEXT("Angle", "Angle")
21 Записывает в OutputConnectors[0].Name значение LOCTEXT("O/H", "O/H")
```

<a id="sym-877765"></a>

## UDMMaterialStageExpressionSine::UDMMaterialStageExpressionSine

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSESine.h, строка 14 · prototype

```
UDMMaterialStageExpressionSine::UDMMaterialStageExpressionSine()
```

[Разбор связанной реализации](symbols-0878.md#sym-877764)

<a id="sym-877766"></a>

## UDMMaterialStageExpressionSmoothStep::UDMMaterialStageExpressionSmoothStep

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSESmoothStep.cpp, строка 10 · function

```
UDMMaterialStageExpressionSmoothStep::UDMMaterialStageExpressionSmoothStep()
```

AST · строки 10–23

```
11 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("SmoothStep", "Smooth Step"), UMaterialExpressionSmoothStep::StaticClass() )
16 Вызывает SetupInputs(3)
18 Записывает в bAllowSingleFloatMatch значение false
20 Записывает в InputConnectors[0].Name значение LOCTEXT("Min", "Min")
21 Записывает в InputConnectors[1].Name значение LOCTEXT("Max", "Max")
22 Записывает в InputConnectors[2].Name значение LOCTEXT("Value", "Value")
```

<a id="sym-877767"></a>

## UDMMaterialStageExpressionSmoothStep::UDMMaterialStageExpressionSmoothStep

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSESmoothStep.h, строка 14 · prototype

```
UDMMaterialStageExpressionSmoothStep::UDMMaterialStageExpressionSmoothStep()
```

[Разбор связанной реализации](symbols-0878.md#sym-877766)

<a id="sym-877768"></a>

## UDMMaterialStageExpressionSquareRoot::UDMMaterialStageExpressionSquareRoot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSESquareRoot.cpp, строка 10 · function

```
UDMMaterialStageExpressionSquareRoot::UDMMaterialStageExpressionSquareRoot()
```

AST · строки 10–17

```
11 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("SquareRoot", "Square Root"), UMaterialExpressionSquareRoot::StaticClass() )
16 Вызывает SetupInputs(1)
```

<a id="sym-877769"></a>

## UDMMaterialStageExpressionSquareRoot::UDMMaterialStageExpressionSquareRoot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSESquareRoot.h, строка 14 · prototype

```
UDMMaterialStageExpressionSquareRoot::UDMMaterialStageExpressionSquareRoot()
```

[Разбор связанной реализации](symbols-0878.md#sym-877768)

<a id="sym-877770"></a>

## UDMMaterialStageExpressionStep::UDMMaterialStageExpressionStep

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEStep.cpp, строка 10 · function

```
UDMMaterialStageExpressionStep::UDMMaterialStageExpressionStep()
```

AST · строки 10–22

```
11 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("Step", "Step"), UMaterialExpressionStep::StaticClass() )
16 Вызывает SetupInputs(2)
18 Записывает в bAllowSingleFloatMatch значение false
20 Записывает в InputConnectors[0].Name значение LOCTEXT("Y", "Y")
21 Записывает в InputConnectors[1].Name значение LOCTEXT("X", "X")
```

<a id="sym-877771"></a>

## UDMMaterialStageExpressionStep::UDMMaterialStageExpressionStep

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEStep.h, строка 14 · prototype

```
UDMMaterialStageExpressionStep::UDMMaterialStageExpressionStep()
```

[Разбор связанной реализации](symbols-0878.md#sym-877770)

<a id="sym-877772"></a>

## UDMMaterialStageExpressionSubtract::UDMMaterialStageExpressionSubtract

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSESubtract.cpp, строка 10 · function

```
UDMMaterialStageExpressionSubtract::UDMMaterialStageExpressionSubtract()
```

AST · строки 10–17

```
11 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("Subtract", "Subtract"), UMaterialExpressionSubtract::StaticClass() )
16 Вызывает SetupInputs(2)
```

<a id="sym-877773"></a>

## UDMMaterialStageExpressionSubtract::UDMMaterialStageExpressionSubtract

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSESubtract.h, строка 14 · prototype

```
UDMMaterialStageExpressionSubtract::UDMMaterialStageExpressionSubtract()
```

[Разбор связанной реализации](symbols-0878.md#sym-877772)

<a id="sym-877774"></a>

## UDMMaterialStageExpressionTangent::UDMMaterialStageExpressionTangent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETangent.cpp, строка 10 · function

```
UDMMaterialStageExpressionTangent::UDMMaterialStageExpressionTangent()
```

AST · строки 10–22

```
11 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("Tangent", "Tangent"), UMaterialExpressionTangent::StaticClass() )
16 Вызывает SetupInputs(1)
18 Записывает в bSingleChannelOnly значение true
20 Записывает в InputConnectors[0].Name значение LOCTEXT("Angle", "Angle")
21 Записывает в OutputConnectors[0].Name значение LOCTEXT("A/O", "A/O")
```

<a id="sym-877775"></a>

## UDMMaterialStageExpressionTangent::UDMMaterialStageExpressionTangent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETangent.h, строка 14 · prototype

```
UDMMaterialStageExpressionTangent::UDMMaterialStageExpressionTangent()
```

[Разбор связанной реализации](symbols-0878.md#sym-877774)

<a id="sym-877776"></a>

## UDMMaterialStageExpressionTextureCoordinate::UDMMaterialStageExpressionTextureCoordinate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureCoordinate.cpp, строка 10 · function

```
UDMMaterialStageExpressionTextureCoordinate::UDMMaterialStageExpressionTextureCoordinate()
```

AST · строки 10–28

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("TextureCoordinates", "Texture Coordinates"), UMaterialExpressionTextureCoordinate::StaticClass() )
16 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionTextureCoordinate, CoordinateIndex))
17 Записывает в CoordinateIndex значение 0
19 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionTextureCoordinate, UTiling))
20 Записывает в UTiling значение 1
22 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionTextureCoordinate, VTiling))
23 Записывает в VTiling значение 1
25 Вызывает Menus.Add(EDMExpressionMenu::Texture)
27 Вызывает OutputConnectors.Add({0, LOCTEXT("UV", "UV"), EDMValueType::VT_Float2})
```

<a id="sym-877777"></a>

## UDMMaterialStageExpressionTextureCoordinate::AddExpressionProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureCoordinate.cpp, строка 30 · function

```
void UDMMaterialStageExpressionTextureCoordinate::AddExpressionProperties(const TArray<UMaterialExpression * > & InExpressions) const
```

AST · строки 30–38

```
32 Вызывает check(InExpressions.Num() == 1)
34 Объявляет — UMaterialExpressionTextureCoordinate* TextureCoordinateExpression = Cast<UMaterialExpressionTextureCoordinate>(InExpressions[0]);
35 Записывает в TextureCoordinateExpression->CoordinateIndex значение CoordinateIndex
36 Записывает в TextureCoordinateExpression->UTiling значение UTiling
37 Записывает в TextureCoordinateExpression->VTiling значение VTiling
```

<a id="sym-877778"></a>

## UDMMaterialStageExpressionTextureSample::UDMMaterialStageExpressionTextureSample

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSample.cpp, строка 17 · function

```
UDMMaterialStageExpressionTextureSample::UDMMaterialStageExpressionTextureSample()
```

AST · строки 17–25

```
18 Инициализирует — : UDMMaterialStageExpressionTextureSampleBase( LOCTEXT("Texture", "Texture"), UMaterialExpressionTextureSample::StaticClass() )
23 Вызывает Menus.Add(EDMExpressionMenu::Texture)
24 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionTextureSample, bUseBaseTexture))
```

<a id="sym-877779"></a>

## UDMMaterialStageExpressionTextureSample::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSample.cpp, строка 27 · function

```
void UDMMaterialStageExpressionTextureSample::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 27–35

```
29 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
31 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionTextureSample, bUseBaseTexture))
33   Вызывает OnUseBaseTextureChanged()
```

<a id="sym-877780"></a>

## UDMMaterialStageExpressionTextureSample::IsPropertyVisible

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSample.cpp, строка 37 · function

```
bool UDMMaterialStageExpressionTextureSample::IsPropertyVisible(FName InProperty) const
```

AST · строки 37–58

```
39 Объявляет — const bool bIsUseBaseTexture = (InProperty == GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionTextureSample, bUseBaseTexture));
40 Объявляет — const bool bIsClampTexture = (InProperty == GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionTextureSample, bClampTexture));
42 Если (bIsUseBaseTexture || bIsClampTexture)
44   Объявляет — const bool bCanUseBaseTexture = CanUseBaseTexture();
46   Если (bIsUseBaseTexture)
48     Возвращает bCanUseBaseTexture
51   Если (bIsClampTexture)
53     Возвращает !bUseBaseTexture || !bCanUseBaseTexture
57 Возвращает Super::IsPropertyVisible(InProperty)
```

<a id="sym-877781"></a>

## UDMMaterialStageExpressionTextureSample::GetUseBaseTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSample.cpp, строка 60 · function

```
bool UDMMaterialStageExpressionTextureSample::GetUseBaseTexture() const
```

AST · строки 60–63

```
62 Возвращает bUseBaseTexture
```

<a id="sym-877782"></a>

## UDMMaterialStageExpressionTextureSample::SetUseBaseTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSample.cpp, строка 65 · function

```
void UDMMaterialStageExpressionTextureSample::SetUseBaseTexture(bool bInUseBaseTexture)
```

AST · строки 65–75

```
67 Если (bUseBaseTexture == bInUseBaseTexture)
69   Завершает вызов без значения
72 Записывает в bUseBaseTexture значение bInUseBaseTexture
74 Вызывает OnUseBaseTextureChanged()
```

<a id="sym-877783"></a>

## UDMMaterialStageExpressionTextureSample::CanUseBaseTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSample.cpp, строка 77 · function

```
bool UDMMaterialStageExpressionTextureSample::CanUseBaseTexture() const
```

AST · строки 77–80

```
79 Возвращает !!GetBaseTextureSample()
```

<a id="sym-877784"></a>

## UDMMaterialStageExpressionTextureSample::GetBaseTextureSample

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSample.cpp, строка 82 · function

```
const UDMMaterialStageExpressionTextureSample * UDMMaterialStageExpressionTextureSample::GetBaseTextureSample() const
```

AST · строки 82–141

```
84 Объявляет — UDMMaterialSubStage* SubStage = Cast<UDMMaterialSubStage>(GetStage());
86 Если (!SubStage)
88   Возвращает nullptr
91 Объявляет — UDMMaterialStage* Stage = SubStage->GetParentStage();
93 Если (!Stage || Stage->IsA<UDMMaterialSubStage>())
95   Возвращает nullptr
98 Объявляет — UDMMaterialLayerObject* Layer = Stage->GetLayer();
100 Если (!Layer || !Layer->IsTextureUVLinkEnabled())
102   Возвращает nullptr
105 Объявляет — UDMMaterialStageThroughputLayerBlend* LayerBlend = Cast<UDMMaterialStageThroughputLayerBlend>(Stage->GetSource());
107 Если (!LayerBlend)
109   Возвращает nullptr
112 Объявляет — UDMMaterialStage* BaseStage = Layer->GetFirstEnabledStage(EDMMaterialLayerStage::Base);
114 Если (!BaseStage)
116   Возвращает nullptr
119 Объявляет — UDMMaterialStageBlend* Blend = Cast<UDMMaterialStageBlend>(BaseStage->GetSource());
121 Если (!Blend)
123   Возвращает nullptr
126 Объявляет — UDMMaterialStageInputThroughput* InputThroughput = Cast<UDMMaterialStageInputThroughput>(Blend->GetInputB());
128 Если (!InputThroughput)
130   Возвращает nullptr
133 Объявляет — UDMMaterialSubStage* BaseSubStage = InputThroughput->GetSubStage();
135 Если (!BaseSubStage)
137   Возвращает nullptr
140 Возвращает Cast<UDMMaterialStageExpressionTextureSample>(BaseSubStage->GetSource())
```

<a id="sym-877785"></a>

## UDMMaterialStageExpressionTextureSample::OnUseBaseTextureChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSample.cpp, строка 143 · function

```
void UDMMaterialStageExpressionTextureSample::OnUseBaseTextureChanged()
```

Передаёт управление Update с аргументами this, EDMUpdateType::Structure | EDMUpdateType::AllowParentUpdate. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает Update(this, EDMUpdateType::Structure | EDMUpdateType::AllowParentUpdate)
```

<a id="sym-877786"></a>

## UDMMaterialStageExpressionTextureSample::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSample.cpp, строка 148 · function

```
void UDMMaterialStageExpressionTextureSample::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

AST · строки 148–171

```
150 Если (!IsComponentValid() || !IsComponentAdded())
152   Завершает вызов без значения
155 Если (InBuildState->HasStageSource(this))
157   Завершает вызов без значения
160 Если (bUseBaseTexture)
162   Если (const UDMMaterialStageExpressionTextureSample* BaseTextureSample = GetBaseTextureSample())
164     Вызывает BaseTextureSample->GenerateExpressions(InBuildState)
165     Вызывает InBuildState->AddStageSourceExpressions(this, InBuildState->GetStageSourceExpressions(BaseTextureSample))
166     Завершает вызов без значения
170 Вызывает Super::GenerateExpressions(InBuildState)
```

<a id="sym-877787"></a>

## UDMMaterialStageExpressionTextureSampleBase::UDMMaterialStageExpressionTextureSampleBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSampleBase.cpp, строка 26 · function

```
UDMMaterialStageExpressionTextureSampleBase::UDMMaterialStageExpressionTextureSampleBase()
```

AST · строки 26–32

```
27 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("UDMMaterialStageExpressionTextureSampleBase", "UDMMaterialStageExpressionTextureSampleBase"), UMaterialExpression::StaticClass() )
31 Пустое тело функции.
```

<a id="sym-877788"></a>

## UDMMaterialStageExpressionTextureSampleBase::UDMMaterialStageExpressionTextureSampleBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSampleBase.cpp, строка 34 · function

```
UDMMaterialStageExpressionTextureSampleBase::UDMMaterialStageExpressionTextureSampleBase(const FText & InName,TSubclassOf<UMaterialExpression> InClass)
```

AST · строки 34–49

```
35 Инициализирует — : UDMMaterialStageExpression(InName, InClass)
37 Записывает в bInputRequired значение true
38 Записывает в bAllowNestedInputs значение true
40 Вызывает InputConnectors.Add({1, LOCTEXT("Texture", "Texture"), EDMValueType::VT_Texture})
41 Вызывает InputConnectors.Add({0, LOCTEXT("UV", "UV"), EDMValueType::VT_Float2})
43 Записывает в bClampTexture значение false
45 Вызывает OutputConnectors.Add({0, LOCTEXT("ColorRGB", "Color (RGB)"), EDMValueType::VT_Float3_RGB})
46 Вызывает OutputConnectors.Add({4, LOCTEXT("Alpha", "Alpha"), EDMValueType::VT_Float1})
48 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionTextureSampleBase, bClampTexture))
```

<a id="sym-877789"></a>

## UDMMaterialStageExpressionTextureSampleBase::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSampleBase.cpp, строка 51 · function

```
void UDMMaterialStageExpressionTextureSampleBase::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

AST · строки 51–85

```
53 Если (!IsComponentValid() || !IsComponentAdded())
55   Завершает вызов без значения
58 Вызывает check(MaterialExpressionClass.Get())
60 Если (InBuildState->HasStageSource(this))
62   Завершает вызов без значения
65 Объявляет — UMaterialExpression* NewExpression = InBuildState->GetBuildUtils().CreateExpression(MaterialExpressionClass.Get(), UE_DM_NodeComment_Default);
66 Вызывает AddExpressionProperties({NewExpression})
68 Вызывает InBuildState->AddStageSourceExpressions(this, {NewExpression})
70 Объявляет — UMaterialExpressionTextureSample* TextureSample = Cast<UMaterialExpressionTextureSample>(NewExpression);
72 Если (!TextureSample)
74   Завершает вызов без значения
77 Объявляет — const UDMMaterialProperty* CurrentProperty = InBuildState->GetCurrentMaterialProperty();
79 Если (!CurrentProperty)
81   Завершает вызов без значения
84 Записывает в TextureSample->SamplerType значение CurrentProperty->GetTextureSamplerType()
```

<a id="sym-877790"></a>

## UDMMaterialStageExpressionTextureSampleBase::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSampleBase.cpp, строка 87 · function

```
void UDMMaterialStageExpressionTextureSampleBase::OnComponentAdded()
```

AST · строки 87–92

```
89 Вызывает Super::OnComponentAdded()
91 Вызывает UpdateMask()
```

<a id="sym-877791"></a>

## UDMMaterialStageExpressionTextureSampleBase::IsPropertyVisible

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSampleBase.cpp, строка 94 · function

```
bool UDMMaterialStageExpressionTextureSampleBase::IsPropertyVisible(FName Property) const
```

AST · строки 94–141

```
96 Если (Property == GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionTextureSampleBase, bClampTexture))
98   Объявляет — UDMMaterialStage* Stage = GetStage();
99   Вызывает check(Stage)
101   Объявляет — UDMMaterialStage* ParentMostStage = Stage;
103   Если (UDMMaterialSubStage* SubStage = Cast<UDMMaterialSubStage>(Stage))
105     Записывает в ParentMostStage значение SubStage->GetParentMostStage()
108   Объявляет — UDMMaterialLayerObject* Layer = ParentMostStage->GetLayer();
109   Вызывает check(Layer)
111   Если (UDMMaterialStage* BaseStage = Layer->GetStage(EDMMaterialLayerStage::Base, /* Enabled Only */ true))
113     Если (UDMMaterialStageThroughput* BaseThroughput = Cast<UDMMaterialStageThroughput>(BaseStage->GetSource()))
115       Если (Layer->IsTextureUVLinkEnabled() && Layer->GetStageType(ParentMostStage) == EDMMaterialLayerStage::Mask && BaseThroughput->SupportsLayerMaskTextureUVLink() && SupportsLayerMaskTextureUVLink())
120         Если (UDMMaterialStageExpressionTextureSampleBase* BaseTextureSample = Cast<UDMMaterialStageExpressionTextureSampleBase>(BaseStage->GetSource()))
122           Возвращает false
125         Если (UDMMaterialStageBlend* Blend = Cast<UDMMaterialStageBlend>(BaseStage->GetSource()))
127           Если (UDMMaterialStageInputExpression* InputExpression = Cast<UDMMaterialStageInputExpression>(Blend->GetInputB()))
129             Если (UDMMaterialStageExpressionTextureSampleBase* InputBaseTextureSample = Cast<UDMMaterialStageExpressionTextureSampleBase>(InputExpression->GetMaterialStageExpression()))
131               Возвращает false
140 Возвращает Super::IsPropertyVisible(Property)
```

<a id="sym-877792"></a>

## UDMMaterialStageExpressionTextureSampleBase::AddExpressionProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSampleBase.cpp, строка 143 · function

```
void UDMMaterialStageExpressionTextureSampleBase::AddExpressionProperties(const TArray<UMaterialExpression * > & InExpressions) const
```

AST · строки 143–188

```
145 Вызывает check(InExpressions.Num() == 1)
147 Объявляет — UDMMaterialStage* Stage = GetStage();
148 Вызывает check(Stage)
150 Объявляет — UDMMaterialStage* ParentMostStage = Stage;
152 Если (UDMMaterialSubStage* SubStage = Cast<UDMMaterialSubStage>(Stage))
154   Записывает в ParentMostStage значение SubStage->GetParentMostStage()
157 Объявляет — UDMMaterialLayerObject* Layer = ParentMostStage->GetLayer();
158 Вызывает check(Layer)
160 Объявляет — bool bClampTextureActual = IsClampTextureEnabled();
162 Если (UDMMaterialStage* BaseStage = Layer->GetStage(EDMMaterialLayerStage::Base, /* Enabled Only */ true))
164   Если (Layer->IsTextureUVLinkEnabled() && Layer->GetStageType(ParentMostStage) == EDMMaterialLayerStage::Mask && SupportsLayerMaskTextureUVLink())
168     Если (UDMMaterialStageExpressionTextureSampleBase* BaseTextureSample = Cast<UDMMaterialStageExpressionTextureSampleBase>(BaseStage->GetSource()))
170       Записывает в bClampTextureActual значение BaseTextureSample->IsClampTextureEnabled()
172     Иначе
172       Если (UDMMaterialStageBlend* Blend = Cast<UDMMaterialStageBlend>(BaseStage->GetSource()))
174         Если (UDMMaterialStageInputExpression* InputExpression = Cast<UDMMaterialStageInputExpression>(Blend->GetInputB()))
176           Если (UDMMaterialStageExpressionTextureSampleBase* InputBaseTextureSample = Cast<UDMMaterialStageExpressionTextureSampleBase>(InputExpression->GetMaterialStageExpression()))
178             Записывает в bClampTextureActual значение InputBaseTextureSample->IsClampTextureEnabled()
186 Объявляет — UMaterialExpressionTextureSample* TextureSamplerExpression = Cast<UMaterialExpressionTextureSample>(InExpressions[0]);
187 Записывает в TextureSamplerExpression->SamplerSource значение bClampTextureActual ? ESamplerSourceMode::SSM_Clamp_WorldGroupSettings : ESamplerSourceMode::SSM_FromTextureAsset
```

<a id="sym-877793"></a>

## UDMMaterialStageExpressionTextureSampleBase::GetInnateMaskOutput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSampleBase.cpp, строка 190 · function

```
int32 UDMMaterialStageExpressionTextureSampleBase::GetInnateMaskOutput(int32 InOutputIndex,int32 InOutputChannels) const
```

AST · строки 190–211

```
192 Если (InOutputIndex == 0)
194   Выбор ветви — switch (InOutputChannels)
196     Ветка FDMMaterialStageConnectorChannel::FIRST_CHANNEL
197       Возвращает 1
199     Ветка FDMMaterialStageConnectorChannel::SECOND_CHANNEL
200       Возвращает 2
202     Ветка FDMMaterialStageConnectorChannel::THIRD_CHANNEL
203       Возвращает 3
205     Ветка FDMMaterialStageConnectorChannel::FOURTH_CHANNEL
206       Возвращает 4
210 Возвращает Super::GetInnateMaskOutput(InOutputIndex, InOutputChannels)
```

<a id="sym-877794"></a>

## UDMMaterialStageExpressionTextureSampleBase::GetOutputChannelOverride

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSampleBase.cpp, строка 213 · function

```
int32 UDMMaterialStageExpressionTextureSampleBase::GetOutputChannelOverride(int32 InOutputIndex) const
```

AST · строки 213–221

```
215 Если (InOutputIndex == 1)
217   Возвращает FDMMaterialStageConnectorChannel::FOURTH_CHANNEL
220 Возвращает Super::GetOutputChannelOverride(InOutputIndex)
```

<a id="sym-877795"></a>

## UDMMaterialStageExpressionTextureSampleBase::CanChangeInputType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSampleBase.cpp, строка 223 · function

```
bool UDMMaterialStageExpressionTextureSampleBase::CanChangeInputType(int32 InInputIndex) const
```

AST · строки 223–232

```
226 Если (InInputIndex == 1)
228   Возвращает false
231 Возвращает Super::CanChangeInputType(InInputIndex)
```

<a id="sym-877796"></a>

## UDMMaterialStageExpressionTextureSampleBase::OnInputUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSampleBase.cpp, строка 234 · function

```
void UDMMaterialStageExpressionTextureSampleBase::OnInputUpdated(int32 InInputIndex,EDMUpdateType InUpdateType)
```

AST · строки 234–241

```
237 Если (InInputIndex == 0)
239   Вызывает UpdateMask()
```

<a id="sym-877797"></a>

## UDMMaterialStageExpressionTextureSampleBase::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSampleBase.cpp, строка 243 · function

```
FText UDMMaterialStageExpressionTextureSampleBase::GetComponentDescription() const
```

AST · строки 243–262

```
245 Если (UDMMaterialStage* Stage = GetStage())
247   Объявляет — const TArray<UDMMaterialStageInput*>& Inputs = Stage->GetInputs();
249   Перебор — for (UDMMaterialStageInput* StageInput : Inputs)
251     Если (UDMMaterialStageInputValue* InputValue = Cast<UDMMaterialStageInputValue>(StageInput))
253       Если (UDMMaterialValue* Value = Cast<UDMMaterialValueTexture>(InputValue->GetValue()))
255         Возвращает Value->GetComponentDescription()
261 Возвращает Super::GetComponentDescription()
```

<a id="sym-877798"></a>

## UDMMaterialStageExpressionTextureSampleBase::GetComponentIcon

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSampleBase.cpp, строка 264 · function

```
FSlateIcon UDMMaterialStageExpressionTextureSampleBase::GetComponentIcon() const
```

AST · строки 264–283

```
266 Если (UDMMaterialStage* Stage = GetStage())
268   Объявляет — const TArray<UDMMaterialStageInput*>& Inputs = Stage->GetInputs();
270   Перебор — for (UDMMaterialStageInput* StageInput : Inputs)
272     Если (UDMMaterialStageInputValue* InputValue = Cast<UDMMaterialStageInputValue>(StageInput))
274       Если (UDMMaterialValue* Value = Cast<UDMMaterialValueTexture>(InputValue->GetValue()))
276         Возвращает Value->GetComponentIcon()
282 Возвращает Super::GetComponentIcon()
```

<a id="sym-877799"></a>

## UDMMaterialStageExpressionTextureSampleBase::SetClampTextureEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSampleBase.cpp, строка 285 · function

```
void UDMMaterialStageExpressionTextureSampleBase::SetClampTextureEnabled(bool bInValue)
```

AST · строки 285–295

```
287 Если (bClampTexture == bInValue)
289   Завершает вызов без значения
292 Записывает в bClampTexture значение bInValue
294 Вызывает Update(this, EDMUpdateType::Value)
```

<a id="sym-877800"></a>

## UDMMaterialStageExpressionTextureSampleBase::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSampleBase.cpp, строка 297 · function

```
void UDMMaterialStageExpressionTextureSampleBase::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 297–309

```
299 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
301 Объявляет — static const FName ClampTextureName = GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionTextureSampleBase, bClampTexture);
303 Объявляет — const FName PropertyName = InPropertyChangedEvent.GetMemberPropertyName();
305 Если (PropertyName == ClampTextureName)
307   Вызывает Update(this, EDMUpdateType::Structure)
```

<a id="sym-877801"></a>

## UDMMaterialStageExpressionTextureSampleBase::UpdateMask

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSampleBase.cpp, строка 311 · function

```
void UDMMaterialStageExpressionTextureSampleBase::UpdateMask()
```

AST · строки 311–492

```
313 Объявляет — UDMMaterialStage* BaseTextureSampleStage = GetStage();
314 Вызывает check(BaseTextureSampleStage)
316 Объявляет — UDMMaterialStage* ParentMostStage = BaseTextureSampleStage;
318 Если (UDMMaterialSubStage* SubStage = Cast<UDMMaterialSubStage>(BaseTextureSampleStage))
320   Записывает в ParentMostStage значение SubStage->GetParentMostStage()
323 Объявляет — UDMMaterialLayerObject* Layer = ParentMostStage->GetLayer();
324 Вызывает check(Layer)
326 Объявляет — const UDMMaterialSlot* Slot = Layer->GetSlot();
327 Вызывает check(Slot)
329 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = Slot->GetMaterialModelEditorOnlyData();
330 Вызывает check(EditorOnlyData)
332 Объявляет — UDMMaterialStage* BaseStage = Layer->GetStage(EDMMaterialLayerStage::Base);
333 Объявляет — UDMMaterialStage* MaskStage = Layer->GetStage(EDMMaterialLayerStage::Mask, /* Enabled Only */ true);
335 Если (!MaskStage)
337   Завершает вызов без значения
340 Вызывает check(BaseStage)
342 Если (!Layer->IsTextureUVLinkEnabled() || BaseStage != ParentMostStage)
344   Завершает вызов без значения
347 Объявляет — const TArray<FDMMaterialStageConnection>& BaseStageInputConnections = BaseTextureSampleStage->GetInputConnectionMap();
349 Если (!BaseStageInputConnections.IsValidIndex(0) || BaseStageInputConnections[0].Channels.Num() != 1 || BaseStageInputConnections[0].Channels[0].SourceIndex < FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT)
352   Завершает вызов без значения
355 Объявляет — const int32 BaseStageInputIdx = BaseStageInputConnections[0].Channels[0].SourceIndex - FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT;
356 Объявляет — const TArray<UDMMaterialStageInput*>& BaseStageInputs = BaseTextureSampleStage->GetInputs();
357 Вызывает check(BaseStageInputs.IsValidIndex(BaseStageInputIdx))
359 Объявляет — UDMMaterialStageInputValue* BaseInputValue = Cast<UDMMaterialStageInputValue>(BaseStageInputs[BaseStageInputIdx]);
361 Если (!BaseInputValue || !BaseInputValue->GetValue())
363   Завершает вызов без значения
366 Объявляет — UTexture* BaseTexture = nullptr;
367 Объявляет — UDMMaterialValueTexture* BaseTextureValue = Cast<UDMMaterialValueTexture>(BaseInputValue->GetValue());
369 Если (BaseTextureValue)
371   Если (BaseTextureValue->HasAlpha() == false)
373     Завершает вызов без значения
376   Записывает в BaseTexture значение BaseTextureValue->GetValue()
379 Если (!BaseTexture)
381   Завершает вызов без значения
384 Объявляет — UDMMaterialStageThroughputLayerBlend* LayerBlend = Cast<UDMMaterialStageThroughputLayerBlend>(MaskStage->GetSource());
385 Вызывает check(LayerBlend)
387 Объявляет — const TArray<FDMMaterialStageConnection>& MaskStageInputConnections = MaskStage->GetInputConnectionMap();
389 Если (MaskStageInputConnections.IsValidIndex(2) && MaskStageInputConnections[2].Channels.Num() == 1 && MaskStageInputConnections[2].Channels[0].SourceIndex >= FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT)
392   Объявляет — const int32 MaskStageInputIdx = MaskStageInputConnections[2].Channels[0].SourceIndex - FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT;
393   Объявляет — const TArray<UDMMaterialStageInput*>& MaskStageInputs = MaskStage->GetInputs();
394   Вызывает check(MaskStageInputs.IsValidIndex(MaskStageInputIdx))
396   Если (UDMMaterialStageInputExpression* LayerBlendInputExpression = Cast<UDMMaterialStageInputExpression>(MaskStageInputs[MaskStageInputIdx]))
398     Если (UDMMaterialStageExpressionTextureSampleBase* LayerBlendTextureSample = Cast<UDMMaterialStageExpressionTextureSampleBase>(LayerBlendInputExpression->GetMaterialStageExpression()))
400       Объявляет — UDMMaterialStage* LayerBlendTextureSampleSubStage = LayerBlendInputExpression->GetSubStage();
401       Объявляет — const TArray<FDMMaterialStageConnection>& LayerBlendTextureSampleSubStageInputConnections = LayerBlendTextureSampleSubStage->GetInputConnectionMap();
403       Если (LayerBlendTextureSampleSubStageInputConnections.IsValidIndex(0) && LayerBlendTextureSampleSubStageInputConnections[0].Channels.Num() == 1 && LayerBlendTextureSampleSubStageInputConnections[0].Channels[0].SourceIndex >= FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT)
406         Объявляет — const int32 LayerBlendTextureSampleSubStageInputIdx = LayerBlendTextureSampleSubStageInputConnections[0].Channels[0].SourceIndex - FDMMaterialStageConnectorChannel::FIRST_STAGE_INPUT;
408         Объявляет — const TArray<UDMMaterialStageInput*>& LayerBlendTextureSampleSubStageInputs = LayerBlendTextureSampleSubStage->GetInputs();
409         Вызывает check(LayerBlendTextureSampleSubStageInputs.IsValidIndex(LayerBlendTextureSampleSubStageInputIdx))
411         Если (UDMMaterialStageInputValue* LayerBlendTextureInputValue = Cast<UDMMaterialStageInputValue>(LayerBlendTextureSampleSubStageInputs[LayerBlendTextureSampleSubStageInputIdx]))
413           Если (UDMMaterialValueTexture* LayerBlendTextureValue = Cast<UDMMaterialValueTexture>(LayerBlendTextureInputValue->GetValue()))
415             Если (LayerBlendTextureValue->GetClass() == BaseTextureValue->GetClass())
417               Если (GUndo)
419                 Вызывает LayerBlendTextureValue->Modify()
422               Вызывает LayerBlendTextureValue->SetValue(BaseTexture)
424             Иначе
426               Объявляет — UDMMaterialValueTexture* NewLayerBlendTextureValue = UDMMaterialValueTexture::CreateMaterialValueTexture(EditorOnlyData, BaseTextureValue->GetValue());
427               Вызывает check(NewLayerBlendTextureValue)
429               Вызывает LayerBlendTextureInputValue->SetValue(NewLayerBlendTextureValue)
431               Если (GUndo)
433                 Вызывает MaskStage->Modify()
437             Вызывает LayerBlend->SetMaskChannelOverride(EAvaColorChannel::Alpha)
439             Завершает вызов без значения
450 Если (GUndo)
452   Вызывает MaskStage->Modify()
455 Вызывает UDMMaterialStageInputExpression::ChangeStageInput_Expression(MaskStage, UDMMaterialStageExpressionTextureSample::StaticClass(), 2, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 1, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL)
459 Объявляет — UDMMaterialStageInputThroughput* InputThroughput = Cast<UDMMaterialStageInputThroughput>(MaskStage->GetInputs().Last());
460 Объявляет — UDMMaterialStageExpressionTextureSampleBase* MaskTextureSample = nullptr;
462 Если (InputThroughput)
464   Записывает в MaskTextureSample значение Cast<UDMMaterialStageExpressionTextureSampleBase>(InputThroughput->GetMaterialStageThroughput())
467 Если (!ensureMsgf(MaskTextureSample, TEXT("Failed, after trying really hard, to get a valid Texture Sample.")))
469   Завершает вызов без значения
472 Объявляет — UDMMaterialStage* MaskTextureSampleStage = MaskTextureSample->GetStage();
473 Вызывает check(MaskTextureSampleStage)
475 Вызывает UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( MaskTextureSampleStage, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, UDMMaterialValueTexture::StaticClass(), FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
483 Объявляет — UDMMaterialStageInputValue* NewInputValue = Cast<UDMMaterialStageInputValue>(MaskTextureSampleStage->GetInputs().Last());
484 Вызывает check(NewInputValue)
486 Объявляет — UDMMaterialValueTexture* NewInputTexture = Cast<UDMMaterialValueTexture>(NewInputValue->GetValue());
487 Вызывает check(NewInputTexture)
489 Вызывает NewInputTexture->SetValue(BaseTexture)
491 Вызывает LayerBlend->SetMaskChannelOverride(EAvaColorChannel::Alpha)
```

<a id="sym-877802"></a>

## UDMMaterialStageExpressionTextureSampleEdgeColor::UDMMaterialStageExpressionTextureSampleEdgeColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSampleEdgeColor.cpp, строка 17 · function

```
UDMMaterialStageExpressionTextureSampleEdgeColor::UDMMaterialStageExpressionTextureSampleEdgeColor()
```

AST · строки 17–33

```
18 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("EdgeColor", "Edge Color"), UMaterialExpressionTextureSample::StaticClass() )
23 Записывает в bInputRequired значение true
24 Записывает в bAllowNestedInputs значение true
26 Вызывает InputConnectors.Add({1, LOCTEXT("Texture", "Texture"), EDMValueType::VT_Texture})
27 Вызывает InputConnectors.Add({0, LOCTEXT("PixelUV", "Pixel UV"), EDMValueType::VT_Float2})
29 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionTextureSampleEdgeColor, EdgeLocation))
30 Записывает в EdgeLocation значение EDMEdgeLocation::TopLeft
32 Вызывает OutputConnectors.Add({0, LOCTEXT("ColorRGB", "Color (RGB)"), EDMValueType::VT_Float3_RGB})
```

<a id="sym-877803"></a>

## UDMMaterialStageExpressionTextureSampleEdgeColor::CanChangeInputType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSampleEdgeColor.cpp, строка 35 · function

```
bool UDMMaterialStageExpressionTextureSampleEdgeColor::CanChangeInputType(int32 InInputIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–38

```
37 Возвращает false
```

<a id="sym-877804"></a>

## UDMMaterialStageExpressionTextureSampleEdgeColor::AddDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSampleEdgeColor.cpp, строка 40 · function

```
void UDMMaterialStageExpressionTextureSampleEdgeColor::AddDefaultInput(int32 InInputIndex) const
```

AST · строки 40–61

```
42 Объявляет — UDMMaterialStage* Stage = GetStage();
43 Вызывает check(Stage)
45 Если (InInputIndex == 1)
47   Объявляет — UDMMaterialStageInputValue* InputValue = UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue(Stage, 1, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, EDMValueType::VT_Float2, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL);
50   Вызывает check(InputValue)
52   Объявляет — UDMMaterialValueFloat2* InputFloat2 = Cast<UDMMaterialValueFloat2>(InputValue->GetValue());
53   Вызывает check(InputFloat2)
55   Вызывает InputFloat2->SetDefaultValue(FVector2D::ZeroVector)
56   Вызывает InputFloat2->ApplyDefaultValue()
57   Завершает вызов без значения
60 Возвращает Super::AddDefaultInput(InInputIndex)
```

<a id="sym-877805"></a>

## UDMMaterialStageExpressionTextureSampleEdgeColor::AddExpressionProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSampleEdgeColor.cpp, строка 63 · function

```
void UDMMaterialStageExpressionTextureSampleEdgeColor::AddExpressionProperties(const TArray<UMaterialExpression * > & InExpressions) const
```

AST · строки 63–80

```
65 Вызывает Super::AddExpressionProperties(InExpressions)
67 Если (InExpressions.IsEmpty())
69   Завершает вызов без значения
72 Объявляет — UMaterialExpressionTextureSample* TextureSample = Cast<UMaterialExpressionTextureSample>(InExpressions[0]);
74 Если (!TextureSample)
76   Завершает вызов без значения
79 Записывает в TextureSample->SamplerSource значение ESamplerSourceMode::SSM_Clamp_WorldGroupSettings
```

<a id="sym-877806"></a>

## UDMMaterialStageExpressionTextureSampleEdgeColor::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSampleEdgeColor.cpp, строка 82 · function

```
void UDMMaterialStageExpressionTextureSampleEdgeColor::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

AST · строки 82–198

```
84 Объявляет — UDMMaterialStage* Stage = GetStage();
85 Вызывает check(Stage)
87 Если (!Stage->GetInputs().IsValidIndex(1))
89   Вызывает Super::Update(InSource, InUpdateType)
90   Завершает вызов без значения
93 Объявляет — UDMMaterialStageInputValue* InputValue = CastChecked<UDMMaterialStageInputValue>(Stage->GetInputs()[1]);
94 Объявляет — UDMMaterialValueFloat2* Float2 = CastChecked<UDMMaterialValueFloat2>(InputValue->GetValue());
96 Объявляет — const FVector2D& Float2Value = Float2->GetValue();
98 Объявляет — const bool bLeftX = FMath::IsNearlyEqual(Float2Value.X, 0.f);
99 Объявляет — const bool bCenterX = FMath::IsNearlyEqual(Float2Value.X, 0.5f);
100 Объявляет — const bool bRightX = FMath::IsNearlyEqual(Float2Value.X, 1.f);
102 Объявляет — const bool bTopY = FMath::IsNearlyEqual(Float2Value.Y, 0.f);
103 Объявляет — const bool bCenterY = FMath::IsNearlyEqual(Float2Value.Y, 0.5f);
104 Объявляет — const bool bBottomY = FMath::IsNearlyEqual(Float2Value.Y, 1.f);
106 Объявляет — const bool bIsValidX = bLeftX || bCenterX || bRightX;
107 Объявляет — const bool bIsValidY = bTopY || bCenterY || bBottomY;
109 Если (!bIsValidX || !bIsValidY)
111   Записывает в EdgeLocation значение EDMEdgeLocation::Custom
112   Вызывает Super::Update(InSource, InUpdateType | EDMUpdateType::Value)
113   Завершает вызов без значения
116 Объявляет — bool bChangedEdgeLocation = false;
118 Если (bTopY && bLeftX)
120   Если (EdgeLocation != EDMEdgeLocation::TopLeft)
122     Записывает в bChangedEdgeLocation значение true
123     Записывает в EdgeLocation значение EDMEdgeLocation::TopLeft
126 Иначе
126   Если (bTopY && bCenterX)
128     Если (EdgeLocation != EDMEdgeLocation::Top)
130       Записывает в bChangedEdgeLocation значение true
131       Записывает в EdgeLocation значение EDMEdgeLocation::Top
134   Иначе
134     Если (bTopY && bRightX)
136       Если (EdgeLocation != EDMEdgeLocation::TopRight)
138         Записывает в bChangedEdgeLocation значение true
139         Записывает в EdgeLocation значение EDMEdgeLocation::TopRight
142     Иначе
142       Если (bCenterY && bLeftX)
144         Если (EdgeLocation != EDMEdgeLocation::Left)
146           Записывает в bChangedEdgeLocation значение true
147           Записывает в EdgeLocation значение EDMEdgeLocation::Left
150       Иначе
150         Если (bCenterY && bCenterX)
152           Если (EdgeLocation != EDMEdgeLocation::Center)
154             Записывает в bChangedEdgeLocation значение true
155             Записывает в EdgeLocation значение EDMEdgeLocation::Center
158         Иначе
158           Если (bCenterY && bRightX)
160             Если (EdgeLocation != EDMEdgeLocation::Right)
162               Записывает в bChangedEdgeLocation значение true
163               Записывает в EdgeLocation значение EDMEdgeLocation::Right
166           Иначе
166             Если (bBottomY && bLeftX)
168               Если (EdgeLocation != EDMEdgeLocation::BottomLeft)
170                 Записывает в bChangedEdgeLocation значение true
171                 Записывает в EdgeLocation значение EDMEdgeLocation::BottomLeft
174             Иначе
174               Если (bBottomY && bCenterX)
176                 Если (EdgeLocation != EDMEdgeLocation::Bottom)
178                   Записывает в bChangedEdgeLocation значение true
179                   Записывает в EdgeLocation значение EDMEdgeLocation::Bottom
182               Иначе
182                 Если (bBottomY && bRightX)
184                   Если (EdgeLocation != EDMEdgeLocation::BottomRight)
186                     Записывает в bChangedEdgeLocation значение true
187                     Записывает в EdgeLocation значение EDMEdgeLocation::BottomRight
191 Если (bChangedEdgeLocation)
193   Вызывает Super::Update(InSource, InUpdateType | EDMUpdateType::Value)
194   Завершает вызов без значения
197 Вызывает Super::Update(InSource, InUpdateType)
```

<a id="sym-877807"></a>

## UDMMaterialStageExpressionTextureSampleEdgeColor::PreEditChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSampleEdgeColor.cpp, строка 200 · function

```
void UDMMaterialStageExpressionTextureSampleEdgeColor::PreEditChange(FEditPropertyChain & InPropertyAboutToChange)
```

Выполняет присваивание PreEditEdgeLocation из EdgeLocation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 200–203

```
202 Записывает в PreEditEdgeLocation значение EdgeLocation
```

<a id="sym-877808"></a>

## UDMMaterialStageExpressionTextureSampleEdgeColor::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSampleEdgeColor.cpp, строка 205 · function

```
void UDMMaterialStageExpressionTextureSampleEdgeColor::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 205–215

```
207 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
209 Объявляет — static const FName EdgeLocationName = GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionTextureSampleEdgeColor, EdgeLocation);
211 Если (InPropertyChangedEvent.MemberProperty && InPropertyChangedEvent.MemberProperty->GetFName() == EdgeLocationName)
213   Вызывает OnEdgeLocationChanged()
```

<a id="sym-877809"></a>

## UDMMaterialStageExpressionTextureSampleEdgeColor::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSampleEdgeColor.cpp, строка 217 · function

```
void UDMMaterialStageExpressionTextureSampleEdgeColor::CopyParametersFrom_Implementation(UObject * InOther)
```

AST · строки 217–221

```
219 Объявляет — UDMMaterialStageExpressionTextureSampleEdgeColor* OtherEdgeColor = CastChecked<UDMMaterialStageExpressionTextureSampleEdgeColor>(InOther);
220 Записывает в OtherEdgeColor->EdgeLocation значение EdgeLocation
```

<a id="sym-877810"></a>

## UDMMaterialStageExpressionTextureSampleEdgeColor::OnEdgeLocationChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETextureSampleEdgeColor.cpp, строка 223 · function

```
void UDMMaterialStageExpressionTextureSampleEdgeColor::OnEdgeLocationChanged()
```

AST · строки 223–300

```
225 Объявляет — UDMMaterialStage* Stage = GetStage();
226 Вызывает check(Stage)
227 Вызывает check(Stage->GetInputs().IsValidIndex(1))
229 Объявляет — UDMMaterialStageInputValue* InputValue = CastChecked<UDMMaterialStageInputValue>(Stage->GetInputs()[1]);
230 Объявляет — UDMMaterialValueFloat2* Float2 = CastChecked<UDMMaterialValueFloat2>(InputValue->GetValue());
232 Если (EdgeLocation != EDMEdgeLocation::Custom)
234   Объявляет — FVector2D Float2Value = FVector2D::ZeroVector;
236   Выбор ветви — switch (EdgeLocation)
238     Ветка EDMEdgeLocation::TopLeft
239       Записывает в Float2Value.X значение 0
240       Записывает в Float2Value.Y значение 0
241       Выходит из ближайшего цикла или switch — break;
243     Ветка EDMEdgeLocation::Top
244       Записывает в Float2Value.X значение 0.5
245       Записывает в Float2Value.Y значение 0
246       Выходит из ближайшего цикла или switch — break;
248     Ветка EDMEdgeLocation::TopRight
249       Записывает в Float2Value.X значение 1.f
250       Записывает в Float2Value.Y значение 0
251       Выходит из ближайшего цикла или switch — break;
253     Ветка EDMEdgeLocation::Left
254       Записывает в Float2Value.X значение 0
255       Записывает в Float2Value.Y значение 0.5
256       Выходит из ближайшего цикла или switch — break;
258     Ветка EDMEdgeLocation::Center
259       Записывает в Float2Value.X значение 0.5
260       Записывает в Float2Value.Y значение 0.5
261       Выходит из ближайшего цикла или switch — break;
263     Ветка EDMEdgeLocation::Right
264       Записывает в Float2Value.X значение 1.f
265       Записывает в Float2Value.Y значение 0.5
266       Выходит из ближайшего цикла или switch — break;
268     Ветка EDMEdgeLocation::BottomLeft
269       Записывает в Float2Value.X значение 0
270       Записывает в Float2Value.Y значение 1.f
271       Выходит из ближайшего цикла или switch — break;
273     Ветка EDMEdgeLocation::Bottom
274       Записывает в Float2Value.X значение 0.5
275       Записывает в Float2Value.Y значение 1.f
276       Выходит из ближайшего цикла или switch — break;
278     Ветка EDMEdgeLocation::BottomRight
279       Записывает в Float2Value.X значение 1.f
280       Записывает в Float2Value.Y значение 1.f
281       Выходит из ближайшего цикла или switch — break;
283     Ветка default
284       Вызывает checkNoEntry()
285       Выходит из ближайшего цикла или switch — break;
288   Вызывает Float2->SetValue(Float2Value)
289   Вызывает Float2->Update(this, EDMUpdateType::Value)
292 Если (EdgeLocation == EDMEdgeLocation::Custom || PreEditEdgeLocation == EDMEdgeLocation::Custom)
294   Вызывает Update(this, EDMUpdateType::Value | EDMUpdateType::RefreshDetailView)
296 Иначе
298   Вызывает Update(this, EDMUpdateType::Value)
```

<a id="sym-877811"></a>

## UDMMaterialStageExpressionTime::UDMMaterialStageExpressionTime

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETime.cpp, строка 10 · function

```
UDMMaterialStageExpressionTime::UDMMaterialStageExpressionTime()
```

AST · строки 10–19

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("Time", "Time"), UMaterialExpressionTime::StaticClass() )
16 Вызывает Menus.Add(EDMExpressionMenu::Time)
18 Вызывает OutputConnectors.Add({0, LOCTEXT("Time", "Time"), EDMValueType::VT_Float1})
```

<a id="sym-877812"></a>

## UDMMaterialStageExpressionTime::UDMMaterialStageExpressionTime

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETime.h, строка 14 · prototype

```
UDMMaterialStageExpressionTime::UDMMaterialStageExpressionTime()
```

[Разбор связанной реализации](symbols-0878.md#sym-877811)

<a id="sym-877813"></a>

## UDMMaterialStageExpressionTransform::UDMMaterialStageExpressionTransform

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETransform.cpp, строка 10 · function

```
UDMMaterialStageExpressionTransform::UDMMaterialStageExpressionTransform()
```

AST · строки 10–27

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("Transform", "Rotate About Axis"), UMaterialExpressionTransform::StaticClass() )
16 Записывает в bInputRequired значение true
18 Вызывает InputConnectors.Add({0, LOCTEXT("Position", "Position"), EDMValueType::VT_Float3_XYZ})
20 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionTransform, TransformSourceType))
21 Записывает в TransformSourceType значение EMaterialVectorCoordTransformSource::TRANSFORMSOURCE_World
23 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionTransform, TransformType))
24 Записывает в TransformType значение EMaterialVectorCoordTransform::TRANSFORM_World
26 Вызывает OutputConnectors.Add({0, LOCTEXT("TransformedPosition", "Transformed Position"), EDMValueType::VT_Float3_XYZ})
```

<a id="sym-877814"></a>

## UDMMaterialStageExpressionTransform::AddExpressionProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETransform.cpp, строка 29 · function

```
void UDMMaterialStageExpressionTransform::AddExpressionProperties(const TArray<UMaterialExpression * > & InExpressions) const
```

AST · строки 29–36

```
31 Вызывает check(InExpressions.Num() == 1)
33 Объявляет — UMaterialExpressionTransform* TransformExpression = Cast<UMaterialExpressionTransform>(InExpressions[0]);
34 Записывает в TransformExpression->TransformSourceType значение TransformSourceType
35 Записывает в TransformExpression->TransformType значение TransformType
```

<a id="sym-877815"></a>

## UDMMaterialStageExpressionTransform::UDMMaterialStageExpressionTransform

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETransform.h, строка 15 · prototype

```
UDMMaterialStageExpressionTransform::UDMMaterialStageExpressionTransform()
```

[Разбор связанной реализации](symbols-0878.md#sym-877813)

<a id="sym-877816"></a>

## UDMMaterialStageExpressionTransform::AddExpressionProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETransform.h, строка 17 · prototype

```
void UDMMaterialStageExpressionTransform::AddExpressionProperties(const TArray<UMaterialExpression * > & InExpressions) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877814)

<a id="sym-877817"></a>

## UDMMaterialStageExpressionTruncate::UDMMaterialStageExpressionTruncate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETruncate.cpp, строка 10 · function

```
UDMMaterialStageExpressionTruncate::UDMMaterialStageExpressionTruncate()
```

AST · строки 10–17

```
11 Инициализирует — : UDMMaterialStageExpressionMathBase( LOCTEXT("Truncate", "Truncate"), UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionTruncate")) )
16 Вызывает SetupInputs(1)
```

<a id="sym-877818"></a>

## UDMMaterialStageExpressionTruncate::UDMMaterialStageExpressionTruncate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSETruncate.h, строка 14 · prototype

```
UDMMaterialStageExpressionTruncate::UDMMaterialStageExpressionTruncate()
```

[Разбор связанной реализации](symbols-0878.md#sym-877817)

<a id="sym-877819"></a>

## UDMMaterialStageExpressionUVRotator::UDMMaterialStageExpressionUVRotator

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEUVRotator.cpp, строка 10 · function

```
UDMMaterialStageExpressionUVRotator::UDMMaterialStageExpressionUVRotator()
```

AST · строки 10–32

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("UVRotator", "UV Rotator"), UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionRotator")) )
16 Вызывает InputConnectors.Add({0, LOCTEXT("UV", "UV"), EDMValueType::VT_Float2})
17 Вызывает InputConnectors.Add({1, LOCTEXT("Time", "Time"), EDMValueType::VT_Float1})
19 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionUVRotator, CenterX))
20 Записывает в CenterX значение 0.5
22 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionUVRotator, CenterY))
23 Записывает в CenterY значение 0.5
25 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionUVRotator, Speed))
26 Записывает в Speed значение 1
28 Вызывает Menus.Add(EDMExpressionMenu::Texture)
29 Вызывает Menus.Add(EDMExpressionMenu::Time)
31 Вызывает OutputConnectors.Add({0, LOCTEXT("RotatedUV", "Rotated UV"), EDMValueType::VT_Float2})
```

<a id="sym-877820"></a>

## UDMMaterialStageExpressionUVRotator::AddDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEUVRotator.cpp, строка 34 · function

```
void UDMMaterialStageExpressionUVRotator::AddDefaultInput(int32 InInputIndex) const
```

AST · строки 34–42

```
36 Если (InInputIndex == 1)
38   Завершает вызов без значения
41 Вызывает UDMMaterialStageExpression::AddDefaultInput(InInputIndex)
```

<a id="sym-877821"></a>

## UDMMaterialStageExpressionUVRotator::AddExpressionProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEUVRotator.cpp, строка 44 · function

```
void UDMMaterialStageExpressionUVRotator::AddExpressionProperties(const TArray<UMaterialExpression * > & InExpressions) const
```

AST · строки 44–52

```
46 Вызывает check(InExpressions.Num() == 1)
48 Объявляет — UMaterialExpressionRotator* RotatorExpression = static_cast<UMaterialExpressionRotator*>(InExpressions[0]);
49 Записывает в RotatorExpression->CenterX значение CenterX
50 Записывает в RotatorExpression->CenterY значение CenterY
51 Записывает в RotatorExpression->Speed значение Speed
```

<a id="sym-877822"></a>

## UDMMaterialStageExpressionUVRotator::UDMMaterialStageExpressionUVRotator

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEUVRotator.h, строка 14 · prototype

```
UDMMaterialStageExpressionUVRotator::UDMMaterialStageExpressionUVRotator()
```

[Разбор связанной реализации](symbols-0878.md#sym-877819)

<a id="sym-877823"></a>

## UDMMaterialStageExpressionUVRotator::AddExpressionProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEUVRotator.h, строка 17 · prototype

```
void UDMMaterialStageExpressionUVRotator::AddExpressionProperties(const TArray<UMaterialExpression * > & InExpressions) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877821)

Комментарий исходника

```
~ Begin UDMMaterialStageSource
```

<a id="sym-877824"></a>

## UDMMaterialStageExpressionUVRotator::AddDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEUVRotator.h, строка 21 · prototype

```
void UDMMaterialStageExpressionUVRotator::AddDefaultInput(int32 InInputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877820)

Комментарий исходника

```
~ Begin UDMMaterialStageThroughput
```

<a id="sym-877825"></a>

## UDMMaterialStageExpressionUVRotator::SupportsLayerMaskTextureUVLink

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEUVRotator.h, строка 22 · function

```
bool UDMMaterialStageExpressionUVRotator::SupportsLayerMaskTextureUVLink() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-877826"></a>

## UDMMaterialStageExpressionUVRotator::GetLayerMaskTextureUVLinkInputIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEUVRotator.h, строка 23 · function

```
int32 UDMMaterialStageExpressionUVRotator::GetLayerMaskTextureUVLinkInputIndex() const
```

AST · строки 23–23

```
23 Возвращает 0
```

<a id="sym-877827"></a>

## UDMMaterialStageExpressionVertexColor::UDMMaterialStageExpressionVertexColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEVertexColor.cpp, строка 10 · function

```
UDMMaterialStageExpressionVertexColor::UDMMaterialStageExpressionVertexColor()
```

AST · строки 10–19

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("VertexColor", "Vertex Color"), UMaterialExpressionVertexColor::StaticClass() )
16 Вызывает Menus.Add(EDMExpressionMenu::Geometry)
18 Вызывает OutputConnectors.Add({0, LOCTEXT("Color", "Color"), EDMValueType::VT_Float4_RGBA})
```

<a id="sym-877828"></a>

## UDMMaterialStageExpressionVertexColor::UDMMaterialStageExpressionVertexColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEVertexColor.h, строка 14 · prototype

```
UDMMaterialStageExpressionVertexColor::UDMMaterialStageExpressionVertexColor()
```

[Разбор связанной реализации](symbols-0878.md#sym-877827)

<a id="sym-877829"></a>

## UDMMaterialStageExpressionVertexNormalWS::UDMMaterialStageExpressionVertexNormalWS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEVertexNormalWS.cpp, строка 10 · function

```
UDMMaterialStageExpressionVertexNormalWS::UDMMaterialStageExpressionVertexNormalWS()
```

AST · строки 10–20

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("VertexNormalWS", "Vertex Normal (WS)"), UMaterialExpressionVertexNormalWS::StaticClass() )
16 Вызывает Menus.Add(EDMExpressionMenu::Geometry)
17 Вызывает Menus.Add(EDMExpressionMenu::WorldSpace)
19 Вызывает OutputConnectors.Add({0, LOCTEXT("Normal", "Normal"), EDMValueType::VT_Float3_XYZ})
```

<a id="sym-877830"></a>

## UDMMaterialStageExpressionVertexNormalWS::UDMMaterialStageExpressionVertexNormalWS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEVertexNormalWS.h, строка 14 · prototype

```
UDMMaterialStageExpressionVertexNormalWS::UDMMaterialStageExpressionVertexNormalWS()
```

[Разбор связанной реализации](symbols-0878.md#sym-877829)

<a id="sym-877831"></a>

## UDMMaterialStageExpressionVertexTangentWS::UDMMaterialStageExpressionVertexTangentWS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEVertexTangentWS.cpp, строка 10 · function

```
UDMMaterialStageExpressionVertexTangentWS::UDMMaterialStageExpressionVertexTangentWS()
```

AST · строки 10–20

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("VertexTangentWS", "Vertex Tangent (WS)"), UMaterialExpressionVertexTangentWS::StaticClass() )
16 Вызывает Menus.Add(EDMExpressionMenu::Geometry)
17 Вызывает Menus.Add(EDMExpressionMenu::WorldSpace)
19 Вызывает OutputConnectors.Add({0, LOCTEXT("Tangent", "Tangent"), EDMValueType::VT_Float3_XYZ})
```

<a id="sym-877832"></a>

## UDMMaterialStageExpressionVertexTangentWS::UDMMaterialStageExpressionVertexTangentWS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEVertexTangentWS.h, строка 14 · prototype

```
UDMMaterialStageExpressionVertexTangentWS::UDMMaterialStageExpressionVertexTangentWS()
```

[Разбор связанной реализации](symbols-0878.md#sym-877831)

<a id="sym-877833"></a>

## UDMMaterialStageExpressionViewSize::UDMMaterialStageExpressionViewSize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEViewSize.cpp, строка 10 · function

```
UDMMaterialStageExpressionViewSize::UDMMaterialStageExpressionViewSize()
```

AST · строки 10–19

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("ViewSize", "ViewSize"), UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionViewSize")) )
16 Вызывает Menus.Add(EDMExpressionMenu::Other)
18 Вызывает OutputConnectors.Add({0, LOCTEXT("Size", "Size"), EDMValueType::VT_Float2})
```

<a id="sym-877834"></a>

## UDMMaterialStageExpressionViewSize::UDMMaterialStageExpressionViewSize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEViewSize.h, строка 14 · prototype

```
UDMMaterialStageExpressionViewSize::UDMMaterialStageExpressionViewSize()
```

[Разбор связанной реализации](symbols-0878.md#sym-877833)

<a id="sym-877835"></a>

## UDMMaterialStageExpressionWorldPosition::UDMMaterialStageExpressionWorldPosition

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPosition.cpp, строка 10 · function

```
UDMMaterialStageExpressionWorldPosition::UDMMaterialStageExpressionWorldPosition()
```

AST · строки 10–23

```
11 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("WorldPosition", "World Position"), UMaterialExpressionWorldPosition::StaticClass() )
16 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionWorldPosition, WorldPositionShaderOffset))
17 Записывает в WorldPositionShaderOffset значение EWorldPositionIncludedOffsets::WPT_Default
19 Вызывает Menus.Add(EDMExpressionMenu::Object)
20 Вызывает Menus.Add(EDMExpressionMenu::WorldSpace)
22 Вызывает OutputConnectors.Add({0, LOCTEXT("Position", "Position"), EDMValueType::VT_Float3_XYZ})
```

<a id="sym-877836"></a>

## UDMMaterialStageExpressionWorldPosition::AddExpressionProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPosition.cpp, строка 25 · function

```
void UDMMaterialStageExpressionWorldPosition::AddExpressionProperties(const TArray<UMaterialExpression * > & InExpressions) const
```

AST · строки 25–31

```
27 Вызывает check(InExpressions.Num() == 1)
29 Объявляет — UMaterialExpressionWorldPosition* WorldPositionExpression = Cast<UMaterialExpressionWorldPosition>(InExpressions[0]);
30 Записывает в WorldPositionExpression->WorldPositionShaderOffset значение WorldPositionShaderOffset
```

<a id="sym-877837"></a>

## UDMMaterialStageExpressionWorldPosition::UDMMaterialStageExpressionWorldPosition

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPosition.h, строка 15 · prototype

```
UDMMaterialStageExpressionWorldPosition::UDMMaterialStageExpressionWorldPosition()
```

[Разбор связанной реализации](symbols-0878.md#sym-877835)

<a id="sym-877838"></a>

## UDMMaterialStageExpressionWorldPosition::AddExpressionProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPosition.h, строка 17 · prototype

```
void UDMMaterialStageExpressionWorldPosition::AddExpressionProperties(const TArray<UMaterialExpression * > & InExpressions) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877836)

<a id="sym-877839"></a>

## UDMMaterialStageExpressionWorldPositionNoise::UDMMaterialStageExpressionWorldPositionNoise

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPositionNoise.cpp, строка 25 · function

```
UDMMaterialStageExpressionWorldPositionNoise::UDMMaterialStageExpressionWorldPositionNoise()
```

AST · строки 25–51

```
26 Инициализирует — : UDMMaterialStageExpression( LOCTEXT("UMaterialExpressionVectorNoise", "Noise"), UMaterialExpressionVectorNoise::StaticClass() ) , LocationType(EDMLocationType::World) , ShaderOffset(EWorldPositionIncludedOffsets::WPT_Default) , NoiseFunction(EVectorNoiseFunction::VNF_VectorALU) , Quality(1) , bTiling(false) , TileSize(300)
37 Записывает в bInputRequired значение true
38 Записывает в bAllowNestedInputs значение true
40 Вызывает InputConnectors.Add({1, LOCTEXT("Scale", "Scale"), EDMValueType::VT_Float3_XYZ})
41 Вызывает InputConnectors.Add({1, LOCTEXT("Offset", "Offset"), EDMValueType::VT_Float3_XYZ})
43 Вызывает OutputConnectors.Add({0, LOCTEXT("ColorRGB", "Color (RGB)"), EDMValueType::VT_Float3_RGB})
45 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionWorldPositionNoise, LocationType))
46 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionWorldPositionNoise, ShaderOffset))
47 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionWorldPositionNoise, NoiseFunction))
48 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionWorldPositionNoise, Quality))
49 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionWorldPositionNoise, bTiling))
50 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionWorldPositionNoise, TileSize))
```

<a id="sym-877840"></a>

## UDMMaterialStageExpressionWorldPositionNoise::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPositionNoise.cpp, строка 53 · function

```
void UDMMaterialStageExpressionWorldPositionNoise::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

AST · строки 53–105

```
55 Если (!IsComponentValid() || !IsComponentAdded())
57   Завершает вызов без значения
60 Вызывает check(MaterialExpressionClass.Get())
62 Если (InBuildState->HasStageSource(this))
64   Завершает вызов без значения
67 Объявляет — UMaterialExpressionWorldPosition* WorldPosition = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionWorldPosition>(UE_DM_NodeComment_Default);
68 Записывает в WorldPosition->WorldPositionShaderOffset значение ShaderOffset
70 Объявляет — UMaterialExpressionDivide* Divide = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionDivide>(UE_DM_NodeComment_Default);
72 Выбор ветви — switch (LocationType)
74   Ветка EDMLocationType::World
75     Вызывает WorldPosition->ConnectExpression(&Divide->A, 0)
76     Выходит из ближайшего цикла или switch — break;
78   Ветка EDMLocationType::Actor
81     Объявляет — TSubclassOf<UMaterialExpression> ActorPositionWSClass = FindClass("MaterialExpressionActorPositionWS");
82     Объявляет — UMaterialExpression* ActorPositionWS = InBuildState->GetBuildUtils().CreateExpression(ActorPositionWSClass, UE_DM_NodeComment_Default);
84     Объявляет — UMaterialExpressionSubtract* Subtract = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionSubtract>(UE_DM_NodeComment_Default);
85     Вызывает WorldPosition->ConnectExpression(&Subtract->A, 0)
86     Вызывает ActorPositionWS->ConnectExpression(&Subtract->B, 0)
87     Вызывает Subtract->ConnectExpression(&Divide->A, 0)
89     Выходит из ближайшего цикла или switch — break;
93 Объявляет — UMaterialExpressionAdd* Add = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionAdd>(UE_DM_NodeComment_Default);
94 Вызывает Divide->ConnectExpression(&Add->A, 0)
96 Объявляет — UMaterialExpressionVectorNoise* VectorNoise = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionVectorNoise>(UE_DM_NodeComment_Default);
97 Записывает в VectorNoise->NoiseFunction значение NoiseFunction
98 Записывает в VectorNoise->Quality значение FMath::Clamp(Quality, 1, 4)
99 Записывает в VectorNoise->bTiling значение bTiling ? 1 : 0
100 Записывает в VectorNoise->TileSize значение TileSize
102 Вызывает Add->ConnectExpression(&VectorNoise->Position, 0)
104 Вызывает InBuildState->AddStageSourceExpressions(this, {WorldPosition, Divide, Add, VectorNoise})
```

<a id="sym-877841"></a>

## UDMMaterialStageExpressionWorldPositionNoise::SetLocationType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPositionNoise.cpp, строка 107 · function

```
void UDMMaterialStageExpressionWorldPositionNoise::SetLocationType(EDMLocationType InLocationType)
```

AST · строки 107–117

```
109 Если (LocationType == InLocationType)
111   Завершает вызов без значения
114 Записывает в LocationType значение InLocationType
116 Вызывает Update(this, EDMUpdateType::Structure)
```

<a id="sym-877842"></a>

## UDMMaterialStageExpressionWorldPositionNoise::SetShaderOffset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPositionNoise.cpp, строка 119 · function

```
void UDMMaterialStageExpressionWorldPositionNoise::SetShaderOffset(EWorldPositionIncludedOffsets InShaderOffset)
```

AST · строки 119–129

```
121 Если (ShaderOffset == InShaderOffset)
123   Завершает вызов без значения
126 Записывает в ShaderOffset значение InShaderOffset
128 Вызывает Update(this, EDMUpdateType::Structure)
```

<a id="sym-877843"></a>

## UDMMaterialStageExpressionWorldPositionNoise::SetNoiseFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPositionNoise.cpp, строка 131 · function

```
void UDMMaterialStageExpressionWorldPositionNoise::SetNoiseFunction(EVectorNoiseFunction InNoiseFunction)
```

AST · строки 131–141

```
133 Если (NoiseFunction == InNoiseFunction)
135   Завершает вызов без значения
138 Записывает в NoiseFunction значение InNoiseFunction
140 Вызывает Update(this, EDMUpdateType::Structure)
```

<a id="sym-877844"></a>

## UDMMaterialStageExpressionWorldPositionNoise::SetQuality

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPositionNoise.cpp, строка 143 · function

```
void UDMMaterialStageExpressionWorldPositionNoise::SetQuality(int32 InQuality)
```

AST · строки 143–153

```
145 Если (Quality == InQuality)
147   Завершает вызов без значения
150 Записывает в Quality значение InQuality
152 Вызывает Update(this, EDMUpdateType::Structure)
```

<a id="sym-877845"></a>

## UDMMaterialStageExpressionWorldPositionNoise::SetTiling

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPositionNoise.cpp, строка 155 · function

```
void UDMMaterialStageExpressionWorldPositionNoise::SetTiling(bool bInTiling)
```

AST · строки 155–165

```
157 Если (bTiling == bInTiling)
159   Завершает вызов без значения
162 Записывает в bTiling значение bInTiling
164 Вызывает Update(this, EDMUpdateType::Structure)
```

<a id="sym-877846"></a>

## UDMMaterialStageExpressionWorldPositionNoise::SetTileSize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPositionNoise.cpp, строка 167 · function

```
void UDMMaterialStageExpressionWorldPositionNoise::SetTileSize(int32 InTileSize)
```

AST · строки 167–177

```
169 Если (TileSize == InTileSize)
171   Завершает вызов без значения
174 Записывает в TileSize значение InTileSize
176 Вызывает Update(this, EDMUpdateType::Structure)
```

<a id="sym-877847"></a>

## UDMMaterialStageExpressionWorldPositionNoise::AddDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPositionNoise.cpp, строка 179 · function

```
void UDMMaterialStageExpressionWorldPositionNoise::AddDefaultInput(int32 InInputIndex) const
```

AST · строки 179–220

```
181 Вызывает Super::AddDefaultInput(InInputIndex)
183 Объявляет — UDMMaterialStage* Stage = GetStage();
184 Вызывает check(Stage)
186 Выбор ветви — switch (InInputIndex)
189   Ветка 0
191     Объявляет — UDMMaterialStageInputValue* InputValue = Cast<UDMMaterialStageInputValue>(Stage->GetInputs().Last());
192     Вызывает check(InputValue)
194     Объявляет — UDMMaterialValueFloat3XYZ* Float3Value = Cast<UDMMaterialValueFloat3XYZ>(InputValue->GetValue());
195     Вызывает check(Float3Value)
197     Вызывает Float3Value->SetDefaultValue({1.f, 10.f, 10.f})
198     Вызывает Float3Value->ApplyDefaultValue()
199     Выходит из ближайшего цикла или switch — break;
203   Ветка 1
205     Объявляет — UDMMaterialStageInputValue* InputValue = Cast<UDMMaterialStageInputValue>(Stage->GetInputs().Last());
206     Вызывает check(InputValue)
208     Объявляет — UDMMaterialValueFloat3XYZ* Float3Value = Cast<UDMMaterialValueFloat3XYZ>(InputValue->GetValue());
209     Вызывает check(Float3Value)
211     Вызывает Float3Value->SetDefaultValue({0.f, 0.f, 0.f})
212     Вызывает Float3Value->ApplyDefaultValue()
213     Выходит из ближайшего цикла или switch — break;
216   Ветка default
218     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-877848"></a>

## UDMMaterialStageExpressionWorldPositionNoise::GetExpressionForInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPositionNoise.cpp, строка 222 · function

```
UMaterialExpression * UDMMaterialStageExpressionWorldPositionNoise::GetExpressionForInput(const TArray<UMaterialExpression * > & InStageSourceExpressions,int32 InInputIndex,int32 InExpressionInputIndex)
```

AST · строки 222–245

```
225 Выбор ветви — switch (InInputIndex)
228   Ветка 0
229     Если (InStageSourceExpressions.IsValidIndex(1))
231       Возвращает InStageSourceExpressions[1]
233     Выходит из ближайшего цикла или switch — break;
236   Ветка 1
237     Если (InStageSourceExpressions.IsValidIndex(2))
239       Возвращает InStageSourceExpressions[2]
241     Выходит из ближайшего цикла или switch — break;
244 Возвращает Super::GetExpressionForInput(InStageSourceExpressions, InInputIndex, InExpressionInputIndex)
```

<a id="sym-877849"></a>

## UDMMaterialStageExpressionWorldPositionNoise::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPositionNoise.cpp, строка 247 · function

```
void UDMMaterialStageExpressionWorldPositionNoise::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 247–269

```
249 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
251 Объявляет — static const FName LocationTypeName = GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionWorldPositionNoise, LocationType);
252 Объявляет — static const FName ShaderOffsetName = GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionWorldPositionNoise, ShaderOffset);
253 Объявляет — static const FName NoiseFunctionName = GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionWorldPositionNoise, NoiseFunction);
254 Объявляет — static const FName QualityName = GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionWorldPositionNoise, Quality);
255 Объявляет — static const FName TilingName = GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionWorldPositionNoise, bTiling);
256 Объявляет — static const FName TileSizeName = GET_MEMBER_NAME_CHECKED(UDMMaterialStageExpressionWorldPositionNoise, TileSize);
258 Объявляет — const FName PropertyName = InPropertyChangedEvent.GetMemberPropertyName();
260 Если (PropertyName == LocationTypeName || PropertyName == ShaderOffsetName || PropertyName == NoiseFunctionName || PropertyName == QualityName || PropertyName == TilingName || PropertyName == TileSizeName)
267   Вызывает Update(this, EDMUpdateType::Structure)
```

<a id="sym-877850"></a>

## UDMMaterialStageExpressionWorldPositionNoise::UDMMaterialStageExpressionWorldPositionNoise

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPositionNoise.h, строка 18 · prototype

```
UDMMaterialStageExpressionWorldPositionNoise::UDMMaterialStageExpressionWorldPositionNoise()
```

[Разбор связанной реализации](symbols-0878.md#sym-877839)

<a id="sym-877851"></a>

## UDMMaterialStageExpressionWorldPositionNoise::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPositionNoise.h, строка 21 · prototype

```
void UDMMaterialStageExpressionWorldPositionNoise::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877840)

Комментарий исходника

```
~ Begin UDMMaterialStageExpression
```

<a id="sym-877852"></a>

## UDMMaterialStageExpressionWorldPositionNoise::GetLocationType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPositionNoise.h, строка 25 · function

```
EDMLocationType UDMMaterialStageExpressionWorldPositionNoise::GetLocationType() const
```

AST · строки 25–25

```
25 Возвращает LocationType
```

<a id="sym-877853"></a>

## UDMMaterialStageExpressionWorldPositionNoise::SetLocationType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPositionNoise.h, строка 28 · prototype

```
void UDMMaterialStageExpressionWorldPositionNoise::SetLocationType(EDMLocationType InLocationType)
```

[Разбор связанной реализации](symbols-0878.md#sym-877841)

<a id="sym-877854"></a>

## UDMMaterialStageExpressionWorldPositionNoise::GetShaderOffset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPositionNoise.h, строка 31 · function

```
TEnumAsByte<EWorldPositionIncludedOffsets> UDMMaterialStageExpressionWorldPositionNoise::GetShaderOffset() const
```

AST · строки 31–31

```
31 Возвращает ShaderOffset
```

<a id="sym-877855"></a>

## UDMMaterialStageExpressionWorldPositionNoise::SetShaderOffset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPositionNoise.h, строка 34 · prototype

```
void UDMMaterialStageExpressionWorldPositionNoise::SetShaderOffset(EWorldPositionIncludedOffsets InShaderOffset)
```

[Разбор связанной реализации](symbols-0878.md#sym-877842)

<a id="sym-877856"></a>

## UDMMaterialStageExpressionWorldPositionNoise::GetNoiseFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPositionNoise.h, строка 37 · function

```
TEnumAsByte<EVectorNoiseFunction> UDMMaterialStageExpressionWorldPositionNoise::GetNoiseFunction() const
```

AST · строки 37–37

```
37 Возвращает NoiseFunction
```

<a id="sym-877857"></a>

## UDMMaterialStageExpressionWorldPositionNoise::SetNoiseFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPositionNoise.h, строка 40 · prototype

```
void UDMMaterialStageExpressionWorldPositionNoise::SetNoiseFunction(EVectorNoiseFunction InNoiseFunction)
```

[Разбор связанной реализации](symbols-0878.md#sym-877843)

<a id="sym-877858"></a>

## UDMMaterialStageExpressionWorldPositionNoise::GetQuality

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPositionNoise.h, строка 43 · function

```
int32 UDMMaterialStageExpressionWorldPositionNoise::GetQuality() const
```

AST · строки 43–43

```
43 Возвращает Quality
```

<a id="sym-877859"></a>

## UDMMaterialStageExpressionWorldPositionNoise::SetQuality

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPositionNoise.h, строка 46 · prototype

```
void UDMMaterialStageExpressionWorldPositionNoise::SetQuality(int32 InQuality)
```

[Разбор связанной реализации](symbols-0878.md#sym-877844)

<a id="sym-877860"></a>

## UDMMaterialStageExpressionWorldPositionNoise::GetTiling

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPositionNoise.h, строка 49 · function

```
bool UDMMaterialStageExpressionWorldPositionNoise::GetTiling() const
```

AST · строки 49–49

```
49 Возвращает bTiling
```

<a id="sym-877861"></a>

## UDMMaterialStageExpressionWorldPositionNoise::SetTiling

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPositionNoise.h, строка 52 · prototype

```
void UDMMaterialStageExpressionWorldPositionNoise::SetTiling(bool bInTiling)
```

[Разбор связанной реализации](symbols-0878.md#sym-877845)

<a id="sym-877862"></a>

## UDMMaterialStageExpressionWorldPositionNoise::GetTileSize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPositionNoise.h, строка 55 · function

```
int32 UDMMaterialStageExpressionWorldPositionNoise::GetTileSize() const
```

AST · строки 55–55

```
55 Возвращает TileSize
```

<a id="sym-877863"></a>

## UDMMaterialStageExpressionWorldPositionNoise::SetTileSize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPositionNoise.h, строка 58 · prototype

```
void UDMMaterialStageExpressionWorldPositionNoise::SetTileSize(int32 InTileSize)
```

[Разбор связанной реализации](symbols-0878.md#sym-877846)

<a id="sym-877864"></a>

## UDMMaterialStageExpressionWorldPositionNoise::AddDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPositionNoise.h, строка 61 · prototype

```
void UDMMaterialStageExpressionWorldPositionNoise::AddDefaultInput(int32 InInputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877847)

Комментарий исходника

```
~ Begin UDMMaterialStageThroughput
```

<a id="sym-877865"></a>

## UDMMaterialStageExpressionWorldPositionNoise::GetExpressionForInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPositionNoise.h, строка 62 · prototype

```
UMaterialExpression * UDMMaterialStageExpressionWorldPositionNoise::GetExpressionForInput(const TArray<UMaterialExpression * > & InStageSourceExpressions,int32 InInputIndex,int32 InExpressionInputIndex)
```

[Разбор связанной реализации](symbols-0878.md#sym-877848)

<a id="sym-877866"></a>

## UDMMaterialStageExpressionWorldPositionNoise::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageExpressions/DMMSEWorldPositionNoise.h, строка 66 · prototype

```
void UDMMaterialStageExpressionWorldPositionNoise::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0878.md#sym-877849)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-877867"></a>

## UDMMaterialStageGradientLinear::UDMMaterialStageGradientLinear

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageGradients/DMMSGLinear.cpp, строка 26 · function

```
UDMMaterialStageGradientLinear::UDMMaterialStageGradientLinear()
```

AST · строки 26–33

```
27 Инициализирует — : UDMMaterialStageGradient(LOCTEXT("GradientLinear", "Linear Gradient")) , Tiling(ELinearGradientTileType::NoTile)
30 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialStageGradientLinear, Tiling))
32 Записывает в MaterialFunction значение GetMaterialFunctionForTilingType(Tiling)
```

<a id="sym-877868"></a>

## UDMMaterialStageGradientLinear::SetTilingType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageGradients/DMMSGLinear.cpp, строка 35 · function

```
void UDMMaterialStageGradientLinear::SetTilingType(ELinearGradientTileType InType)
```

AST · строки 35–45

```
37 Если (Tiling == InType)
39   Завершает вызов без значения
42 Записывает в Tiling значение InType
44 Вызывает OnTilingChanged()
```

<a id="sym-877869"></a>

## UDMMaterialStageGradientLinear::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageGradients/DMMSGLinear.cpp, строка 47 · function

```
void UDMMaterialStageGradientLinear::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 47–57

```
49 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
51 Объявляет — const FName MemberName = PropertyChangedEvent.GetMemberPropertyName();
53 Если (MemberName == GET_MEMBER_NAME_CHECKED(UDMMaterialStageGradientLinear, Tiling))
55   Вызывает OnTilingChanged()
```

<a id="sym-877870"></a>

## UDMMaterialStageGradientLinear::PostEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageGradients/DMMSGLinear.cpp, строка 59 · function

```
void UDMMaterialStageGradientLinear::PostEditUndo()
```

AST · строки 59–64

```
61 Вызывает Super::PostEditUndo()
63 Вызывает SetMaterialFunction(GetMaterialFunctionForTilingType(Tiling))
```

<a id="sym-877871"></a>

## UDMMaterialStageGradientLinear::GetMaterialFunctionForTilingType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageGradients/DMMSGLinear.cpp, строка 66 · function

```
UMaterialFunctionInterface * UDMMaterialStageGradientLinear::GetMaterialFunctionForTilingType(ELinearGradientTileType) const
```

AST · строки 66–82

```
68 Выбор ветви — switch (Tiling)
70   Ветка ELinearGradientTileType::NoTile
71     Возвращает LinearGradientNoTileFunction.LoadSynchronous()
73   Ветка ELinearGradientTileType::Tile
74     Возвращает LinearGradientTileFunction.LoadSynchronous()
76   Ветка ELinearGradientTileType::TileAndMirror
77     Возвращает LinearGradientTileAndMirrorFunction.LoadSynchronous()
79   Ветка default
80     Возвращает UDMMaterialStageFunction::NoOp.LoadSynchronous()
```

<a id="sym-877872"></a>

## UDMMaterialStageGradientLinear::OnTilingChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageGradients/DMMSGLinear.cpp, строка 84 · function

```
void UDMMaterialStageGradientLinear::OnTilingChanged()
```

AST · строки 84–92

```
86 Объявляет — const bool bWasUpdateCalled = SetMaterialFunction(GetMaterialFunctionForTilingType(Tiling));
88 Если (!bWasUpdateCalled)
90   Вызывает Update(this, EDMUpdateType::Structure)
```

<a id="sym-877873"></a>

## UDMMaterialStageGradientRadial::UDMMaterialStageGradientRadial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageGradients/DMMSGRadial.cpp, строка 16 · function

```
UDMMaterialStageGradientRadial::UDMMaterialStageGradientRadial()
```

AST · строки 16–20

```
17 Инициализирует — : UDMMaterialStageGradient(LOCTEXT("GradientRadial", "Radial Gradient"))
19 Записывает в MaterialFunction значение RadialGradientFunction.LoadSynchronous()
```

<a id="sym-877874"></a>

## UDMMaterialStageInputExpression::CreateStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIExpression.cpp, строка 15 · function

```
UDMMaterialStage * UDMMaterialStageInputExpression::CreateStage(TSubclassOf<UDMMaterialStageExpression> InMaterialStageExpressionClass,UDMMaterialLayerObject * InLayer)
```

AST · строки 15–33

```
17 Вызывает check(InMaterialStageExpressionClass)
19 Вызывает GetAvailableInputExpressions()
20 Вызывает check(InputExpressions.Contains(TStrongObjectPtr<UClass>(InMaterialStageExpressionClass.Get())))
22 Объявляет — const FDMUpdateGuard Guard;
24 Объявляет — UDMMaterialStage* NewStage = UDMMaterialStage::CreateMaterialStage(InLayer);
26 Объявляет — UDMMaterialStageInputExpression* InputExpression = NewObject<UDMMaterialStageInputExpression>(NewStage, NAME_None, RF_Transactional);
27 Вызывает check(InputExpression)
28 Вызывает InputExpression->SetMaterialStageExpressionClass(InMaterialStageExpressionClass)
30 Вызывает NewStage->SetSource(InputExpression)
32 Возвращает NewStage
```

<a id="sym-877875"></a>

## UDMMaterialStageInputExpression::SetMaterialStageExpressionClass

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIExpression.cpp, строка 35 · function

```
void UDMMaterialStageInputExpression::SetMaterialStageExpressionClass(TSubclassOf<UDMMaterialStageExpression> InMaterialStageExpressionClass)
```

Передаёт управление SetMaterialStageThroughputClass с аргументами InMaterialStageExpressionClass. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает SetMaterialStageThroughputClass(InMaterialStageExpressionClass)
```

<a id="sym-877876"></a>

## UDMMaterialStageInputExpression::GetMaterialStageExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIExpression.cpp, строка 40 · function

```
UDMMaterialStageExpression * UDMMaterialStageInputExpression::GetMaterialStageExpression() const
```

AST · строки 40–43

```
42 Возвращает Cast<UDMMaterialStageExpression>(GetMaterialStageThroughput())
```

<a id="sym-877877"></a>

## UDMMaterialStageInputExpression::GetAvailableInputExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIExpression.cpp, строка 45 · function

```
const TArray<TStrongObjectPtr<UClass>> & UDMMaterialStageInputExpression::GetAvailableInputExpressions()
```

Границы Ctags · строки 45–53

```
47 Если (InputExpressions.IsEmpty())
49   Вызывает GenerateExpressionList()
52 Возвращает InputExpressions
```

<a id="sym-877878"></a>

## UDMMaterialStageInputExpression::ChangeStageSource_Expression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIExpression.cpp, строка 55 · function

```
UDMMaterialStageInputExpression * UDMMaterialStageInputExpression::ChangeStageSource_Expression(UDMMaterialStage * InStage,TSubclassOf<UDMMaterialStageExpression> InExpressionClass)
```

AST · строки 55–76

```
58 Вызывает check(InStage)
60 Если (!InStage->CanChangeSource())
62   Возвращает nullptr
65 Вызывает check(InExpressionClass)
66 Вызывает check(!InExpressionClass->HasAnyClassFlags(UE::DynamicMaterial::InvalidClassFlags))
68 Объявляет — UDMMaterialStageInputExpression* NewInputExpression = InStage->ChangeSource<UDMMaterialStageInputExpression>( [InExpressionClass](UDMMaterialStage* InStage, UDMMaterialStageSource* InNewSource) { const FDMUpdateGuard Guard; CastChecked<UDMMaterialStageInputExpression>(InNewSource)->SetMaterialStageExpressionClass(InExpressionClass); });
75 Возвращает NewInputExpression
```

<a id="sym-877879"></a>

## UDMMaterialStageInputExpression::ChangeStageSource_Expression::__anon33e2a66f0102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIExpression.cpp, строка 70 · function

```
UDMMaterialStageInputExpression::ChangeStageSource_Expression::__anon33e2a66f0102(UDMMaterialStage* InStage, UDMMaterialStageSource* InNewSource)
```

Лямбда AST · строки 70–73

```
69 Захват лямбды — [InExpressionClass]
71 Объявляет — const FDMUpdateGuard Guard;
72 Вызывает CastChecked<UDMMaterialStageInputExpression>(InNewSource)->SetMaterialStageExpressionClass(InExpressionClass)
```

<a id="sym-877880"></a>

## UDMMaterialStageInputExpression::ChangeStageInput_Expression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIExpression.cpp, строка 78 · function

```
UDMMaterialStageInputExpression * UDMMaterialStageInputExpression::ChangeStageInput_Expression(UDMMaterialStage * InStage,TSubclassOf<UDMMaterialStageExpression> InExpressionClass,int32 InInputIdx,int32 InInputChannel,int32 InOutputIdx,int32 InOutputChannel)
```

AST · строки 78–100

```
82 Вызывает check(InStage)
84 Объявляет — UDMMaterialStageSource* Source = InStage->GetSource();
85 Вызывает check(Source)
87 Вызывает check(InExpressionClass)
88 Вызывает check(!InExpressionClass->HasAnyClassFlags(UE::DynamicMaterial::InvalidClassFlags))
90 Объявляет — UDMMaterialStageInputExpression* NewInputExpression = InStage->ChangeInput<UDMMaterialStageInputExpression>( InInputIdx, InInputChannel, InOutputIdx, InOutputChannel, [InExpressionClass](UDMMaterialStage* InStage, UDMMaterialStageInput* InNewInput) { const FDMUpdateGuard Guard; CastChecked<UDMMaterialStageInputExpression>(InNewInput)->SetMaterialStageExpressionClass(InExpressionClass); } );
99 Возвращает NewInputExpression
```

<a id="sym-877881"></a>

## UDMMaterialStageInputExpression::ChangeStageInput_Expression::__anon33e2a66f0202

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIExpression.cpp, строка 93 · function

```
UDMMaterialStageInputExpression::ChangeStageInput_Expression::__anon33e2a66f0202(UDMMaterialStage* InStage, UDMMaterialStageInput* InNewInput)
```

Лямбда AST · строки 93–96

```
92 Захват лямбды — [InExpressionClass]
94 Объявляет — const FDMUpdateGuard Guard;
95 Вызывает CastChecked<UDMMaterialStageInputExpression>(InNewInput)->SetMaterialStageExpressionClass(InExpressionClass)
```

<a id="sym-877882"></a>

## UDMMaterialStageInputExpression::GetMaterialStageExpressionClass

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIExpression.cpp, строка 102 · function

```
TSubclassOf<UDMMaterialStageExpression> UDMMaterialStageInputExpression::GetMaterialStageExpressionClass() const
```

AST · строки 102–105

```
104 Возвращает TSubclassOf<UDMMaterialStageExpression>(GetMaterialStageThroughputClass())
```

<a id="sym-877883"></a>

## UDMMaterialStageInputExpression::GenerateExpressionList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIExpression.cpp, строка 107 · function

```
void UDMMaterialStageInputExpression::GenerateExpressionList()
```

AST · строки 107–124

```
109 Вызывает InputExpressions.Empty()
111 Объявляет — const TArray<TStrongObjectPtr<UClass>>& SourceList = UDMMaterialStageExpression::GetAvailableSourceExpressions();
113 Перебор — for (const TStrongObjectPtr<UClass>& SourceClass : SourceList)
115   Объявляет — UDMMaterialStageExpression* StageExpressionCDO = CastChecked<UDMMaterialStageExpression>(SourceClass->GetDefaultObject(true));
117   Если (StageExpressionCDO->IsInputRequired())
119     Переходит к следующей итерации — continue;
122   Вызывает InputExpressions.Add(SourceClass)
```

<a id="sym-877884"></a>

## UDMMaterialStageInputFunction::CreateStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIFunction.cpp, строка 10 · function

```
UDMMaterialStage * UDMMaterialStageInputFunction::CreateStage(UDMMaterialLayerObject * InLayer)
```

AST · строки 10–24

```
12 Объявляет — const FDMUpdateGuard Guard;
14 Объявляет — UDMMaterialStage* NewStage = UDMMaterialStage::CreateMaterialStage(InLayer);
16 Объявляет — UDMMaterialStageInputFunction* InputFunction = NewObject<UDMMaterialStageInputFunction>(NewStage, NAME_None, RF_Transactional);
17 Вызывает check(InputFunction)
19 Вызывает InputFunction->Init()
21 Вызывает NewStage->SetSource(InputFunction)
23 Возвращает NewStage
```

<a id="sym-877885"></a>

## UDMMaterialStageInputFunction::ChangeStageSource_Function

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIFunction.cpp, строка 26 · function

```
UDMMaterialStageInputFunction * UDMMaterialStageInputFunction::ChangeStageSource_Function(UDMMaterialStage * InStage,UMaterialFunctionInterface * InMaterialFunction)
```

AST · строки 26–48

```
29 Вызывает check(InStage)
31 Если (!InStage->CanChangeSource())
33   Возвращает nullptr
36 Вызывает check(InMaterialFunction)
38 Объявляет — UDMMaterialStageInputFunction* NewInputFunction = InStage->ChangeSource<UDMMaterialStageInputFunction>( [InMaterialFunction](UDMMaterialStage* InStage, UDMMaterialStageSource* InNewSource) { const FDMUpdateGuard Guard; UDMMaterialStageInputFunction* NewFunction = CastChecked<UDMMaterialStageInputFunction>(InNewSource); NewFunction->Init(); NewFunction->SetMaterialFunction(InMaterialFunction); });
47 Возвращает NewInputFunction
```

<a id="sym-877886"></a>

## UDMMaterialStageInputFunction::ChangeStageSource_Function::__anon265e0ae50102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIFunction.cpp, строка 40 · function

```
UDMMaterialStageInputFunction::ChangeStageSource_Function::__anon265e0ae50102(UDMMaterialStage* InStage, UDMMaterialStageSource* InNewSource)
```

Лямбда AST · строки 40–45

```
39 Захват лямбды — [InMaterialFunction]
41 Объявляет — const FDMUpdateGuard Guard;
42 Объявляет — UDMMaterialStageInputFunction* NewFunction = CastChecked<UDMMaterialStageInputFunction>(InNewSource);
43 Вызывает NewFunction->Init()
44 Вызывает NewFunction->SetMaterialFunction(InMaterialFunction)
```

<a id="sym-877887"></a>

## UDMMaterialStageInputFunction::ChangeStageInput_Function

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIFunction.cpp, строка 50 · function

```
UDMMaterialStageInputFunction * UDMMaterialStageInputFunction::ChangeStageInput_Function(UDMMaterialStage * InStage,UMaterialFunctionInterface * InMaterialFunction,int32 InInputIdx,int32 InInputChannel,int32 InOutputIdx,int32 InOutputChannel)
```

AST · строки 50–73

```
54 Вызывает check(InStage)
56 Объявляет — UDMMaterialStageSource* Source = InStage->GetSource();
57 Вызывает check(Source)
59 Вызывает check(InMaterialFunction)
61 Объявляет — UDMMaterialStageInputFunction* NewInputFunction = InStage->ChangeInput<UDMMaterialStageInputFunction>( InInputIdx, InInputChannel, InOutputIdx, InOutputChannel, [InMaterialFunction](UDMMaterialStage* InStage, UDMMaterialStageInput* InNewInput) { const FDMUpdateGuard Guard; UDMMaterialStageInputFunction* NewFunction = CastChecked<UDMMaterialStageInputFunction>(InNewInput); NewFunction->Init(); NewFunction->SetMaterialFunction(InMaterialFunction); } );
72 Возвращает NewInputFunction
```

<a id="sym-877888"></a>

## UDMMaterialStageInputFunction::ChangeStageInput_Function::__anon265e0ae50202

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIFunction.cpp, строка 64 · function

```
UDMMaterialStageInputFunction::ChangeStageInput_Function::__anon265e0ae50202(UDMMaterialStage* InStage, UDMMaterialStageInput* InNewInput)
```

Лямбда AST · строки 64–69

```
63 Захват лямбды — [InMaterialFunction]
65 Объявляет — const FDMUpdateGuard Guard;
66 Объявляет — UDMMaterialStageInputFunction* NewFunction = CastChecked<UDMMaterialStageInputFunction>(InNewInput);
67 Вызывает NewFunction->Init()
68 Вызывает NewFunction->SetMaterialFunction(InMaterialFunction)
```

<a id="sym-877889"></a>

## UDMMaterialStageInputFunction::Init

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIFunction.cpp, строка 75 · function

```
void UDMMaterialStageInputFunction::Init()
```

AST · строки 75–78

```
77 Вызывает SetMaterialStageThroughputClass(UDMMaterialStageFunction::StaticClass())
```

<a id="sym-877890"></a>

## UDMMaterialStageInputFunction::GetMaterialStageFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIFunction.cpp, строка 80 · function

```
UDMMaterialStageFunction * UDMMaterialStageInputFunction::GetMaterialStageFunction() const
```

AST · строки 80–83

```
82 Возвращает Cast<UDMMaterialStageFunction>(GetMaterialStageThroughput())
```

<a id="sym-877891"></a>

## UDMMaterialStageInputFunction::GetMaterialFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIFunction.cpp, строка 85 · function

```
UMaterialFunctionInterface * UDMMaterialStageInputFunction::GetMaterialFunction() const
```

AST · строки 85–93

```
87 Если (UDMMaterialStageFunction* StageFunction = GetMaterialStageFunction())
89   Возвращает StageFunction->GetMaterialFunction()
92 Возвращает nullptr
```

<a id="sym-877892"></a>

## UDMMaterialStageInputFunction::SetMaterialFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIFunction.cpp, строка 95 · function

```
void UDMMaterialStageInputFunction::SetMaterialFunction(UMaterialFunctionInterface * InMaterialFunction)
```

AST · строки 95–101

```
97 Если (UDMMaterialStageFunction* StageFunction = GetMaterialStageFunction())
99   Вызывает StageFunction->SetMaterialFunction(InMaterialFunction)
```

<a id="sym-877893"></a>

## UDMMaterialStageInputGradient::CreateStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIGradient.cpp, строка 13 · function

```
UDMMaterialStage * UDMMaterialStageInputGradient::CreateStage(TSubclassOf<UDMMaterialStageGradient> InMaterialStageGradientClass,UDMMaterialLayerObject * InLayer)
```

AST · строки 13–31

```
15 Вызывает check(InMaterialStageGradientClass)
17 Вызывает GetAvailableGradients()
18 Вызывает check(Gradients.Contains(TStrongObjectPtr<UClass>(InMaterialStageGradientClass.Get())))
20 Объявляет — const FDMUpdateGuard Guard;
22 Объявляет — UDMMaterialStage* NewStage = UDMMaterialStage::CreateMaterialStage(InLayer);
24 Объявляет — UDMMaterialStageInputGradient* InputExpression = NewObject<UDMMaterialStageInputGradient>(NewStage, NAME_None, RF_Transactional);
25 Вызывает check(InputExpression)
26 Вызывает InputExpression->SetMaterialStageGradientClass(InMaterialStageGradientClass)
28 Вызывает NewStage->SetSource(InputExpression)
30 Возвращает NewStage
```

<a id="sym-877894"></a>

## UDMMaterialStageInputGradient::ChangeStageSource_Gradient

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIGradient.cpp, строка 33 · function

```
UDMMaterialStageInputGradient * UDMMaterialStageInputGradient::ChangeStageSource_Gradient(UDMMaterialStage * InStage,TSubclassOf<UDMMaterialStageGradient> InGradientClass)
```

AST · строки 33–54

```
36 Вызывает check(InStage)
38 Если (!InStage->CanChangeSource())
40   Возвращает nullptr
43 Вызывает check(InGradientClass)
44 Вызывает check(!InGradientClass->HasAnyClassFlags(UE::DynamicMaterial::InvalidClassFlags))
46 Объявляет — UDMMaterialStageInputGradient* NewInputGradient = InStage->ChangeSource<UDMMaterialStageInputGradient>( [InGradientClass](UDMMaterialStage* InStage, UDMMaterialStageSource* InNewSource) { const FDMUpdateGuard Guard; CastChecked<UDMMaterialStageInputGradient>(InNewSource)->SetMaterialStageGradientClass(InGradientClass); });
53 Возвращает NewInputGradient
```

<a id="sym-877895"></a>

## UDMMaterialStageInputGradient::ChangeStageSource_Gradient::__anonaa88ac8d0102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIGradient.cpp, строка 48 · function

```
UDMMaterialStageInputGradient::ChangeStageSource_Gradient::__anonaa88ac8d0102(UDMMaterialStage* InStage, UDMMaterialStageSource* InNewSource)
```

Лямбда AST · строки 48–51

```
47 Захват лямбды — [InGradientClass]
49 Объявляет — const FDMUpdateGuard Guard;
50 Вызывает CastChecked<UDMMaterialStageInputGradient>(InNewSource)->SetMaterialStageGradientClass(InGradientClass)
```

<a id="sym-877896"></a>

## UDMMaterialStageInputGradient::ChangeStageInput_Gradient

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIGradient.cpp, строка 56 · function

```
UDMMaterialStageInputGradient * UDMMaterialStageInputGradient::ChangeStageInput_Gradient(UDMMaterialStage * InStage,TSubclassOf<UDMMaterialStageGradient> InGradientClass,int32 InInputIdx,int32 InInputChannel,int32 InOutputChannel)
```

AST · строки 56–77

```
59 Вызывает check(InStage)
61 Объявляет — UDMMaterialStageSource* Source = InStage->GetSource();
62 Вызывает check(Source)
64 Вызывает check(InGradientClass)
65 Вызывает check(!InGradientClass->HasAnyClassFlags(UE::DynamicMaterial::InvalidClassFlags))
67 Объявляет — UDMMaterialStageInputGradient* NewInputGradient = InStage->ChangeInput<UDMMaterialStageInputGradient>( InInputIdx, InInputChannel, 0, InOutputChannel, [InGradientClass](UDMMaterialStage* InStage, UDMMaterialStageInput* InNewInput) { const FDMUpdateGuard Guard; CastChecked<UDMMaterialStageInputGradient>(InNewInput)->SetMaterialStageGradientClass(InGradientClass); } );
76 Возвращает NewInputGradient
```

<a id="sym-877897"></a>

## UDMMaterialStageInputGradient::ChangeStageInput_Gradient::__anonaa88ac8d0202

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIGradient.cpp, строка 70 · function

```
UDMMaterialStageInputGradient::ChangeStageInput_Gradient::__anonaa88ac8d0202(UDMMaterialStage* InStage, UDMMaterialStageInput* InNewInput)
```

Лямбда AST · строки 70–73

```
69 Захват лямбды — [InGradientClass]
71 Объявляет — const FDMUpdateGuard Guard;
72 Вызывает CastChecked<UDMMaterialStageInputGradient>(InNewInput)->SetMaterialStageGradientClass(InGradientClass)
```

<a id="sym-877898"></a>

## UDMMaterialStageInputGradient::SetMaterialStageGradientClass

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIGradient.cpp, строка 79 · function

```
void UDMMaterialStageInputGradient::SetMaterialStageGradientClass(TSubclassOf<UDMMaterialStageGradient> InMaterialStageGradientClass)
```

Передаёт управление SetMaterialStageThroughputClass с аргументами InMaterialStageGradientClass. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает SetMaterialStageThroughputClass(InMaterialStageGradientClass)
```

<a id="sym-877899"></a>

## UDMMaterialStageInputGradient::GetMaterialStageGradient

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIGradient.cpp, строка 84 · function

```
UDMMaterialStageGradient * UDMMaterialStageInputGradient::GetMaterialStageGradient() const
```

AST · строки 84–87

```
86 Возвращает Cast<UDMMaterialStageGradient>(GetMaterialStageThroughput())
```

<a id="sym-877900"></a>

## UDMMaterialStageInputGradient::GetAvailableGradients

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIGradient.cpp, строка 89 · function

```
const TArray<TStrongObjectPtr<UClass>> & UDMMaterialStageInputGradient::GetAvailableGradients()
```

Границы Ctags · строки 89–97

```
91 Если (Gradients.IsEmpty())
93   Вызывает GenerateGradientList()
96 Возвращает Gradients
```

<a id="sym-877901"></a>

## UDMMaterialStageInputGradient::GetMaterialStageGradientClass

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIGradient.cpp, строка 99 · function

```
TSubclassOf<UDMMaterialStageGradient> UDMMaterialStageInputGradient::GetMaterialStageGradientClass() const
```

AST · строки 99–102

```
101 Возвращает TSubclassOf<UDMMaterialStageGradient>(GetMaterialStageThroughputClass())
```

<a id="sym-877902"></a>

## UDMMaterialStageInputGradient::GenerateGradientList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIGradient.cpp, строка 104 · function

```
void UDMMaterialStageInputGradient::GenerateGradientList()
```

AST · строки 104–121

```
106 Вызывает Gradients.Empty()
108 Объявляет — const TArray<TStrongObjectPtr<UClass>>& SourceList = UDMMaterialStageExpression::GetAvailableSourceExpressions();
110 Перебор — for (const TStrongObjectPtr<UClass>& SourceClass : SourceList)
112   Объявляет — UDMMaterialStageGradient* StageGradientCDO = CastChecked<UDMMaterialStageGradient>(SourceClass->GetDefaultObject(true));
114   Если (StageGradientCDO->IsInputRequired())
116     Переходит к следующей итерации — continue;
119   Вызывает Gradients.Add(SourceClass)
```

<a id="sym-877903"></a>

## UDMMaterialStageInputSlot::CreateStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSISlot.cpp, строка 22 · function

```
UDMMaterialStage * UDMMaterialStageInputSlot::CreateStage(UDMMaterialSlot * InSourceSlot,EDMMaterialPropertyType InMaterialProperty,UDMMaterialLayerObject * InLayer)
```

AST · строки 22–48

```
25 Вызывает check(InSourceSlot)
27 Если (IsValid(InLayer))
29   Объявляет — UDMMaterialSlot* LayerSlot = InLayer->GetSlot();
30   Вызывает check(LayerSlot)
31   Вызывает check(LayerSlot != InSourceSlot)
32   Вызывает check(LayerSlot->GetMaterialModelEditorOnlyData() == InSourceSlot->GetMaterialModelEditorOnlyData())
35 Объявляет — const FDMUpdateGuard Guard;
37 Объявляет — UDMMaterialStage* NewStage = UDMMaterialStage::CreateMaterialStage(InLayer);
39 Объявляет — UDMMaterialStageInputSlot* InputSlot = NewObject<UDMMaterialStageInputSlot>(NewStage, NAME_None, RF_Transactional);
40 Вызывает check(InputSlot)
42 Вызывает InputSlot->SetSlot(InSourceSlot)
43 Вызывает InputSlot->SetMaterialProperty(InMaterialProperty)
45 Вызывает NewStage->SetSource(InputSlot)
47 Возвращает NewStage
```

<a id="sym-877904"></a>

## UDMMaterialStageInputSlot::ChangeStageSource_Slot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSISlot.cpp, строка 50 · function

```
UDMMaterialStageInputSlot * UDMMaterialStageInputSlot::ChangeStageSource_Slot(UDMMaterialStage * InStage,UDMMaterialSlot * InSlot,EDMMaterialPropertyType InProperty)
```

AST · строки 50–86

```
53 Вызывает check(InStage)
55 Если (!InStage->CanChangeSource())
57   Возвращает nullptr
60 Объявляет — UDMMaterialLayerObject* Layer = InStage->GetLayer();
61 Вызывает check(Layer)
63 Объявляет — UDMMaterialSlot* Slot = Layer->GetSlot();
64 Вызывает check(Slot)
66 Вызывает check(InSlot)
67 Вызывает check(Slot != InSlot)
68 Вызывает check(InSlot->GetMaterialModelEditorOnlyData() == Slot->GetMaterialModelEditorOnlyData())
70 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = Slot->GetMaterialModelEditorOnlyData();
71 Вызывает check(ModelEditorOnlyData)
73 Объявляет — TArray<EDMMaterialPropertyType> SlotPropertes = ModelEditorOnlyData->GetMaterialPropertiesForSlot(InSlot);
74 Вызывает check(SlotPropertes.Contains(InProperty))
76 Объявляет — UDMMaterialStageInputSlot* InputSlot = InStage->ChangeSource<UDMMaterialStageInputSlot>( [InSlot, InProperty](UDMMaterialStage* InStage, UDMMaterialStageSource* InNewSource) { const FDMUpdateGuard Guard; UDMMaterialStageInputSlot* InputSlot = CastChecked<UDMMaterialStageInputSlot>(InNewSource); InputSlot->SetSlot(InSlot); InputSlot->SetMaterialProperty(InProperty); });
85 Возвращает InputSlot
```

<a id="sym-877905"></a>

## UDMMaterialStageInputSlot::ChangeStageSource_Slot::__anon56747d610102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSISlot.cpp, строка 78 · function

```
UDMMaterialStageInputSlot::ChangeStageSource_Slot::__anon56747d610102(UDMMaterialStage* InStage, UDMMaterialStageSource* InNewSource)
```

Лямбда AST · строки 78–83

```
77 Захват лямбды — [InSlot, InProperty]
79 Объявляет — const FDMUpdateGuard Guard;
80 Объявляет — UDMMaterialStageInputSlot* InputSlot = CastChecked<UDMMaterialStageInputSlot>(InNewSource);
81 Вызывает InputSlot->SetSlot(InSlot)
82 Вызывает InputSlot->SetMaterialProperty(InProperty)
```

<a id="sym-877906"></a>

## UDMMaterialStageInputSlot::ChangeStageInput_Slot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSISlot.cpp, строка 88 · function

```
UDMMaterialStageInputSlot * UDMMaterialStageInputSlot::ChangeStageInput_Slot(UDMMaterialStage * InStage,int32 InInputIdx,int32 InInputChannel,UDMMaterialSlot * InSlot,EDMMaterialPropertyType InProperty,int32 InOutputIdx,int32 InOutputChannel)
```

AST · строки 88–139

```
91 Вызывает check(InStage)
93 Объявляет — UDMMaterialStageSource* Source = InStage->GetSource();
94 Вызывает check(Source)
96 Объявляет — UDMMaterialStageThroughput* Throughput = Cast<UDMMaterialStageThroughput>(Source);
97 Вызывает check(Throughput)
99 Объявляет — const TArray<FDMMaterialStageConnector>& InputConnectors = Throughput->GetInputConnectors();
100 Вызывает check(InputConnectors.IsValidIndex(InInputIdx))
102 Объявляет — UDMMaterialLayerObject* Layer = InStage->GetLayer();
103 Вызывает check(Layer)
105 Объявляет — UDMMaterialSlot* Slot = Layer->GetSlot();
106 Вызывает check(Slot)
108 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = Slot->GetMaterialModelEditorOnlyData();
109 Вызывает check(ModelEditorOnlyData == InSlot->GetMaterialModelEditorOnlyData())
111 Объявляет — const TArray<EDMMaterialPropertyType> SlotPropertes = ModelEditorOnlyData->GetMaterialPropertiesForSlot(InSlot);
112 Вызывает check(SlotPropertes.Contains(InProperty))
114 Объявляет — const TArray<EDMValueType>& SlotPropertyOutputTypes = InSlot->GetOutputConnectorTypesForMaterialProperty(InProperty);
115 Вызывает check(SlotPropertyOutputTypes.IsValidIndex(InOutputIdx))
117 Если (InOutputChannel == FDMMaterialStageConnectorChannel::WHOLE_CHANNEL)
119   Вызывает check(Throughput->CanInputAcceptType(InInputIdx, SlotPropertyOutputTypes[InOutputIdx]))
121 Иначе
123   Вызывает check(UDMValueDefinitionLibrary::GetValueDefinition(SlotPropertyOutputTypes[InOutputIdx]).IsFloatType())
124   Вызывает check(Throughput->CanInputAcceptType(InInputIdx, EDMValueType::VT_Float1))
127 Объявляет — UDMMaterialStageInputSlot* NewInputSlot = InStage->ChangeInput<UDMMaterialStageInputSlot>( InInputIdx, InInputChannel, InOutputIdx, InOutputChannel, [InSlot, InProperty](UDMMaterialStage* InStage, UDMMaterialStageInput* InNewInput) { const FDMUpdateGuard Guard; UDMMaterialStageInputSlot* NewInputSlot = CastChecked<UDMMaterialStageInputSlot>(InNewInput); NewInputSlot->SetSlot(InSlot); NewInputSlot->SetMaterialProperty(InProperty); } );
138 Возвращает NewInputSlot
```

<a id="sym-877907"></a>

## UDMMaterialStageInputSlot::ChangeStageInput_Slot::__anon56747d610202

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSISlot.cpp, строка 130 · function

```
UDMMaterialStageInputSlot::ChangeStageInput_Slot::__anon56747d610202(UDMMaterialStage* InStage, UDMMaterialStageInput* InNewInput)
```

Лямбда AST · строки 130–135

```
129 Захват лямбды — [InSlot, InProperty]
131 Объявляет — const FDMUpdateGuard Guard;
132 Объявляет — UDMMaterialStageInputSlot* NewInputSlot = CastChecked<UDMMaterialStageInputSlot>(InNewInput);
133 Вызывает NewInputSlot->SetSlot(InSlot)
134 Вызывает NewInputSlot->SetMaterialProperty(InProperty)
```

<a id="sym-877908"></a>

## UDMMaterialStageInputSlot::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSISlot.cpp, строка 141 · function

```
FText UDMMaterialStageInputSlot::GetComponentDescription() const
```

AST · строки 141–152

```
143 Если (Slot)
145   Если (Slot->IsComponentValid())
147     Возвращает Slot->GetDescription()
151 Возвращает Super::GetComponentDescription()
```

<a id="sym-877909"></a>

## UDMMaterialStageInputSlot::GetComponentIcon

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSISlot.cpp, строка 154 · function

```
FSlateIcon UDMMaterialStageInputSlot::GetComponentIcon() const
```

AST · строки 154–165

```
156 Если (Slot)
158   Если (Slot->IsComponentValid())
160     Возвращает Slot->GetComponentIcon()
164 Возвращает Super::GetComponentIcon()
```

<a id="sym-877910"></a>

## UDMMaterialStageInputSlot::GetChannelDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSISlot.cpp, строка 167 · function

```
FText UDMMaterialStageInputSlot::GetChannelDescription(const FDMMaterialStageConnectorChannel & Channel)
```

Возвращает результат GetComponentDescription без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает GetComponentDescription()
```

<a id="sym-877911"></a>

## UDMMaterialStageInputSlot::SetSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSISlot.cpp, строка 172 · function

```
void UDMMaterialStageInputSlot::SetSlot(UDMMaterialSlot * InSlot)
```

AST · строки 172–204

```
174 Если (!IsComponentValid())
176   Завершает вызов без значения
179 Если (Slot == InSlot)
181   Завершает вызов без значения
184 Если (UDMMaterialStage* Stage = GetStage())
186   Если (UDMMaterialLayerObject* Layer = Stage->GetLayer())
188     Если (Layer->GetSlot() == InSlot)
190       Завершает вызов без значения
195 Вызывает DeinitSlot()
197 Записывает в Slot значение InSlot
199 Вызывает InitSlot()
201 Вызывает UpdateOutputConnectors()
203 Вызывает Update(this, EDMUpdateType::Structure)
```

<a id="sym-877912"></a>

## UDMMaterialStageInputSlot::SetMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSISlot.cpp, строка 206 · function

```
void UDMMaterialStageInputSlot::SetMaterialProperty(EDMMaterialPropertyType InMaterialProperty)
```

AST · строки 206–223

```
208 Если (!IsComponentValid())
210   Завершает вызов без значения
213 Если (MaterialProperty == InMaterialProperty)
215   Завершает вызов без значения
218 Записывает в MaterialProperty значение InMaterialProperty
220 Вызывает UpdateOutputConnectors()
222 Вызывает Update(this, EDMUpdateType::Structure)
```

<a id="sym-877913"></a>

## UDMMaterialStageInputSlot::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSISlot.cpp, строка 225 · function

```
void UDMMaterialStageInputSlot::OnComponentRemoved()
```

AST · строки 225–230

```
227 Вызывает Super::OnComponentRemoved()
229 Вызывает DeinitSlot()
```

<a id="sym-877914"></a>

## UDMMaterialStageInputSlot::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSISlot.cpp, строка 232 · function

```
UDMMaterialComponent * UDMMaterialStageInputSlot::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

AST · строки 232–241

```
235 Если (InPathSegment.GetToken() == SlotPathToken)
237   Возвращает Slot
240 Возвращает Super::GetSubComponentByPath(InPath, InPathSegment)
```

<a id="sym-877915"></a>

## UDMMaterialStageInputSlot::InitSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSISlot.cpp, строка 243 · function

```
void UDMMaterialStageInputSlot::InitSlot()
```

AST · строки 243–267

```
245 Если (Slot)
247   Вызывает Slot->GetOnUpdate().AddUObject(this, &UDMMaterialStageInputSlot::OnSlotUpdated)
248   Вызывает Slot->GetOnConnectorsUpdateDelegate().AddUObject(this, &UDMMaterialStageInputSlot::OnSlotConnectorsUpdated)
249   Вызывает Slot->GetOnRemoved().AddUObject(this, &UDMMaterialStageInputSlot::OnSlotRemoved)
251   Если (UDMMaterialStage* Stage = GetStage())
253     Если (UDMMaterialLayerObject* Layer = Stage->GetLayer())
255       Если (UDMMaterialSlot* StageSlot = Layer->GetSlot())
257         Если (GUndo)
259           Вызывает Slot->Modify()
262         Вызывает Slot->ReferencedBySlot(StageSlot)
```

<a id="sym-877916"></a>

## UDMMaterialStageInputSlot::DeinitSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSISlot.cpp, строка 269 · function

```
void UDMMaterialStageInputSlot::DeinitSlot()
```

AST · строки 269–294

```
271 Если (Slot)
273   Вызывает Slot->GetOnUpdate().RemoveAll(this)
274   Вызывает Slot->GetOnConnectorsUpdateDelegate().RemoveAll(this)
275   Вызывает Slot->GetOnRemoved().RemoveAll(this)
277   Если (UDMMaterialStage* Stage = GetStage())
280     Если (UDMMaterialLayerObject* Layer = Stage->GetLayer())
282       Если (UDMMaterialSlot* StageSlot = Layer->GetSlot())
284         Если (GUndo)
286           Вызывает Slot->Modify()
289         Вызывает Slot->UnreferencedBySlot(StageSlot)
```

<a id="sym-877917"></a>

## UDMMaterialStageInputSlot::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSISlot.cpp, строка 296 · function

```
void UDMMaterialStageInputSlot::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

AST · строки 296–312

```
298 Если (!IsComponentValid() || !IsComponentAdded())
300   Завершает вызов без значения
303 Вызывает check(Slot)
305 Если (InBuildState->HasStageSource(this))
307   Завершает вызов без значения
310 Вызывает Slot->GenerateExpressions(InBuildState)
311 Вызывает InBuildState->AddStageSourceExpressions(this, InBuildState->GetSlotExpressions(Slot))
```

<a id="sym-877918"></a>

## UDMMaterialStageInputSlot::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSISlot.cpp, строка 314 · function

```
void UDMMaterialStageInputSlot::PostLoad()
```

AST · строки 314–324

```
316 Вызывает Super::PostLoad()
318 Если (!IsComponentValid())
320   Завершает вызов без значения
323 Вызывает InitSlot()
```

<a id="sym-877919"></a>

## UDMMaterialStageInputSlot::PostEditImport

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSISlot.cpp, строка 326 · function

```
void UDMMaterialStageInputSlot::PostEditImport()
```

AST · строки 326–336

```
328 Вызывает Super::PostEditImport()
330 Если (!IsComponentValid())
332   Завершает вызов без значения
335 Вызывает InitSlot()
```

<a id="sym-877920"></a>

## UDMMaterialStageInputSlot::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSISlot.cpp, строка 338 · function

```
void UDMMaterialStageInputSlot::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

AST · строки 338–344

```
341 Вызывает Super::PostEditorDuplicate(InMaterialModel, InParent)
343 Вызывает InitSlot()
```

<a id="sym-877921"></a>

## UDMMaterialStageInputSlot::UDMMaterialStageInputSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSISlot.cpp, строка 346 · function

```
UDMMaterialStageInputSlot::UDMMaterialStageInputSlot()
```

AST · строки 346–350

```
347 Инициализирует — : Slot(nullptr) , MaterialProperty(EDMMaterialPropertyType::None)
349 Пустое тело функции.
```

<a id="sym-877922"></a>

## UDMMaterialStageInputSlot::OnSlotUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSISlot.cpp, строка 352 · function

```
void UDMMaterialStageInputSlot::OnSlotUpdated(UDMMaterialComponent * InComponent,UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

AST · строки 352–365

```
354 Если (!IsComponentValid())
356   Завершает вызов без значения
359 Если (Slot != InSource)
361   Завершает вызов без значения
364 Вызывает Update(InSource, InUpdateType)
```

<a id="sym-877923"></a>

## UDMMaterialStageInputSlot::OnSlotConnectorsUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSISlot.cpp, строка 367 · function

```
void UDMMaterialStageInputSlot::OnSlotConnectorsUpdated(UDMMaterialSlot * InSlot)
```

AST · строки 367–406

```
369 Если (!IsComponentValid())
371   Завершает вызов без значения
374 Вызывает UpdateOutputConnectors()
376 Объявляет — UDMMaterialStage* Stage = GetStage();
377 Вызывает check(Stage)
379 Объявляет — UDMMaterialLayerObject* Layer = Stage->GetLayer();
380 Вызывает check(Layer)
382 Объявляет — UDMMaterialSlot* StageSlot = Layer->GetSlot();
383 Вызывает check(StageSlot)
385 Если (Layer->GetStageType(Stage) == EDMMaterialLayerStage::Base)
387   Если (UDMMaterialStage* MaskStage = Layer->GetStage(EDMMaterialLayerStage::Mask))
389     Вызывает MaskStage->Update(InSlot, EDMUpdateType::Structure)
392 Иначе
394   Объявляет — EDMMaterialPropertyType StageProperty = Layer->GetMaterialProperty();
395   Вызывает check(StageProperty != EDMMaterialPropertyType::None)
397   Если (UDMMaterialLayerObject* NextLayer = Layer->GetNextLayer(StageProperty, EDMMaterialLayerStage::Base))
399     Вызывает NextLayer->GetStage(EDMMaterialLayerStage::Base)->ResetInputConnectionMap()
401   Иначе
403     Вызывает StageSlot->UpdateOutputConnectorTypes()
```

<a id="sym-877924"></a>

## UDMMaterialStageInputSlot::OnSlotRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSISlot.cpp, строка 408 · function

```
void UDMMaterialStageInputSlot::OnSlotRemoved(UDMMaterialComponent * InComponent,EDMComponentLifetimeState InLifetimeState)
```

AST · строки 408–421

```
410 Если (!IsComponentValid())
412   Завершает вызов без значения
415 Если (Slot != InComponent)
417   Завершает вызов без значения
420 Вызывает SetSlot(nullptr)
```

<a id="sym-877925"></a>

## UDMMaterialStageInputSlot::OnParentSlotRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSISlot.cpp, строка 423 · function

```
void UDMMaterialStageInputSlot::OnParentSlotRemoved(UDMMaterialComponent * InComponent,EDMComponentLifetimeState InLifetimeState)
```

AST · строки 423–434

```
425 Если (!IsComponentValid())
427   Завершает вызов без значения
430 Вызывает check(InComponent)
431 Вызывает check(InComponent == Slot)
433 Вызывает SetSlot(nullptr)
```

<a id="sym-877926"></a>

## UDMMaterialStageInputSlot::UpdateOutputConnectors

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSISlot.cpp, строка 436 · function

```
void UDMMaterialStageInputSlot::UpdateOutputConnectors()
```

AST · строки 436–472

```
438 Если (!IsComponentValid())
440   Завершает вызов без значения
443 Вызывает OutputConnectors.Empty()
445 Если (Slot)
447   Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = Slot->GetMaterialModelEditorOnlyData();
448   Вызывает check(ModelEditorOnlyData)
450   Объявляет — const TMap<EDMMaterialPropertyType, UDMMaterialProperty*> MaterialProperties = ModelEditorOnlyData->GetMaterialProperties();
452   Если (MaterialProperties.Contains(MaterialProperty))
454     Объявляет — const FText MaterialPropertyName = UE::DynamicMaterialEditor::Private::GetMaterialPropertyShortDisplayName(MaterialProperty);
455     Объявляет — const TArray<EDMValueType>& OutputTypes = Slot->GetOutputConnectorTypesForMaterialProperty(MaterialProperty);
457     Цикл — for (int32 OutputTypeIdx = 0; OutputTypeIdx < OutputTypes.Num(); ++OutputTypeIdx)
459       Объявляет — static const FText SlotConnectorTemplate = LOCTEXT("SlotOutputType", "{0}: Slot Output {1} ({2})");
461       Объявляет — FText SlotConnectorName = FText::Format( SlotConnectorTemplate, MaterialPropertyName, FText::AsNumber(OutputTypeIdx), UDMValueDefinitionLibrary::GetValueDefinition(OutputTypes[OutputTypeIdx]).GetDisplayName() );
468       Вызывает OutputConnectors.Add({OutputTypeIdx, SlotConnectorName, OutputTypes[OutputTypeIdx]})
```

<a id="sym-877927"></a>

## UDMMaterialStageInputTextureUV::CreateStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSITextureUV.cpp, строка 34 · function

```
UDMMaterialStage * UDMMaterialStageInputTextureUV::CreateStage(UDynamicMaterialModel * InMaterialModel,UDMMaterialLayerObject * InLayer)
```

AST · строки 34–48

```
36 Объявляет — const FDMUpdateGuard Guard;
38 Объявляет — UDMMaterialStage* NewStage = UDMMaterialStage::CreateMaterialStage(InLayer);
40 Объявляет — UDMMaterialStageInputTextureUV* InputTextureUV = NewObject<UDMMaterialStageInputTextureUV>(NewStage, NAME_None, RF_Transactional);
41 Вызывает check(InputTextureUV)
43 Вызывает InputTextureUV->Init(InMaterialModel)
45 Вызывает NewStage->SetSource(InputTextureUV)
47 Возвращает NewStage
```

<a id="sym-877928"></a>

## UDMMaterialStageInputTextureUV::ChangeStageSource_UV

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSITextureUV.cpp, строка 50 · function

```
UDMMaterialStageInputTextureUV * UDMMaterialStageInputTextureUV::ChangeStageSource_UV(UDMMaterialStage * InStage,bool bInDoUpdate)
```

AST · строки 50–79

```
52 Вызывает check(InStage)
54 Если (!InStage->CanChangeSource())
56   Возвращает nullptr
59 Объявляет — UDMMaterialLayerObject* Layer = InStage->GetLayer();
60 Вызывает check(Layer)
62 Объявляет — UDMMaterialSlot* Slot = Layer->GetSlot();
63 Вызывает check(Slot)
65 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = Slot->GetMaterialModelEditorOnlyData();
66 Вызывает check(ModelEditorOnlyData)
68 Объявляет — UDynamicMaterialModel* MaterialModel = ModelEditorOnlyData->GetMaterialModel();
69 Вызывает check(MaterialModel)
71 Объявляет — UDMMaterialStageInputTextureUV* InputTextureUV = InStage->ChangeSource<UDMMaterialStageInputTextureUV>( [MaterialModel](UDMMaterialStage* InStage, UDMMaterialStageSource* InNewSource) { const FDMUpdateGuard Guard; CastChecked<UDMMaterialStageInputTextureUV>(InNewSource)->Init(MaterialModel);; });
78 Возвращает InputTextureUV
```

<a id="sym-877929"></a>

## UDMMaterialStageInputTextureUV::ChangeStageSource_UV::__anon3ddaf11b0102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSITextureUV.cpp, строка 73 · function

```
UDMMaterialStageInputTextureUV::ChangeStageSource_UV::__anon3ddaf11b0102(UDMMaterialStage* InStage, UDMMaterialStageSource* InNewSource)
```

Лямбда AST · строки 73–76

```
72 Захват лямбды — [MaterialModel]
74 Объявляет — const FDMUpdateGuard Guard;
75 Вызывает CastChecked<UDMMaterialStageInputTextureUV>(InNewSource)->Init(MaterialModel)
75 Операция — ;
```

<a id="sym-877930"></a>

## UDMMaterialStageInputTextureUV::ChangeStageInput_UV

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSITextureUV.cpp, строка 81 · function

```
UDMMaterialStageInputTextureUV * UDMMaterialStageInputTextureUV::ChangeStageInput_UV(UDMMaterialStage * InStage,int32 InInputIdx,int32 InInputChannel,int32 InOutputChannel)
```

AST · строки 81–111

```
84 Вызывает check(InStage)
86 Объявляет — UDMMaterialStageSource* Source = InStage->GetSource();
87 Вызывает check(Source)
89 Объявляет — UDMMaterialLayerObject* Layer = InStage->GetLayer();
90 Вызывает check(Layer)
92 Объявляет — UDMMaterialSlot* Slot = Layer->GetSlot();
93 Вызывает check(Slot)
95 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = Slot->GetMaterialModelEditorOnlyData();
96 Вызывает check(ModelEditorOnlyData)
98 Объявляет — UDynamicMaterialModel* MaterialModel = ModelEditorOnlyData->GetMaterialModel();
99 Вызывает check(MaterialModel)
101 Объявляет — UDMMaterialStageInputTextureUV* NewInputTextureUV = InStage->ChangeInput<UDMMaterialStageInputTextureUV>( InInputIdx, InInputChannel, 0, InOutputChannel, [MaterialModel](UDMMaterialStage* InStage, UDMMaterialStageInput* InNewInput) { const FDMUpdateGuard Guard; CastChecked<UDMMaterialStageInputTextureUV>(InNewInput)->Init(MaterialModel); } );
110 Возвращает NewInputTextureUV
```

<a id="sym-877931"></a>

## UDMMaterialStageInputTextureUV::ChangeStageInput_UV::__anon3ddaf11b0202

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSITextureUV.cpp, строка 104 · function

```
UDMMaterialStageInputTextureUV::ChangeStageInput_UV::__anon3ddaf11b0202(UDMMaterialStage* InStage, UDMMaterialStageInput* InNewInput)
```

Лямбда AST · строки 104–107

```
103 Захват лямбды — [MaterialModel]
105 Объявляет — const FDMUpdateGuard Guard;
106 Вызывает CastChecked<UDMMaterialStageInputTextureUV>(InNewInput)->Init(MaterialModel)
```

<a id="sym-877932"></a>

## UDMMaterialStageInputTextureUV::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSITextureUV.cpp, строка 113 · function

```
FText UDMMaterialStageInputTextureUV::GetComponentDescription() const
```

Возвращает результат LOCTEXT с аргументами "TexureUV", "Texture UV". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает LOCTEXT("TexureUV", "Texture UV")
```

<a id="sym-877933"></a>

## UDMMaterialStageInputTextureUV::GetComponentIcon

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSITextureUV.cpp, строка 118 · function

```
FSlateIcon UDMMaterialStageInputTextureUV::GetComponentIcon() const
```

AST · строки 118–121

```
120 Возвращает GetDefault<UDMTextureUV>()->GetComponentIcon()
```

<a id="sym-877934"></a>

## UDMMaterialStageInputTextureUV::GetChannelDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSITextureUV.cpp, строка 123 · function

```
FText UDMMaterialStageInputTextureUV::GetChannelDescription(const FDMMaterialStageConnectorChannel & Channel)
```

Возвращает результат LOCTEXT с аргументами "TextureUV", "Texture UV". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает LOCTEXT("TextureUV", "Texture UV")
```

<a id="sym-877935"></a>

## UDMMaterialStageInputTextureUV::Init

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSITextureUV.cpp, строка 128 · function

```
void UDMMaterialStageInputTextureUV::Init(UDynamicMaterialModel * InMaterialModel)
```

AST · строки 128–134

```
130 Вызывает check(InMaterialModel)
132 Записывает в TextureUV значение UDMTextureUV::CreateTextureUV(InMaterialModel)
133 Вызывает InitTextureUV()
```

<a id="sym-877936"></a>

## UDMMaterialStageInputTextureUV::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSITextureUV.cpp, строка 136 · function

```
void UDMMaterialStageInputTextureUV::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

AST · строки 136–153

```
138 Если (!IsComponentValid() || !IsComponentAdded())
140   Завершает вызов без значения
143 Если (InBuildState->HasStageSource(this))
145   Завершает вызов без значения
148 Объявляет — TArray<UMaterialExpression*> Expressions = CreateTextureUVExpressions(InBuildState, TextureUV);
150 Вызывает AddEffects(InBuildState, Expressions)
152 Вызывает InBuildState->AddStageSourceExpressions(this, Expressions)
```

<a id="sym-877937"></a>

## UDMMaterialStageInputTextureUV::Modify

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSITextureUV.cpp, строка 155 · function

```
bool UDMMaterialStageInputTextureUV::Modify(bool bInAlwaysMarkDirty)
```

AST · строки 155–165

```
157 Объявляет — const bool bSaved = Super::Modify(bInAlwaysMarkDirty);
159 Если (TextureUV)
161   Вызывает TextureUV->Modify(bInAlwaysMarkDirty)
164 Возвращает bSaved
```

<a id="sym-877938"></a>

## UDMMaterialStageInputTextureUV::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSITextureUV.cpp, строка 167 · function

```
void UDMMaterialStageInputTextureUV::PostLoad()
```

AST · строки 167–205

```
169 Объявляет — const bool bComponentValid = IsComponentValid();
171 Если (bComponentValid)
173   Если (FDynamicMaterialModule::AreUObjectsSafe() && !TextureUV)
175     Если (UDMMaterialStage* Stage = GetStage())
177       Если (UDMMaterialLayerObject* Layer = Stage->GetLayer())
179         Если (UDMMaterialSlot* Slot = Layer->GetSlot())
181           Если (UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = Slot->GetMaterialModelEditorOnlyData())
183             Если (UDynamicMaterialModel* MaterialModel = ModelEditorOnlyData->GetMaterialModel())
185               Вызывает Init(MaterialModel)
187               Если (IsComponentAdded())
189                 Вызывает TextureUV->SetComponentState(EDMComponentLifetimeState::Added)
199 Вызывает Super::PostLoad()
201 Если (bComponentValid)
203   Вызывает InitTextureUV()
```

<a id="sym-877939"></a>

## UDMMaterialStageInputTextureUV::PostEditImport

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSITextureUV.cpp, строка 207 · function

```
void UDMMaterialStageInputTextureUV::PostEditImport()
```

AST · строки 207–217

```
209 Вызывает Super::PostEditImport()
211 Если (!IsComponentValid())
213   Завершает вызов без значения
216 Вызывает InitTextureUV()
```

<a id="sym-877940"></a>

## UDMMaterialStageInputTextureUV::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSITextureUV.cpp, строка 219 · function

```
void UDMMaterialStageInputTextureUV::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

AST · строки 219–235

```
222 Вызывает Super::PostEditorDuplicate(InMaterialModel, InParent)
224 Если (TextureUV)
226   Если (GUndo)
228     Вызывает TextureUV->Modify()
231   Вызывает TextureUV->PostEditorDuplicate(InMaterialModel, this)
234 Вызывает InitTextureUV()
```

<a id="sym-877941"></a>

## UDMMaterialStageInputTextureUV::UDMMaterialStageInputTextureUV

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSITextureUV.cpp, строка 237 · function

```
UDMMaterialStageInputTextureUV::UDMMaterialStageInputTextureUV()
```

AST · строки 237–242

```
239 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialStageInputTextureUV, TextureUV))
241 Вызывает UpdateOutputConnectors()
```

<a id="sym-877942"></a>

## UDMMaterialStageInputTextureUV::UpdateOutputConnectors

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSITextureUV.cpp, строка 244 · function

```
void UDMMaterialStageInputTextureUV::UpdateOutputConnectors()
```

AST · строки 244–253

```
246 Если (!IsComponentValid())
248   Завершает вызов без значения
251 Вызывает OutputConnectors.Empty()
252 Вызывает OutputConnectors.Add({0, LOCTEXT("UV", "UV"), EDMValueType::VT_Float2})
```

<a id="sym-877943"></a>

## UDMMaterialStageInputTextureUV::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSITextureUV.cpp, строка 255 · function

```
void UDMMaterialStageInputTextureUV::OnComponentAdded()
```

AST · строки 255–273

```
257 Если (!IsComponentValid())
259   Завершает вызов без значения
262 Вызывает Super::OnComponentAdded()
264 Если (TextureUV)
266   Если (GUndo)
268     Вызывает TextureUV->Modify()
271   Вызывает TextureUV->SetComponentState(EDMComponentLifetimeState::Added)
```

<a id="sym-877944"></a>

## UDMMaterialStageInputTextureUV::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSITextureUV.cpp, строка 275 · function

```
void UDMMaterialStageInputTextureUV::OnComponentRemoved()
```

AST · строки 275–288

```
277 Вызывает Super::OnComponentRemoved()
279 Если (TextureUV)
281   Если (GUndo)
283     Вызывает TextureUV->Modify()
286   Вызывает TextureUV->SetComponentState(EDMComponentLifetimeState::Removed)
```

<a id="sym-877945"></a>

## UDMMaterialStageInputTextureUV::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSITextureUV.cpp, строка 290 · function

```
UDMMaterialComponent * UDMMaterialStageInputTextureUV::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

AST · строки 290–299

```
293 Если (InPathSegment.GetToken() == TextureUVPathToken)
295   Возвращает TextureUV
298 Возвращает Super::GetSubComponentByPath(InPath, InPathSegment)
```

<a id="sym-877946"></a>

## UDMMaterialStageInputTextureUV::OnTextureUVUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSITextureUV.cpp, строка 301 · function

```
void UDMMaterialStageInputTextureUV::OnTextureUVUpdated(UDMMaterialComponent * InComponent,UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

AST · строки 301–312

```
303 Если (!IsComponentValid())
305   Завершает вызов без значения
308 Если (InSource == TextureUV && EnumHasAnyFlags(InUpdateType, EDMUpdateType::Structure))
310   Вызывает Update(InSource, InUpdateType)
```

<a id="sym-877947"></a>

## UDMMaterialStageInputTextureUV::CreateScalarParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSITextureUV.cpp, строка 314 · function

```
UMaterialExpressionScalarParameter * UDMMaterialStageInputTextureUV::CreateScalarParameter(const TSharedRef<FDMMaterialBuildState> & InBuildState,FName InParamName,EDMMaterialParameterGroup InParameterGroup,float InValue)
```

AST · строки 314–328

```
317 Объявляет — UMaterialExpressionScalarParameter* NewExpression = InBuildState->GetBuildUtils().CreateExpressionParameter<UMaterialExpressionScalarParameter>( InParamName, InParameterGroup, UE_DM_NodeComment_Default );
323 Вызывает check(NewExpression)
325 Записывает в NewExpression->DefaultValue значение InValue
327 Возвращает NewExpression
```

<a id="sym-877948"></a>

## UDMMaterialStageInputTextureUV::CreateTextureUVExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSITextureUV.cpp, строка 330 · function

```
TArray<UMaterialExpression * > UDMMaterialStageInputTextureUV::CreateTextureUVExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState,UDMTextureUV * InTextureUV)
```

AST · строки 330–483

```
333 Если (InBuildState->IsIgnoringUVs())
335   Объявляет — UMaterialExpression* UVSourceExpression = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionTextureCoordinate>(UE_DM_NodeComment_Default);
337   Возвращает {UVSourceExpression}
340 Вызывает check(IsValid(InTextureUV))
342 Объявляет — static const FString MaterialFunc_Name_TextureUV_Mirror_None = "MaterialFunction'/DynamicMaterial/MaterialFunctions/MF_DM_TextureUV.MF_DM_TextureUV'";
343 Объявляет — static const FString MaterialFunc_Name_TextureUV_Mirror_X = "MaterialFunction'/DynamicMaterial/MaterialFunctions/MF_DM_TextureUV_Mirror_X.MF_DM_TextureUV_Mirror_X'";
344 Объявляет — static const FString MaterialFunc_Name_TextureUV_Mirror_Y = "MaterialFunction'/DynamicMaterial/MaterialFunctions/MF_DM_TextureUV_Mirror_Y.MF_DM_TextureUV_Mirror_Y'";
345 Объявляет — static const FString MaterialFunc_Name_TextureUV_Mirror_XY = "MaterialFunction'/DynamicMaterial/MaterialFunctions/MF_DM_TextureUV_Mirror_XY.MF_DM_TextureUV_Mirror_XY'";
347 Объявляет — using namespace UE::DynamicMaterial;
349 Объявляет — UMaterialExpressionMaterialFunctionCall* TextureUVFunc = nullptr;
351 Если (InTextureUV->GetMirrorOnX() == false && InTextureUV->GetMirrorOnY() == false)
353   Записывает в TextureUVFunc значение FDMMaterialFunctionLibrary::Get().MakeExpression( InBuildState->GetDynamicMaterial(), "MF_DM_TextureUVFunc", MaterialFunc_Name_TextureUV_Mirror_None, UE_DM_NodeComment_Default )
361 Иначе
361   Если (InTextureUV->GetMirrorOnY() == false)
363     Записывает в TextureUVFunc значение FDMMaterialFunctionLibrary::Get().MakeExpression( InBuildState->GetDynamicMaterial(), "MF_DM_TextureUV_Mirror_X", MaterialFunc_Name_TextureUV_Mirror_X, UE_DM_NodeComment_Default )
371   Иначе
371     Если (InTextureUV->GetMirrorOnX() == false)
373       Записывает в TextureUVFunc значение FDMMaterialFunctionLibrary::Get().MakeExpression( InBuildState->GetDynamicMaterial(), "MF_DM_TextureUV_Mirror_Y", MaterialFunc_Name_TextureUV_Mirror_Y, UE_DM_NodeComment_Default )
381     Иначе
383       Записывает в TextureUVFunc значение FDMMaterialFunctionLibrary::Get().MakeExpression( InBuildState->GetDynamicMaterial(), "MF_DM_TextureUV_Mirror_XY", MaterialFunc_Name_TextureUV_Mirror_XY, UE_DM_NodeComment_Default )
391 Объявляет — TMap<FName, int32> NameToInputIndex;
392 Цикл — for (FExpressionInputIterator It{ TextureUVFunc }; It; ++It)
394   Вызывает NameToInputIndex.Emplace(It->InputName, It.Index)
398 Объявляет — TArray<UMaterialExpression*> Nodes;
401 Объявляет — static const FName UVInputName = TEXT("UV");
402 Вызывает check(NameToInputIndex.Contains(UVInputName))
403 Объявляет — TSubclassOf<UMaterialExpression> UVSourceClass = nullptr;
405 Выбор ветви — switch (InTextureUV->GetUVSource())
407   Ветка EDMUVSource::Texture
408     Записывает в UVSourceClass значение UMaterialExpressionTextureCoordinate::StaticClass()
409     Выходит из ближайшего цикла или switch — break;
411   Ветка EDMUVSource::ScreenPosition
412     Записывает в UVSourceClass значение UDMMaterialStageExpression::FindClass(TEXT("MaterialExpressionScreenPosition"))
413     Выходит из ближайшего цикла или switch — break;
415   Ветка EDMUVSource::WorldPosition
416     Записывает в UVSourceClass значение UMaterialExpressionWorldPosition::StaticClass()
417     Выходит из ближайшего цикла или switch — break;
419   Ветка default
420     Вызывает checkNoEntry()
421     Выходит из ближайшего цикла или switch — break;
424 Вызывает check(UVSourceClass.Get())
425 Объявляет — UMaterialExpression* UVSourceNode = InBuildState->GetBuildUtils().CreateExpression(UVSourceClass.Get(), UE_DM_NodeComment_Default);
427 Вызывает Nodes.Add(UVSourceNode)
429 Если (InTextureUV->GetUVSource() == EDMUVSource::WorldPosition)
431   Объявляет — UMaterialExpression* UVSourceNodeMask = InBuildState->GetBuildUtils().CreateExpressionBitMask(UVSourceNode, 0, FDMMaterialStageConnectorChannel::SECOND_CHANNEL + FDMMaterialStageConnectorChannel::THIRD_CHANNEL);
434   Вызывает Nodes.Add(UVSourceNodeMask)
437 Вызывает Nodes.Last()->ConnectExpression(TextureUVFunc->GetInput(NameToInputIndex[UVInputName]), 0)
439 Объявляет — auto CreateParameterExpression = [InTextureUV, &InBuildState, &NameToInputIndex, TextureUVFunc, &Nodes] (FName InPropertyName, int32 InComponent, FName InInputName, float InDefaultValue) { UMaterialExpressionScalarParameter* ParamNode = CreateScalarParameter( InBuildState, InTextureUV->GetMaterialParameterName(InPropertyName, InComponent), InTextureUV->GetParameterGroup(InPropertyName, InComponent) ); ParamNode->DefaultValue = InDefaultValue; ParamNode->ConnectExpression(TextureUVFunc->GetInput(NameToInputIndex[InInputName]), 0); Nodes.Add(ParamNode); };
453 Вызывает CreateParameterExpression(UDMTextureUV::NAME_Offset, 0, TEXT("OffsetX"), InTextureUV->GetOffset().X)
454 Вызывает CreateParameterExpression(UDMTextureUV::NAME_Offset, 1, TEXT("OffsetY"), InTextureUV->GetOffset().Y)
455 Вызывает CreateParameterExpression(UDMTextureUV::NAME_Pivot, 0, TEXT("PivotX"), InTextureUV->GetPivot().X)
456 Вызывает CreateParameterExpression(UDMTextureUV::NAME_Pivot, 1, TEXT("PivotY"), InTextureUV->GetPivot().Y)
457 Вызывает CreateParameterExpression(UDMTextureUV::NAME_Rotation, 0, TEXT("Rotation"), InTextureUV->GetRotation())
458 Вызывает CreateParameterExpression(UDMTextureUV::NAME_Tiling, 0, TEXT("TilingX"), InTextureUV->GetTiling().X)
459 Вызывает CreateParameterExpression(UDMTextureUV::NAME_Tiling, 1, TEXT("TilingY"), InTextureUV->GetTiling().Y)
461 Если (UMaterialExpression* GlobalOffset = InBuildState->GetGlobalExpression(UDynamicMaterialModel::GlobalOffsetValueName))
463   Вызывает check(NameToInputIndex.Contains(UDynamicMaterialModel::GlobalOffsetParameterName))
464   Вызывает GlobalOffset->ConnectExpression(TextureUVFunc->GetInput(NameToInputIndex[UDynamicMaterialModel::GlobalOffsetParameterName]), 0)
467 Если (UMaterialExpression* GlobalTiling = InBuildState->GetGlobalExpression(UDynamicMaterialModel::GlobalTilingValueName))
469   Вызывает check(NameToInputIndex.Contains(UDynamicMaterialModel::GlobalTilingParameterName))
470   Вызывает GlobalTiling->ConnectExpression(TextureUVFunc->GetInput(NameToInputIndex[UDynamicMaterialModel::GlobalTilingParameterName]), 0)
473 Если (UMaterialExpression* GlobalRotation = InBuildState->GetGlobalExpression(UDynamicMaterialModel::GlobalRotationValueName))
475   Вызывает check(NameToInputIndex.Contains(UDynamicMaterialModel::GlobalRotationParameterName))
476   Вызывает GlobalRotation->ConnectExpression(TextureUVFunc->GetInput(NameToInputIndex[UDynamicMaterialModel::GlobalRotationParameterName]), 0)
480 Вызывает Nodes.Add(TextureUVFunc)
482 Возвращает Nodes
```

<a id="sym-877949"></a>

## UDMMaterialStageInputTextureUV::CreateTextureUVExpressions::__anon3ddaf11b0302

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSITextureUV.cpp, строка 441 · function

```
UDMMaterialStageInputTextureUV::CreateTextureUVExpressions::__anon3ddaf11b0302(FName InPropertyName, int32 InComponent, FName InInputName, float InDefaultValue)
```

Лямбда AST · строки 441–452

```
439 Захват лямбды — [InTextureUV, &InBuildState, &NameToInputIndex, TextureUVFunc, &Nodes]
442 Объявляет — UMaterialExpressionScalarParameter* ParamNode = CreateScalarParameter( InBuildState, InTextureUV->GetMaterialParameterName(InPropertyName, InComponent), InTextureUV->GetParameterGroup(InPropertyName, InComponent) );
448 Записывает в ParamNode->DefaultValue значение InDefaultValue
449 Вызывает ParamNode->ConnectExpression(TextureUVFunc->GetInput(NameToInputIndex[InInputName]), 0)
451 Вызывает Nodes.Add(ParamNode)
```

<a id="sym-877950"></a>

## UDMMaterialStageInputTextureUV::InitTextureUV

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSITextureUV.cpp, строка 485 · function

```
void UDMMaterialStageInputTextureUV::InitTextureUV()
```

AST · строки 485–497

```
487 Если (TextureUV)
489   Если (GUndo)
491     Вызывает TextureUV->Modify()
494   Вызывает TextureUV->SetParentComponent(this)
495   Вызывает TextureUV->GetOnUpdate().AddUObject(this, &UDMMaterialStageInputTextureUV::OnTextureUVUpdated)
```

<a id="sym-877951"></a>

## UDMMaterialStageInputTextureUV::AddEffects

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSITextureUV.cpp, строка 499 · function

```
void UDMMaterialStageInputTextureUV::AddEffects(const TSharedRef<FDMMaterialBuildState> & InBuildState,TArray<UMaterialExpression * > & InOutExpressions) const
```

AST · строки 499–525

```
501 Объявляет — UDMMaterialStage* Stage = GetStage();
503 Если (!Stage)
505   Завершает вызов без значения
508 Объявляет — UDMMaterialLayerObject* Layer = Stage->GetLayer();
510 Если (!Layer)
512   Завершает вызов без значения
515 Объявляет — UDMMaterialEffectStack* EffectStack = Layer->GetEffectStack();
517 Если (!EffectStack)
519   Завершает вызов без значения
522 Объявляет — int32 Channel = FDMMaterialStageConnectorChannel::WHOLE_CHANNEL;
523 Объявляет — int32 OutputIndex = 0;
524 Вызывает EffectStack->ApplyEffects(InBuildState, EDMMaterialEffectTarget::TextureUV, InOutExpressions, Channel, OutputIndex)
```

<a id="sym-877952"></a>

## UDMMaterialStageInputThroughput::SetMaterialStageThroughputClass

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIThroughput.cpp, строка 22 · function

```
void UDMMaterialStageInputThroughput::SetMaterialStageThroughputClass(TSubclassOf<UDMMaterialStageThroughput> InMaterialStageThroughputClass)
```

AST · строки 22–65

```
24 Если (GetMaterialStageThroughputClass() == InMaterialStageThroughputClass)
26   Завершает вызов без значения
29 Вызывает OutputConnectors.Empty()
31 Если (SubStage)
33   Если (GUndo)
35     Вызывает SubStage->Modify()
38   Вызывает SubStage->SetParentComponent(nullptr)
39   Вызывает SubStage->GetOnUpdate().RemoveAll(this)
40   Вызывает SubStage->SetComponentState(EDMComponentLifetimeState::Removed)
41   Записывает в SubStage значение nullptr
44 Если (InMaterialStageThroughputClass.Get())
46   Записывает в SubStage значение UDMMaterialSubStage::CreateMaterialSubStage(GetStage())
47   Вызывает check(SubStage)
49   Вызывает InitSubStage()
51   Объявляет — UDMMaterialStageThroughput* Throughput = NewObject<UDMMaterialStageThroughput>(SubStage, InMaterialStageThroughputClass, NAME_None, RF_Transactional);
52   Вызывает check(Throughput)
54   Вызывает SubStage->SetSource(Throughput)
56   Записывает в OutputConnectors значение Throughput->GetOutputConnectors()
58   Если (IsComponentAdded())
60     Вызывает SubStage->SetComponentState(EDMComponentLifetimeState::Added)
64 Вызывает Update(this, EDMUpdateType::Structure)
```

<a id="sym-877953"></a>

## UDMMaterialStageInputThroughput::GetMaterialStageThroughput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIThroughput.cpp, строка 67 · function

```
UDMMaterialStageThroughput * UDMMaterialStageInputThroughput::GetMaterialStageThroughput() const
```

AST · строки 67–75

```
69 Если (SubStage)
71   Возвращает Cast<UDMMaterialStageThroughput>(SubStage->GetSource())
74 Возвращает nullptr
```

<a id="sym-877954"></a>

## UDMMaterialStageInputThroughput::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIThroughput.cpp, строка 77 · function

```
void UDMMaterialStageInputThroughput::OnComponentAdded()
```

AST · строки 77–85

```
79 Вызывает UDMMaterialStageInput::OnComponentAdded()
81 Если (IsComponentValid() && SubStage)
83   Вызывает SubStage->SetComponentState(EDMComponentLifetimeState::Added)
```

<a id="sym-877955"></a>

## UDMMaterialStageInputThroughput::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIThroughput.cpp, строка 87 · function

```
void UDMMaterialStageInputThroughput::OnComponentRemoved()
```

AST · строки 87–100

```
89 Вызывает Super::OnComponentRemoved()
91 Если (SubStage)
93   Если (GUndo)
95     Вызывает SubStage->Modify()
98   Вызывает SubStage->SetComponentState(EDMComponentLifetimeState::Removed)
```

<a id="sym-877956"></a>

## UDMMaterialStageInputThroughput::GetComponentPathInternal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIThroughput.cpp, строка 102 · function

```
void UDMMaterialStageInputThroughput::GetComponentPathInternal(TArray<FString> & OutChildComponentPathComponents) const
```

AST · строки 102–114

```
105 Если (OutChildComponentPathComponents.IsEmpty() == false && SubStage)
107   Если (OutChildComponentPathComponents.Last() == SubStage->GetComponentPathComponent())
109     Записывает в OutChildComponentPathComponents.Last() значение FString(TEXT("SubStage"))
113 Вызывает Super::GetComponentPathInternal(OutChildComponentPathComponents)
```

<a id="sym-877957"></a>

## UDMMaterialStageInputThroughput::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIThroughput.cpp, строка 116 · function

```
UDMMaterialComponent * UDMMaterialStageInputThroughput::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

AST · строки 116–125

```
119 Если (InPathSegment.GetToken() == SubStagePathToken)
121   Возвращает SubStage
124 Возвращает Super::GetSubComponentByPath(InPath, InPathSegment)
```

<a id="sym-877958"></a>

## UDMMaterialStageInputThroughput::InitSubStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIThroughput.cpp, строка 127 · function

```
void UDMMaterialStageInputThroughput::InitSubStage()
```

AST · строки 127–139

```
129 Если (SubStage)
131   Если (GUndo)
133     Вызывает SubStage->Modify()
136   Вызывает SubStage->SetParentComponent(this)
137   Вызывает SubStage->GetOnUpdate().AddUObject(this, &UDMMaterialStageInputThroughput::OnSubStageUpdated)
```

<a id="sym-877959"></a>

## UDMMaterialStageInputThroughput::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIThroughput.cpp, строка 141 · function

```
void UDMMaterialStageInputThroughput::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

AST · строки 141–157

```
143 Если (!IsComponentValid() || !IsComponentAdded())
145   Завершает вызов без значения
148 Вызывает check(SubStage)
150 Если (InBuildState->HasStageSource(this))
152   Завершает вызов без значения
155 Вызывает SubStage->GenerateExpressions(InBuildState)
156 Вызывает InBuildState->AddStageSourceExpressions(this, InBuildState->GetStageExpressions(SubStage))
```

<a id="sym-877960"></a>

## UDMMaterialStageInputThroughput::GetInnateMaskOutput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIThroughput.cpp, строка 159 · function

```
int32 UDMMaterialStageInputThroughput::GetInnateMaskOutput(int32 OutputIndex,int32 OutputChannels) const
```

AST · строки 159–167

```
161 Если (UDMMaterialStageThroughput* Throughput = GetMaterialStageThroughput())
163   Возвращает Throughput->GetInnateMaskOutput(OutputIndex, OutputChannels)
166 Возвращает Super::GetInnateMaskOutput(OutputIndex, OutputChannels)
```

<a id="sym-877961"></a>

## UDMMaterialStageInputThroughput::GetOutputChannelOverride

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIThroughput.cpp, строка 169 · function

```
int32 UDMMaterialStageInputThroughput::GetOutputChannelOverride(int32 InOutputIndex) const
```

AST · строки 169–177

```
171 Если (UDMMaterialStageThroughput* Throughput = GetMaterialStageThroughput())
173   Возвращает Throughput->GetOutputChannelOverride(InOutputIndex)
176 Возвращает Super::GetOutputChannelOverride(InOutputIndex)
```

<a id="sym-877962"></a>

## UDMMaterialStageInputThroughput::IsPropertyVisible

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIThroughput.cpp, строка 179 · function

```
bool UDMMaterialStageInputThroughput::IsPropertyVisible(FName Property) const
```

AST · строки 179–187

```
181 Если (UDMMaterialStageThroughput* Throughput = GetMaterialStageThroughput())
183   Возвращает Throughput->IsPropertyVisible(Property)
186 Возвращает Super::IsPropertyVisible(Property)
```

<a id="sym-877963"></a>

## UDMMaterialStageInputThroughput::Modify

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIThroughput.cpp, строка 189 · function

```
bool UDMMaterialStageInputThroughput::Modify(bool bInAlwaysMarkDirty)
```

AST · строки 189–199

```
191 Объявляет — const bool bSaved = Super::Modify(bInAlwaysMarkDirty);
193 Если (SubStage)
195   Вызывает SubStage->Modify(bInAlwaysMarkDirty)
198 Возвращает bSaved
```

<a id="sym-877964"></a>

## UDMMaterialStageInputThroughput::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIThroughput.cpp, строка 201 · function

```
void UDMMaterialStageInputThroughput::PostLoad()
```

AST · строки 201–211

```
203 Вызывает Super::PostLoad()
205 Если (!IsComponentValid())
207   Завершает вызов без значения
210 Вызывает InitSubStage()
```

<a id="sym-877965"></a>

## UDMMaterialStageInputThroughput::PostEditImport

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIThroughput.cpp, строка 213 · function

```
void UDMMaterialStageInputThroughput::PostEditImport()
```

AST · строки 213–223

```
215 Вызывает Super::PostEditImport()
217 Если (!IsComponentValid())
219   Завершает вызов без значения
222 Вызывает InitSubStage()
```

<a id="sym-877966"></a>

## UDMMaterialStageInputThroughput::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIThroughput.cpp, строка 225 · function

```
void UDMMaterialStageInputThroughput::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

AST · строки 225–241

```
228 Вызывает Super::PostEditorDuplicate(InMaterialModel, InParent)
230 Если (SubStage)
232   Если (GUndo)
234     Вызывает SubStage->Modify()
237   Вызывает SubStage->PostEditorDuplicate(InMaterialModel, this)
240 Вызывает InitSubStage()
```

<a id="sym-877967"></a>

## UDMMaterialStageInputThroughput::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIThroughput.cpp, строка 243 · function

```
FText UDMMaterialStageInputThroughput::GetComponentDescription() const
```

AST · строки 243–259

```
245 Если (UDMMaterialStageThroughput* Throughput = GetMaterialStageThroughput())
247   Возвращает Throughput->GetComponentDescription()
250 Если (TSubclassOf<UDMMaterialStageThroughput> MaterialStageThroughputClass = GetMaterialStageThroughputClass())
252   Вызывает check(MaterialStageThroughputClass.Get())
253   Объявляет — UDMMaterialStageThroughput* ThroughputCDO = Cast<UDMMaterialStageThroughput>(MaterialStageThroughputClass->GetDefaultObject(/* Create if needed */ true));
255   Возвращает ThroughputCDO->GetComponentDescription()
258 Возвращает Super::GetComponentDescription()
```

<a id="sym-877968"></a>

## UDMMaterialStageInputThroughput::GetComponentIcon

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIThroughput.cpp, строка 261 · function

```
FSlateIcon UDMMaterialStageInputThroughput::GetComponentIcon() const
```

AST · строки 261–277

```
263 Если (UDMMaterialStageThroughput* Throughput = GetMaterialStageThroughput())
265   Возвращает Throughput->GetComponentIcon()
268 Если (TSubclassOf<UDMMaterialStageThroughput> MaterialStageThroughputClass = GetMaterialStageThroughputClass())
270   Вызывает check(MaterialStageThroughputClass.Get())
271   Объявляет — UDMMaterialStageThroughput* ThroughputCDO = Cast<UDMMaterialStageThroughput>(MaterialStageThroughputClass->GetDefaultObject(/* Create if needed */ true));
273   Возвращает ThroughputCDO->GetComponentIcon()
276 Возвращает Super::GetComponentIcon()
```

<a id="sym-877969"></a>

## UDMMaterialStageInputThroughput::GetChannelDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIThroughput.cpp, строка 279 · function

```
FText UDMMaterialStageInputThroughput::GetChannelDescription(const FDMMaterialStageConnectorChannel & Channel)
```

AST · строки 279–289

```
281 Если (TSubclassOf<UDMMaterialStageThroughput> MaterialStageThroughputClass = GetMaterialStageThroughputClass())
283   Объявляет — UDMMaterialStageThroughput* ThroughputCDO = Cast<UDMMaterialStageThroughput>(MaterialStageThroughputClass->GetDefaultObject(true));
285   Возвращает ThroughputCDO->GetDescription()
288 Возвращает FText::GetEmpty()
```

<a id="sym-877970"></a>

## UDMMaterialStageInputThroughput::GetMaterialStageThroughputClass

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIThroughput.cpp, строка 291 · function

```
TSubclassOf<UDMMaterialStageThroughput> UDMMaterialStageInputThroughput::GetMaterialStageThroughputClass() const
```

AST · строки 291–299

```
293 Если (UDMMaterialStageThroughput* Throughput = GetMaterialStageThroughput())
295   Возвращает Throughput->GetClass()
298 Возвращает nullptr
```

<a id="sym-877971"></a>

## UDMMaterialStageInputThroughput::UDMMaterialStageInputThroughput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIThroughput.cpp, строка 301 · function

```
UDMMaterialStageInputThroughput::UDMMaterialStageInputThroughput()
```

AST · строки 301–305

```
302 Инициализирует — : SubStage(nullptr)
304 Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialStageInputThroughput, SubStage))
```

<a id="sym-877972"></a>

## UDMMaterialStageInputThroughput::OnSubStageUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIThroughput.cpp, строка 307 · function

```
void UDMMaterialStageInputThroughput::OnSubStageUpdated(UDMMaterialComponent * InComponent,UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

AST · строки 307–318

```
309 Если (!IsComponentValid())
311   Завершает вызов без значения
314 Если (InSource == SubStage)
316   Вызывает Update(InSource, InUpdateType)
```

<a id="sym-877973"></a>

## UDMMaterialStageInputValue::CreateStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 29 · function

```
UDMMaterialStage * UDMMaterialStageInputValue::CreateStage(UDMMaterialValue * InValue,UDMMaterialLayerObject * InLayer)
```

AST · строки 29–44

```
31 Вызывает check(InValue)
33 Объявляет — const FDMUpdateGuard Guard;
35 Объявляет — UDMMaterialStage* NewStage = UDMMaterialStage::CreateMaterialStage(InLayer);
37 Объявляет — UDMMaterialStageInputValue* InputValue = NewObject<UDMMaterialStageInputValue>(NewStage, NAME_None, RF_Transactional);
38 Вызывает check(InputValue)
39 Вызывает InputValue->SetValue(InValue)
41 Вызывает NewStage->SetSource(InputValue)
43 Возвращает NewStage
```

<a id="sym-877974"></a>

## UDMMaterialStageInputValue::ChangeStageSource_NewLocalValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 46 · function

```
UDMMaterialStageInputValue * UDMMaterialStageInputValue::ChangeStageSource_NewLocalValue(UDMMaterialStage * InStage,EDMValueType InValueType)
```

AST · строки 46–52

```
48 Возвращает ChangeStageSource_NewLocalValue( InStage, UDMValueDefinitionLibrary::GetValueDefinition(InValueType).GetValueClass() )
```

<a id="sym-877975"></a>

## UDMMaterialStageInputValue::ChangeStageSource_NewLocalValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 54 · function

```
UDMMaterialStageInputValue * UDMMaterialStageInputValue::ChangeStageSource_NewLocalValue(UDMMaterialStage * InStage,TSubclassOf<UDMMaterialValue> InValueClass)
```

AST · строки 54–88

```
56 Вызывает check(InStage)
58 Если (!InStage->CanChangeSource())
60   Возвращает nullptr
63 Объявляет — UDMMaterialLayerObject* Layer = InStage->GetLayer();
64 Вызывает check(Layer)
66 Объявляет — UDMMaterialSlot* Slot = Layer->GetSlot();
67 Вызывает check(Slot)
69 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = Slot->GetMaterialModelEditorOnlyData();
70 Вызывает check(ModelEditorOnlyData)
72 Объявляет — UDynamicMaterialModel* MaterialModel = ModelEditorOnlyData->GetMaterialModel();
73 Вызывает check(MaterialModel)
77 Объявляет — UDMMaterialValue* NewValue = UDMMaterialValue::CreateMaterialValue(MaterialModel, TEXT(""), InValueClass, true);
78 Вызывает check(NewValue)
80 Объявляет — UDMMaterialStageInputValue* InputValue = InStage->ChangeSource<UDMMaterialStageInputValue>( [NewValue](UDMMaterialStage* InStage, UDMMaterialStageSource* InNewSource) { const FDMUpdateGuard Guard; CastChecked<UDMMaterialStageInputValue>(InNewSource)->SetValue(NewValue); });
87 Возвращает InputValue
```

<a id="sym-877976"></a>

## UDMMaterialStageInputValue::ChangeStageSource_NewLocalValue::__anon7ad1c5fc0102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 82 · function

```
UDMMaterialStageInputValue::ChangeStageSource_NewLocalValue::__anon7ad1c5fc0102(UDMMaterialStage* InStage, UDMMaterialStageSource* InNewSource)
```

Лямбда AST · строки 82–85

```
81 Захват лямбды — [NewValue]
83 Объявляет — const FDMUpdateGuard Guard;
84 Вызывает CastChecked<UDMMaterialStageInputValue>(InNewSource)->SetValue(NewValue)
```

<a id="sym-877977"></a>

## UDMMaterialStageInputValue::ChangeStageSource_Value

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 90 · function

```
UDMMaterialStageInputValue * UDMMaterialStageInputValue::ChangeStageSource_Value(UDMMaterialStage * InStage,UDMMaterialValue * InValue)
```

AST · строки 90–119

```
92 Вызывает check(InStage)
94 Если (!InStage->CanChangeSource())
96   Возвращает nullptr
99 Объявляет — UDMMaterialLayerObject* Layer = InStage->GetLayer();
100 Вызывает check(Layer)
102 Объявляет — UDMMaterialSlot* Slot = Layer->GetSlot();
103 Вызывает check(Slot)
105 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = Slot->GetMaterialModelEditorOnlyData();
106 Вызывает check(ModelEditorOnlyData)
108 Объявляет — UDynamicMaterialModel* MaterialModel = ModelEditorOnlyData->GetMaterialModel();
109 Вызывает check(MaterialModel)
111 Объявляет — UDMMaterialStageInputValue* InputValue = InStage->ChangeSource<UDMMaterialStageInputValue>( [InValue](UDMMaterialStage* InStage, UDMMaterialStageSource* InNewSource) { const FDMUpdateGuard Guard; CastChecked<UDMMaterialStageInputValue>(InNewSource)->SetValue(InValue); });
118 Возвращает InputValue
```

<a id="sym-877978"></a>

## UDMMaterialStageInputValue::ChangeStageSource_Value::__anon7ad1c5fc0202

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 113 · function

```
UDMMaterialStageInputValue::ChangeStageSource_Value::__anon7ad1c5fc0202(UDMMaterialStage* InStage, UDMMaterialStageSource* InNewSource)
```

Лямбда AST · строки 113–116

```
112 Захват лямбды — [InValue]
114 Объявляет — const FDMUpdateGuard Guard;
115 Вызывает CastChecked<UDMMaterialStageInputValue>(InNewSource)->SetValue(InValue)
```

<a id="sym-877979"></a>

## UDMMaterialStageInputValue::ChangeStageSource_NewValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 121 · function

```
UDMMaterialStageInputValue * UDMMaterialStageInputValue::ChangeStageSource_NewValue(UDMMaterialStage * InStage,EDMValueType InValueType)
```

AST · строки 121–127

```
123 Возвращает ChangeStageSource_NewValue( InStage, UDMValueDefinitionLibrary::GetValueDefinition(InValueType).GetValueClass() )
```

<a id="sym-877980"></a>

## UDMMaterialStageInputValue::ChangeStageSource_NewValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 129 · function

```
UDMMaterialStageInputValue * UDMMaterialStageInputValue::ChangeStageSource_NewValue(UDMMaterialStage * InStage,TSubclassOf<UDMMaterialValue> InValueClass)
```

AST · строки 129–162

```
132 Вызывает check(InStage)
134 Если (!InStage->CanChangeSource())
136   Возвращает nullptr
139 Объявляет — UDMMaterialLayerObject* Layer = InStage->GetLayer();
140 Вызывает check(Layer)
142 Объявляет — UDMMaterialSlot* Slot = Layer->GetSlot();
143 Вызывает check(Slot)
145 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = Slot->GetMaterialModelEditorOnlyData();
146 Вызывает check(ModelEditorOnlyData)
148 Объявляет — UDynamicMaterialModel* MaterialModel = ModelEditorOnlyData->GetMaterialModel();
149 Вызывает check(MaterialModel)
151 Объявляет — UDMMaterialValue* NewValue = MaterialModel->AddValue(InValueClass);
152 Вызывает check(NewValue)
154 Объявляет — UDMMaterialStageInputValue* InputValue = InStage->ChangeSource<UDMMaterialStageInputValue>( [NewValue](UDMMaterialStage* InStage, UDMMaterialStageSource* InNewSource) { const FDMUpdateGuard Guard; CastChecked<UDMMaterialStageInputValue>(InNewSource)->SetValue(NewValue); });
161 Возвращает InputValue
```

<a id="sym-877981"></a>

## UDMMaterialStageInputValue::ChangeStageSource_NewValue::__anon7ad1c5fc0302

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 156 · function

```
UDMMaterialStageInputValue::ChangeStageSource_NewValue::__anon7ad1c5fc0302(UDMMaterialStage* InStage, UDMMaterialStageSource* InNewSource)
```

Лямбда AST · строки 156–159

```
155 Захват лямбды — [NewValue]
157 Объявляет — const FDMUpdateGuard Guard;
158 Вызывает CastChecked<UDMMaterialStageInputValue>(InNewSource)->SetValue(NewValue)
```

<a id="sym-877982"></a>

## UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 164 · function

```
UDMMaterialStageInputValue * UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue(UDMMaterialStage * InStage,int32 InInputIdx,int32 InInputChannel,EDMValueType InValueType,int32 InOutputChannel)
```

AST · строки 164–174

```
167 Возвращает ChangeStageInput_NewLocalValue( InStage, InInputIdx, InInputChannel, UDMValueDefinitionLibrary::GetValueDefinition(InValueType).GetValueClass(), InOutputChannel )
```

<a id="sym-877983"></a>

## UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 176 · function

```
UDMMaterialStageInputValue * UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue(UDMMaterialStage * InStage,int32 InInputIdx,int32 InInputChannel,TSubclassOf<UDMMaterialValue> InValueClass,int32 InOutputChannel)
```

AST · строки 176–222

```
179 Вызывает check(InStage)
181 Объявляет — UDMMaterialStageSource* Source = InStage->GetSource();
182 Вызывает check(Source)
184 Объявляет — UDMMaterialStageThroughput* Throughput = Cast<UDMMaterialStageThroughput>(Source);
185 Вызывает check(Throughput)
187 Объявляет — const TArray<FDMMaterialStageConnector>& InputConnectors = Throughput->GetInputConnectors();
188 Вызывает check(InputConnectors.IsValidIndex(InInputIdx))
189 Вызывает check(Throughput->CanInputAcceptType(InInputIdx, InValueClass.GetDefaultObject()->GetType()))
191 Объявляет — UDMMaterialLayerObject* Layer = InStage->GetLayer();
192 Вызывает check(Layer)
194 Объявляет — UDMMaterialSlot* Slot = Layer->GetSlot();
195 Вызывает check(Slot)
197 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = Slot->GetMaterialModelEditorOnlyData();
198 Вызывает check(ModelEditorOnlyData)
200 Объявляет — UDynamicMaterialModel* MaterialModel = ModelEditorOnlyData->GetMaterialModel();
201 Вызывает check(MaterialModel)
205 Объявляет — UDMMaterialValue* NewValue = UDMMaterialValue::CreateMaterialValue(MaterialModel, TEXT(""), InValueClass, true);
206 Вызывает check(NewValue)
208 Объявляет — UDMMaterialStageInputValue* NewInputValue = InStage->ChangeInput<UDMMaterialStageInputValue>( InInputIdx, InInputChannel, 0, InOutputChannel, [NewValue](UDMMaterialStage* InStage, UDMMaterialStageInput* InNewInput) { const FDMUpdateGuard Guard; CastChecked<UDMMaterialStageInputValue>(InNewInput)->SetValue(NewValue); } );
217 Вызывает NewInputValue->ApplyDefaultLayerSettings()
219 Вызывает NewInputValue->ApplyWholeLayerValue()
221 Возвращает NewInputValue
```

<a id="sym-877984"></a>

## UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue::__anon7ad1c5fc0402

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 211 · function

```
UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue::__anon7ad1c5fc0402(UDMMaterialStage* InStage, UDMMaterialStageInput* InNewInput)
```

Лямбда AST · строки 211–214

```
210 Захват лямбды — [NewValue]
212 Объявляет — const FDMUpdateGuard Guard;
213 Вызывает CastChecked<UDMMaterialStageInputValue>(InNewInput)->SetValue(NewValue)
```

<a id="sym-877985"></a>

## UDMMaterialStageInputValue::ChangeStageInput_Value

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 224 · function

```
UDMMaterialStageInputValue * UDMMaterialStageInputValue::ChangeStageInput_Value(UDMMaterialStage * InStage,int32 InInputIdx,int32 InInputChannel,UDMMaterialValue * InValue,int32 OutputChannel)
```

AST · строки 224–273

```
226 Вызывает check(InStage)
227 Вызывает check(InValue)
229 Объявляет — UDMMaterialStageSource* Source = InStage->GetSource();
230 Вызывает check(Source)
232 Объявляет — UDMMaterialStageThroughput* Throughput = Cast<UDMMaterialStageThroughput>(Source);
233 Вызывает check(Throughput)
235 Объявляет — const TArray<FDMMaterialStageConnector>& InputConnectors = Throughput->GetInputConnectors();
236 Вызывает check(InputConnectors.IsValidIndex(InInputIdx))
238 Если (OutputChannel == FDMMaterialStageConnectorChannel::WHOLE_CHANNEL)
240   Вызывает check(Throughput->CanInputAcceptType(InInputIdx, InValue->GetType()))
242 Иначе
244   Вызывает check(UDMValueDefinitionLibrary::GetValueDefinition(InValue->GetType()).IsFloatType())
245   Вызывает check(Throughput->CanInputAcceptType(InInputIdx, EDMValueType::VT_Float1))
248 Объявляет — UDMMaterialLayerObject* Layer = InStage->GetLayer();
249 Вызывает check(Layer)
251 Объявляет — UDMMaterialSlot* Slot = Layer->GetSlot();
252 Вызывает check(Slot)
254 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = Slot->GetMaterialModelEditorOnlyData();
255 Вызывает check(ModelEditorOnlyData)
257 Объявляет — UDynamicMaterialModel* MaterialModel = ModelEditorOnlyData->GetMaterialModel();
258 Вызывает check(MaterialModel)
259 Вызывает check(MaterialModel == InValue->GetMaterialModel())
261 Объявляет — UDMMaterialStageInputValue* NewInputValue = InStage->ChangeInput<UDMMaterialStageInputValue>( InInputIdx, InInputChannel, 0, OutputChannel, [InValue](UDMMaterialStage* InStage, UDMMaterialStageInput* InNewInput) { const FDMUpdateGuard Guard; CastChecked<UDMMaterialStageInputValue>(InNewInput)->SetValue(InValue); } );
270 Вызывает NewInputValue->ApplyWholeLayerValue()
272 Возвращает NewInputValue
```

<a id="sym-877986"></a>

## UDMMaterialStageInputValue::ChangeStageInput_Value::__anon7ad1c5fc0502

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 264 · function

```
UDMMaterialStageInputValue::ChangeStageInput_Value::__anon7ad1c5fc0502(UDMMaterialStage* InStage, UDMMaterialStageInput* InNewInput)
```

Лямбда AST · строки 264–267

```
263 Захват лямбды — [InValue]
265 Объявляет — const FDMUpdateGuard Guard;
266 Вызывает CastChecked<UDMMaterialStageInputValue>(InNewInput)->SetValue(InValue)
```

<a id="sym-877987"></a>

## UDMMaterialStageInputValue::ChangeStageInput_NewValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 275 · function

```
UDMMaterialStageInputValue * UDMMaterialStageInputValue::ChangeStageInput_NewValue(UDMMaterialStage * InStage,int32 InInputIdx,int32 InInputChannel,EDMValueType InValueType,int32 InOutputChannel)
```

AST · строки 275–285

```
278 Возвращает ChangeStageInput_NewValue( InStage, InInputIdx, InInputChannel, UDMValueDefinitionLibrary::GetValueDefinition(InValueType).GetValueClass(), InOutputChannel )
```

<a id="sym-877988"></a>

## UDMMaterialStageInputValue::ChangeStageInput_NewValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 287 · function

```
UDMMaterialStageInputValue * UDMMaterialStageInputValue::ChangeStageInput_NewValue(UDMMaterialStage * InStage,int32 InInputIdx,int32 InInputChannel,TSubclassOf<UDMMaterialValue> InValueClass,int32 InOutputChannel)
```

AST · строки 287–329

```
290 Вызывает check(InStage)
292 Объявляет — UDMMaterialStageSource* Source = InStage->GetSource();
293 Вызывает check(Source)
295 Объявляет — UDMMaterialStageThroughput* Throughput = Cast<UDMMaterialStageThroughput>(Source);
296 Вызывает check(Throughput)
298 Объявляет — const TArray<FDMMaterialStageConnector>& InputConnectors = Throughput->GetInputConnectors();
299 Вызывает check(InputConnectors.IsValidIndex(InInputIdx))
300 Вызывает check(Throughput->CanInputAcceptType(InInputIdx, InValueClass.GetDefaultObject()->GetType()))
302 Объявляет — UDMMaterialLayerObject* Layer = InStage->GetLayer();
303 Вызывает check(Layer)
305 Объявляет — UDMMaterialSlot* Slot = Layer->GetSlot();
306 Вызывает check(Slot)
308 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = Slot->GetMaterialModelEditorOnlyData();
309 Вызывает check(ModelEditorOnlyData)
311 Объявляет — UDynamicMaterialModel* MaterialModel = ModelEditorOnlyData->GetMaterialModel();
312 Вызывает check(MaterialModel)
314 Объявляет — UDMMaterialValue* NewValue = MaterialModel->AddValue(InValueClass);
315 Вызывает check(NewValue)
317 Объявляет — UDMMaterialStageInputValue* NewInputValue = InStage->ChangeInput<UDMMaterialStageInputValue>( InInputIdx, InInputChannel, 0, InOutputChannel, [NewValue](UDMMaterialStage* InStage, UDMMaterialStageInput* InNewInput) { const FDMUpdateGuard Guard; CastChecked<UDMMaterialStageInputValue>(InNewInput)->SetValue(NewValue); } );
326 Вызывает NewInputValue->ApplyWholeLayerValue()
328 Возвращает NewInputValue
```

<a id="sym-877989"></a>

## UDMMaterialStageInputValue::ChangeStageInput_NewValue::__anon7ad1c5fc0602

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 320 · function

```
UDMMaterialStageInputValue::ChangeStageInput_NewValue::__anon7ad1c5fc0602(UDMMaterialStage* InStage, UDMMaterialStageInput* InNewInput)
```

Лямбда AST · строки 320–323

```
319 Захват лямбды — [NewValue]
321 Объявляет — const FDMUpdateGuard Guard;
322 Вызывает CastChecked<UDMMaterialStageInputValue>(InNewInput)->SetValue(NewValue)
```

<a id="sym-877990"></a>

## UDMMaterialStageInputValue::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 331 · function

```
FText UDMMaterialStageInputValue::GetComponentDescription() const
```

AST · строки 331–370

```
333 Если (!Value->IsComponentValid())
335   Возвращает FText::GetEmpty()
338 Если (Value->GetParameter())
340   Если (Value->IsLocal())
342     Объявляет — static const FText Template = LOCTEXT("ComponentDescriptionLocalNamed", "{0}");
344     Возвращает FText::Format(Template, Value->GetTypeName())
347   Иначе
349     Объявляет — static const FText Template = LOCTEXT("ComponentDescriptionGlobalNamed", "{0} (Global)");
351     Возвращает FText::Format(Template, Value->GetTypeName())
354 Иначе
356   Если (Value->IsLocal())
358     Объявляет — static const FText Template = LOCTEXT("ComponentDescriptionLocal", "{0}");
360     Возвращает FText::Format(Template, Value->GetTypeName())
363   Иначе
365     Объявляет — static const FText Template = LOCTEXT("ComponentDescriptionGlobal", "{0} (Global)");
367     Возвращает FText::Format(Template, Value->GetTypeName())
```

<a id="sym-877991"></a>

## UDMMaterialStageInputValue::GetComponentIcon

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 372 · function

```
FSlateIcon UDMMaterialStageInputValue::GetComponentIcon() const
```

AST · строки 372–380

```
374 Если (Value && Value->IsComponentValid())
376   Возвращает Value->GetComponentIcon()
379 Возвращает Super::GetComponentIcon()
```

<a id="sym-877992"></a>

## UDMMaterialStageInputValue::GetChannelDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 382 · function

```
FText UDMMaterialStageInputValue::GetChannelDescription(const FDMMaterialStageConnectorChannel & Channel)
```

AST · строки 382–398

```
384 Если (!Value->IsComponentValid())
386   Возвращает FText::GetEmpty()
389 Если (Value->IsLocal())
391   Возвращает LOCTEXT("LocalValue", "Local Value")
394 Возвращает FText::Format( LOCTEXT("ChannelDescriptionGlobal", "Value {0} (Global)"), FText::FromName(Value->GetMaterialParameterName()) )
```

<a id="sym-877993"></a>

## UDMMaterialStageInputValue::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 400 · function

```
void UDMMaterialStageInputValue::SetValue(UDMMaterialValue * InValue)
```

AST · строки 400–467

```
402 Если (!IsComponentValid())
404   Завершает вызов без значения
407 Если (Value == InValue)
409   Завершает вызов без значения
412 Если (InValue)
414   Если (UDMMaterialStage* Stage = GetStage())
416     Если (UDMMaterialLayerObject* Layer = Stage->GetLayer())
418       Если (UDMMaterialSlot* Slot = Layer->GetSlot())
420         Если (UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = Slot->GetMaterialModelEditorOnlyData())
422           Если (ModelEditorOnlyData->GetMaterialModel() != InValue->GetMaterialModel())
424             Завершает вызов без значения
432 Если (Value)
434   Вызывает DeinitInputValue()
436   Если (!IsSharedStageValue())
438     Если (GUndo)
440       Вызывает Value->Modify()
443     Вызывает Value->SetComponentState(EDMComponentLifetimeState::Removed)
447 Записывает в Value значение InValue
449 Если (Value)
451   Вызывает InitInputValue()
453   Если (IsComponentAdded())
455     Если (GUndo)
457       Вызывает Value->Modify()
460     Вызывает Value->SetComponentState(EDMComponentLifetimeState::Added)
464 Вызывает UpdateOutputConnectors()
466 Вызывает Update(this, EDMUpdateType::Structure)
```

<a id="sym-877994"></a>

## UDMMaterialStageInputValue::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 469 · function

```
void UDMMaterialStageInputValue::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

AST · строки 469–488

```
471 Если (!IsComponentValid() || !IsComponentAdded())
473   Завершает вызов без значения
476 Если (InBuildState->HasStageSource(this))
478   Завершает вызов без значения
481 Если (!Value)
483   Завершает вызов без значения
486 Вызывает Value->GenerateExpression(InBuildState)
487 Вызывает InBuildState->AddStageSourceExpressions(this, InBuildState->GetValueExpressions(Value))
```

<a id="sym-877995"></a>

## UDMMaterialStageInputValue::GetInnateMaskOutput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 490 · function

```
int32 UDMMaterialStageInputValue::GetInnateMaskOutput(int32 OutputIndex,int32 OutputChannels) const
```

AST · строки 490–498

```
492 Если (OutputIndex == 0 && Value)
494   Возвращает Value->GetInnateMaskOutput(OutputChannels)
497 Возвращает UDMMaterialStageSource::GetInnateMaskOutput(OutputIndex, OutputChannels)
```

<a id="sym-877996"></a>

## UDMMaterialStageInputValue::ApplyDefaultLayerSettings

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 500 · function

```
void UDMMaterialStageInputValue::ApplyDefaultLayerSettings()
```

AST · строки 500–577

```
502 Если (!Value)
504   Завершает вызов без значения
507 Объявляет — const EDMValueType ValueType = Value->GetType();
509 Выбор ветви — switch (ValueType)
511   Ветка EDMValueType::VT_Float3_RGB
512   Ветка EDMValueType::VT_Float4_RGBA
513   Ветка EDMValueType::VT_Texture
514     Выходит из ближайшего цикла или switch — break;
517   Ветка default
518     Завершает вызов без значения
521 Объявляет — const UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get();
523 Если (!Settings)
525   Завершает вызов без значения
528 Объявляет — UDMMaterialLayerObject* Layer = GetTypedParent<UDMMaterialLayerObject>(/* Allow Subclasses */ true);
530 Если (!Layer)
532   Завершает вызов без значения
535 Объявляет — const EDMMaterialPropertyType Property = Layer->GetMaterialProperty();
537 Если (Property == EDMMaterialPropertyType::None)
539   Завершает вызов без значения
542 Объявляет — const FDMDefaultMaterialPropertySlotValue& DefaultSlotValue = Settings->GetDefaultSlotValue(Property);
544 Выбор ветви — switch (ValueType)
546   Ветка EDMValueType::VT_Float3_RGB
548     Объявляет — UDMMaterialValueFloat3RGB* Float3Value = Cast<UDMMaterialValueFloat3RGB>(Value);
549     Вызывает Float3Value->SetDefaultValue(DefaultSlotValue.Color)
550     Вызывает Float3Value->ApplyDefaultValue()
551     Выходит из ближайшего цикла или switch — break;
554   Ветка EDMValueType::VT_Float4_RGBA
556     Объявляет — UDMMaterialValueFloat4* Float4Value = Cast<UDMMaterialValueFloat4>(Value);
557     Вызывает Float4Value->SetDefaultValue(DefaultSlotValue.Color)
558     Вызывает Float4Value->ApplyDefaultValue()
559     Выходит из ближайшего цикла или switch — break;
562   Ветка EDMValueType::VT_Texture
564     Если (UTexture* Texture = DefaultSlotValue.Texture.LoadSynchronous())
566       Объявляет — UDMMaterialValueTexture* TextureValue = Cast<UDMMaterialValueTexture>(Value);
568       Если (TextureValue->GetClass() == UDMMaterialValueTexture::StaticClass() || !TextureValue->GetDefaultValue())
570         Вызывает TextureValue->SetDefaultValue(Texture)
571         Вызывает TextureValue->ApplyDefaultValue()
574     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-877997"></a>

## UDMMaterialStageInputValue::Modify

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 579 · function

```
bool UDMMaterialStageInputValue::Modify(bool bInAlwaysMarkDirty)
```

AST · строки 579–589

```
581 Объявляет — const bool bSaved = Super::Modify(bInAlwaysMarkDirty);
583 Если (Value)
585   Вызывает Value->Modify(bInAlwaysMarkDirty)
588 Возвращает bSaved
```

<a id="sym-877998"></a>

## UDMMaterialStageInputValue::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 591 · function

```
void UDMMaterialStageInputValue::OnComponentAdded()
```

AST · строки 591–609

```
593 Вызывает Super::OnComponentAdded()
595 Если (!IsComponentValid())
597   Завершает вызов без значения
600 Если (Value)
602   Если (GUndo)
604     Вызывает Value->Modify()
607   Вызывает Value->SetComponentState(EDMComponentLifetimeState::Added)
```

<a id="sym-877999"></a>

## UDMMaterialStageInputValue::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 611 · function

```
void UDMMaterialStageInputValue::OnComponentRemoved()
```

AST · строки 611–624

```
613 Вызывает Super::OnComponentRemoved()
615 Если (Value && !IsSharedStageValue())
617   Если (GUndo)
619     Вызывает Value->Modify()
622   Вызывает Value->SetComponentState(EDMComponentLifetimeState::Removed)
```

<a id="sym-878000"></a>

## UDMMaterialStageInputValue::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Components/MaterialStageInputs/DMMSIValue.cpp, строка 626 · function

```
UDMMaterialComponent * UDMMaterialStageInputValue::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

AST · строки 626–635

```
629 Если (InPathSegment.GetToken() == ValuePathToken)
631   Возвращает Value
634 Возвращает Super::GetSubComponentByPath(InPath, InPathSegment)
```

