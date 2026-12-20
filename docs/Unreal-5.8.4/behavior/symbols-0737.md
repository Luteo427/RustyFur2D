# Записи 736001–737000

[По модулям](README.md) · [Предыдущий том](symbols-0736.md) · [Следующий том](symbols-0738.md)

<a id="sym-736001"></a>

## FRigVMBlueprintCompilerContext::CopyTermDefaultsToDefaultObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintCompiler.h, строка 38 · prototype

```
UE_API void FRigVMBlueprintCompilerContext::CopyTermDefaultsToDefaultObject(UObject * DefaultObject)
```

[Разбор связанной реализации](symbols-0734.md#sym-733424)

<a id="sym-736002"></a>

## FRigVMBlueprintCompilerContext::EnsureProperGeneratedClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintCompiler.h, строка 39 · prototype

```
UE_API void FRigVMBlueprintCompilerContext::EnsureProperGeneratedClass(UClass * & TargetUClass)
```

[Разбор связанной реализации](symbols-0734.md#sym-733425)

<a id="sym-736003"></a>

## FRigVMBlueprintCompilerContext::SpawnNewClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintCompiler.h, строка 40 · prototype

```
UE_API void FRigVMBlueprintCompilerContext::SpawnNewClass(const FString & NewClassName)
```

[Разбор связанной реализации](symbols-0734.md#sym-733426)

<a id="sym-736004"></a>

## FRigVMBlueprintCompilerContext::OnNewClassSet

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintCompiler.h, строка 41 · prototype

```
UE_API void FRigVMBlueprintCompilerContext::OnNewClassSet(UBlueprintGeneratedClass * ClassToUse)
```

[Разбор связанной реализации](symbols-0734.md#sym-733427)

<a id="sym-736005"></a>

## FRigVMBlueprintCompilerContext::PruneIsolatedNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintCompiler.h, строка 42 · function

```
void FRigVMBlueprintCompilerContext::PruneIsolatedNodes(const TArray<UEdGraphNode * > & RootSet,TArray<UEdGraphNode * > & GraphNodes)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-736006"></a>

## FRigVMBlueprintCompilerContext::CleanAndSanitizeClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintCompiler.h, строка 43 · prototype

```
UE_API void FRigVMBlueprintCompilerContext::CleanAndSanitizeClass(UBlueprintGeneratedClass * ClassToClean,UObject * & InOldCDO)
```

[Разбор связанной реализации](symbols-0734.md#sym-733428)

<a id="sym-736007"></a>

## FRigVMBlueprintCompilerContext::MergeUbergraphPagesIn

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintCompiler.h, строка 44 · function

```
void FRigVMBlueprintCompilerContext::MergeUbergraphPagesIn(UEdGraph * Ubergraph)
```

Границы Ctags · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-736008"></a>

## FRigVMBlueprintCompilerContext::PreCompileUpdateBlueprintOnLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintCompiler.h, строка 45 · prototype

```
UE_API void FRigVMBlueprintCompilerContext::PreCompileUpdateBlueprintOnLoad(UBlueprint * BP)
```

[Разбор связанной реализации](symbols-0734.md#sym-733429)

<a id="sym-736009"></a>

## FRigVMBlueprintCompilerContext::CreateFunctionList

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintCompiler.h, строка 46 · function

```
void FRigVMBlueprintCompilerContext::CreateFunctionList()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-736010"></a>

## FRigVMBlueprintCompilerContext::ProcessOneFunctionGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintCompiler.h, строка 47 · function

```
void FRigVMBlueprintCompilerContext::ProcessOneFunctionGraph(UEdGraph * SourceGraph,bool bInternalFunction=false)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-736011"></a>

## FRigVMBlueprintCompilerContext::MarkCompilationFailed

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintCompiler.h, строка 52 · prototype

```
UE_API void FRigVMBlueprintCompilerContext::MarkCompilationFailed(const FString & Message)
```

[Разбор связанной реализации](symbols-0734.md#sym-733422)

Комментарий исходника

```
used to fail a compilation and mark the blueprint in error
```

<a id="sym-736012"></a>

## FRigVMOldPublicFunctionArg::FRigVMOldPublicFunctionArg

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 36 · function

```
FRigVMOldPublicFunctionArg::FRigVMOldPublicFunctionArg()
```

AST · строки 36–42

```
37 Инициализирует — : Name(NAME_None) , CPPType(NAME_None) , CPPTypeObjectPath(NAME_None) , bIsArray(false) , Direction(ERigVMPinDirection::Input)
42 Пустое тело функции.
```

<a id="sym-736013"></a>

## FRigVMOldPublicFunctionArg::GetPinType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 59 · prototype

```
UE_API FEdGraphPinType FRigVMOldPublicFunctionArg::GetPinType() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733430)

<a id="sym-736014"></a>

## FRigVMOldPublicFunctionData::FRigVMOldPublicFunctionData

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 67 · function

```
FRigVMOldPublicFunctionData::FRigVMOldPublicFunctionData()
```

AST · строки 67–69

```
68 Инициализирует — :Name(NAME_None)
69 Пустое тело функции.
```

<a id="sym-736015"></a>

## FRigVMOldPublicFunctionData::~FRigVMOldPublicFunctionData

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 71 · prototype

```
UE_API FRigVMOldPublicFunctionData::~FRigVMOldPublicFunctionData()
```

[Разбор связанной реализации](symbols-0734.md#sym-733431)

<a id="sym-736016"></a>

## FRigVMOldPublicFunctionData::IsMutable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 91 · prototype

```
UE_API bool FRigVMOldPublicFunctionData::IsMutable() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733432)

<a id="sym-736017"></a>

## URigVMBlueprint::GetRuntimeAssetInterface

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 100 · function

```
TScriptInterface<IRigVMRuntimeAssetInterface> URigVMBlueprint::GetRuntimeAssetInterface() const
```

AST · строки 100–100

```
100 Возвращает TScriptInterface<IRigVMRuntimeAssetInterface>(GetRigVMGeneratedClass())
```

<a id="sym-736018"></a>

## URigVMBlueprint::GetRuntimeAssetClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 101 · function

```
UClass * URigVMBlueprint::GetRuntimeAssetClass() const
```

Возвращает результат URigVMBlueprintGeneratedClass::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает URigVMBlueprintGeneratedClass::StaticClass()
```

<a id="sym-736019"></a>

## URigVMBlueprint::GetAssetObjectForEditor

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 102 · function

```
UObject * URigVMBlueprint::GetAssetObjectForEditor()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 102–102

```
102 Возвращает this
```

<a id="sym-736020"></a>

## URigVMBlueprint::BeginDestroy

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 103 · prototype

```
UE_API void URigVMBlueprint::BeginDestroy()
```

[Разбор связанной реализации](symbols-0734.md#sym-733433)

<a id="sym-736021"></a>

## URigVMBlueprint::GetObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 104 · function

```
UObject * URigVMBlueprint::GetObject()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 104–104

```
104 Возвращает this
```

<a id="sym-736022"></a>

## URigVMBlueprint::GetPublicGraphFunctions

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 105 · function

```
const TArray<FRigVMGraphFunctionHeader> & URigVMBlueprint::GetPublicGraphFunctions() const
```

Границы Ctags · строки 105–105

```
105 Возвращает PublicGraphFunctions
```

<a id="sym-736023"></a>

## URigVMBlueprint::SetPublicGraphFunctions

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 106 · function

```
void URigVMBlueprint::SetPublicGraphFunctions(const TArray<FRigVMGraphFunctionHeader> & InHeaders)
```

Выполняет присваивание PublicGraphFunctions из InHeaders. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–106

```
106 Записывает в PublicGraphFunctions значение InHeaders
```

<a id="sym-736024"></a>

## URigVMBlueprint::GetRigVMClient

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 107 · function

```
FRigVMClient * URigVMBlueprint::GetRigVMClient()
```

Применяет унарный оператор & к RigVMClient и возвращает результат.

AST · строки 107–107

```
107 Возвращает &RigVMClient
```

<a id="sym-736025"></a>

## URigVMBlueprint::GetRigVMClient

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 108 · function

```
const FRigVMClient * URigVMBlueprint::GetRigVMClient() const
```

Применяет унарный оператор & к RigVMClient и возвращает результат.

AST · строки 108–108

```
108 Возвращает &RigVMClient
```

<a id="sym-736026"></a>

## URigVMBlueprint::GetAssetVariant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 109 · function

```
FRigVMVariant & URigVMBlueprint::GetAssetVariant()
```

Границы Ctags · строки 109–109

```
109 Возвращает AssetVariant
```

<a id="sym-736027"></a>

## URigVMBlueprint::GetAssetVariant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 110 · function

```
const FRigVMVariant & URigVMBlueprint::GetAssetVariant() const
```

Границы Ctags · строки 110–110

```
110 Возвращает AssetVariant
```

<a id="sym-736028"></a>

## URigVMBlueprint::GetVMCompileSettings

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 111 · function

```
FRigVMCompileSettings & URigVMBlueprint::GetVMCompileSettings()
```

Границы Ctags · строки 111–111

```
111 Возвращает VMCompileSettings
```

<a id="sym-736029"></a>

## URigVMBlueprint::GetVMRuntimeSettings

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 112 · function

```
FRigVMRuntimeSettings & URigVMBlueprint::GetVMRuntimeSettings()
```

Границы Ctags · строки 112–112

```
112 Возвращает VMRuntimeSettings
```

<a id="sym-736030"></a>

## URigVMBlueprint::IsRegeneratingOnLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 113 · function

```
bool URigVMBlueprint::IsRegeneratingOnLoad() const
```

AST · строки 113–113

```
113 Возвращает bIsRegeneratingOnLoad
```

<a id="sym-736031"></a>

## URigVMBlueprint::GetAssetVariables

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 114 · prototype

```
UE_API TArray<FRigVMGraphVariableDescription> URigVMBlueprint::GetAssetVariables() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733495)

<a id="sym-736032"></a>

## URigVMBlueprint::GetLastEditedDocuments

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 115 · function

```
TArray<struct FEditedDocumentInfo> & URigVMBlueprint::GetLastEditedDocuments()
```

Границы Ctags · строки 115–115

```
115 Возвращает LastEditedDocuments
```

<a id="sym-736033"></a>

## URigVMBlueprint::GetRequiredPlugins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 116 · prototype

```
UE_API const TArray<FString> & URigVMBlueprint::GetRequiredPlugins(bool bRefresh=true) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733468)

<a id="sym-736034"></a>

## URigVMBlueprint::GetRigGraphDisplaySettings

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 117 · function

```
FRigVMEdGraphDisplaySettings & URigVMBlueprint::GetRigGraphDisplaySettings()
```

Границы Ctags · строки 117–117

```
117 Возвращает RigGraphDisplaySettings
```

<a id="sym-736035"></a>

## URigVMBlueprint::AppendToClassSchema

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 120 · prototype

```
UE_API void URigVMBlueprint::AppendToClassSchema(FAppendToClassSchemaContext & Context)
```

[Разбор связанной реализации](symbols-0734.md#sym-733469)

<a id="sym-736036"></a>

## URigVMBlueprint::CopyBlueprintToAsset

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 124 · prototype

```
UE_API bool URigVMBlueprint::CopyBlueprintToAsset(URigVMBlueprint * InBlueprint,URigVMRuntimeAsset * InAsset)
```

[Разбор связанной реализации](symbols-0734.md#sym-733470)

<a id="sym-736037"></a>

## URigVMBlueprint::GetRigVMGeneratedClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 128 · function

```
UClass * URigVMBlueprint::GetRigVMGeneratedClass() const
```

AST · строки 128–128

```
128 Возвращает GeneratedClass
```

<a id="sym-736038"></a>

## URigVMBlueprint::GetExternalVariables

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 129 · prototype

```
UE_API TArray<FRigVMExternalVariable> URigVMBlueprint::GetExternalVariables(bool bFallbackToBlueprint) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733444)

<a id="sym-736039"></a>

## URigVMBlueprint::GetVariablesStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 130 · function

```
const UStruct * URigVMBlueprint::GetVariablesStruct()
```

Возвращает результат GetRigVMBlueprintGeneratedClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает GetRigVMBlueprintGeneratedClass()
```

<a id="sym-736040"></a>

## URigVMBlueprint::GetVariablesMemory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 131 · function

```
uint8 * URigVMBlueprint::GetVariablesMemory()
```

AST · строки 131–131

```
131 Возвращает GetRigVMBlueprintGeneratedClass()->GetVariablesMemory()
```

<a id="sym-736041"></a>

## URigVMBlueprint::GetVariableDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 132 · prototype

```
UE_API FString URigVMBlueprint::GetVariableDefaultValue(const FName & InName,bool bFromDebuggedObject) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733496)

<a id="sym-736042"></a>

## URigVMBlueprint::GetVM

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 133 · prototype

```
UE_API URigVM * URigVMBlueprint::GetVM(bool bCreateIfNeeded=true) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733445)

<a id="sym-736043"></a>

## URigVMBlueprint::GetRigVMExtendedExecuteContext

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 134 · prototype

```
UE_API FRigVMExtendedExecuteContext * URigVMBlueprint::GetRigVMExtendedExecuteContext()
```

[Разбор связанной реализации](symbols-0734.md#sym-733446)

<a id="sym-736044"></a>

## URigVMBlueprint::GetRigVMGraphFunctionHost

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 135 · function

```
TScriptInterface<IRigVMGraphFunctionHost> URigVMBlueprint::GetRigVMGraphFunctionHost()
```

Возвращает результат GetRigVMBlueprintGeneratedClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает GetRigVMBlueprintGeneratedClass()
```

<a id="sym-736045"></a>

## URigVMBlueprint::GetRigVMGraphFunctionHost

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 136 · function

```
TScriptInterface<const IRigVMGraphFunctionHost> URigVMBlueprint::GetRigVMGraphFunctionHost() const
```

Возвращает результат GetRigVMBlueprintGeneratedClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает GetRigVMBlueprintGeneratedClass()
```

<a id="sym-736046"></a>

## URigVMBlueprint::GetCurrentMessageLog

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 137 · function

```
FCompilerResultsLog * URigVMBlueprint::GetCurrentMessageLog() const
```

AST · строки 137–137

```
137 Возвращает CurrentMessageLog
```

<a id="sym-736047"></a>

## URigVMBlueprint::SetAssetStatus

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 138 · prototype

```
UE_API void URigVMBlueprint::SetAssetStatus(const ERigVMAssetStatus & InStatus)
```

[Разбор связанной реализации](symbols-0734.md#sym-733447)

<a id="sym-736048"></a>

## URigVMBlueprint::GetAssetStatus

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 139 · prototype

```
UE_API ERigVMAssetStatus URigVMBlueprint::GetAssetStatus() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733448)

<a id="sym-736049"></a>

## URigVMBlueprint::IsUpToDate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 140 · function

```
bool URigVMBlueprint::IsUpToDate() const
```

Возвращает результат UBlueprint::IsUpToDate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает UBlueprint::IsUpToDate()
```

<a id="sym-736050"></a>

## URigVMBlueprint::GetArchetypeInstances

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 141 · prototype

```
UE_API TArray<UObject * > URigVMBlueprint::GetArchetypeInstances(bool bIncludeCDO,bool bIncludeDerivedClasses) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733449)

<a id="sym-736051"></a>

## URigVMBlueprint::GetObjectBeingDebuggedPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 142 · function

```
const FString & URigVMBlueprint::GetObjectBeingDebuggedPath() const
```

Возвращает результат UBlueprint::GetObjectPathToDebug без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 142–142

```
142 Возвращает UBlueprint::GetObjectPathToDebug()
```

<a id="sym-736052"></a>

## URigVMBlueprint::GetWorldBeingDebugged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 143 · function

```
UWorld * URigVMBlueprint::GetWorldBeingDebugged() const
```

Возвращает результат UBlueprint::GetWorldBeingDebugged без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает UBlueprint::GetWorldBeingDebugged()
```

<a id="sym-736053"></a>

## URigVMBlueprint::SetWorldBeingDebugged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 144 · function

```
void URigVMBlueprint::SetWorldBeingDebugged(UWorld * NewWorld)
```

Возвращает результат UBlueprint::SetWorldBeingDebugged с аргументами NewWorld. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает UBlueprint::SetWorldBeingDebugged(NewWorld)
```

<a id="sym-736054"></a>

## URigVMBlueprint::GetDebugInfo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 145 · prototype

```
UE_API FRigVMDebugInfo & URigVMBlueprint::GetDebugInfo()
```

[Разбор связанной реализации](symbols-0734.md#sym-733450)

<a id="sym-736055"></a>

## URigVMBlueprint::GetFunctionLibraryEdGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 146 · function

```
TObjectPtr<URigVMEdGraph> & URigVMBlueprint::GetFunctionLibraryEdGraph()
```

Границы Ctags · строки 146–146

```
146 Возвращает FunctionLibraryEdGraph
```

<a id="sym-736056"></a>

## URigVMBlueprint::CreateRigVMHostSuper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 147 · prototype

```
UE_API URigVMHost * URigVMBlueprint::CreateRigVMHostSuper(UObject * InOuter,FName InName=NAME_None,EObjectFlags InFlags=RF_NoFlags)
```

[Разбор связанной реализации](symbols-0734.md#sym-733451)

<a id="sym-736057"></a>

## URigVMBlueprint::MarkAssetAsStructurallyModified

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 148 · prototype

```
UE_API void URigVMBlueprint::MarkAssetAsStructurallyModified(bool bSkipDirtyAssetStatus=false)
```

[Разбор связанной реализации](symbols-0734.md#sym-733452)

<a id="sym-736058"></a>

## URigVMBlueprint::MarkAssetAsModified

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 149 · prototype

```
UE_API void URigVMBlueprint::MarkAssetAsModified(FPropertyChangedEvent PropertyChangedEvent=FPropertyChangedEvent (nullptr))
```

[Разбор связанной реализации](symbols-0734.md#sym-733453)

<a id="sym-736059"></a>

## URigVMBlueprint::AddUbergraphPage

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 150 · prototype

```
UE_API void URigVMBlueprint::AddUbergraphPage(URigVMEdGraph * RigVMEdGraph)
```

[Разбор связанной реализации](symbols-0734.md#sym-733454)

<a id="sym-736060"></a>

## URigVMBlueprint::AddLastEditedDocument

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 151 · prototype

```
UE_API void URigVMBlueprint::AddLastEditedDocument(URigVMEdGraph * RigVMEdGraph)
```

[Разбор связанной реализации](symbols-0734.md#sym-733455)

<a id="sym-736061"></a>

## URigVMBlueprint::Compile

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 152 · prototype

```
UE_API void URigVMBlueprint::Compile()
```

[Разбор связанной реализации](symbols-0734.md#sym-733456)

<a id="sym-736062"></a>

## URigVMBlueprint::CompileBlueprint

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 153 · prototype

```
UE_API FCompilerResultsLog URigVMBlueprint::CompileBlueprint()
```

[Разбор связанной реализации](symbols-0734.md#sym-733437)

<a id="sym-736063"></a>

## URigVMBlueprint::PatchVariableNodesOnLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 154 · prototype

```
UE_API void URigVMBlueprint::PatchVariableNodesOnLoad()
```

[Разбор связанной реализации](symbols-0734.md#sym-733457)

<a id="sym-736064"></a>

## URigVMBlueprint::AddPinWatch

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 155 · prototype

```
UE_API void URigVMBlueprint::AddPinWatch(UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0734.md#sym-733458)

<a id="sym-736065"></a>

## URigVMBlueprint::RemovePinWatch

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 156 · prototype

```
UE_API void URigVMBlueprint::RemovePinWatch(UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0734.md#sym-733459)

<a id="sym-736066"></a>

## URigVMBlueprint::ClearPinWatches

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 157 · prototype

```
UE_API void URigVMBlueprint::ClearPinWatches()
```

[Разбор связанной реализации](symbols-0734.md#sym-733460)

<a id="sym-736067"></a>

## URigVMBlueprint::IsPinBeingWatched

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 158 · prototype

```
UE_API bool URigVMBlueprint::IsPinBeingWatched(const UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733461)

<a id="sym-736068"></a>

## URigVMBlueprint::NodeContainsWatchedPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 159 · prototype

```
UE_API bool URigVMBlueprint::NodeContainsWatchedPins(const UEdGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733462)

<a id="sym-736069"></a>

## URigVMBlueprint::ForeachPinWatch

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 160 · prototype

```
UE_API void URigVMBlueprint::ForeachPinWatch(TFunctionRef<void (UEdGraphPin *)> Task)
```

[Разбор связанной реализации](symbols-0734.md#sym-733464)

<a id="sym-736070"></a>

## URigVMBlueprint::GetUserDefinedStructGuidToPathName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 161 · prototype

```
UE_API TMap<FString,FSoftObjectPath> & URigVMBlueprint::GetUserDefinedStructGuidToPathName(bool bFromCDO)
```

[Разбор связанной реализации](symbols-0734.md#sym-733465)

<a id="sym-736071"></a>

## URigVMBlueprint::GetUserDefinedEnumToPathName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 162 · prototype

```
UE_API TMap<FString,FSoftObjectPath> & URigVMBlueprint::GetUserDefinedEnumToPathName(bool bFromCDO)
```

[Разбор связанной реализации](symbols-0734.md#sym-733466)

<a id="sym-736072"></a>

## URigVMBlueprint::GetUserDefinedTypesInUse

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 163 · prototype

```
UE_API TSet<TObjectPtr<UObject>> & URigVMBlueprint::GetUserDefinedTypesInUse(bool bFromCDO)
```

[Разбор связанной реализации](symbols-0734.md#sym-733467)

<a id="sym-736073"></a>

## URigVMBlueprint::GetFunctionGraphs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 164 · function

```
TArray<TObjectPtr<UEdGraph>> & URigVMBlueprint::GetFunctionGraphs()
```

Границы Ctags · строки 164–164

```
164 Возвращает FunctionGraphs
```

<a id="sym-736074"></a>

## URigVMBlueprint::IsReferencedObjectPathsStored

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 165 · function

```
bool & URigVMBlueprint::IsReferencedObjectPathsStored()
```

Границы Ctags · строки 165–165

```
165 Возвращает ReferencedObjectPathsStored
```

<a id="sym-736075"></a>

## URigVMBlueprint::GetReferencedObjectPaths

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 166 · function

```
TArray<FSoftObjectPath> & URigVMBlueprint::GetReferencedObjectPaths()
```

Границы Ctags · строки 166–166

```
166 Возвращает ReferencedObjectPaths
```

<a id="sym-736076"></a>

## URigVMBlueprint::GetSupportedEventNames

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 167 · function

```
TArray<FName> & URigVMBlueprint::GetSupportedEventNames()
```

Границы Ctags · строки 167–167

```
167 Возвращает SupportedEventNames
```

<a id="sym-736077"></a>

## URigVMBlueprint::UpdateSupportedEventNames

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 168 · prototype

```
UE_API void URigVMBlueprint::UpdateSupportedEventNames()
```

[Разбор связанной реализации](symbols-0734.md#sym-733434)

<a id="sym-736078"></a>

## URigVMBlueprint::GetFunctionReferenceNodeData

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 169 · function

```
TArray<FRigVMReferenceNodeData> & URigVMBlueprint::GetFunctionReferenceNodeData()
```

Границы Ctags · строки 169–169

```
169 Возвращает FunctionReferenceNodeData
```

<a id="sym-736079"></a>

## URigVMBlueprint::NotifyGraphRenamedSuper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 170 · function

```
void URigVMBlueprint::NotifyGraphRenamedSuper(class UEdGraph * Graph,FName OldName,FName NewName)
```

Передаёт управление UBlueprint::NotifyGraphRenamed с аргументами Graph, OldName, NewName. Сам вызов записан как отдельная инструкция.

AST · строки 170–170

```
170 Вызывает UBlueprint::NotifyGraphRenamed(Graph, OldName, NewName)
```

<a id="sym-736080"></a>

## URigVMBlueprint::GetDefaultsObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 171 · prototype

```
UE_API UObject * URigVMBlueprint::GetDefaultsObject()
```

[Разбор связанной реализации](symbols-0734.md#sym-733435)

<a id="sym-736081"></a>

## URigVMBlueprint::PostEditChangeBlueprintActors

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 172 · prototype

```
UE_API void URigVMBlueprint::PostEditChangeBlueprintActors()
```

[Разбор связанной реализации](symbols-0734.md#sym-733436)

<a id="sym-736082"></a>

## URigVMBlueprint::URigVMBlueprint

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 175 · prototype

```
UE_API URigVMBlueprint::URigVMBlueprint()
```

[Разбор связанной реализации](symbols-0734.md#sym-733438)

<a id="sym-736083"></a>

## URigVMBlueprint::GetRigVMBlueprintGeneratedClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 178 · prototype

```
UE_API URigVMBlueprintGeneratedClass * URigVMBlueprint::GetRigVMBlueprintGeneratedClass() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733440)

Комментарий исходника

```
Get the (full) generated class for this rigvm blueprint
```

<a id="sym-736084"></a>

## URigVMBlueprint::GetRigVMGeneratedClassPrototype

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 180 · function

```
UClass * URigVMBlueprint::GetRigVMGeneratedClassPrototype() const
```

Возвращает результат URigVMBlueprintGeneratedClass::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает URigVMBlueprintGeneratedClass::StaticClass()
```

<a id="sym-736085"></a>

## URigVMBlueprint::Serialize

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 182 · function

```
void URigVMBlueprint::Serialize(FArchive & Ar)
```

AST · строки 182–182

```
182 Вызывает IRigVMEditorAssetInterface ::SerializeImpl(Ar)
```

<a id="sym-736086"></a>

## URigVMBlueprint::SerializeSuper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 183 · function

```
void URigVMBlueprint::SerializeSuper(FArchive & Ar)
```

AST · строки 183–183

```
183 Вызывает UBlueprint ::Serialize(Ar)
```

<a id="sym-736087"></a>

## URigVMBlueprint::PostSerialize

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 184 · prototype

```
UE_API void URigVMBlueprint::PostSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0734.md#sym-733441)

<a id="sym-736088"></a>

## URigVMBlueprint::GetBlueprintClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 189 · prototype

```
UE_API UClass * URigVMBlueprint::GetBlueprintClass() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733442)

Комментарий исходника

```
UBlueprint interface
```

<a id="sym-736089"></a>

## URigVMBlueprint::RegenerateClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 190 · prototype

```
UE_API UClass * URigVMBlueprint::RegenerateClass(UClass * ClassToRegenerate,UObject * PreviousCDO)
```

[Разбор связанной реализации](symbols-0734.md#sym-733443)

<a id="sym-736090"></a>

## URigVMBlueprint::SupportedByDefaultBlueprintFactory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 191 · function

```
bool URigVMBlueprint::SupportedByDefaultBlueprintFactory() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 191–191

```
191 Возвращает false
```

<a id="sym-736091"></a>

## URigVMBlueprint::IsValidForBytecodeOnlyRecompile

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 192 · function

```
bool URigVMBlueprint::IsValidForBytecodeOnlyRecompile() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 192–192

```
192 Возвращает false
```

<a id="sym-736092"></a>

## URigVMBlueprint::LoadModulesRequiredForCompilation

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 193 · function

```
void URigVMBlueprint::LoadModulesRequiredForCompilation()
```

AST · строки 193–193

```
193 Пустое тело функции.
```

<a id="sym-736093"></a>

## URigVMBlueprint::GetTypeActions

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 194 · prototype

```
UE_API void URigVMBlueprint::GetTypeActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733511)

<a id="sym-736094"></a>

## URigVMBlueprint::GetInstanceActions

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 195 · prototype

```
UE_API void URigVMBlueprint::GetInstanceActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733512)

<a id="sym-736095"></a>

## URigVMBlueprint::SetObjectBeingDebugged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 196 · function

```
void URigVMBlueprint::SetObjectBeingDebugged(UObject * NewObject)
```

Передаёт управление IRigVMEditorAssetInterface::SetObjectBeingDebugged с аргументами NewObject. Сам вызов записан как отдельная инструкция.

AST · строки 196–196

```
196 Вызывает IRigVMEditorAssetInterface::SetObjectBeingDebugged(NewObject)
```

<a id="sym-736096"></a>

## URigVMBlueprint::SetObjectBeingDebuggedSuper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 197 · function

```
void URigVMBlueprint::SetObjectBeingDebuggedSuper(UObject * NewObject)
```

Передаёт управление UBlueprint::SetObjectBeingDebugged с аргументами NewObject. Сам вызов записан как отдельная инструкция.

AST · строки 197–197

```
197 Вызывает UBlueprint::SetObjectBeingDebugged(NewObject)
```

<a id="sym-736097"></a>

## URigVMBlueprint::GetObjectBeingDebugged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 198 · prototype

```
UE_API UObject * URigVMBlueprint::GetObjectBeingDebugged(bool bEvenIfPendingKill=false)
```

[Разбор связанной реализации](symbols-0734.md#sym-733476)

<a id="sym-736098"></a>

## URigVMBlueprint::GetObjectBeingDebugged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 199 · function

```
UObject * URigVMBlueprint::GetObjectBeingDebugged(bool bEvenIfPendingKill=false) const
```

AST · строки 199–199

```
199 Возвращает const_cast<URigVMBlueprint*>(this)->GetObjectBeingDebugged(bEvenIfPendingKill)
```

<a id="sym-736099"></a>

## URigVMBlueprint::PreSave

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 200 · prototype

```
UE_API void URigVMBlueprint::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0734.md#sym-733477)

<a id="sym-736100"></a>

## URigVMBlueprint::PostLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 201 · prototype

```
UE_API void URigVMBlueprint::PostLoad()
```

[Разбор связанной реализации](symbols-0734.md#sym-733478)

<a id="sym-736101"></a>

## URigVMBlueprint::DeclareConstructClasses

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 203 · prototype

```
UE_API void URigVMBlueprint::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-0734.md#sym-733479)

<a id="sym-736102"></a>

## URigVMBlueprint::IsPostLoadThreadSafe

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 205 · function

```
bool URigVMBlueprint::IsPostLoadThreadSafe() const
```

Возвращает результат IRigVMEditorAssetInterface::IsPostLoadThreadSafe без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–205

```
205 Возвращает IRigVMEditorAssetInterface::IsPostLoadThreadSafe()
```

<a id="sym-736103"></a>

## URigVMBlueprint::PostTransacted

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 206 · function

```
void URigVMBlueprint::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

Передаёт управление IRigVMEditorAssetInterface::PostTransacted с аргументами TransactionEvent. Сам вызов записан как отдельная инструкция.

AST · строки 206–206

```
206 Вызывает IRigVMEditorAssetInterface::PostTransacted(TransactionEvent)
```

<a id="sym-736104"></a>

## URigVMBlueprint::PostTransactedSuper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 207 · function

```
void URigVMBlueprint::PostTransactedSuper(const FTransactionObjectEvent & TransactionEvent)
```

Передаёт управление UBlueprint::PostTransacted с аргументами TransactionEvent. Сам вызов записан как отдельная инструкция.

AST · строки 207–207

```
207 Вызывает UBlueprint::PostTransacted(TransactionEvent)
```

<a id="sym-736105"></a>

## URigVMBlueprint::ReplaceDeprecatedNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 208 · function

```
void URigVMBlueprint::ReplaceDeprecatedNodes()
```

Передаёт управление IRigVMEditorAssetInterface::ReplaceDeprecatedNodes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 208–208

```
208 Вызывает IRigVMEditorAssetInterface::ReplaceDeprecatedNodes()
```

<a id="sym-736106"></a>

## URigVMBlueprint::ReplaceDeprecatedNodesSuper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 209 · function

```
void URigVMBlueprint::ReplaceDeprecatedNodesSuper()
```

Передаёт управление UBlueprint::ReplaceDeprecatedNodes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 209–209

```
209 Вызывает UBlueprint::ReplaceDeprecatedNodes()
```

<a id="sym-736107"></a>

## URigVMBlueprint::PreDuplicate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 210 · function

```
void URigVMBlueprint::PreDuplicate(FObjectDuplicationParameters & DupParams)
```

Передаёт управление IRigVMEditorAssetInterface::PreDuplicate с аргументами DupParams. Сам вызов записан как отдельная инструкция.

AST · строки 210–210

```
210 Вызывает IRigVMEditorAssetInterface::PreDuplicate(DupParams)
```

<a id="sym-736108"></a>

## URigVMBlueprint::PreDuplicateSuper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 211 · function

```
void URigVMBlueprint::PreDuplicateSuper(FObjectDuplicationParameters & DupParams)
```

Передаёт управление UBlueprint::PreDuplicate с аргументами DupParams. Сам вызов записан как отдельная инструкция.

AST · строки 211–211

```
211 Вызывает UBlueprint::PreDuplicate(DupParams)
```

<a id="sym-736109"></a>

## URigVMBlueprint::PostDuplicate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 212 · function

```
void URigVMBlueprint::PostDuplicate(bool bDuplicateForPIE)
```

Передаёт управление IRigVMEditorAssetInterface::PostDuplicate с аргументами bDuplicateForPIE. Сам вызов записан как отдельная инструкция.

AST · строки 212–212

```
212 Вызывает IRigVMEditorAssetInterface::PostDuplicate(bDuplicateForPIE)
```

<a id="sym-736110"></a>

## URigVMBlueprint::PostDuplicateSuper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 213 · function

```
void URigVMBlueprint::PostDuplicateSuper(bool bDuplicateForPIE)
```

Передаёт управление UBlueprint::PostDuplicate с аргументами bDuplicateForPIE. Сам вызов записан как отдельная инструкция.

AST · строки 213–213

```
213 Вызывает UBlueprint::PostDuplicate(bDuplicateForPIE)
```

<a id="sym-736111"></a>

## URigVMBlueprint::GetAssetRegistryTags

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 214 · function

```
void URigVMBlueprint::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

Передаёт управление IRigVMEditorAssetInterface::GetAssetRegistryTags с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 214–214

```
214 Вызывает IRigVMEditorAssetInterface::GetAssetRegistryTags(Context)
```

<a id="sym-736112"></a>

## URigVMBlueprint::GetAssetRegistryTagsSuper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 215 · function

```
void URigVMBlueprint::GetAssetRegistryTagsSuper(FAssetRegistryTagsContext Context) const
```

Передаёт управление UBlueprint::GetAssetRegistryTags с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 215–215

```
215 Вызывает UBlueprint::GetAssetRegistryTags(Context)
```

<a id="sym-736113"></a>

## URigVMBlueprint::SupportsGlobalVariables

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 216 · function

```
bool URigVMBlueprint::SupportsGlobalVariables() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 216–216

```
216 Возвращает true
```

<a id="sym-736114"></a>

## URigVMBlueprint::SupportsLocalVariables

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 217 · function

```
bool URigVMBlueprint::SupportsLocalVariables() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 217–217

```
217 Возвращает true
```

<a id="sym-736115"></a>

## URigVMBlueprint::SupportsFunctions

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 218 · function

```
bool URigVMBlueprint::SupportsFunctions() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 218–218

```
218 Возвращает true
```

<a id="sym-736116"></a>

## URigVMBlueprint::SupportsMacros

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 219 · function

```
bool URigVMBlueprint::SupportsMacros() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 219–219

```
219 Возвращает false
```

<a id="sym-736117"></a>

## URigVMBlueprint::SupportsDelegates

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 220 · function

```
bool URigVMBlueprint::SupportsDelegates() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 220–220

```
220 Возвращает false
```

<a id="sym-736118"></a>

## URigVMBlueprint::SupportsEventGraphs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 221 · function

```
bool URigVMBlueprint::SupportsEventGraphs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 221–221

```
221 Возвращает true
```

<a id="sym-736119"></a>

## URigVMBlueprint::SupportsAnimLayers

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 222 · function

```
bool URigVMBlueprint::SupportsAnimLayers() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 222–222

```
222 Возвращает false
```

<a id="sym-736120"></a>

## URigVMBlueprint::ExportGraphToText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 223 · function

```
bool URigVMBlueprint::ExportGraphToText(UEdGraph * InEdGraph,FString & OutText)
```

AST · строки 223–223

```
223 Вызывает IRigVMEditorAssetInterface::ExportGraphToText(InEdGraph, OutText)
223 Возвращает true
```

<a id="sym-736121"></a>

## URigVMBlueprint::TryImportGraphFromText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 224 · function

```
bool URigVMBlueprint::TryImportGraphFromText(const FString & InClipboardText,UEdGraph ** OutGraphPtr=nullptr)
```

Возвращает результат IRigVMEditorAssetInterface::TryImportGraphFromText с аргументами InClipboardText, OutGraphPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–224

```
224 Возвращает IRigVMEditorAssetInterface::TryImportGraphFromText(InClipboardText, OutGraphPtr)
```

<a id="sym-736122"></a>

## URigVMBlueprint::CanImportGraphFromText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 225 · function

```
bool URigVMBlueprint::CanImportGraphFromText(const FString & InClipboardText)
```

Возвращает результат IRigVMEditorAssetInterface::CanImportGraphFromText с аргументами InClipboardText. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–225

```
225 Возвращает IRigVMEditorAssetInterface::CanImportGraphFromText(InClipboardText)
```

<a id="sym-736123"></a>

## URigVMBlueprint::RequiresForceLoadMembers

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 226 · function

```
bool URigVMBlueprint::RequiresForceLoadMembers(UObject * InObject) const
```

Возвращает результат IRigVMEditorAssetInterface::RequiresForceLoadMembers с аргументами InObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–226

```
226 Возвращает IRigVMEditorAssetInterface::RequiresForceLoadMembers(InObject)
```

<a id="sym-736124"></a>

## URigVMBlueprint::RequiresForceLoadMembersSuper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 227 · function

```
bool URigVMBlueprint::RequiresForceLoadMembersSuper(UObject * InObject) const
```

Возвращает результат UBlueprint::RequiresForceLoadMembers с аргументами InObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–227

```
227 Возвращает UBlueprint::RequiresForceLoadMembers(InObject)
```

<a id="sym-736125"></a>

## URigVMBlueprint::PostEditChangeChainProperty

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 231 · prototype

```
UE_API void URigVMBlueprint::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0734.md#sym-733472)

Комментарий исходника

```
UObject interface
```

<a id="sym-736126"></a>

## URigVMBlueprint::PostRename

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 232 · prototype

```
UE_API void URigVMBlueprint::PostRename(UObject * OldOuter,const FName OldName)
```

[Разбор связанной реализации](symbols-0734.md#sym-733473)

<a id="sym-736127"></a>

## URigVMBlueprint::GetPreloadDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 234 · prototype

```
UE_API void URigVMBlueprint::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-0734.md#sym-733474)

Комментарий исходника

```
Called during cooking. Must return all objects that will be Preload()ed when this is serialized at load time.
```

<a id="sym-736128"></a>

## URigVMBlueprint::GetUberGraphs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 236 · function

```
TArray<TObjectPtr<UEdGraph>> & URigVMBlueprint::GetUberGraphs()
```

Границы Ctags · строки 236–236

```
236 Возвращает UbergraphPages
```

<a id="sym-736129"></a>

## URigVMBlueprint::GetAllEdGraphs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 237 · function

```
void URigVMBlueprint::GetAllEdGraphs(TArray<UEdGraph * > & Graphs) const
```

Передаёт управление UBlueprint::GetAllGraphs с аргументами Graphs. Сам вызов записан как отдельная инструкция.

AST · строки 237–237

```
237 Вызывает UBlueprint::GetAllGraphs(Graphs)
```

<a id="sym-736130"></a>

## URigVMBlueprint::SetUberGraphs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 238 · function

```
void URigVMBlueprint::SetUberGraphs(const TArray<TObjectPtr<UEdGraph>> & InGraphs)
```

Выполняет присваивание UbergraphPages из InGraphs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 238–238

```
238 Записывает в UbergraphPages значение InGraphs
```

<a id="sym-736131"></a>

## URigVMBlueprint::PostSaveRoot

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 239 · prototype

```
UE_API void URigVMBlueprint::PostSaveRoot(FObjectPostSaveRootContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0734.md#sym-733475)

<a id="sym-736132"></a>

## URigVMBlueprint::GetAssetName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 242 · function

```
FString URigVMBlueprint::GetAssetName() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–242

```
242 Возвращает GetName()
```

<a id="sym-736133"></a>

## URigVMBlueprint::GetRigVMSchemaClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 243 · function

```
UClass * URigVMBlueprint::GetRigVMSchemaClass() const
```

Возвращает результат URigVMSchema::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–243

```
243 Возвращает URigVMSchema::StaticClass()
```

<a id="sym-736134"></a>

## URigVMBlueprint::GetRigVMExecuteContextStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 244 · function

```
UScriptStruct * URigVMBlueprint::GetRigVMExecuteContextStruct() const
```

Возвращает результат FRigVMExecuteContext::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–244

```
244 Возвращает FRigVMExecuteContext::StaticStruct()
```

<a id="sym-736135"></a>

## URigVMBlueprint::GetRigVMEdGraphClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 245 · function

```
UClass * URigVMBlueprint::GetRigVMEdGraphClass() const
```

Возвращает результат URigVMEdGraph::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–245

```
245 Возвращает URigVMEdGraph::StaticClass()
```

<a id="sym-736136"></a>

## URigVMBlueprint::GetRigVMEdGraphNodeClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 246 · function

```
UClass * URigVMBlueprint::GetRigVMEdGraphNodeClass() const
```

Возвращает результат URigVMEdGraphNode::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–246

```
246 Возвращает URigVMEdGraphNode::StaticClass()
```

<a id="sym-736137"></a>

## URigVMBlueprint::GetRigVMEdGraphSchemaClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 247 · function

```
UClass * URigVMBlueprint::GetRigVMEdGraphSchemaClass() const
```

Возвращает результат URigVMEdGraphSchema::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–247

```
247 Возвращает URigVMEdGraphSchema::StaticClass()
```

<a id="sym-736138"></a>

## URigVMBlueprint::GetRigVMEditorSettingsClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 248 · function

```
UClass * URigVMBlueprint::GetRigVMEditorSettingsClass() const
```

Возвращает результат URigVMEditorSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–248

```
248 Возвращает URigVMEditorSettings::StaticClass()
```

<a id="sym-736139"></a>

## URigVMBlueprint::GetEditorObjectForRigVMGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 249 · function

```
UObject * URigVMBlueprint::GetEditorObjectForRigVMGraph(const URigVMGraph * InVMGraph) const
```

Возвращает результат IRigVMEditorAssetInterface::GetEditorObjectForRigVMGraph с аргументами InVMGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–249

```
249 Возвращает IRigVMEditorAssetInterface::GetEditorObjectForRigVMGraph(InVMGraph)
```

<a id="sym-736140"></a>

## URigVMBlueprint::GetRigVMGraphForEditorObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 250 · function

```
URigVMGraph * URigVMBlueprint::GetRigVMGraphForEditorObject(UObject * InObject) const
```

Возвращает результат IRigVMEditorAssetInterface::GetRigVMGraphForEditorObject с аргументами InObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–250

```
250 Возвращает IRigVMEditorAssetInterface::GetRigVMGraphForEditorObject(InObject)
```

<a id="sym-736141"></a>

## URigVMBlueprint::HandleRigVMGraphAdded

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 251 · function

```
void URigVMBlueprint::HandleRigVMGraphAdded(const FRigVMClient * InClient,const FString & InNodePath)
```

Возвращает результат IRigVMEditorAssetInterface::HandleRigVMGraphAdded с аргументами InClient, InNodePath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–251

```
251 Возвращает IRigVMEditorAssetInterface::HandleRigVMGraphAdded(InClient, InNodePath)
```

<a id="sym-736142"></a>

## URigVMBlueprint::HandleRigVMGraphRemoved

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 252 · function

```
void URigVMBlueprint::HandleRigVMGraphRemoved(const FRigVMClient * InClient,const FString & InNodePath)
```

Возвращает результат IRigVMEditorAssetInterface::HandleRigVMGraphRemoved с аргументами InClient, InNodePath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–252

```
252 Возвращает IRigVMEditorAssetInterface::HandleRigVMGraphRemoved(InClient, InNodePath)
```

<a id="sym-736143"></a>

## URigVMBlueprint::HandleRigVMGraphRenamed

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 253 · function

```
void URigVMBlueprint::HandleRigVMGraphRenamed(const FRigVMClient * InClient,const FString & InOldNodePath,const FString & InNewNodePath)
```

Возвращает результат IRigVMEditorAssetInterface::HandleRigVMGraphRenamed с аргументами InClient, InOldNodePath, InNewNodePath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–253

```
253 Возвращает IRigVMEditorAssetInterface::HandleRigVMGraphRenamed(InClient, InOldNodePath, InNewNodePath)
```

<a id="sym-736144"></a>

## URigVMBlueprint::HandleConfigureRigVMController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 254 · function

```
void URigVMBlueprint::HandleConfigureRigVMController(const FRigVMClient * InClient,URigVMController * InControllerToConfigure)
```

Возвращает результат IRigVMEditorAssetInterface::HandleConfigureRigVMController с аргументами InClient, InControllerToConfigure. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–254

```
254 Возвращает IRigVMEditorAssetInterface::HandleConfigureRigVMController(InClient, InControllerToConfigure)
```

<a id="sym-736145"></a>

## URigVMBlueprint::IncrementVMRecompileBracket

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 255 · function

```
void URigVMBlueprint::IncrementVMRecompileBracket()
```

Возвращает результат IRigVMEditorAssetInterface::IncrementVMRecompileBracket без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–255

```
255 Возвращает IRigVMEditorAssetInterface::IncrementVMRecompileBracket()
```

<a id="sym-736146"></a>

## URigVMBlueprint::DecrementVMRecompileBracket

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 256 · function

```
void URigVMBlueprint::DecrementVMRecompileBracket()
```

Возвращает результат IRigVMEditorAssetInterface::DecrementVMRecompileBracket без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–256

```
256 Возвращает IRigVMEditorAssetInterface::DecrementVMRecompileBracket()
```

<a id="sym-736147"></a>

## URigVMBlueprint::RefreshAllModels

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 257 · function

```
void URigVMBlueprint::RefreshAllModels(ERigVMLoadType InLoadType=ERigVMLoadType::PostLoad)
```

Возвращает результат IRigVMEditorAssetInterface::RefreshAllModels с аргументами InLoadType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–257

```
257 Возвращает IRigVMEditorAssetInterface::RefreshAllModels(InLoadType)
```

<a id="sym-736148"></a>

## URigVMBlueprint::OnRigVMRegistryChanged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 258 · function

```
void URigVMBlueprint::OnRigVMRegistryChanged()
```

Возвращает результат IRigVMEditorAssetInterface::OnRigVMRegistryChanged без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–258

```
258 Возвращает IRigVMEditorAssetInterface::OnRigVMRegistryChanged()
```

<a id="sym-736149"></a>

## URigVMBlueprint::GetModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 259 · function

```
URigVMGraph * URigVMBlueprint::GetModel(const FString & InNodePath) const
```

Возвращает результат IRigVMEditorAssetInterface::GetModel с аргументами InNodePath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–259

```
259 Возвращает IRigVMEditorAssetInterface::GetModel(InNodePath)
```

<a id="sym-736150"></a>

## URigVMBlueprint::OnGetFocusedGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 260 · function

```
FRigVMGetFocusedGraph & URigVMBlueprint::OnGetFocusedGraph()
```

Возвращает результат IRigVMEditorAssetInterface::OnGetFocusedGraph без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 260–260

```
260 Возвращает IRigVMEditorAssetInterface::OnGetFocusedGraph()
```

<a id="sym-736151"></a>

## URigVMBlueprint::OnGetFocusedGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 261 · function

```
const FRigVMGetFocusedGraph & URigVMBlueprint::OnGetFocusedGraph() const
```

Возвращает результат IRigVMEditorAssetInterface::OnGetFocusedGraph без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 261–261

```
261 Возвращает IRigVMEditorAssetInterface::OnGetFocusedGraph()
```

<a id="sym-736152"></a>

## URigVMBlueprint::SetupPinRedirectorsForBackwardsCompatibility

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 262 · function

```
void URigVMBlueprint::SetupPinRedirectorsForBackwardsCompatibility()
```

Возвращает результат IRigVMEditorAssetInterface::SetupPinRedirectorsForBackwardsCompatibility без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–262

```
262 Возвращает IRigVMEditorAssetInterface::SetupPinRedirectorsForBackwardsCompatibility()
```

<a id="sym-736153"></a>

## URigVMBlueprint::OnModified

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 263 · function

```
FRigVMGraphModifiedEvent & URigVMBlueprint::OnModified()
```

Возвращает результат IRigVMEditorAssetInterface::OnModified без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 263–263

```
263 Возвращает IRigVMEditorAssetInterface::OnModified()
```

<a id="sym-736154"></a>

## URigVMBlueprint::IsFunctionPublic

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 264 · function

```
bool URigVMBlueprint::IsFunctionPublic(const FName & InFunctionName) const
```

Возвращает результат IRigVMEditorAssetInterface::IsFunctionPublic с аргументами InFunctionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–264

```
264 Возвращает IRigVMEditorAssetInterface::IsFunctionPublic(InFunctionName)
```

<a id="sym-736155"></a>

## URigVMBlueprint::MarkFunctionPublic

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 265 · function

```
void URigVMBlueprint::MarkFunctionPublic(const FName & InFunctionName,bool bIsPublic=true)
```

Возвращает результат IRigVMEditorAssetInterface::MarkFunctionPublic с аргументами InFunctionName, bIsPublic. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–265

```
265 Возвращает IRigVMEditorAssetInterface::MarkFunctionPublic(InFunctionName, bIsPublic)
```

<a id="sym-736156"></a>

## URigVMBlueprint::RenameGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 266 · function

```
void URigVMBlueprint::RenameGraph(const FString & InNodePath,const FName & InNewName)
```

Возвращает результат IRigVMEditorAssetInterface::RenameGraph с аргументами InNodePath, InNewName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–266

```
266 Возвращает IRigVMEditorAssetInterface::RenameGraph(InNodePath, InNewName)
```

<a id="sym-736157"></a>

## URigVMBlueprint::RecompileVM

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 270 · function

```
void URigVMBlueprint::RecompileVM()
```

Передаёт управление IRigVMEditorAssetInterface::RecompileVM без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 270–270

```
270 Вызывает IRigVMEditorAssetInterface::RecompileVM()
```

<a id="sym-736158"></a>

## URigVMBlueprint::RecompileVMIfRequired

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 272 · function

```
void URigVMBlueprint::RecompileVMIfRequired()
```

Возвращает результат IRigVMEditorAssetInterface::RecompileVMIfRequired без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–272

```
272 Возвращает IRigVMEditorAssetInterface::RecompileVMIfRequired()
```

<a id="sym-736159"></a>

## URigVMBlueprint::RequestAutoVMRecompilation

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 274 · function

```
void URigVMBlueprint::RequestAutoVMRecompilation()
```

Возвращает результат IRigVMEditorAssetInterface::RequestAutoVMRecompilation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–274

```
274 Возвращает IRigVMEditorAssetInterface::RequestAutoVMRecompilation()
```

<a id="sym-736160"></a>

## URigVMBlueprint::SetAutoVMRecompile

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 276 · function

```
void URigVMBlueprint::SetAutoVMRecompile(bool bAutoRecompile)
```

Возвращает результат IRigVMEditorAssetInterface::SetAutoVMRecompile с аргументами bAutoRecompile. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–276

```
276 Возвращает IRigVMEditorAssetInterface::SetAutoVMRecompile(bAutoRecompile)
```

<a id="sym-736161"></a>

## URigVMBlueprint::GetAutoVMRecompile

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 278 · function

```
bool URigVMBlueprint::GetAutoVMRecompile() const
```

Возвращает результат IRigVMEditorAssetInterface::GetAutoVMRecompile без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–278

```
278 Возвращает IRigVMEditorAssetInterface::GetAutoVMRecompile()
```

<a id="sym-736162"></a>

## URigVMBlueprint::RequestRigVMInit

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 281 · function

```
void URigVMBlueprint::RequestRigVMInit()
```

Передаёт управление IRigVMEditorAssetInterface::RequestRigVMInit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 281–281

```
281 Вызывает IRigVMEditorAssetInterface::RequestRigVMInit()
```

<a id="sym-736163"></a>

## URigVMBlueprint::GetModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 284 · function

```
URigVMGraph * URigVMBlueprint::GetModel(const UEdGraph * InEdGraph=nullptr) const
```

Возвращает результат IRigVMEditorAssetInterface::GetModel с аргументами InEdGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–284

```
284 Возвращает IRigVMEditorAssetInterface::GetModel(InEdGraph)
```

<a id="sym-736164"></a>

## URigVMBlueprint::GetDefaultModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 287 · function

```
URigVMGraph * URigVMBlueprint::GetDefaultModel() const
```

Возвращает результат IRigVMEditorAssetInterface::GetDefaultModel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–287

```
287 Возвращает IRigVMEditorAssetInterface::GetDefaultModel()
```

<a id="sym-736165"></a>

## URigVMBlueprint::GetAllModels

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 290 · function

```
TArray<URigVMGraph * > URigVMBlueprint::GetAllModels() const
```

Возвращает результат IRigVMEditorAssetInterface::GetAllModels без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–290

```
290 Возвращает IRigVMEditorAssetInterface::GetAllModels()
```

<a id="sym-736166"></a>

## URigVMBlueprint::GetLocalFunctionLibrary

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 293 · function

```
URigVMFunctionLibrary * URigVMBlueprint::GetLocalFunctionLibrary() const
```

Возвращает результат IRigVMEditorAssetInterface::GetLocalFunctionLibrary без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–293

```
293 Возвращает IRigVMEditorAssetInterface::GetLocalFunctionLibrary()
```

<a id="sym-736167"></a>

## URigVMBlueprint::GetOrCreateLocalFunctionLibrary

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 296 · function

```
URigVMFunctionLibrary * URigVMBlueprint::GetOrCreateLocalFunctionLibrary(bool bSetupUndoRedo=true)
```

Возвращает результат IRigVMEditorAssetInterface::GetOrCreateLocalFunctionLibrary с аргументами bSetupUndoRedo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–296

```
296 Возвращает IRigVMEditorAssetInterface::GetOrCreateLocalFunctionLibrary(bSetupUndoRedo)
```

<a id="sym-736168"></a>

## URigVMBlueprint::AddModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 299 · function

```
URigVMGraph * URigVMBlueprint::AddModel(FString InName=TEXT ("Rig Graph"),bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

Возвращает результат IRigVMEditorAssetInterface::AddModel с аргументами InName, bSetupUndoRedo, bPrintPythonCommand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–299

```
299 Возвращает IRigVMEditorAssetInterface::AddModel(InName, bSetupUndoRedo, bPrintPythonCommand)
```

<a id="sym-736169"></a>

## URigVMBlueprint::RemoveModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 302 · function

```
bool URigVMBlueprint::RemoveModel(FString InName=TEXT ("Rig Graph"),bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

Возвращает результат IRigVMEditorAssetInterface::RemoveModel с аргументами InName, bSetupUndoRedo, bPrintPythonCommand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–302

```
302 Возвращает IRigVMEditorAssetInterface::RemoveModel(InName, bSetupUndoRedo, bPrintPythonCommand)
```

<a id="sym-736170"></a>

## URigVMBlueprint::GetFocusedModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 306 · function

```
URigVMGraph * URigVMBlueprint::GetFocusedModel() const
```

Возвращает результат IRigVMEditorAssetInterface::GetFocusedModel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–306

```
306 Возвращает IRigVMEditorAssetInterface::GetFocusedModel()
```

<a id="sym-736171"></a>

## URigVMBlueprint::GetController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 309 · function

```
URigVMController * URigVMBlueprint::GetController(const URigVMGraph * InGraph=nullptr) const
```

Возвращает результат IRigVMEditorAssetInterface::GetController с аргументами InGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–309

```
309 Возвращает IRigVMEditorAssetInterface::GetController(InGraph)
```

<a id="sym-736172"></a>

## URigVMBlueprint::GetController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 310 · function

```
URigVMController * URigVMBlueprint::GetController(const UEdGraph * InGraph) const
```

Возвращает результат IRigVMEditorAssetInterface::GetController с аргументами InGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–310

```
310 Возвращает IRigVMEditorAssetInterface::GetController(InGraph)
```

<a id="sym-736173"></a>

## URigVMBlueprint::GetControllerByName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 313 · function

```
URigVMController * URigVMBlueprint::GetControllerByName(const FString InGraphName=TEXT ("")) const
```

Возвращает результат IRigVMEditorAssetInterface::GetControllerByName с аргументами InGraphName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–313

```
313 Возвращает IRigVMEditorAssetInterface::GetControllerByName(InGraphName)
```

<a id="sym-736174"></a>

## URigVMBlueprint::GetOrCreateController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 316 · function

```
URigVMController * URigVMBlueprint::GetOrCreateController(URigVMGraph * InGraph=nullptr)
```

Возвращает результат IRigVMEditorAssetInterface::GetOrCreateController с аргументами InGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–316

```
316 Возвращает IRigVMEditorAssetInterface::GetOrCreateController(InGraph)
```

<a id="sym-736175"></a>

## URigVMBlueprint::GetOrCreateController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 317 · function

```
URigVMController * URigVMBlueprint::GetOrCreateController(const UEdGraph * InGraph)
```

Возвращает результат IRigVMEditorAssetInterface::GetOrCreateController с аргументами InGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–317

```
317 Возвращает IRigVMEditorAssetInterface::GetOrCreateController(InGraph)
```

<a id="sym-736176"></a>

## URigVMBlueprint::GeneratePythonCommands

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 320 · function

```
TArray<FString> URigVMBlueprint::GeneratePythonCommands(const FString InNewBlueprintName)
```

AST · строки 320–320

```
320 Возвращает TArray<FString>()
```

<a id="sym-736177"></a>

## URigVMBlueprint::GeneratePythonCommands

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 323 · function

```
TArray<FString> URigVMBlueprint::GeneratePythonCommands()
```

Возвращает результат IRigVMEditorAssetInterface::GeneratePythonCommands без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–323

```
323 Возвращает IRigVMEditorAssetInterface::GeneratePythonCommands()
```

<a id="sym-736178"></a>

## URigVMBlueprint::GeneratePythonContextCommands

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 324 · prototype

```
UE_API TArray<FString> URigVMBlueprint::GeneratePythonContextCommands(const FString InNewBlueprintName,bool bCreateAsset)
```

[Разбор связанной реализации](symbols-0734.md#sym-733497)

<a id="sym-736179"></a>

## URigVMBlueprint::GetExternalDependenciesForCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 327 · function

```
TArray<FRigVMExternalDependency> URigVMBlueprint::GetExternalDependenciesForCategory(const FName & InCategory) const
```

Возвращает результат IRigVMEditorAssetInterface::GetExternalDependenciesForCategory с аргументами InCategory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–327

```
327 Возвращает IRigVMEditorAssetInterface::GetExternalDependenciesForCategory(InCategory)
```

<a id="sym-736180"></a>

## URigVMBlueprint::ShouldBeMarkedDirtyUponTransaction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 330 · function

```
bool URigVMBlueprint::ShouldBeMarkedDirtyUponTransaction() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 330–330

```
330 Возвращает false
```

<a id="sym-736181"></a>

## URigVMBlueprint::GetVariablesPropertyBag

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 331 · function

```
FRigVMPropertyBag * URigVMBlueprint::GetVariablesPropertyBag()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 331–331

```
331 Возвращает nullptr
```

<a id="sym-736182"></a>

## URigVMBlueprint::GetDrawContainer

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 333 · function

```
FRigVMDrawContainer & URigVMBlueprint::GetDrawContainer()
```

Границы Ctags · строки 333–333

```
333 Возвращает DrawContainer
```

<a id="sym-736183"></a>

## URigVMBlueprint::GetRigVMHostClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 411 · function

```
UClass * URigVMBlueprint::GetRigVMHostClass() const
```

AST · строки 411–411

```
411 Возвращает GeneratedClass
```

<a id="sym-736184"></a>

## URigVMBlueprint::CreateRigVMHost

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 414 · function

```
URigVMHost * URigVMBlueprint::CreateRigVMHost()
```

Возвращает результат IRigVMEditorAssetInterface::CreateRigVMHostImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–414

```
414 Возвращает IRigVMEditorAssetInterface::CreateRigVMHostImpl()
```

<a id="sym-736185"></a>

## URigVMBlueprint::GetDebuggedRigVMHost

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 417 · function

```
URigVMHost * URigVMBlueprint::GetDebuggedRigVMHost()
```

Возвращает результат IRigVMEditorAssetInterface::GetDebuggedRigVMHost без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–417

```
417 Возвращает IRigVMEditorAssetInterface::GetDebuggedRigVMHost()
```

<a id="sym-736186"></a>

## URigVMBlueprint::GetAvailableRigVMStructs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 420 · function

```
TArray<UStruct * > URigVMBlueprint::GetAvailableRigVMStructs() const
```

Возвращает результат IRigVMEditorAssetInterface::GetAvailableRigVMStructs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 420–420

```
420 Возвращает IRigVMEditorAssetInterface::GetAvailableRigVMStructs()
```

<a id="sym-736187"></a>

## URigVMBlueprint::GetMemberVariables

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 424 · function

```
TArray<FRigVMGraphVariableDescription> URigVMBlueprint::GetMemberVariables() const
```

Возвращает результат GetAssetVariables без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–424

```
424 Возвращает GetAssetVariables()
```

<a id="sym-736188"></a>

## URigVMBlueprint::AddMemberVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 427 · prototype

```
UE_API FName URigVMBlueprint::AddMemberVariable(const FName & InName,const FString & InCPPType,bool bIsPublic=false,bool bIsReadOnly=false,FString InDefaultValue=TEXT (""))
```

[Разбор связанной реализации](symbols-0734.md#sym-733498)

<a id="sym-736189"></a>

## URigVMBlueprint::RemoveMemberVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 430 · prototype

```
UE_API bool URigVMBlueprint::RemoveMemberVariable(const FName & InName)
```

[Разбор связанной реализации](symbols-0734.md#sym-733499)

<a id="sym-736190"></a>

## URigVMBlueprint::BulkRemoveMemberVariables

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 433 · prototype

```
UE_API bool URigVMBlueprint::BulkRemoveMemberVariables(const TArray<FName> & InNames)
```

[Разбор связанной реализации](symbols-0734.md#sym-733500)

<a id="sym-736191"></a>

## URigVMBlueprint::RenameMemberVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 436 · prototype

```
UE_API bool URigVMBlueprint::RenameMemberVariable(const FName & InOldName,const FName & InNewName)
```

[Разбор связанной реализации](symbols-0734.md#sym-733501)

<a id="sym-736192"></a>

## URigVMBlueprint::ChangeMemberVariableType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 439 · prototype

```
UE_API bool URigVMBlueprint::ChangeMemberVariableType(const FName & InName,const FString & InCPPType,bool bIsPublic=false,bool bIsReadOnly=false,FString InDefaultValue=TEXT (""))
```

[Разбор связанной реализации](symbols-0734.md#sym-733502)

<a id="sym-736193"></a>

## URigVMBlueprint::ChangeMemberVariableType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 440 · prototype

```
UE_API bool URigVMBlueprint::ChangeMemberVariableType(const FName & InName,const FEdGraphPinType & InType)
```

[Разбор связанной реализации](symbols-0734.md#sym-733503)

<a id="sym-736194"></a>

## URigVMBlueprint::SetVariableIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 443 · prototype

```
UE_API bool URigVMBlueprint::SetVariableIndex(const FName & InName,int32 NewIndex)
```

[Разбор связанной реализации](symbols-0734.md#sym-733504)

<a id="sym-736195"></a>

## URigVMBlueprint::SetVariableIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 444 · prototype

```
UE_API bool URigVMBlueprint::SetVariableIndex(const FGuid & InVariableGuid,int32 NewIndex)
```

[Разбор связанной реализации](symbols-0734.md#sym-733505)

<a id="sym-736196"></a>

## URigVMBlueprint::GetAssetVariantBP

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 447 · function

```
FRigVMVariant URigVMBlueprint::GetAssetVariantBP() const
```

AST · строки 447–447

```
447 Возвращает AssetVariant
```

<a id="sym-736197"></a>

## URigVMBlueprint::GetAssetVariantRef

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 450 · function

```
FRigVMVariantRef URigVMBlueprint::GetAssetVariantRef() const
```

Возвращает результат IRigVMEditorAssetInterface::GetAssetVariantRefImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–450

```
450 Возвращает IRigVMEditorAssetInterface::GetAssetVariantRefImpl()
```

<a id="sym-736198"></a>

## URigVMBlueprint::SplitAssetVariant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 454 · function

```
bool URigVMBlueprint::SplitAssetVariant()
```

Возвращает результат IRigVMEditorAssetInterface::SplitAssetVariantImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 454–454

```
454 Возвращает IRigVMEditorAssetInterface::SplitAssetVariantImpl()
```

<a id="sym-736199"></a>

## URigVMBlueprint::JoinAssetVariant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 458 · function

```
bool URigVMBlueprint::JoinAssetVariant(const FGuid & InGuid)
```

Возвращает результат IRigVMEditorAssetInterface::JoinAssetVariantImpl с аргументами InGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 458–458

```
458 Возвращает IRigVMEditorAssetInterface::JoinAssetVariantImpl(InGuid)
```

<a id="sym-736200"></a>

## URigVMBlueprint::GetMatchingVariants

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 461 · function

```
TArray<FRigVMVariantRef> URigVMBlueprint::GetMatchingVariants() const
```

Возвращает результат IRigVMEditorAssetInterface::GetMatchingVariantsImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–461

```
461 Возвращает IRigVMEditorAssetInterface::GetMatchingVariantsImpl()
```

<a id="sym-736201"></a>

## URigVMBlueprint::SuspendNotifications

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 473 · function

```
void URigVMBlueprint::SuspendNotifications(bool bSuspendNotifs)
```

Возвращает результат IRigVMEditorAssetInterface::SuspendNotifications с аргументами bSuspendNotifs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 473–473

```
473 Возвращает IRigVMEditorAssetInterface::SuspendNotifications(bSuspendNotifs)
```

<a id="sym-736202"></a>

## URigVMBlueprint::GetEditorHost

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 483 · function

```
TObjectPtr<URigVMHost> & URigVMBlueprint::GetEditorHost()
```

Границы Ctags · строки 483–483

```
483 Возвращает EditorHost
```

<a id="sym-736203"></a>

## URigVMBlueprint::FindHostMemberVariableUniqueName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 485 · prototype

```
FName URigVMBlueprint::FindHostMemberVariableUniqueName(TSharedPtr<FKismetNameValidator> InNameValidator,const FString & InBaseName)
```

[Разбор связанной реализации](symbols-0734.md#sym-733506)

<a id="sym-736204"></a>

## URigVMBlueprint::AddHostMemberVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 486 · prototype

```
int32 URigVMBlueprint::AddHostMemberVariable(URigVMBlueprint * InBlueprint,const FGuid InVarGuid,const FName & InVarName,FEdGraphPinType InVarType,bool bIsPublic,bool bIsReadOnly,FString InDefaultValue)
```

[Разбор связанной реализации](symbols-0734.md#sym-733507)

<a id="sym-736205"></a>

## URigVMBlueprint::AddHostMemberVariableFromExternal

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 487 · prototype

```
UE_API FName URigVMBlueprint::AddHostMemberVariableFromExternal(FRigVMExternalVariable InVariableToCreate,FString InDefaultValue=FString ())
```

[Разбор связанной реализации](symbols-0734.md#sym-733508)

<a id="sym-736206"></a>

## URigVMBlueprint::OnPreVariablesChanged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 492 · function

```
FOnRigVMPreVariablesChanged & URigVMBlueprint::OnPreVariablesChanged()
```

Границы Ctags · строки 492–492

```
492 Возвращает OnPreVariablesChangedDelegate
```

<a id="sym-736207"></a>

## URigVMBlueprint::OnPostVariablesChanged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 493 · function

```
FOnRigVMPostVariablesChanged & URigVMBlueprint::OnPostVariablesChanged()
```

Границы Ctags · строки 493–493

```
493 Возвращает OnPostVariablesChangedDelegate
```

<a id="sym-736208"></a>

## URigVMBlueprint::HandlePreVariableChange

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 494 · prototype

```
UE_API void URigVMBlueprint::HandlePreVariableChange(UObject * InObject)
```

[Разбор связанной реализации](symbols-0734.md#sym-733509)

<a id="sym-736209"></a>

## URigVMBlueprint::HandlePostVariableChange

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 495 · prototype

```
UE_API void URigVMBlueprint::HandlePostVariableChange(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-0734.md#sym-733510)

<a id="sym-736210"></a>

## URigVMBlueprint::OnBlueprintChanged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 498 · prototype

```
UE_API void URigVMBlueprint::OnBlueprintChanged(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-0734.md#sym-733480)

<a id="sym-736211"></a>

## URigVMBlueprint::OnSetObjectBeingDebuggedReceived

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 499 · prototype

```
UE_API void URigVMBlueprint::OnSetObjectBeingDebuggedReceived(UObject * InObject)
```

[Разбор связанной реализации](symbols-0734.md#sym-733481)

<a id="sym-736212"></a>

## URigVMBlueprint::SetupDefaultObjectDuringCompilation

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 504 · function

```
void URigVMBlueprint::SetupDefaultObjectDuringCompilation(URigVMHost * InCDO)
```

Передаёт управление IRigVMEditorAssetInterface::SetupDefaultObjectDuringCompilation с аргументами InCDO. Сам вызов записан как отдельная инструкция.

AST · строки 504–504

```
504 Вызывает IRigVMEditorAssetInterface::SetupDefaultObjectDuringCompilation(InCDO)
```

<a id="sym-736213"></a>

## URigVMBlueprint::PreCompile

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 505 · prototype

```
UE_API void URigVMBlueprint::PreCompile()
```

[Разбор связанной реализации](symbols-0734.md#sym-733482)

<a id="sym-736214"></a>

## URigVMBlueprint::FindGeneratedPropertyByName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 507 · prototype

```
UE_API FProperty * URigVMBlueprint::FindGeneratedPropertyByName(const FName & InName)
```

[Разбор связанной реализации](symbols-0734.md#sym-733483)

<a id="sym-736215"></a>

## URigVMBlueprint::SetVariableTooltip

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 508 · prototype

```
UE_API bool URigVMBlueprint::SetVariableTooltip(const FName & InName,const FText & InTooltip)
```

[Разбор связанной реализации](symbols-0734.md#sym-733484)

<a id="sym-736216"></a>

## URigVMBlueprint::GetVariableTooltip

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 509 · prototype

```
UE_API FText URigVMBlueprint::GetVariableTooltip(const FName & InName) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733485)

<a id="sym-736217"></a>

## URigVMBlueprint::SetVariableCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 510 · prototype

```
UE_API bool URigVMBlueprint::SetVariableCategory(const FName & InName,const FString & InCategory)
```

[Разбор связанной реализации](symbols-0734.md#sym-733486)

<a id="sym-736218"></a>

## URigVMBlueprint::GetVariableCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 511 · prototype

```
UE_API FString URigVMBlueprint::GetVariableCategory(const FName & InName)
```

[Разбор связанной реализации](symbols-0734.md#sym-733487)

<a id="sym-736219"></a>

## URigVMBlueprint::GetVariableMetadataValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 512 · prototype

```
UE_API FString URigVMBlueprint::GetVariableMetadataValue(const FName & InName,const FName & InKey)
```

[Разбор связанной реализации](symbols-0734.md#sym-733488)

<a id="sym-736220"></a>

## URigVMBlueprint::SetVariableExposeOnSpawn

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 513 · prototype

```
UE_API bool URigVMBlueprint::SetVariableExposeOnSpawn(const FName & InName,const bool bInExposeOnSpawn)
```

[Разбор связанной реализации](symbols-0734.md#sym-733489)

<a id="sym-736221"></a>

## URigVMBlueprint::SetVariableExposeToCinematics

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 514 · prototype

```
UE_API bool URigVMBlueprint::SetVariableExposeToCinematics(const FName & InName,const bool bInExposeToCinematics)
```

[Разбор связанной реализации](symbols-0734.md#sym-733490)

<a id="sym-736222"></a>

## URigVMBlueprint::SetVariablePrivate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 515 · prototype

```
UE_API bool URigVMBlueprint::SetVariablePrivate(const FName & InName,const bool bInPrivate)
```

[Разбор связанной реализации](symbols-0734.md#sym-733491)

<a id="sym-736223"></a>

## URigVMBlueprint::SetVariablePublic

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 516 · prototype

```
UE_API bool URigVMBlueprint::SetVariablePublic(const FName & InName,const bool bIsPublic)
```

[Разбор связанной реализации](symbols-0734.md#sym-733492)

<a id="sym-736224"></a>

## URigVMBlueprint::OnCopyVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 518 · prototype

```
UE_API FString URigVMBlueprint::OnCopyVariable(const FName & InName) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733493)

Комментарий исходника

```
virtual bool ChangeAssetVariableType(const FName& InName, const FEdGraphPinType& InType) override;
```

<a id="sym-736225"></a>

## URigVMBlueprint::OnPasteVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintLegacy.h, строка 519 · prototype

```
UE_API bool URigVMBlueprint::OnPasteVariable(const FString & InText)
```

[Разбор связанной реализации](symbols-0734.md#sym-733494)

<a id="sym-736226"></a>

## FRigVMBlueprintUtils::ForAllRigVMStructs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintUtils.h, строка 21 · prototype

```
UE_API void FRigVMBlueprintUtils::ForAllRigVMStructs(TFunction<void (UScriptStruct *)> InFunction)
```

[Разбор связанной реализации](symbols-0734.md#sym-733519)

Комментарий исходника

```
Call a function for each valid rig unit struct
```

<a id="sym-736227"></a>

## FRigVMBlueprintUtils::HandleReconstructAllBlueprintNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintUtils.h, строка 24 · prototype

```
UE_API void FRigVMBlueprintUtils::HandleReconstructAllBlueprintNodes(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-0734.md#sym-733520)

Комментарий исходника

```
Handle blueprint node reconstruction
```

<a id="sym-736228"></a>

## FRigVMBlueprintUtils::HandleReconstructAllBlueprintNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintUtils.h, строка 25 · prototype

```
UE_API void FRigVMBlueprintUtils::HandleReconstructAllBlueprintNodes(FRigVMEditorAssetInterfacePtr InBlueprint)
```

[Разбор связанной реализации](symbols-0734.md#sym-733521)

<a id="sym-736229"></a>

## FRigVMBlueprintUtils::HandleRefreshAllNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintUtils.h, строка 28 · prototype

```
UE_API void FRigVMBlueprintUtils::HandleRefreshAllNodes(FRigVMEditorAssetInterfacePtr InBlueprint)
```

[Разбор связанной реализации](symbols-0734.md#sym-733522)

Комментарий исходника

```
Handle blueprint node refresh
```

<a id="sym-736230"></a>

## FRigVMBlueprintUtils::HandleRefreshAllBlueprintNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintUtils.h, строка 29 · prototype

```
UE_API void FRigVMBlueprintUtils::HandleRefreshAllBlueprintNodes(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-0734.md#sym-733523)

<a id="sym-736231"></a>

## FRigVMBlueprintUtils::HandleAssetDeleted

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintUtils.h, строка 32 · prototype

```
UE_API void FRigVMBlueprintUtils::HandleAssetDeleted(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0734.md#sym-733524)

Комментарий исходника

```
Handle blueprint deleted
```

<a id="sym-736232"></a>

## FRigVMBlueprintUtils::RemoveMemberVariableIfNotUsed

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintUtils.h, строка 35 · prototype

```
UE_API void FRigVMBlueprintUtils::RemoveMemberVariableIfNotUsed(FRigVMEditorAssetInterfacePtr Blueprint,const FName VarName)
```

[Разбор связанной реализации](symbols-0734.md#sym-733525)

Комментарий исходника

```
remove the variable if not used by anybody else but ToBeDeleted
```

<a id="sym-736233"></a>

## FRigVMBlueprintUtils::CreateNewGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintUtils.h, строка 38 · prototype

```
UE_API URigVMEdGraph * FRigVMBlueprintUtils::CreateNewGraph(UObject * ParentScope,const FName & GraphName,TSubclassOf<class URigVMEdGraph> GraphClass,TSubclassOf<class URigVMEdGraphSchema> SchemaClass)
```

[Разбор связанной реализации](symbols-0734.md#sym-733526)

Комментарий исходника

```
Create a new EdGraph
```

<a id="sym-736234"></a>

## FRigVMBlueprintUtils::ValidateName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintUtils.h, строка 40 · prototype

```
UE_API FName FRigVMBlueprintUtils::ValidateName(FRigVMEditorAssetInterfacePtr InBlueprint,const FString & InName)
```

[Разбор связанной реализации](symbols-0734.md#sym-733513)

<a id="sym-736235"></a>

## FRigVMBlueprintUtils::GetNodeByGUID

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintUtils.h, строка 43 · prototype

```
UE_API UEdGraphNode * FRigVMBlueprintUtils::GetNodeByGUID(const FRigVMEditorAssetInterfacePtr InBlueprint,const FGuid & InNodeGuid)
```

[Разбор связанной реализации](symbols-0734.md#sym-733514)

Комментарий исходника

```
Searches all nodes in a Blueprint and checks for a matching Guid
```

<a id="sym-736236"></a>

## FRigVMBlueprintUtils::FindAssetForGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintUtils.h, строка 46 · prototype

```
UE_API FRigVMEditorAssetInterfacePtr FRigVMBlueprintUtils::FindAssetForGraph(const UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-0734.md#sym-733515)

Комментарий исходника

```
Helper function to get the asset that ultimately owns a graph.
```

<a id="sym-736237"></a>

## FRigVMBlueprintUtils::FindAssetForNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintUtils.h, строка 49 · prototype

```
UE_API FRigVMEditorAssetInterfacePtr FRigVMBlueprintUtils::FindAssetForNode(const UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-0734.md#sym-733516)

Комментарий исходника

```
Helper function to get the asset that ultimately owns a graph.
```

<a id="sym-736238"></a>

## FRigVMBlueprintUtils::FindUniqueVariableName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintUtils.h, строка 52 · prototype

```
UE_API FName FRigVMBlueprintUtils::FindUniqueVariableName(const IRigVMEditorAssetInterface * InBlueprint,const FString & InBaseName)
```

[Разбор связанной реализации](symbols-0734.md#sym-733517)

Комментарий исходника

```
Helper function to find a unique name for an asset variable
```

<a id="sym-736239"></a>

## FRigVMASTLinkDescription::FRigVMASTLinkDescription

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 43 · function

```
FRigVMASTLinkDescription::FRigVMASTLinkDescription()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-736240"></a>

## FRigVMASTLinkDescription::FRigVMASTLinkDescription

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 45 · function

```
FRigVMASTLinkDescription::FRigVMASTLinkDescription(const FRigVMASTProxy & InSourceProxy,const FRigVMASTProxy & InTargetProxy,const FString & InSegmentPath)
```

AST · строки 45–50

```
46 Инициализирует — : SourceProxy(InSourceProxy) , TargetProxy(InTargetProxy) , SegmentPath(InSegmentPath) , LinkIndex(INDEX_NONE)
50 Пустое тело функции.
```

<a id="sym-736241"></a>

## FRigVMASTLinkDescription::FRigVMASTLinkDescription

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 52 · function

```
FRigVMASTLinkDescription::FRigVMASTLinkDescription(const FRigVMASTLinkDescription & InOther)
```

AST · строки 52–57

```
53 Инициализирует — : SourceProxy(InOther.SourceProxy) , TargetProxy(InOther.TargetProxy) , SegmentPath(InOther.SegmentPath) , LinkIndex(INDEX_NONE)
57 Пустое тело функции.
```

<a id="sym-736242"></a>

## FRigVMASTLinkDescription::operator =

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 60 · prototype

```
FRigVMASTLinkDescription & FRigVMASTLinkDescription::operator =(const FRigVMASTLinkDescription &)
```

Явное объявление · строки 60–60

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-736243"></a>

## FRigVMExprAST::~FRigVMExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 100 · prototype

```
FRigVMExprAST::~FRigVMExprAST()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-736244"></a>

## FRigVMExprAST::FRigVMExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 103 · prototype

```
FRigVMExprAST::FRigVMExprAST(const FRigVMExprAST &)
```

Явное объявление · строки 103–103

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-736245"></a>

## FRigVMExprAST::GetParser

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 107 · function

```
const FRigVMParserAST * FRigVMExprAST::GetParser() const
```

AST · строки 107–107

```
107 Возвращает ParserPtr
```

<a id="sym-736246"></a>

## FRigVMExprAST::GetName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 111 · function

```
FName FRigVMExprAST::GetName() const
```

AST · строки 111–111

```
111 Возвращает Name
```

<a id="sym-736247"></a>

## FRigVMExprAST::GetType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 115 · function

```
EType FRigVMExprAST::GetType() const
```

AST · строки 115–115

```
115 Возвращает Type
```

<a id="sym-736248"></a>

## FRigVMExprAST::GetTypeName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 119 · prototype

```
UE_API FName FRigVMExprAST::GetTypeName() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733528)

Комментарий исходника

```
returns the name of the expression's type
@return the name of the expression's type
```

<a id="sym-736249"></a>

## FRigVMExprAST::IsA

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 124 · prototype

```
bool FRigVMExprAST::IsA(EType InType) const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736250"></a>

## FRigVMExprAST::IsNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 127 · function

```
bool FRigVMExprAST::IsNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 127–130

```
129 Возвращает false
```

<a id="sym-736251"></a>

## FRigVMExprAST::IsVar

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 133 · function

```
bool FRigVMExprAST::IsVar() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 133–136

```
135 Возвращает false
```

<a id="sym-736252"></a>

## FRigVMExprAST::GetIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 140 · function

```
int32 FRigVMExprAST::GetIndex() const
```

AST · строки 140–140

```
140 Возвращает Index
```

<a id="sym-736253"></a>

## FRigVMExprAST::IsValid

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 143 · function

```
bool FRigVMExprAST::IsValid() const
```

AST · строки 143–143

```
143 Возвращает GetIndex() != INDEX_NONE
```

<a id="sym-736254"></a>

## FRigVMExprAST::GetProxy

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 146 · function

```
const FRigVMASTProxy & FRigVMExprAST::GetProxy() const
```

Границы Ctags · строки 146–150

```
148 Объявляет — static const FRigVMASTProxy EmptyProxy;
149 Возвращает EmptyProxy
```

<a id="sym-736255"></a>

## FRigVMExprAST::GetParent

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 154 · prototype

```
UE_API const FRigVMExprAST * FRigVMExprAST::GetParent() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733529)

Комментарий исходника

```
returns the parent of this expression
@return the parent of this expression
```

<a id="sym-736256"></a>

## FRigVMExprAST::GetFirstParentOfType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 159 · prototype

```
UE_API const FRigVMExprAST * FRigVMExprAST::GetFirstParentOfType(EType InExprType) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733530)

Комментарий исходника

```
returns the first parent in the tree of a given type
@param InExprType The type of expression to look for in the parent tree
@return the first parent in the tree of a given type
```

<a id="sym-736257"></a>

## FRigVMExprAST::IsParentedTo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 164 · prototype

```
UE_API bool FRigVMExprAST::IsParentedTo(const FRigVMExprAST * InParentExpr) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733531)

Комментарий исходника

```
returns true if a given expression is parented to another expression
@param InParentExpr The potential parent to check
@return True if this expression is parented to the InParentExpr
```

<a id="sym-736258"></a>

## FRigVMExprAST::IsParentOf

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 169 · prototype

```
UE_API bool FRigVMExprAST::IsParentOf(const FRigVMExprAST * InChildExpr) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733532)

Комментарий исходника

```
returns true if a given expression is a parent of another expression
@param InChildExpr The potential child to check
@return True if this expression is a parent of the InChildExpr
```

<a id="sym-736259"></a>

## FRigVMExprAST::GetBlock

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 173 · prototype

```
UE_API const FRigVMBlockExprAST * FRigVMExprAST::GetBlock() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733534)

Комментарий исходника

```
returns the block of this expression
@return the block of this expression
```

<a id="sym-736260"></a>

## FRigVMExprAST::GetRootBlock

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 177 · prototype

```
UE_API const FRigVMBlockExprAST * FRigVMExprAST::GetRootBlock() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733535)

Комментарий исходника

```
returns the root / top level block of this expression
@return the root / top level block of this expression
```

<a id="sym-736261"></a>

## FRigVMExprAST::GetBlocks

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 183 · prototype

```
UE_API FRigVMBlockArray FRigVMExprAST::GetBlocks(bool bSortByDepth) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733536)

<a id="sym-736262"></a>

## FRigVMExprAST::GetBlockCombinationHash

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 187 · prototype

```
UE_API TOptional<uint32> FRigVMExprAST::GetBlockCombinationHash() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733539)

Комментарий исходника

```
returns the unique block combination hash for this expression (or INDEX_NONE)
@return the unique block combination name for this expression (or INDEX_NONE)
```

<a id="sym-736263"></a>

## FRigVMExprAST::GetBlockCombinationName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 191 · prototype

```
UE_API const FString & FRigVMExprAST::GetBlockCombinationName() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733541)

Комментарий исходника

```
returns the unique block combination name for this expression (or an empty string)
@return the unique block combination name for this expression (or an empty string)
```

<a id="sym-736264"></a>

## FRigVMExprAST::GetMinChildIndexWithinParent

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 195 · prototype

```
UE_API int32 FRigVMExprAST::GetMinChildIndexWithinParent(const FRigVMExprAST * InParentExpr) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733543)

Комментарий исходника

```
returns the lowest child index found for this expression within a parent (or INDEX_NONE)
@return the lowest child index found for this expression within a parent (or INDEX_NONE)
```

<a id="sym-736265"></a>

## FRigVMExprAST::NumChildren

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 199 · function

```
int32 FRigVMExprAST::NumChildren() const
```

Возвращает результат Children.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–199

```
199 Возвращает Children.Num()
```

<a id="sym-736266"></a>

## FRigVMExprAST::IsConstant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 203 · prototype

```
UE_API bool FRigVMExprAST::IsConstant() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733550)

Комментарий исходника

```
returns true if this expressions is constant (non varying)
@return true if this expressions is constant (non varying)
```

<a id="sym-736267"></a>

## FRigVMExprAST::IsVarying

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 207 · function

```
bool FRigVMExprAST::IsVarying() const
```

AST · строки 207–207

```
207 Возвращает !IsConstant()
```

<a id="sym-736268"></a>

## FRigVMExprAST::GetMaximumDepth

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 211 · prototype

```
UE_API int32 FRigVMExprAST::GetMaximumDepth() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733551)

Комментарий исходника

```
returns the maximum depth of the expression in tree (number of recursive parents)
@return the maximum depth of the expression in tree (number of recursive parents)
```

<a id="sym-736269"></a>

## FRigVMExprAST::operator []

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 216 · function

```
const FRigVMExprAST * FRigVMExprAST::operator [](int32 InIndex) const
```

Возвращает результат индексирования Children значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Children.

AST · строки 216–216

```
216 Возвращает Children[InIndex]
```

<a id="sym-736270"></a>

## FRigVMExprAST::begin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 219 · function

```
TArray<FRigVMExprAST * >::RangedForConstIteratorType FRigVMExprAST::begin() const
```

Возвращает результат Children.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–219

```
219 Возвращает Children.begin()
```

<a id="sym-736271"></a>

## FRigVMExprAST::end

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 221 · function

```
TArray<FRigVMExprAST * >::RangedForConstIteratorType FRigVMExprAST::end() const
```

Возвращает результат Children.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–221

```
221 Возвращает Children.end()
```

<a id="sym-736272"></a>

## FRigVMExprAST::ChildAt

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 228 · function

```
const ObjectType * FRigVMExprAST::ChildAt(int32 InIndex) const
```

AST · строки 228–231

```
230 Возвращает Children[InIndex]->To<ObjectType>()
```

<a id="sym-736273"></a>

## FRigVMExprAST::ChildAt

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 236 · function

```
const FRigVMExprAST * FRigVMExprAST::ChildAt(int32 InIndex) const
```

Возвращает результат индексирования Children значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Children.

AST · строки 236–239

```
238 Возвращает Children[InIndex]
```

<a id="sym-736274"></a>

## FRigVMExprAST::GetFirstChildOfType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 244 · prototype

```
UE_API const FRigVMExprAST * FRigVMExprAST::GetFirstChildOfType(EType InExprType) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733533)

Комментарий исходника

```
returns the first parent in the tree of a given type
@param InExprType The type of expression to look for in the parent tree
@return the first parent in the tree of a given type
```

<a id="sym-736275"></a>

## FRigVMExprAST::NumParents

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 248 · function

```
int32 FRigVMExprAST::NumParents() const
```

Возвращает результат Parents.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–248

```
248 Возвращает Parents.Num()
```

<a id="sym-736276"></a>

## FRigVMExprAST::ParentAt

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 255 · function

```
const ObjectType * FRigVMExprAST::ParentAt(int32 InIndex) const
```

AST · строки 255–258

```
257 Возвращает Parents[InIndex]->To<ObjectType>()
```

<a id="sym-736277"></a>

## FRigVMExprAST::ParentAt

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 263 · function

```
const FRigVMExprAST * FRigVMExprAST::ParentAt(int32 InIndex) const
```

Возвращает результат индексирования Parents значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Parents.

AST · строки 263–266

```
265 Возвращает Parents[InIndex]
```

<a id="sym-736278"></a>

## FRigVMExprAST::To

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 273 · function

```
const ObjectType * FRigVMExprAST::To() const
```

AST · строки 273–277

```
275 Вызывает checkNoEntry()
276 Возвращает nullptr
```

<a id="sym-736279"></a>

## FRigVMExprAST::To

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 284 · function

```
ObjectType * FRigVMExprAST::To()
```

AST · строки 284–287

```
286 Возвращает (ObjectType*)this
```

<a id="sym-736280"></a>

## FRigVMExprAST::FRigVMExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 292 · prototype

```
UE_API FRigVMExprAST::FRigVMExprAST(EType InType=EType::Invalid,const FRigVMASTProxy & InProxy=FRigVMASTProxy ())
```

[Разбор связанной реализации](symbols-0734.md#sym-733527)

Комментарий исходника

```
default constructor (protected so that only parser can access it)
```

<a id="sym-736281"></a>

## FRigVMExprAST::AddParent

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 297 · prototype

```
UE_API void FRigVMExprAST::AddParent(FRigVMExprAST * InParent)
```

[Разбор связанной реализации](symbols-0734.md#sym-733544)

Комментарий исходника

```
adds a parent to this expression
this in consequence also adds this as a child to the parent
@param InParent the parent to add
```

<a id="sym-736282"></a>

## FRigVMExprAST::RemoveParent

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 302 · prototype

```
UE_API void FRigVMExprAST::RemoveParent(FRigVMExprAST * InParent)
```

[Разбор связанной реализации](symbols-0734.md#sym-733545)

Комментарий исходника

```
removes a parent from this expression
this in consequence also removes this as a child from the parent
@param InParent the parent to remove
```

<a id="sym-736283"></a>

## FRigVMExprAST::RemoveChild

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 307 · prototype

```
UE_API void FRigVMExprAST::RemoveChild(FRigVMExprAST * InChild)
```

[Разбор связанной реализации](symbols-0734.md#sym-733546)

Комментарий исходника

```
removes a child from this expression
this in consequence also removes this as a parent from the child
@param InChild the child to remove
```

<a id="sym-736284"></a>

## FRigVMExprAST::ReplaceParent

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 313 · prototype

```
UE_API void FRigVMExprAST::ReplaceParent(FRigVMExprAST * InCurrentParent,FRigVMExprAST * InNewParent,TArray<int32> * OutParentIndices=nullptr)
```

[Разбор связанной реализации](symbols-0734.md#sym-733547)

Комментарий исходника

```
replaces a parent of this expression with a new one
@param InCurrentParent the current parent to replace
@param InNewParent the new parent to replace it with
@param OutParentIndices The list of parent indices affected
```

<a id="sym-736285"></a>

## FRigVMExprAST::ReplaceChild

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 319 · prototype

```
UE_API void FRigVMExprAST::ReplaceChild(FRigVMExprAST * InCurrentChild,FRigVMExprAST * InNewChild,TArray<int32> * OutChildIndices=nullptr)
```

[Разбор связанной реализации](symbols-0734.md#sym-733548)

Комментарий исходника

```
replaces a child of this expression with a new one
@param InCurrentChild the current child to replace
@param InNewChild the new child to replace it with
@param OutChildIndices The list of child indices affected
```

<a id="sym-736286"></a>

## FRigVMExprAST::ReplaceBy

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 323 · prototype

```
UE_API void FRigVMExprAST::ReplaceBy(FRigVMExprAST * InReplacement)
```

[Разбор связанной реализации](symbols-0734.md#sym-733549)

Комментарий исходника

```
replaces this expression with another one
@param InReplacement the expression to replace this one
```

<a id="sym-736287"></a>

## FRigVMExprAST::GetBlocksImpl

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 326 · prototype

```
UE_API void FRigVMExprAST::GetBlocksImpl(FRigVMBlockArray & InOutBlocks) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733542)

Комментарий исходника

```
computes all of the block this expression is in
```

<a id="sym-736288"></a>

## FRigVMExprAST::DumpText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 332 · prototype

```
UE_API FString FRigVMExprAST::DumpText(const FString & InPrefix=FString ()) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733552)

Комментарий исходника

```
returns a string containing an indented tree structure
for debugging purposes. this is only used by the parser
@param InPrefix the prefix to use for indentation
@return the text representation of this part of the tree
```

<a id="sym-736289"></a>

## FRigVMExprAST::InvalidateCaches

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 335 · prototype

```
UE_API void FRigVMExprAST::InvalidateCaches()
```

[Разбор связанной реализации](symbols-0734.md#sym-733553)

Комментарий исходника

```
Resets the internal caches of the expression
```

<a id="sym-736290"></a>

## FRigVMExprAST::InvalidateCachesImpl

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 336 · prototype

```
UE_API void FRigVMExprAST::InvalidateCachesImpl(TArray<bool> & OutProcessed)
```

[Разбор связанной реализации](symbols-0734.md#sym-733554)

<a id="sym-736291"></a>

## FRigVMExprAST::To

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 363 · function

```
const FRigVMBlockExprAST * FRigVMExprAST::To() const
```

AST · строки 363–367

```
365 Вызывает ensure(IsA(EType::Block))
366 Возвращает (const FRigVMBlockExprAST*)this
```

<a id="sym-736292"></a>

## FRigVMExprAST::To

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 374 · function

```
const FRigVMNodeExprAST * FRigVMExprAST::To() const
```

AST · строки 374–384

```
376 Вызывает ensure( IsA(EType::Entry) || IsA(EType::InvokeEntry) || IsA(EType::CallExtern) || IsA(EType::InlineFunction) || IsA(EType::NoOp) )
383 Возвращает (const FRigVMNodeExprAST*)this
```

<a id="sym-736293"></a>

## FRigVMExprAST::To

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 391 · function

```
const FRigVMEntryExprAST * FRigVMExprAST::To() const
```

AST · строки 391–395

```
393 Вызывает ensure(IsA(EType::Entry))
394 Возвращает (const FRigVMEntryExprAST*)this
```

<a id="sym-736294"></a>

## FRigVMExprAST::To

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 402 · function

```
const FRigVMInvokeEntryExprAST * FRigVMExprAST::To() const
```

AST · строки 402–406

```
404 Вызывает ensure(IsA(EType::InvokeEntry))
405 Возвращает (const FRigVMInvokeEntryExprAST*)this
```

<a id="sym-736295"></a>

## FRigVMExprAST::To

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 413 · function

```
const FRigVMCallExternExprAST * FRigVMExprAST::To() const
```

AST · строки 413–417

```
415 Вызывает ensure(IsA(EType::CallExtern))
416 Возвращает (const FRigVMCallExternExprAST*)this
```

<a id="sym-736296"></a>

## FRigVMExprAST::To

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 424 · function

```
const FRigVMInlineFunctionExprAST * FRigVMExprAST::To() const
```

AST · строки 424–428

```
426 Вызывает ensure(IsA(EType::InlineFunction))
427 Возвращает (const FRigVMInlineFunctionExprAST*)this
```

<a id="sym-736297"></a>

## FRigVMExprAST::To

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 435 · function

```
const FRigVMNoOpExprAST * FRigVMExprAST::To() const
```

AST · строки 435–439

```
437 Вызывает ensure(IsA(EType::NoOp))
438 Возвращает (const FRigVMNoOpExprAST*)this
```

<a id="sym-736298"></a>

## FRigVMExprAST::To

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 446 · function

```
const FRigVMVarExprAST * FRigVMExprAST::To() const
```

AST · строки 446–450

```
448 Вызывает ensure(IsA(EType::Var))
449 Возвращает (const FRigVMVarExprAST*)this
```

<a id="sym-736299"></a>

## FRigVMExprAST::To

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 457 · function

```
const FRigVMLiteralExprAST * FRigVMExprAST::To() const
```

AST · строки 457–461

```
459 Вызывает ensure(IsA(EType::Literal))
460 Возвращает (const FRigVMLiteralExprAST*)this
```

<a id="sym-736300"></a>

## FRigVMExprAST::To

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 468 · function

```
const FRigVMAssignExprAST * FRigVMExprAST::To() const
```

AST · строки 468–472

```
470 Вызывает ensure(IsA(EType::Assign))
471 Возвращает (const FRigVMAssignExprAST*)this
```

<a id="sym-736301"></a>

## FRigVMExprAST::To

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 479 · function

```
const FRigVMCopyExprAST * FRigVMExprAST::To() const
```

AST · строки 479–483

```
481 Вызывает ensure(IsA(EType::Copy))
482 Возвращает (const FRigVMCopyExprAST*)this
```

<a id="sym-736302"></a>

## FRigVMExprAST::To

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 490 · function

```
const FRigVMCachedValueExprAST * FRigVMExprAST::To() const
```

AST · строки 490–494

```
492 Вызывает ensure(IsA(EType::CachedValue))
493 Возвращает (const FRigVMCachedValueExprAST*)this
```

<a id="sym-736303"></a>

## FRigVMExprAST::To

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 501 · function

```
const FRigVMExitExprAST * FRigVMExprAST::To() const
```

AST · строки 501–505

```
503 Вызывает ensure(IsA(EType::Exit))
504 Возвращает (const FRigVMExitExprAST*)this
```

<a id="sym-736304"></a>

## FRigVMBlockExprAST::~FRigVMBlockExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 517 · prototype

```
FRigVMBlockExprAST::~FRigVMBlockExprAST()
```

Явное объявление · строки 517–517

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-736305"></a>

## FRigVMBlockExprAST::FRigVMBlockExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 520 · prototype

```
FRigVMBlockExprAST::FRigVMBlockExprAST(const FRigVMBlockExprAST &)
```

Явное объявление · строки 520–520

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-736306"></a>

## FRigVMBlockExprAST::ShouldExecute

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 525 · prototype

```
UE_API bool FRigVMBlockExprAST::ShouldExecute() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733555)

Комментарий исходника

```
returns true if this block needs to execute
this is determined by the block containing an entry expression
@return true if this block needs to execute
```

<a id="sym-736307"></a>

## FRigVMBlockExprAST::ContainsEntry

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 529 · prototype

```
UE_API bool FRigVMBlockExprAST::ContainsEntry() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733556)

Комментарий исходника

```
returns true if this block contains an entry expression
@return true if this block contains an entry expression
```

<a id="sym-736308"></a>

## FRigVMBlockExprAST::Contains

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 534 · prototype

```
UE_API bool FRigVMBlockExprAST::Contains(const FRigVMExprAST * InExpression,TMap<const FRigVMExprAST *,bool> * ContainedExpressionsCache=nullptr) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733557)

Комментарий исходника

```
returns true if this block contains a given expression
@param InExpression the expression to check
@return true if this block contains a given expression
```

<a id="sym-736309"></a>

## FRigVMBlockExprAST::IsA

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 537 · function

```
bool FRigVMBlockExprAST::IsA(EType InType) const
```

Результат определяет оператор == для левого операнда InType и правого операнда EType::Block.

AST · строки 537–540

```
539 Возвращает InType == EType::Block
```

<a id="sym-736310"></a>

## FRigVMBlockExprAST::IsObsolete

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 543 · prototype

```
UE_API bool FRigVMBlockExprAST::IsObsolete() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733558)

Комментарий исходника

```
returns true in case this block should not be executed
```

<a id="sym-736311"></a>

## FRigVMBlockExprAST::FRigVMBlockExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 548 · function

```
FRigVMBlockExprAST::FRigVMBlockExprAST(EType InType=EType::Block,const FRigVMASTProxy & InProxy=FRigVMASTProxy ())
```

AST · строки 548–551

```
549 Инициализирует — : FRigVMExprAST(InType, InProxy) , bIsObsolete(false)
551 Пустое тело функции.
```

<a id="sym-736312"></a>

## FRigVMNodeExprAST::~FRigVMNodeExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 569 · prototype

```
FRigVMNodeExprAST::~FRigVMNodeExprAST()
```

Явное объявление · строки 569–569

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-736313"></a>

## FRigVMNodeExprAST::FRigVMNodeExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 572 · prototype

```
FRigVMNodeExprAST::FRigVMNodeExprAST(const FRigVMNodeExprAST &)
```

Явное объявление · строки 572–572

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-736314"></a>

## FRigVMNodeExprAST::GetProxy

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 575 · function

```
const FRigVMASTProxy & FRigVMNodeExprAST::GetProxy() const
```

Границы Ctags · строки 575–575

```
575 Возвращает Proxy
```

<a id="sym-736315"></a>

## FRigVMNodeExprAST::IsNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 577 · function

```
bool FRigVMNodeExprAST::IsNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 577–580

```
579 Возвращает true
```

<a id="sym-736316"></a>

## FRigVMNodeExprAST::GetNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 584 · function

```
URigVMNode * FRigVMNodeExprAST::GetNode() const
```

AST · строки 584–584

```
584 Возвращает GetProxy().GetSubjectChecked<URigVMNode>()
```

<a id="sym-736317"></a>

## FRigVMNodeExprAST::IsConstant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 586 · prototype

```
UE_API bool FRigVMNodeExprAST::IsConstant() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733561)

<a id="sym-736318"></a>

## FRigVMNodeExprAST::FindExprWithPinName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 587 · prototype

```
UE_API const FRigVMExprAST * FRigVMNodeExprAST::FindExprWithPinName(const FName & InPinName) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733562)

<a id="sym-736319"></a>

## FRigVMNodeExprAST::FindVarWithPinName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 588 · prototype

```
UE_API const FRigVMVarExprAST * FRigVMNodeExprAST::FindVarWithPinName(const FName & InPinName) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733563)

<a id="sym-736320"></a>

## FRigVMNodeExprAST::GetPinNameForChildIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 589 · prototype

```
UE_API const FName & FRigVMNodeExprAST::GetPinNameForChildIndex(int32 InChildIndex) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733564)

<a id="sym-736321"></a>

## FRigVMNodeExprAST::SetSegmentPathForChild

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 591 · prototype

```
void FRigVMNodeExprAST::SetSegmentPathForChild(int32 InChildIndex,const FString & InSegmentPath)
```

[Разбор связанной реализации](symbols-0734.md#sym-733565)

<a id="sym-736322"></a>

## FRigVMNodeExprAST::GetSegmentPathForChild

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 592 · prototype

```
const FString & FRigVMNodeExprAST::GetSegmentPathForChild(int32 InChildIndex) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733566)

<a id="sym-736323"></a>

## FRigVMNodeExprAST::FRigVMNodeExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 597 · prototype

```
UE_API FRigVMNodeExprAST::FRigVMNodeExprAST(EType InType,const FRigVMASTProxy & InNodeProxy)
```

[Разбор связанной реализации](symbols-0734.md#sym-733567)

Комментарий исходника

```
default constructor (protected so that only parser can access it)
```

<a id="sym-736324"></a>

## FRigVMNodeExprAST::IsA

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 600 · function

```
bool FRigVMNodeExprAST::IsA(EType InType) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 600–603

```
602 Возвращает false
```

<a id="sym-736325"></a>

## FRigVMEntryExprAST::~FRigVMEntryExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 625 · prototype

```
FRigVMEntryExprAST::~FRigVMEntryExprAST()
```

Явное объявление · строки 625–625

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-736326"></a>

## FRigVMEntryExprAST::FRigVMEntryExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 628 · prototype

```
FRigVMEntryExprAST::FRigVMEntryExprAST(const FRigVMEntryExprAST &)
```

Явное объявление · строки 628–628

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-736327"></a>

## FRigVMEntryExprAST::IsA

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 631 · function

```
bool FRigVMEntryExprAST::IsA(EType InType) const
```

AST · строки 631–638

```
633 Если (FRigVMBlockExprAST::IsA(InType))
635   Возвращает true
637 Возвращает InType == EType::Entry
```

<a id="sym-736328"></a>

## FRigVMEntryExprAST::GetEventName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 642 · prototype

```
UE_API FName FRigVMEntryExprAST::GetEventName() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733568)

Комментарий исходника

```
returns the name of the entry / event
@return the name of the entry / event
```

<a id="sym-736329"></a>

## FRigVMEntryExprAST::FRigVMEntryExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 647 · function

```
FRigVMEntryExprAST::FRigVMEntryExprAST(const FRigVMASTProxy & InNodeProxy)
```

AST · строки 647–649

```
648 Инициализирует — : FRigVMNodeExprAST(EType::Entry, InNodeProxy)
649 Пустое тело функции.
```

<a id="sym-736330"></a>

## FRigVMInvokeEntryExprAST::~FRigVMInvokeEntryExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 665 · prototype

```
FRigVMInvokeEntryExprAST::~FRigVMInvokeEntryExprAST()
```

Явное объявление · строки 665–665

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-736331"></a>

## FRigVMInvokeEntryExprAST::FRigVMInvokeEntryExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 668 · prototype

```
FRigVMInvokeEntryExprAST::FRigVMInvokeEntryExprAST(const FRigVMInvokeEntryExprAST &)
```

Явное объявление · строки 668–668

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-736332"></a>

## FRigVMInvokeEntryExprAST::IsA

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 671 · function

```
bool FRigVMInvokeEntryExprAST::IsA(EType InType) const
```

AST · строки 671–678

```
673 Если (FRigVMNodeExprAST::IsA(InType))
675   Возвращает true
677 Возвращает InType == EType::InvokeEntry
```

<a id="sym-736333"></a>

## FRigVMInvokeEntryExprAST::GetEventName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 682 · prototype

```
UE_API FName FRigVMInvokeEntryExprAST::GetEventName() const
```

Комментарий исходника

```
returns the name of the entry / event
@return the name of the entry / event
```

<a id="sym-736334"></a>

## FRigVMInvokeEntryExprAST::FRigVMInvokeEntryExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 687 · function

```
FRigVMInvokeEntryExprAST::FRigVMInvokeEntryExprAST(const FRigVMASTProxy & InNodeProxy)
```

AST · строки 687–689

```
688 Инициализирует — : FRigVMNodeExprAST(EType::InvokeEntry, InNodeProxy)
689 Пустое тело функции.
```

<a id="sym-736335"></a>

## FRigVMCallExternExprAST::~FRigVMCallExternExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 708 · prototype

```
FRigVMCallExternExprAST::~FRigVMCallExternExprAST()
```

Явное объявление · строки 708–708

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-736336"></a>

## FRigVMCallExternExprAST::FRigVMCallExternExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 711 · prototype

```
FRigVMCallExternExprAST::FRigVMCallExternExprAST(const FRigVMCallExternExprAST &)
```

Явное объявление · строки 711–711

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-736337"></a>

## FRigVMCallExternExprAST::IsA

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 714 · function

```
bool FRigVMCallExternExprAST::IsA(EType InType) const
```

Результат определяет оператор == для левого операнда InType и правого операнда EType::CallExtern.

AST · строки 714–717

```
716 Возвращает InType == EType::CallExtern
```

<a id="sym-736338"></a>

## FRigVMCallExternExprAST::FRigVMCallExternExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 722 · function

```
FRigVMCallExternExprAST::FRigVMCallExternExprAST(const FRigVMASTProxy & InNodeProxy)
```

AST · строки 722–724

```
723 Инициализирует — : FRigVMNodeExprAST(EType::CallExtern, InNodeProxy)
724 Пустое тело функции.
```

<a id="sym-736339"></a>

## FRigVMInlineFunctionExprAST::~FRigVMInlineFunctionExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 739 · prototype

```
FRigVMInlineFunctionExprAST::~FRigVMInlineFunctionExprAST()
```

Явное объявление · строки 739–739

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-736340"></a>

## FRigVMInlineFunctionExprAST::FRigVMInlineFunctionExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 742 · prototype

```
FRigVMInlineFunctionExprAST::FRigVMInlineFunctionExprAST(const FRigVMInlineFunctionExprAST &)
```

Явное объявление · строки 742–742

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-736341"></a>

## FRigVMInlineFunctionExprAST::IsA

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 745 · function

```
bool FRigVMInlineFunctionExprAST::IsA(EType InType) const
```

Результат определяет оператор == для левого операнда InType и правого операнда EType::InlineFunction.

AST · строки 745–748

```
747 Возвращает InType == EType::InlineFunction
```

<a id="sym-736342"></a>

## FRigVMInlineFunctionExprAST::IsConstant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 751 · function

```
bool FRigVMInlineFunctionExprAST::IsConstant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 751–751

```
751 Возвращает false
```

<a id="sym-736343"></a>

## FRigVMInlineFunctionExprAST::FRigVMInlineFunctionExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 756 · function

```
FRigVMInlineFunctionExprAST::FRigVMInlineFunctionExprAST(const FRigVMASTProxy & InNodeProxy)
```

AST · строки 756–758

```
757 Инициализирует — : FRigVMNodeExprAST(EType::InlineFunction, InNodeProxy)
758 Пустое тело функции.
```

<a id="sym-736344"></a>

## FRigVMNoOpExprAST::~FRigVMNoOpExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 777 · prototype

```
FRigVMNoOpExprAST::~FRigVMNoOpExprAST()
```

Явное объявление · строки 777–777

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-736345"></a>

## FRigVMNoOpExprAST::FRigVMNoOpExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 780 · prototype

```
FRigVMNoOpExprAST::FRigVMNoOpExprAST(const FRigVMNoOpExprAST &)
```

Явное объявление · строки 780–780

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-736346"></a>

## FRigVMNoOpExprAST::IsA

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 783 · function

```
bool FRigVMNoOpExprAST::IsA(EType InType) const
```

Результат определяет оператор == для левого операнда InType и правого операнда EType::NoOp.

AST · строки 783–786

```
785 Возвращает InType == EType::NoOp
```

<a id="sym-736347"></a>

## FRigVMNoOpExprAST::FRigVMNoOpExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 791 · function

```
FRigVMNoOpExprAST::FRigVMNoOpExprAST(const FRigVMASTProxy & InNodeProxy)
```

AST · строки 791–793

```
792 Инициализирует — : FRigVMNodeExprAST(EType::NoOp, InNodeProxy)
793 Пустое тело функции.
```

<a id="sym-736348"></a>

## FRigVMVarExprAST::~FRigVMVarExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 811 · prototype

```
FRigVMVarExprAST::~FRigVMVarExprAST()
```

Явное объявление · строки 811–811

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-736349"></a>

## FRigVMVarExprAST::FRigVMVarExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 814 · prototype

```
FRigVMVarExprAST::FRigVMVarExprAST(const FRigVMVarExprAST &)
```

Явное объявление · строки 814–814

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-736350"></a>

## FRigVMVarExprAST::IsA

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 817 · function

```
bool FRigVMVarExprAST::IsA(EType InType) const
```

Результат определяет оператор == для левого операнда InType и правого операнда EType::Var.

AST · строки 817–820

```
819 Возвращает InType == EType::Var
```

<a id="sym-736351"></a>

## FRigVMVarExprAST::IsVar

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 822 · function

```
bool FRigVMVarExprAST::IsVar() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 822–825

```
824 Возвращает true
```

<a id="sym-736352"></a>

## FRigVMVarExprAST::IsConstant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 827 · prototype

```
UE_API bool FRigVMVarExprAST::IsConstant() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733569)

<a id="sym-736353"></a>

## FRigVMVarExprAST::GetProxy

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 830 · function

```
const FRigVMASTProxy & FRigVMVarExprAST::GetProxy() const
```

Границы Ctags · строки 830–830

```
830 Возвращает Proxy
```

<a id="sym-736354"></a>

## FRigVMVarExprAST::GetPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 834 · function

```
URigVMPin * FRigVMVarExprAST::GetPin() const
```

AST · строки 834–834

```
834 Если (ensure(GetProxy().GetSubject()))
834   Возвращает GetProxy().GetSubjectChecked<URigVMPin>()
834 Возвращает nullptr
```

<a id="sym-736355"></a>

## FRigVMVarExprAST::GetCPPType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 838 · prototype

```
UE_API FString FRigVMVarExprAST::GetCPPType() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733570)

Комментарий исходника

```
returns the C++ data type of this variable
@return the C++ data type of this variable
```

<a id="sym-736356"></a>

## FRigVMVarExprAST::GetCPPTypeObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 842 · prototype

```
UE_API UObject * FRigVMVarExprAST::GetCPPTypeObject() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733571)

Комментарий исходника

```
returns the C++ data type object (ustruct / uenum)
@return the C++ data type object (ustruct / uenum)
```

<a id="sym-736357"></a>

## FRigVMVarExprAST::GetPinDirection

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 846 · prototype

```
UE_API ERigVMPinDirection FRigVMVarExprAST::GetPinDirection() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733572)

Комментарий исходника

```
returns the pin direction of this variable (input, output, hidden etc)
@return the pin direction of this variable (input, output, hidden etc)
```

<a id="sym-736358"></a>

## FRigVMVarExprAST::GetDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 850 · prototype

```
UE_API FString FRigVMVarExprAST::GetDefaultValue() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733573)

Комментарий исходника

```
returns the default value on the pin for this variable
@return the default value on the pin for this variable
```

<a id="sym-736359"></a>

## FRigVMVarExprAST::IsExecuteContext

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 854 · prototype

```
UE_API bool FRigVMVarExprAST::IsExecuteContext() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733574)

Комментарий исходника

```
returns true if this variable is an execute context
@return true if this variable is an execute context
```

<a id="sym-736360"></a>

## FRigVMVarExprAST::IsGraphVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 858 · prototype

```
UE_API bool FRigVMVarExprAST::IsGraphVariable() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733575)

Комментарий исходника

```
returns true if this variable is a graph variable
@return true if this variable is a graph variable
```

<a id="sym-736361"></a>

## FRigVMVarExprAST::IsEnumValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 861 · prototype

```
UE_API bool FRigVMVarExprAST::IsEnumValue() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733576)

Комментарий исходника

```
returns true if this is a constant enum index
```

<a id="sym-736362"></a>

## FRigVMVarExprAST::SupportsSoftLinks

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 864 · prototype

```
UE_API bool FRigVMVarExprAST::SupportsSoftLinks() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733577)

Комментарий исходника

```
returns true if this variable allows links to be "soft", so without a cache / computed value.
```

<a id="sym-736363"></a>

## FRigVMVarExprAST::GetVariableCloneExpr

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 867 · function

```
const FRigVMVarExprAST * FRigVMVarExprAST::GetVariableCloneExpr() const
```

AST · строки 867–870

```
869 Возвращает ClonedVarExpr
```

<a id="sym-736364"></a>

## FRigVMVarExprAST::FRigVMVarExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 875 · function

```
FRigVMVarExprAST::FRigVMVarExprAST(EType InType,const FRigVMASTProxy & InPinProxy)
```

AST · строки 875–879

```
876 Инициализирует — : FRigVMExprAST(InType) , Proxy(InPinProxy)
878 Пустое тело функции.
```

<a id="sym-736365"></a>

## FRigVMLiteralExprAST::~FRigVMLiteralExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 901 · prototype

```
FRigVMLiteralExprAST::~FRigVMLiteralExprAST()
```

Явное объявление · строки 901–901

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-736366"></a>

## FRigVMLiteralExprAST::FRigVMLiteralExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 904 · prototype

```
FRigVMLiteralExprAST::FRigVMLiteralExprAST(const FRigVMLiteralExprAST &)
```

Явное объявление · строки 904–904

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-736367"></a>

## FRigVMLiteralExprAST::IsA

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 907 · function

```
bool FRigVMLiteralExprAST::IsA(EType InType) const
```

AST · строки 907–914

```
909 Если (FRigVMVarExprAST::IsA(InType))
911   Возвращает true
913 Возвращает InType == EType::Literal
```

<a id="sym-736368"></a>

## FRigVMLiteralExprAST::IsConstant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 916 · function

```
bool FRigVMLiteralExprAST::IsConstant() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 916–919

```
918 Возвращает true
```

<a id="sym-736369"></a>

## FRigVMLiteralExprAST::FRigVMLiteralExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 924 · function

```
FRigVMLiteralExprAST::FRigVMLiteralExprAST(const FRigVMASTProxy & InPinProxy)
```

AST · строки 924–926

```
925 Инициализирует — : FRigVMVarExprAST(EType::Literal, InPinProxy)
926 Пустое тело функции.
```

<a id="sym-736370"></a>

## FRigVMAssignExprAST::~FRigVMAssignExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 945 · prototype

```
FRigVMAssignExprAST::~FRigVMAssignExprAST()
```

Явное объявление · строки 945–945

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-736371"></a>

## FRigVMAssignExprAST::FRigVMAssignExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 948 · prototype

```
FRigVMAssignExprAST::FRigVMAssignExprAST(const FRigVMAssignExprAST &)
```

Явное объявление · строки 948–948

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-736372"></a>

## FRigVMAssignExprAST::GetLink

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 951 · function

```
const FRigVMASTLinkDescription & FRigVMAssignExprAST::GetLink() const
```

Границы Ctags · строки 951–951

```
951 Возвращает Link
```

<a id="sym-736373"></a>

## FRigVMAssignExprAST::GetSourceProxy

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 954 · function

```
const FRigVMASTProxy & FRigVMAssignExprAST::GetSourceProxy() const
```

Границы Ctags · строки 954–954

```
954 Возвращает Link.SourceProxy
```

<a id="sym-736374"></a>

## FRigVMAssignExprAST::GetSourcePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 958 · function

```
URigVMPin * FRigVMAssignExprAST::GetSourcePin() const
```

AST · строки 958–958

```
958 Возвращает Link.SourceProxy.GetSubjectChecked<URigVMPin>()
```

<a id="sym-736375"></a>

## FRigVMAssignExprAST::GetTargetProxy

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 961 · function

```
const FRigVMASTProxy & FRigVMAssignExprAST::GetTargetProxy() const
```

Границы Ctags · строки 961–961

```
961 Возвращает Link.TargetProxy
```

<a id="sym-736376"></a>

## FRigVMAssignExprAST::GetTargetPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 965 · function

```
URigVMPin * FRigVMAssignExprAST::GetTargetPin() const
```

AST · строки 965–965

```
965 Возвращает Link.TargetProxy.GetSubjectChecked<URigVMPin>()
```

<a id="sym-736377"></a>

## FRigVMAssignExprAST::GetProxy

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 967 · function

```
const FRigVMASTProxy & FRigVMAssignExprAST::GetProxy() const
```

Возвращает результат GetTargetProxy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 967–967

```
967 Возвращает GetTargetProxy()
```

<a id="sym-736378"></a>

## FRigVMAssignExprAST::IsA

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 970 · function

```
bool FRigVMAssignExprAST::IsA(EType InType) const
```

Результат определяет оператор == для левого операнда InType и правого операнда EType::Assign.

AST · строки 970–973

```
972 Возвращает InType == EType::Assign
```

<a id="sym-736379"></a>

## FRigVMAssignExprAST::FRigVMAssignExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 978 · function

```
FRigVMAssignExprAST::FRigVMAssignExprAST(EType InType,const FRigVMASTLinkDescription & InLink)
```

AST · строки 978–982

```
979 Инициализирует — : FRigVMExprAST(InType) , Link(InLink)
981 Пустое тело функции.
```

<a id="sym-736380"></a>

## FRigVMCopyExprAST::~FRigVMCopyExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1002 · prototype

```
FRigVMCopyExprAST::~FRigVMCopyExprAST()
```

Явное объявление · строки 1002–1002

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-736381"></a>

## FRigVMCopyExprAST::FRigVMCopyExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1005 · prototype

```
FRigVMCopyExprAST::FRigVMCopyExprAST(const FRigVMCopyExprAST &)
```

Явное объявление · строки 1005–1005

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-736382"></a>

## FRigVMCopyExprAST::IsA

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1008 · function

```
bool FRigVMCopyExprAST::IsA(EType InType) const
```

AST · строки 1008–1015

```
1010 Если (FRigVMAssignExprAST::IsA(InType))
1012   Возвращает true
1014 Возвращает InType == EType::Copy
```

<a id="sym-736383"></a>

## FRigVMCopyExprAST::FRigVMCopyExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1020 · function

```
FRigVMCopyExprAST::FRigVMCopyExprAST(const FRigVMASTLinkDescription & InLink)
```

AST · строки 1020–1022

```
1021 Инициализирует — : FRigVMAssignExprAST(EType::Copy, InLink)
1022 Пустое тело функции.
```

<a id="sym-736384"></a>

## FRigVMCachedValueExprAST::~FRigVMCachedValueExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1041 · prototype

```
FRigVMCachedValueExprAST::~FRigVMCachedValueExprAST()
```

Явное объявление · строки 1041–1041

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-736385"></a>

## FRigVMCachedValueExprAST::FRigVMCachedValueExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1044 · prototype

```
FRigVMCachedValueExprAST::FRigVMCachedValueExprAST(const FRigVMCachedValueExprAST &)
```

Явное объявление · строки 1044–1044

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-736386"></a>

## FRigVMCachedValueExprAST::IsA

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1047 · function

```
bool FRigVMCachedValueExprAST::IsA(EType InType) const
```

Результат определяет оператор == для левого операнда InType и правого операнда EType::CachedValue.

AST · строки 1047–1050

```
1049 Возвращает InType == EType::CachedValue
```

<a id="sym-736387"></a>

## FRigVMCachedValueExprAST::GetVarExpr

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1054 · function

```
const FRigVMVarExprAST * FRigVMCachedValueExprAST::GetVarExpr() const
```

AST · строки 1054–1054

```
1054 Возвращает ChildAt<FRigVMVarExprAST>(0)
```

<a id="sym-736388"></a>

## FRigVMCachedValueExprAST::GetCallExternExpr

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1058 · function

```
const FRigVMCallExternExprAST * FRigVMCachedValueExprAST::GetCallExternExpr() const
```

AST · строки 1058–1058

```
1058 Возвращает ChildAt<FRigVMCallExternExprAST>(1)
```

<a id="sym-736389"></a>

## FRigVMCachedValueExprAST::FRigVMCachedValueExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1063 · function

```
FRigVMCachedValueExprAST::FRigVMCachedValueExprAST(const FRigVMASTProxy & InProxy)
```

AST · строки 1063–1065

```
1064 Инициализирует — : FRigVMExprAST(EType::CachedValue, InProxy)
1065 Пустое тело функции.
```

<a id="sym-736390"></a>

## FRigVMExitExprAST::~FRigVMExitExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1082 · prototype

```
FRigVMExitExprAST::~FRigVMExitExprAST()
```

Явное объявление · строки 1082–1082

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-736391"></a>

## FRigVMExitExprAST::FRigVMExitExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1085 · prototype

```
FRigVMExitExprAST::FRigVMExitExprAST(const FRigVMExitExprAST &)
```

Явное объявление · строки 1085–1085

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-736392"></a>

## FRigVMExitExprAST::IsA

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1088 · function

```
bool FRigVMExitExprAST::IsA(EType InType) const
```

Результат определяет оператор == для левого операнда InType и правого операнда EType::Exit.

AST · строки 1088–1091

```
1090 Возвращает InType == EType::Exit
```

<a id="sym-736393"></a>

## FRigVMExitExprAST::IsConstant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1093 · function

```
bool FRigVMExitExprAST::IsConstant() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1093–1096

```
1095 Возвращает true
```

<a id="sym-736394"></a>

## FRigVMExitExprAST::FRigVMExitExprAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1101 · function

```
FRigVMExitExprAST::FRigVMExitExprAST(const FRigVMASTProxy & InProxy)
```

AST · строки 1101–1103

```
1102 Инициализирует — : FRigVMExprAST(EType::Exit, InProxy)
1103 Пустое тело функции.
```

<a id="sym-736395"></a>

## FRigVMParserASTSettings::Fast

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1151 · function

```
FRigVMParserASTSettings FRigVMParserASTSettings::Fast(UScriptStruct * InExecuteContextStruct=nullptr)
```

AST · строки 1151–1159

```
1153 Объявляет — FRigVMParserASTSettings Settings;
1154 Записывает в Settings.bFoldAssignments значение false
1155 Записывает в Settings.bFoldSubPinCopies значение false
1156 Записывает в Settings.bFoldLiterals значение false
1157 Записывает в Settings.ExecuteContextStruct значение InExecuteContextStruct ? InExecuteContextStruct : FRigVMExecuteContext::StaticStruct()
1158 Возвращает Settings
```

<a id="sym-736396"></a>

## FRigVMParserASTSettings::Optimized

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1163 · function

```
FRigVMParserASTSettings FRigVMParserASTSettings::Optimized(UScriptStruct * InExecuteContextStruct=nullptr)
```

AST · строки 1163–1171

```
1165 Объявляет — FRigVMParserASTSettings Settings;
1166 Записывает в Settings.bFoldAssignments значение true
1167 Записывает в Settings.bFoldSubPinCopies значение false
1168 Записывает в Settings.bFoldLiterals значение true
1169 Записывает в Settings.ExecuteContextStruct значение InExecuteContextStruct ? InExecuteContextStruct : FRigVMExecuteContext::StaticStruct()
1170 Возвращает Settings
```

<a id="sym-736397"></a>

## FRigVMParserASTSettings::Report

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1173 · prototype

```
UE_API void FRigVMParserASTSettings::Report(EMessageSeverity::Type InSeverity,UObject * InSubject,const FString & InMessage) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733578)

<a id="sym-736398"></a>

## FRigVMParserASTSettings::Reportf

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1176 · function

```
void FRigVMParserASTSettings::Reportf(EMessageSeverity::Type InSeverity,UObject * InSubject,UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Fmt,Types...Args) const
```

AST · строки 1176–1182

```
1181 Вызывает Report(InSeverity, InSubject, FString::Printf(Fmt, Args...))
```

<a id="sym-736399"></a>

## FRigVMParserAST::FRigVMParserAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1199 · prototype

```
UE_API FRigVMParserAST::FRigVMParserAST(TArray<URigVMGraph * > InGraphs,URigVMController * InController=nullptr,const FRigVMParserASTSettings & InSettings=FRigVMParserASTSettings::Fast (),const TArray<FRigVMExternalVariable> & InExternalVariables=TArray<FRigVMExternalVariable> ())
```

[Разбор связанной реализации](symbols-0734.md#sym-733579)

Комментарий исходника

```
default constructor
@param InGraph The graph / model to parse
@param InSettings The parse settings to use
```

<a id="sym-736400"></a>

## FRigVMParserAST::~FRigVMParserAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1202 · prototype

```
UE_API FRigVMParserAST::~FRigVMParserAST()
```

[Разбор связанной реализации](symbols-0734.md#sym-733580)

Комментарий исходника

```
default destructor
```

<a id="sym-736401"></a>

## FRigVMParserAST::Num

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1205 · function

```
int32 FRigVMParserAST::Num() const
```

Возвращает результат RootExpressions.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1205–1205

```
1205 Возвращает RootExpressions.Num()
```

<a id="sym-736402"></a>

## FRigVMParserAST::operator []

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1210 · function

```
const FRigVMExprAST * FRigVMParserAST::operator [](int32 InIndex) const
```

Возвращает результат индексирования RootExpressions значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа RootExpressions.

AST · строки 1210–1210

```
1210 Возвращает RootExpressions[InIndex]
```

<a id="sym-736403"></a>

## FRigVMParserAST::begin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1213 · function

```
TArray<FRigVMExprAST * >::RangedForConstIteratorType FRigVMParserAST::begin() const
```

Возвращает результат RootExpressions.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1213–1213

```
1213 Возвращает RootExpressions.begin()
```

<a id="sym-736404"></a>

## FRigVMParserAST::end

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1216 · function

```
TArray<FRigVMExprAST * >::RangedForConstIteratorType FRigVMParserAST::end() const
```

Возвращает результат RootExpressions.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1216–1216

```
1216 Возвращает RootExpressions.end()
```

<a id="sym-736405"></a>

## FRigVMParserAST::At

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1221 · function

```
const FRigVMExprAST * FRigVMParserAST::At(int32 InIndex) const
```

Возвращает результат индексирования RootExpressions значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа RootExpressions.

AST · строки 1221–1221

```
1221 Возвращает RootExpressions[InIndex]
```

<a id="sym-736406"></a>

## FRigVMParserAST::GetExprForSubject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1226 · prototype

```
UE_API const FRigVMExprAST * FRigVMParserAST::GetExprForSubject(const FRigVMASTProxy & InProxy) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733599)

Комментарий исходника

```
returns the expression for a given subject. subjects include nodes and pins.
@param InSubject the subject to retrieve the expression for (node or pin)
@return the expressoin for the given subject (or nullptr)
```

<a id="sym-736407"></a>

## FRigVMParserAST::GetExpressionsForSubject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1231 · prototype

```
UE_API TArray<const FRigVMExprAST * > FRigVMParserAST::GetExpressionsForSubject(UObject * InSubject) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733600)

Комментарий исходника

```
returns all expressions for a given subject. subjects include nodes and pins.
@param InSubject the subject to retrieve the expression for (node or pin)
@return all expressions for the given subject
```

<a id="sym-736408"></a>

## FRigVMParserAST::PrepareCycleChecking

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1237 · prototype

```
UE_API void FRigVMParserAST::PrepareCycleChecking(URigVMPin * InPin)
```

[Разбор связанной реализации](symbols-0734.md#sym-733601)

Комментарий исходника

```
Prepares the parser for cycle checking on a given pin.
This marks up the parents and childen of the corresponding expression in the graph,
to allow the client to determine if a new parent / child relationship could cause a cycle.
@param InPin the pin to initialize the cycle checking for
```

<a id="sym-736409"></a>

## FRigVMParserAST::CanLink

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1244 · prototype

```
UE_API bool FRigVMParserAST::CanLink(URigVMPin * InSourcePin,URigVMPin * InTargetPin,FString * OutFailureReason)
```

[Разбор связанной реализации](symbols-0734.md#sym-733602)

Комментарий исходника

```
Performs a cycle check for a new potential link (assign or copy) between two pins.
@param InSourcePin the source (left) pin of the potential assign / copy
@param InTargetPin the target (right) pin of the potential assign / copy
@param OutFailureReason an optional storage for the possible failure reason description
@return true if the potential link (assign / copy) can be established
```

<a id="sym-736410"></a>

## FRigVMParserAST::DumpText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1249 · prototype

```
UE_API FString FRigVMParserAST::DumpText() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733605)

Комментарий исходника

```
returns a string containing an indented tree structure
for debugging purposes.
@return the simple text representing this abstract syntax tree
```

<a id="sym-736411"></a>

## FRigVMParserAST::DumpDot

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1254 · prototype

```
UE_API FString FRigVMParserAST::DumpDot() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733606)

Комментарий исходника

```
returns a string containing a dot file notation
for debugging purposes.
@return the dot file text representing this abstract syntax tree
```

<a id="sym-736412"></a>

## FRigVMParserAST::GetObsoleteBlock

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1257 · prototype

```
UE_API FRigVMBlockExprAST * FRigVMParserAST::GetObsoleteBlock(bool bCreateIfMissing=true)
```

[Разбор связанной реализации](symbols-0734.md#sym-733609)

Комментарий исходника

```
returns an obsolete block for unmanaged expression
```

<a id="sym-736413"></a>

## FRigVMParserAST::GetObsoleteBlock

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1258 · prototype

```
UE_API const FRigVMBlockExprAST * FRigVMParserAST::GetObsoleteBlock(bool bCreateIfMissing=true) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733610)

<a id="sym-736414"></a>

## FRigVMParserAST::GetPinOverrides

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1261 · function

```
const URigVMPin::FPinOverrideMap & FRigVMParserAST::GetPinOverrides() const
```

Границы Ctags · строки 1261–1261

```
1261 Возвращает PinOverrides
```

<a id="sym-736415"></a>

## FRigVMParserAST::GetSettings

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1264 · function

```
const FRigVMParserASTSettings & FRigVMParserAST::GetSettings() const
```

Границы Ctags · строки 1264–1264

```
1264 Возвращает Settings
```

<a id="sym-736416"></a>

## FRigVMParserAST::MakeExpr

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1270 · function

```
ExprType * FRigVMParserAST::MakeExpr(FRigVMExprAST::EType InType,const FRigVMASTProxy & InProxy)
```

AST · строки 1270–1276

```
1272 Объявляет — ExprType* Expr = new ExprType(InType, InProxy);
1273 Записывает в Expr->ParserPtr значение this
1274 Записывает в Expr->Index значение Expressions.Add(Expr)
1275 Возвращает Expr
```

<a id="sym-736417"></a>

## FRigVMParserAST::MakeExpr

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1280 · function

```
ExprType * FRigVMParserAST::MakeExpr(FRigVMExprAST::EType InType,const FRigVMASTLinkDescription & InLink)
```

AST · строки 1280–1286

```
1282 Объявляет — ExprType* Expr = new ExprType(InType, InLink);
1283 Записывает в Expr->ParserPtr значение this
1284 Записывает в Expr->Index значение Expressions.Add(Expr)
1285 Возвращает Expr
```

<a id="sym-736418"></a>

## FRigVMParserAST::MakeExpr

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1290 · function

```
ExprType * FRigVMParserAST::MakeExpr(FRigVMExprAST::EType InType,const FRigVMASTProxy & InProxyA,const FRigVMASTProxy & InProxyB)
```

AST · строки 1290–1296

```
1292 Объявляет — ExprType* Expr = new ExprType(InType, InProxyA, InProxyB);
1293 Записывает в Expr->ParserPtr значение this
1294 Записывает в Expr->Index значение Expressions.Add(Expr)
1295 Возвращает Expr
```

<a id="sym-736419"></a>

## FRigVMParserAST::MakeExpr

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1300 · function

```
ExprType * FRigVMParserAST::MakeExpr(const FRigVMASTProxy & InProxyA,const FRigVMASTProxy & InProxyBB)
```

AST · строки 1300–1306

```
1302 Объявляет — ExprType* Expr = new ExprType(InProxyA, InProxyBB);
1303 Записывает в Expr->ParserPtr значение this
1304 Записывает в Expr->Index значение Expressions.Add(Expr)
1305 Возвращает Expr
```

<a id="sym-736420"></a>

## FRigVMParserAST::MakeExpr

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1310 · function

```
ExprType * FRigVMParserAST::MakeExpr(const FRigVMASTProxy & InProxy)
```

AST · строки 1310–1316

```
1312 Объявляет — ExprType* Expr = new ExprType(InProxy);
1313 Записывает в Expr->ParserPtr значение this
1314 Записывает в Expr->Index значение Expressions.Add(Expr)
1315 Возвращает Expr
```

<a id="sym-736421"></a>

## FRigVMParserAST::MakeExpr

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1320 · function

```
ExprType * FRigVMParserAST::MakeExpr(const FRigVMASTLinkDescription & InLink)
```

AST · строки 1320–1326

```
1322 Объявляет — ExprType* Expr = new ExprType(InLink);
1323 Записывает в Expr->ParserPtr значение this
1324 Записывает в Expr->Index значение Expressions.Add(Expr)
1325 Возвращает Expr
```

<a id="sym-736422"></a>

## FRigVMParserAST::MakeExpr

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1330 · function

```
ExprType * FRigVMParserAST::MakeExpr()
```

AST · строки 1330–1336

```
1332 Объявляет — ExprType* Expr = new ExprType();
1333 Записывает в Expr->ParserPtr значение this
1334 Записывает в Expr->Index значение Expressions.Add(Expr)
1335 Возвращает Expr
```

<a id="sym-736423"></a>

## FRigVMParserAST::RemoveExpressions

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1340 · prototype

```
UE_API void FRigVMParserAST::RemoveExpressions(TArray<FRigVMExprAST * > InExprs)
```

[Разбор связанной реализации](symbols-0734.md#sym-733611)

Комментарий исходника

```
removes an array of expressions from the parser
@param InExprs the expressions to remove
```

<a id="sym-736424"></a>

## FRigVMParserAST::TraverseParents

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1347 · prototype

```
UE_API void FRigVMParserAST::TraverseParents(const FRigVMExprAST * InExpr,TFunctionRef<bool (const FRigVMExprAST *)> InContinuePredicate)
```

[Разбор связанной реализации](symbols-0734.md#sym-733612)

Комментарий исходника

```
a static helper function to traverse along all parents of an expression,
provided a predicate to return true if the traverse should continue,
and false if the traverse should stop.
@param InExpr the expression to start the traverse at
@param InContinuePredicate the predicate to use to break out of the traverse (return false)
```

<a id="sym-736425"></a>

## FRigVMParserAST::TraverseChildren

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1354 · prototype

```
UE_API void FRigVMParserAST::TraverseChildren(const FRigVMExprAST * InExpr,TFunctionRef<bool (const FRigVMExprAST *)> InContinuePredicate)
```

[Разбор связанной реализации](symbols-0734.md#sym-733613)

Комментарий исходника

```
a static helper function to traverse along all children of an expression,
provided a predicate to return true if the traverse should continue,
and false if the traverse should stop.
@param InExpr the expression to start the traverse at
@param InContinuePredicate the predicate to use to break out of the traverse (return false)
```

<a id="sym-736426"></a>

## FRigVMParserAST::FoldEntries

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1357 · prototype

```
UE_API void FRigVMParserAST::FoldEntries()
```

[Разбор связанной реализации](symbols-0734.md#sym-733591)

Комментарий исходника

```
helper function to fold all entries with the same event name into one block
```

<a id="sym-736427"></a>

## FRigVMParserAST::InjectExitsToEntries

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1360 · prototype

```
UE_API void FRigVMParserAST::InjectExitsToEntries()
```

[Разбор связанной реализации](symbols-0734.md#sym-733592)

Комментарий исходника

```
helper function to inject an exit expression at the end of every entry expressoin
```

<a id="sym-736428"></a>

## FRigVMParserAST::RefreshExprIndices

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1363 · prototype

```
UE_API void FRigVMParserAST::RefreshExprIndices()
```

[Разбор связанной реализации](symbols-0734.md#sym-733593)

Комментарий исходника

```
helper function to refresh the expression indices (used after deleting an expression)
```

<a id="sym-736429"></a>

## FRigVMParserAST::FoldNoOps

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1366 · prototype

```
UE_API void FRigVMParserAST::FoldNoOps()
```

[Разбор связанной реализации](symbols-0734.md#sym-733594)

Комментарий исходника

```
helper function to fold / remove the no op expressions (parameters mostly)
```

<a id="sym-736430"></a>

## FRigVMParserAST::FoldLiterals

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1369 · prototype

```
UE_API void FRigVMParserAST::FoldLiterals()
```

[Разбор связанной реализации](symbols-0734.md#sym-733597)

Комментарий исходника

```
helper function to fold / merge redundant literals with the same value
```

<a id="sym-736431"></a>

## FRigVMParserAST::FoldAssignments

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1372 · prototype

```
UE_API void FRigVMParserAST::FoldAssignments()
```

[Разбор связанной реализации](symbols-0734.md#sym-733595)

Комментарий исходника

```
helper function to fold / remove obsolete assignments and reduce assignment chains
```

<a id="sym-736432"></a>

## FRigVMParserAST::FoldSubPinCopies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1375 · prototype

```
UE_API void FRigVMParserAST::FoldSubPinCopies()
```

[Разбор связанной реализации](symbols-0734.md#sym-733596)

Комментарий исходника

```
helper function to fold / remove obsolete copies from a sub pin to a root pin
```

<a id="sym-736433"></a>

## FRigVMParserAST::Inline

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1378 · prototype

```
UE_API void FRigVMParserAST::Inline(const TArray<URigVMGraph * > & InGraphs)
```

[Разбор связанной реализации](symbols-0734.md#sym-733618)

Комментарий исходника

```
helper function to inline all contributing nodes of the graph
```

<a id="sym-736434"></a>

## FRigVMParserAST::Inline

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1379 · prototype

```
UE_API void FRigVMParserAST::Inline(const TArray<URigVMGraph * > & InGraphs,const TArray<FRigVMASTProxy> & InNodeProxies)
```

[Разбор связанной реализации](symbols-0734.md#sym-733619)

<a id="sym-736435"></a>

## FRigVMParserAST::GetSourceLinkIndices

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1382 · prototype

```
UE_API TArray<int32> FRigVMParserAST::GetSourceLinkIndices(const FRigVMASTProxy & InPinProxy,bool bRecursive=false) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733614)

Комментарий исходника

```
helper functions to retrieve links for a given pin
```

<a id="sym-736436"></a>

## FRigVMParserAST::GetTargetLinkIndices

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1383 · prototype

```
UE_API TArray<int32> FRigVMParserAST::GetTargetLinkIndices(const FRigVMASTProxy & InPinProxy,bool bRecursive=false) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733615)

<a id="sym-736437"></a>

## FRigVMParserAST::GetLinkIndices

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1384 · prototype

```
UE_API TArray<int32> FRigVMParserAST::GetLinkIndices(const FRigVMASTProxy & InPinProxy,bool bGetSource,bool bRecursive) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733616)

<a id="sym-736438"></a>

## FRigVMParserAST::GetLink

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1387 · prototype

```
UE_API const FRigVMASTLinkDescription & FRigVMParserAST::GetLink(int32 InLinkIndex) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733617)

Комментарий исходника

```
function to retrieve a link given its index
```

<a id="sym-736439"></a>

## FRigVMParserAST::TraverseMutableNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1390 · prototype

```
UE_API FRigVMExprAST * FRigVMParserAST::TraverseMutableNode(const FRigVMASTProxy & InNodeProxy,FRigVMExprAST * InParentExpr)
```

[Разбор связанной реализации](symbols-0734.md#sym-733581)

Комментарий исходника

```
traverse a single mutable node (constructs entry, call extern and other expressions)
```

<a id="sym-736440"></a>

## FRigVMParserAST::TraverseNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1393 · prototype

```
UE_API FRigVMExprAST * FRigVMParserAST::TraverseNode(const FRigVMASTProxy & InNodeProxy,FRigVMExprAST * InParentExpr)
```

[Разбор связанной реализации](symbols-0734.md#sym-733583)

Комментарий исходника

```
traverse a single pure node (constructs call extern expressions)
```

<a id="sym-736441"></a>

## FRigVMParserAST::CreateExpressionForNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1396 · prototype

```
UE_API FRigVMExprAST * FRigVMParserAST::CreateExpressionForNode(const FRigVMASTProxy & InNodeProxy,FRigVMExprAST * InParentExpr)
```

[Разбор связанной реализации](symbols-0734.md#sym-733585)

Комментарий исходника

```
returns the expression for a given node
```

<a id="sym-736442"></a>

## FRigVMParserAST::TraversePins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1399 · prototype

```
UE_API TArray<FRigVMExprAST * > FRigVMParserAST::TraversePins(const FRigVMASTProxy & InNodeProxy,FRigVMExprAST * InParentExpr)
```

[Разбор связанной реализации](symbols-0734.md#sym-733586)

Комментарий исходника

```
traverse an array of pins for a given node
```

<a id="sym-736443"></a>

## FRigVMParserAST::TraversePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1402 · prototype

```
UE_API FRigVMExprAST * FRigVMParserAST::TraversePin(const FRigVMASTProxy & InPinProxy,FRigVMExprAST * InParentExpr)
```

[Разбор связанной реализации](symbols-0734.md#sym-733587)

Комментарий исходника

```
traverse a single pin (constructs var + literal expressions)
```

<a id="sym-736444"></a>

## FRigVMParserAST::TraverseLink

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1405 · prototype

```
UE_API FRigVMExprAST * FRigVMParserAST::TraverseLink(int32 InLinkIndex,FRigVMExprAST * InParentExpr)
```

[Разбор связанной реализации](symbols-0734.md#sym-733589)

Комментарий исходника

```
traverse a single link (constructs assign + copy expressions)
```

<a id="sym-736445"></a>

## FRigVMParserAST::TraverseNodeExpressionForRequiredVariableClone

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1407 · prototype

```
UE_API bool FRigVMParserAST::TraverseNodeExpressionForRequiredVariableClone(FRigVMNodeExprAST * InNodeExpr)
```

[Разбор связанной реализации](symbols-0734.md#sym-733590)

<a id="sym-736446"></a>

## FRigVMParserAST::ShouldLinkBeSkipped

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1409 · prototype

```
UE_API bool FRigVMParserAST::ShouldLinkBeSkipped(const FRigVMASTLinkDescription & InLink) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733629)

<a id="sym-736447"></a>

## FRigVMParserAST::GetLinkAsString

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1411 · prototype

```
UE_API FString FRigVMParserAST::GetLinkAsString(const FRigVMASTLinkDescription & InLink)
```

[Разбор связанной реализации](symbols-0734.md#sym-733630)

<a id="sym-736448"></a>

## FRigVMParserAST::IncrementCacheVersion

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1413 · prototype

```
UE_API void FRigVMParserAST::IncrementCacheVersion() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733631)

<a id="sym-736449"></a>

## FRigVMParserAST::IsNoOpUnitNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1415 · prototype

```
bool FRigVMParserAST::IsNoOpUnitNode(const URigVMNode * InNode)
```

[Разбор связанной реализации](symbols-0734.md#sym-733632)

<a id="sym-736450"></a>

## FRigVMParserAST::IsConstantDispatchNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1416 · prototype

```
bool FRigVMParserAST::IsConstantDispatchNode(const URigVMNode * InNode)
```

[Разбор связанной реализации](symbols-0734.md#sym-733633)

<a id="sym-736451"></a>

## FRigVMParserAST::IsConstantDispatchValuePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1417 · prototype

```
bool FRigVMParserAST::IsConstantDispatchValuePin(const URigVMPin * InPin)
```

[Разбор связанной реализации](symbols-0734.md#sym-733634)

<a id="sym-736452"></a>

## FRigVMParserAST::IsMakeStructDispatchNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1418 · prototype

```
bool FRigVMParserAST::IsMakeStructDispatchNode(const URigVMNode * InNode)
```

[Разбор связанной реализации](symbols-0734.md#sym-733635)

<a id="sym-736453"></a>

## FRigVMParserAST::IsMakeStructDispatchElementsPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1419 · prototype

```
bool FRigVMParserAST::IsMakeStructDispatchElementsPin(const URigVMPin * InPin)
```

[Разбор связанной реализации](symbols-0734.md#sym-733636)

<a id="sym-736454"></a>

## FRigVMParserAST::IsMakeStructDispatchStructPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1420 · prototype

```
bool FRigVMParserAST::IsMakeStructDispatchStructPin(const URigVMPin * InPin)
```

[Разбор связанной реализации](symbols-0734.md#sym-733637)

<a id="sym-736455"></a>

## FRigVMParserAST::IsBreakStructDispatchNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1421 · prototype

```
bool FRigVMParserAST::IsBreakStructDispatchNode(const URigVMNode * InNode)
```

[Разбор связанной реализации](symbols-0734.md#sym-733638)

<a id="sym-736456"></a>

## FRigVMParserAST::IsBreakStructDispatchStructPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1422 · prototype

```
bool FRigVMParserAST::IsBreakStructDispatchStructPin(const URigVMPin * InPin)
```

[Разбор связанной реализации](symbols-0734.md#sym-733639)

<a id="sym-736457"></a>

## FRigVMParserAST::IsBreakStructDispatchElementsPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1423 · prototype

```
bool FRigVMParserAST::IsBreakStructDispatchElementsPin(const URigVMPin * InPin)
```

[Разбор связанной реализации](symbols-0734.md#sym-733640)

<a id="sym-736458"></a>

## FRigVMParserAST::IsFloatOrFloatArrayPinOnVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMAST.h, строка 1425 · prototype

```
bool FRigVMParserAST::IsFloatOrFloatArrayPinOnVariable(const URigVMPin * InPin)
```

[Разбор связанной реализации](symbols-0734.md#sym-733641)

<a id="sym-736459"></a>

## FRigVMCallstack::GetCallPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 20 · prototype

```
UE_API FString FRigVMCallstack::GetCallPath(bool bIncludeLast=true) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733642)

Комментарий исходника

```
Returns the path
```

<a id="sym-736460"></a>

## FRigVMCallstack::Num

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 23 · prototype

```
UE_API int32 FRigVMCallstack::Num() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733643)

Комментарий исходника

```
Returns the number of entries on this callstack
```

<a id="sym-736461"></a>

## FRigVMCallstack::Last

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 26 · prototype

```
UE_API const UObject * FRigVMCallstack::Last() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733644)

Комментарий исходника

```
Returns the last object in the callstack
```

<a id="sym-736462"></a>

## FRigVMCallstack::operator []

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 29 · prototype

```
UE_API const UObject * FRigVMCallstack::operator [](int32 InIndex) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733645)

Комментарий исходника

```
Returns the element at a given index
```

<a id="sym-736463"></a>

## FRigVMCallstack::Contains

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 32 · prototype

```
UE_API bool FRigVMCallstack::Contains(const UObject * InEntry) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733646)

Комментарий исходника

```
Returns true if the stack contains a given entry
```

<a id="sym-736464"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 34 · function

```
uint32 GetTypeHash(const FRigVMCallstack & Callstack)
```

AST · строки 34–37

```
36 Возвращает Callstack.GetEntryTypeHash(Callstack.Num() - 1)
```

<a id="sym-736465"></a>

## FRigVMCallstack::operator ==

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 39 · function

```
bool FRigVMCallstack::operator ==(const FRigVMCallstack & Other) const
```

AST · строки 39–53

```
41 Если (Num() == Other.Num())
43   Цикл — for (int32 Index = 0; Index < Num(); Index++)
45     Если (operator[](Index) != Other[Index])
47       Возвращает false
50   Возвращает true
52 Возвращает false
```

<a id="sym-736466"></a>

## FRigVMCallstack::operator !=

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 55 · function

```
bool FRigVMCallstack::operator !=(const FRigVMCallstack & Other) const
```

AST · строки 55–58

```
57 Возвращает !(*this == Other)
```

<a id="sym-736467"></a>

## FRigVMCallstack::operator <

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 60 · function

```
bool FRigVMCallstack::operator <(const FRigVMCallstack & Other) const
```

AST · строки 60–78

```
62 Если (Num() < Other.Num())
64   Возвращает true
67 Если (Num() > Other.Num())
69   Возвращает false
72 Если (Num() == 0)
74   Возвращает false
77 Возвращает operator[](0) < Other[0]
```

<a id="sym-736468"></a>

## FRigVMCallstack::operator >

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 80 · function

```
bool FRigVMCallstack::operator >(const FRigVMCallstack & Other) const
```

AST · строки 80–98

```
82 Если (Num() > Other.Num())
84   Возвращает true
87 Если (Num() < Other.Num())
89   Возвращает false
92 Если (Num() == 0)
94   Возвращает true
97 Возвращает operator[](0) > Other[0]
```

<a id="sym-736469"></a>

## FRigVMCallstack::GetStack

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 100 · function

```
TArray<TWeakObjectPtr<UObject>> FRigVMCallstack::GetStack() const
```

AST · строки 100–100

```
100 Возвращает Stack
```

<a id="sym-736470"></a>

## FRigVMCallstack::GetCallStackUpTo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 102 · prototype

```
UE_API FRigVMCallstack FRigVMCallstack::GetCallStackUpTo(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733648)

<a id="sym-736471"></a>

## FRigVMCallstack::GetEntryTypeHash

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 106 · function

```
uint32 FRigVMCallstack::GetEntryTypeHash(int32 Index) const
```

AST · строки 106–120

```
108 Если (Index < 0)
110   Возвращает 0
113 Объявляет — const uint32 StackHash = Stack[Index].IsValid() ? GetTypeHash(Stack[Index]->GetPathName()) : 0;
114 Если (Index == 0)
116   Возвращает StackHash
119 Возвращает HashCombine(GetEntryTypeHash(Index - 1), StackHash)
```

<a id="sym-736472"></a>

## FRigVMASTProxy::FRigVMASTProxy

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 139 · function

```
FRigVMASTProxy::FRigVMASTProxy()
```

AST · строки 139–145

```
141 Ветка препроцессора — #if UE_BUILD_DEBUG
142   Записывает в DebugName значение FString()
144 Вызывает Callstack.Stack.Push(nullptr)
```

<a id="sym-736473"></a>

## FRigVMASTProxy::FRigVMASTProxy

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 147 · function

```
FRigVMASTProxy::FRigVMASTProxy(const FRigVMASTProxy & InOther)
```

AST · строки 147–153

```
149 Записывает в Callstack.Stack значение InOther.Callstack.Stack
150 Ветка препроцессора — #if UE_BUILD_DEBUG
151   Записывает в DebugName значение Callstack.GetCallPath()
```

<a id="sym-736474"></a>

## FRigVMASTProxy::operator =

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 155 · function

```
FRigVMASTProxy & FRigVMASTProxy::operator =(const FRigVMASTProxy & InOther)
```

Границы Ctags · строки 155–165

```
157 Если (this != &InOther)
159   Записывает в Callstack.Stack значение InOther.Callstack.Stack
160   Ветка препроцессора — #if UE_BUILD_DEBUG
161     Записывает в DebugName значение Callstack.GetCallPath()
164 Возвращает *this
```

<a id="sym-736475"></a>

## FRigVMASTProxy::MakeFromUObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 167 · prototype

```
UE_API FRigVMASTProxy FRigVMASTProxy::MakeFromUObject(UObject * InSubject)
```

[Разбор связанной реализации](symbols-0734.md#sym-733649)

<a id="sym-736476"></a>

## FRigVMASTProxy::MakeFromCallPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 168 · prototype

```
UE_API FRigVMASTProxy FRigVMASTProxy::MakeFromCallPath(const FString & InCallPath,UObject * InRootObject)
```

[Разбор связанной реализации](symbols-0734.md#sym-733650)

<a id="sym-736477"></a>

## FRigVMASTProxy::MakeFromCallstack

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 169 · prototype

```
UE_API FRigVMASTProxy FRigVMASTProxy::MakeFromCallstack(const FRigVMCallstack & InCallstack)
```

[Разбор связанной реализации](symbols-0734.md#sym-733651)

<a id="sym-736478"></a>

## FRigVMASTProxy::MakeFromCallstack

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 170 · prototype

```
UE_API FRigVMASTProxy FRigVMASTProxy::MakeFromCallstack(const TArray<TWeakObjectPtr<UObject>> * InCallstack)
```

[Разбор связанной реализации](symbols-0734.md#sym-733652)

<a id="sym-736479"></a>

## FRigVMASTProxy::GetSibling

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 172 · function

```
FRigVMASTProxy FRigVMASTProxy::GetSibling(UObject * InSubject) const
```

AST · строки 172–180

```
174 Объявляет — FRigVMASTProxy Sibling = *this;
175 Записывает в Sibling.Callstack.Stack.Last() значение InSubject
176 Ветка препроцессора — #if UE_BUILD_DEBUG
177   Записывает в Sibling.DebugName значение Sibling.Callstack.GetCallPath()
179 Возвращает Sibling
```

<a id="sym-736480"></a>

## FRigVMASTProxy::GetParent

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 182 · function

```
FRigVMASTProxy FRigVMASTProxy::GetParent() const
```

AST · строки 182–192

```
184 Вызывает ensure(Callstack.Num() > 1)
186 Объявляет — FRigVMASTProxy Parent = *this;
187 Вызывает Parent.Callstack.Stack.Pop()
188 Ветка препроцессора — #if UE_BUILD_DEBUG
189   Записывает в Parent.DebugName значение Parent.Callstack.GetCallPath()
191 Возвращает Parent
```

<a id="sym-736481"></a>

## FRigVMASTProxy::GetChild

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 194 · function

```
FRigVMASTProxy FRigVMASTProxy::GetChild(UObject * InSubject) const
```

AST · строки 194–208

```
196 Объявляет — FRigVMASTProxy Child = *this;
198 Если (!Child.IsValid())
200   Вызывает Child.Callstack.Stack.Reset()
203 Вызывает Child.Callstack.Stack.Push(InSubject)
204 Ветка препроцессора — #if UE_BUILD_DEBUG
205   Записывает в Child.DebugName значение Child.Callstack.GetCallPath()
207 Возвращает Child
```

<a id="sym-736482"></a>

## FRigVMASTProxy::GetCallstack

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 210 · function

```
const FRigVMCallstack & FRigVMASTProxy::GetCallstack() const
```

Границы Ctags · строки 210–210

```
210 Возвращает Callstack
```

<a id="sym-736483"></a>

## FRigVMASTProxy::GetSubject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 212 · function

```
UObject * FRigVMASTProxy::GetSubject() const
```

AST · строки 212–212

```
212 Возвращает Callstack.Stack.Last().IsValid() ? Callstack.Stack.Last().Get() : nullptr
```

<a id="sym-736484"></a>

## FRigVMASTProxy::GetSubject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 215 · function

```
T * FRigVMASTProxy::GetSubject() const
```

AST · строки 215–215

```
215 Возвращает Cast<T>(GetSubject())
```

<a id="sym-736485"></a>

## FRigVMASTProxy::GetSubjectChecked

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 218 · function

```
T * FRigVMASTProxy::GetSubjectChecked() const
```

AST · строки 218–218

```
218 Возвращает CastChecked<T>(GetSubject())
```

<a id="sym-736486"></a>

## FRigVMASTProxy::IsValid

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 220 · function

```
bool FRigVMASTProxy::IsValid() const
```

AST · строки 220–220

```
220 Возвращает Callstack.Num() > 0 && GetSubject() != nullptr
```

<a id="sym-736487"></a>

## FRigVMASTProxy::IsA

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 223 · function

```
bool FRigVMASTProxy::IsA() const
```

AST · строки 223–223

```
223 Возвращает GetSubject() ? GetSubject()->IsA<T>() : false
```

<a id="sym-736488"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 225 · function

```
uint32 GetTypeHash(const FRigVMASTProxy & Proxy)
```

AST · строки 225–228

```
227 Возвращает GetTypeHash(Proxy.GetCallstack())
```

<a id="sym-736489"></a>

## FRigVMASTProxy::operator ==

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 230 · function

```
bool FRigVMASTProxy::operator ==(const FRigVMASTProxy & Other) const
```

AST · строки 230–233

```
232 Возвращает GetCallstack() == Other.GetCallstack()
```

<a id="sym-736490"></a>

## FRigVMASTProxy::operator !=

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 235 · function

```
bool FRigVMASTProxy::operator !=(const FRigVMASTProxy & Other) const
```

AST · строки 235–238

```
237 Возвращает GetCallstack() != Other.GetCallstack()
```

<a id="sym-736491"></a>

## FRigVMASTProxy::operator <

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 240 · function

```
bool FRigVMASTProxy::operator <(const FRigVMASTProxy & Other) const
```

AST · строки 240–243

```
242 Возвращает GetCallstack() < Other.GetCallstack()
```

<a id="sym-736492"></a>

## FRigVMASTProxy::operator >

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMASTProxy.h, строка 245 · function

```
bool FRigVMASTProxy::operator >(const FRigVMASTProxy & Other) const
```

AST · строки 245–248

```
247 Возвращает GetCallstack() > Other.GetCallstack()
```

<a id="sym-736493"></a>

## FRigVMCodeConversionSettings::FRigVMCodeConversionSettings

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 16 · function

```
FRigVMCodeConversionSettings::FRigVMCodeConversionSettings()
```

AST · строки 16–20

```
17 Инициализирует — : TargetModule(TEXT("Test")) , bWriteFiles(false)
19 Пустое тело функции.
```

<a id="sym-736494"></a>

## FRigVMCodeConverter::FRigVMCodeConverter

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 102 · prototype

```
UE_API FRigVMCodeConverter::FRigVMCodeConverter(IRigVMEditorAssetInterface * InEditorAsset,const FRigVMCodeConversionSettings & InSettings)
```

[Разбор связанной реализации](symbols-0734.md#sym-733653)

Комментарий исходника

```
Constructs a converter and parses the VM's bytecode into JSON.

This is a potentially expensive operation that analyzes the entire VM.
Check HasError() after construction to verify success.

@param InEditorAsset The editor asset containing the RigVM to nativize.
@param InSettings Conversion settings (target module, output paths, etc.).
```

<a id="sym-736495"></a>

## FRigVMCodeConverter::GetAssetName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 105 · prototype

```
UE_API FString FRigVMCodeConverter::GetAssetName() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733654)

Комментарий исходника

```
Returns the sanitized asset name used for generated class names.
```

<a id="sym-736496"></a>

## FRigVMCodeConverter::Render

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 113 · prototype

```
UE_API TSharedPtr<FRigVMCodeOutput> FRigVMCodeConverter::Render(const TSharedPtr<FRigVMCodeTemplate> & InTemplate)
```

[Разбор связанной реализации](symbols-0734.md#sym-733685)

Комментарий исходника

```
Renders a template using the parsed JSON data.

@param InTemplate The template to render.
@return The rendered output with content and metadata.
```

<a id="sym-736497"></a>

## FRigVMCodeConverter::HasError

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 116 · function

```
bool FRigVMCodeConverter::HasError() const
```

AST · строки 116–116

```
116 Возвращает bHasError
```

<a id="sym-736498"></a>

## FRigVMCodeConverter::GetJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 119 · function

```
const inja::json & FRigVMCodeConverter::GetJson() const
```

Границы Ctags · строки 119–119

```
119 Возвращает Json
```

<a id="sym-736499"></a>

## FRigVMCodeConverter::ToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 128 · prototype

```
UE_API inja::json FRigVMCodeConverter::ToJson(const FRigVMGraphVariableDescription & InVariable)
```

[Разбор связанной реализации](symbols-0734.md#sym-733655)

Комментарий исходника

```
Converts an external variable description to JSON.
```

<a id="sym-736500"></a>

## FRigVMCodeConverter::ToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 131 · prototype

```
UE_API inja::json FRigVMCodeConverter::ToJson(const FRigVMFunction * InFunction)
```

[Разбор связанной реализации](symbols-0734.md#sym-733656)

Комментарий исходника

```
Converts a function (unit or dispatch) to JSON.
```

<a id="sym-736501"></a>

## FRigVMCodeConverter::ToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 134 · prototype

```
UE_API inja::json FRigVMCodeConverter::ToJson(const FRigVMBranchInfo & InBlock)
```

[Разбор связанной реализации](symbols-0734.md#sym-733657)

Комментарий исходника

```
Converts a branch/block to JSON.
```

<a id="sym-736502"></a>

## FRigVMCodeConverter::ToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 137 · prototype

```
UE_API inja::json FRigVMCodeConverter::ToJson(const FRigVMPredicateBranch & InPredicateBranch)
```

[Разбор связанной реализации](symbols-0734.md#sym-733658)

Комментарий исходника

```
Converts a predicate branch to JSON.
```

<a id="sym-736503"></a>

## FRigVMCodeConverter::ToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 140 · prototype

```
UE_API inja::json FRigVMCodeConverter::ToJson(const FRigVMCallableInfo * InCallable)
```

[Разбор связанной реализации](symbols-0734.md#sym-733659)

Комментарий исходника

```
Converts a callable (user function) to JSON.
```

<a id="sym-736504"></a>

## FRigVMCodeConverter::ToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 143 · prototype

```
UE_API inja::json FRigVMCodeConverter::ToJson(const FRigVMCallableArgument & InCallableArgument)
```

[Разбор связанной реализации](symbols-0734.md#sym-733660)

Комментарий исходника

```
Converts a callable argument to JSON.
```

<a id="sym-736505"></a>

## FRigVMCodeConverter::ToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 146 · prototype

```
UE_API inja::json FRigVMCodeConverter::ToJson(const FRigVMInstructionArray & InInstructions,int32 InFirstIndex,int32 InLastIndex)
```

[Разбор связанной реализации](symbols-0734.md#sym-733661)

Комментарий исходника

```
Converts a range of instructions to JSON.
```

<a id="sym-736506"></a>

## FRigVMCodeConverter::ToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 149 · prototype

```
UE_API inja::json FRigVMCodeConverter::ToJson(const FRigVMInstruction & InInstruction)
```

[Разбор связанной реализации](symbols-0734.md#sym-733662)

Комментарий исходника

```
Converts a single instruction to JSON.
```

<a id="sym-736507"></a>

## FRigVMCodeConverter::ToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 152 · prototype

```
UE_API inja::json FRigVMCodeConverter::ToJson(const FRigVMMemoryStorageStruct & InMemoryStorageStruct)
```

[Разбор связанной реализации](symbols-0734.md#sym-733663)

Комментарий исходника

```
Converts a memory storage struct (literal or work memory) to JSON.
```

<a id="sym-736508"></a>

## FRigVMCodeConverter::ToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 155 · prototype

```
UE_API inja::json FRigVMCodeConverter::ToJson(const FRigVMPropertyPath & InPropertyPaths)
```

[Разбор связанной реализации](symbols-0734.md#sym-733665)

Комментарий исходника

```
Converts a property path to JSON.
```

<a id="sym-736509"></a>

## FRigVMCodeConverter::ToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 158 · prototype

```
UE_API inja::json FRigVMCodeConverter::ToJson(ERigVMPinDirection InDirection,const FProperty * InProperty,const FString & InDefaultValue,int32 InMemoryType)
```

[Разбор связанной реализации](symbols-0734.md#sym-733666)

Комментарий исходника

```
Converts a property with direction and default value to JSON.
```

<a id="sym-736510"></a>

## FRigVMCodeConverter::ToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 161 · prototype

```
UE_API inja::json FRigVMCodeConverter::ToJson(const FRigVMOperand & InOperand,const ERigVMPinDirection & InDirection,int32 InInstructionIndex)
```

[Разбор связанной реализации](symbols-0734.md#sym-733667)

Комментарий исходника

```
Converts an operand reference to JSON with access expression.
```

<a id="sym-736511"></a>

## FRigVMCodeConverter::ToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 169 · function

```
inja::json FRigVMCodeConverter::ToJson(int64 InEnumValue,bool bTrimWhiteSpace=false)
```

AST · строки 169–173

```
171 Объявляет — const UEnum* Enum = StaticEnum<EnumType>();
172 Возвращает ToJson(Enum, InEnumValue, bTrimWhiteSpace)
```

<a id="sym-736512"></a>

## FRigVMCodeConverter::ToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 176 · prototype

```
UE_API inja::json FRigVMCodeConverter::ToJson(const UEnum * InEnum,int64 InEnumValue,bool bTrimWhiteSpace=false)
```

[Разбор связанной реализации](symbols-0734.md#sym-733668)

Комментарий исходника

```
Converts an enum value to its display name as JSON.
```

<a id="sym-736513"></a>

## FRigVMCodeConverter::ToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 179 · prototype

```
UE_API inja::json FRigVMCodeConverter::ToJson(const FString & InString)
```

[Разбор связанной реализации](symbols-0734.md#sym-733669)

Комментарий исходника

```
Converts FString to inja::json (UTF-8 encoded).
```

<a id="sym-736514"></a>

## FRigVMCodeConverter::ToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 182 · prototype

```
UE_API inja::json FRigVMCodeConverter::ToJson(const FName & InName)
```

[Разбор связанной реализации](symbols-0734.md#sym-733670)

Комментарий исходника

```
Converts FName to inja::json.
```

<a id="sym-736515"></a>

## FRigVMCodeConverter::ToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 185 · prototype

```
UE_API inja::json FRigVMCodeConverter::ToJson(const FText & InText)
```

[Разбор связанной реализации](symbols-0734.md#sym-733671)

Комментарий исходника

```
Converts FText to inja::json.
```

<a id="sym-736516"></a>

## FRigVMCodeConverter::FromJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 188 · prototype

```
UE_API FString FRigVMCodeConverter::FromJson(const inja::json & InJson)
```

[Разбор связанной реализации](symbols-0734.md#sym-733672)

Комментарий исходника

```
Converts inja::json to FString.
```

<a id="sym-736517"></a>

## FRigVMCodeConverter::FromJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 191 · prototype

```
UE_API FString FRigVMCodeConverter::FromJson(const std::string & InJson)
```

[Разбор связанной реализации](symbols-0734.md#sym-733673)

Комментарий исходника

```
Converts std::string to FString.
```

<a id="sym-736518"></a>

## FRigVMCodeConverter::GetLazyBlocks

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 203 · prototype

```
UE_API inja::json FRigVMCodeConverter::GetLazyBlocks(int32 InFirstInstruction,int32 InLastInstruction,int32 CallableIndex,int32 BlockIndex)
```

[Разбор связанной реализации](symbols-0734.md#sym-733674)

Комментарий исходника

```
Extracts lazy block information for a range of instructions.

Lazy values are evaluated on-demand rather than eagerly. This method
identifies which blocks contain lazy values and how to access them.
```

<a id="sym-736519"></a>

## FRigVMCodeConverter::ProcessDependency

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 218 · prototype

```
UE_API bool FRigVMCodeConverter::ProcessDependency(const UObject * InObject)
```

[Разбор связанной реализации](symbols-0734.md#sym-733675)

Комментарий исходника

```
Processes a type dependency and extracts include/library requirements.

For native UE types, extracts the header path and module name.
Returns false for non-native types (which cannot be nativized).

@param InObject The UObject (typically UStruct, UClass, or UEnum) to process.
@return True if the dependency is valid for nativization.
```

<a id="sym-736520"></a>

## FRigVMCodeConverter::ProcessInclude

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 221 · prototype

```
UE_API void FRigVMCodeConverter::ProcessInclude(const FString & InInclude)
```

[Разбор связанной реализации](symbols-0734.md#sym-733676)

Комментарий исходника

```
Adds an include path to the includes list.
```

<a id="sym-736521"></a>

## FRigVMCodeConverter::SanitizeName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 228 · prototype

```
UE_API FString FRigVMCodeConverter::SanitizeName(const FString & InString)
```

[Разбор связанной реализации](symbols-0734.md#sym-733677)

Комментарий исходника

```
Converts a string to a valid C++ identifier (replaces invalid chars with '_').
```

<a id="sym-736522"></a>

## FRigVMCodeConverter::SanitizeNativeType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 231 · prototype

```
UE_API FString FRigVMCodeConverter::SanitizeNativeType(const FString & InString) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733678)

Комментарий исходника

```
Sanitizes a native type name, handling 2D array remapping.
```

<a id="sym-736523"></a>

## FRigVMCodeConverter::SanitizePropertyName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 234 · prototype

```
UE_API FString FRigVMCodeConverter::SanitizePropertyName(const FString & InString,int32 InMemoryType)
```

[Разбор связанной реализации](symbols-0734.md#sym-733679)

Комментарий исходника

```
Sanitizes a property name, ensuring uniqueness within a memory type.
```

<a id="sym-736524"></a>

## FRigVMCodeConverter::GetPropertyPathHash

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 241 · prototype

```
UE_API uint32 FRigVMCodeConverter::GetPropertyPathHash(const FRigVMPropertyPath & InPropertyPath)
```

[Разбор связанной реализации](symbols-0734.md#sym-733680)

Комментарий исходника

```
Computes a hash for a property path (used for deduplication).
```

<a id="sym-736525"></a>

## FRigVMCodeConverter::GetNativePathForProperty

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 244 · prototype

```
UE_API void FRigVMCodeConverter::GetNativePathForProperty(const FProperty * InProperty,inja::json & OutJsonObject)
```

[Разбор связанной реализации](symbols-0734.md#sym-733681)

Комментарий исходника

```
Populates JSON object with native path information for a property.
```

<a id="sym-736526"></a>

## FRigVMCodeConverter::GetNativePath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 247 · prototype

```
UE_API inja::json FRigVMCodeConverter::GetNativePath(const UObject * InObject)
```

[Разбор связанной реализации](symbols-0734.md#sym-733682)

Комментарий исходника

```
Gets the native path (UObject path name) as JSON.
```

<a id="sym-736527"></a>

## FRigVMCodeConverter::GetNativeTypeForOperand

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 250 · prototype

```
UE_API FString FRigVMCodeConverter::GetNativeTypeForOperand(const FRigVMOperand & InOperand,int32 InInstructionIndex) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733683)

Комментарий исходника

```
Resolves the C++ type string for an operand.
```

<a id="sym-736528"></a>

## FRigVMCodeConverter::FindObjectFromNativePath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 254 · function

```
const T * FRigVMCodeConverter::FindObjectFromNativePath(const FString & InNativePath) const
```

AST · строки 254–257

```
256 Возвращает Cast<T>(FindObjectFromNativePath(InNativePath))
```

<a id="sym-736529"></a>

## FRigVMCodeConverter::FindObjectFromNativePath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeConverter.h, строка 260 · prototype

```
UE_API const UObject * FRigVMCodeConverter::FindObjectFromNativePath(const FString & InNativePath) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733684)

Комментарий исходника

```
Finds a UObject by its native path (cached lookup).
```

<a id="sym-736530"></a>

## FRigVMCodeEnvironment::FRigVMCodeEnvironment

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeEnvironment.h, строка 69 · prototype

```
UE_API FRigVMCodeEnvironment::FRigVMCodeEnvironment(const FString & InTemplateFolder,FRigVMCodeConverter * InConverter)
```

[Разбор связанной реализации](symbols-0734.md#sym-733686)

Комментарий исходника

```
Constructs the environment and registers all custom template functions.

@param InTemplateFolder Base folder for template includes (passed to inja::Environment).
@param InConverter Back-reference to converter for context-dependent lookups.
```

<a id="sym-736531"></a>

## FRigVMCodeEnvironment::sanitize

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeEnvironment.h, строка 78 · prototype

```
UE_API inja::json FRigVMCodeEnvironment::sanitize(inja::Renderer * InRenderer,inja::Arguments & InArguments)
```

[Разбор связанной реализации](symbols-0734.md#sym-733694)

Комментарий исходника

```
Sanitizes a string to be a valid C++ identifier. Replaces invalid chars with '_'.
```

<a id="sym-736532"></a>

## FRigVMCodeEnvironment::starts_with

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeEnvironment.h, строка 81 · prototype

```
UE_API inja::json FRigVMCodeEnvironment::starts_with(inja::Renderer * InRenderer,inja::Arguments & InArguments)
```

[Разбор связанной реализации](symbols-0734.md#sym-733695)

Комментарий исходника

```
Returns true if Arg0 starts with Arg1.
```

<a id="sym-736533"></a>

## FRigVMCodeEnvironment::ends_with

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeEnvironment.h, строка 84 · prototype

```
UE_API inja::json FRigVMCodeEnvironment::ends_with(inja::Renderer * InRenderer,inja::Arguments & InArguments)
```

[Разбор связанной реализации](symbols-0734.md#sym-733696)

Комментарий исходника

```
Returns true if Arg0 ends with Arg1.
```

<a id="sym-736534"></a>

## FRigVMCodeEnvironment::remove_whitespace

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeEnvironment.h, строка 87 · prototype

```
UE_API inja::json FRigVMCodeEnvironment::remove_whitespace(inja::Renderer * InRenderer,inja::Arguments & InArguments)
```

[Разбор связанной реализации](symbols-0734.md#sym-733697)

Комментарий исходника

```
Removes all whitespace (spaces and tabs) from Arg0.
```

<a id="sym-736535"></a>

## FRigVMCodeEnvironment::format_number

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeEnvironment.h, строка 90 · prototype

```
UE_API inja::json FRigVMCodeEnvironment::format_number(inja::Renderer * InRenderer,inja::Arguments & InArguments)
```

[Разбор связанной реализации](symbols-0734.md#sym-733698)

Комментарий исходника

```
Printf-style formatting: format_number("%04d", 42) -> "0042".
```

<a id="sym-736536"></a>

## FRigVMCodeEnvironment::tabs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeEnvironment.h, строка 97 · prototype

```
UE_API inja::json FRigVMCodeEnvironment::tabs(inja::Renderer * InRenderer,inja::Arguments & InArguments)
```

[Разбор связанной реализации](symbols-0734.md#sym-733700)

Комментарий исходника

```
Returns the current indentation as a string of tab characters.
```

<a id="sym-736537"></a>

## FRigVMCodeEnvironment::inc_tabs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeEnvironment.h, строка 100 · prototype

```
UE_API void FRigVMCodeEnvironment::inc_tabs(inja::Renderer * InRenderer,inja::Arguments & InArguments)
```

[Разбор связанной реализации](symbols-0734.md#sym-733701)

Комментарий исходника

```
Increments the indentation level.
```

<a id="sym-736538"></a>

## FRigVMCodeEnvironment::dec_tabs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeEnvironment.h, строка 103 · prototype

```
UE_API void FRigVMCodeEnvironment::dec_tabs(inja::Renderer * InRenderer,inja::Arguments & InArguments)
```

[Разбор связанной реализации](symbols-0734.md#sym-733702)

Комментарий исходника

```
Decrements the indentation level.
```

<a id="sym-736539"></a>

## FRigVMCodeEnvironment::has_key

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeEnvironment.h, строка 110 · prototype

```
UE_API inja::json FRigVMCodeEnvironment::has_key(inja::Renderer * InRenderer,inja::Arguments & InArguments)
```

[Разбор связанной реализации](symbols-0734.md#sym-733703)

Комментарий исходника

```
Returns true if Arg0 (object) contains Arg1 (key) with a truthy value.
```

<a id="sym-736540"></a>

## FRigVMCodeEnvironment::count_key

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeEnvironment.h, строка 113 · prototype

```
UE_API inja::json FRigVMCodeEnvironment::count_key(inja::Renderer * InRenderer,inja::Arguments & InArguments)
```

[Разбор связанной реализации](symbols-0734.md#sym-733704)

Комментарий исходника

```
Counts elements in Arg0 (array) that contain Arg1 (key) with a truthy value.
```

<a id="sym-736541"></a>

## FRigVMCodeEnvironment::cpp_get_default_for_native_type

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeEnvironment.h, строка 130 · prototype

```
UE_API inja::json FRigVMCodeEnvironment::cpp_get_default_for_native_type(inja::Renderer * InRenderer,inja::Arguments & InArguments)
```

[Разбор связанной реализации](symbols-0734.md#sym-733705)

Комментарий исходника

```
Returns the default value expression for a C++ native type.

Examples:
  - "bool" -> "true"
  - "float" -> "0.f"
  - "FVector" -> "FVector::ZeroVector"
  - "FTransform" -> "FTransform::Identity"
  - Enum types -> "(EnumType)0"
  - Pointers -> "nullptr"
```

<a id="sym-736542"></a>

## FRigVMCodeEnvironment::cpp_get_initialize_code_for_property

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeEnvironment.h, строка 145 · prototype

```
UE_API inja::json FRigVMCodeEnvironment::cpp_get_initialize_code_for_property(inja::Renderer * InRenderer,inja::Arguments & InArguments)
```

[Разбор связанной реализации](symbols-0734.md#sym-733706)

Комментарий исходника

```
Generates C++ initialization code for a property.

Handles complex types like structs, arrays, enums with proper initialization syntax.
Returns an array of code lines that can be iterated in templates.

@param Arg0 Memory type string ("Literal" or "Work")
@param Arg1 Sanitized property name
@param Arg2 Original property name
@param Arg3 Native C++ type
@param Arg4 Native path for type lookup
@param Arg5 Default value string
```

<a id="sym-736543"></a>

## FRigVMCodeEnvironment::cpp_get_block_to_run_operand

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeEnvironment.h, строка 155 · prototype

```
UE_API inja::json FRigVMCodeEnvironment::cpp_get_block_to_run_operand(inja::Renderer * InRenderer,inja::Arguments & InArguments)
```

[Разбор связанной реализации](symbols-0734.md#sym-733713)

Комментарий исходника

```
Resolves the BlockToRun operand for Execute instructions with control flow.

Used to generate the operand access expression for instructions that branch
to different blocks based on runtime values.

@param Arg0 Instruction JSON object (must have Index and Operands keys)
```

<a id="sym-736544"></a>

## FRigVMCodeEnvironment::cpp_is_default_value

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeEnvironment.h, строка 168 · prototype

```
UE_API inja::json FRigVMCodeEnvironment::cpp_is_default_value(inja::Renderer * InRenderer,inja::Arguments & InArguments)
```

[Разбор связанной реализации](symbols-0734.md#sym-733714)

Комментарий исходника

```
Checks if a property's default value matches the header inline default.

Used to skip redundant constructor initialization when the value equals
what the header already initializes to. This reduces code size and improves
constructor performance.

@param Arg0 Native C++ type (e.g., "FVector", "FTransform", "bool")
@param Arg1 Default value string to check
@return true if the value matches the header default and can be skipped
```

<a id="sym-736545"></a>

## FRigVMCodeEnvironment::ToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeEnvironment.h, строка 175 · prototype

```
UE_API inja::json FRigVMCodeEnvironment::ToJson(const FString & InString)
```

[Разбор связанной реализации](symbols-0734.md#sym-733715)

Комментарий исходника

```
Converts FString to inja::json.
```

<a id="sym-736546"></a>

## FRigVMCodeEnvironment::ToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeEnvironment.h, строка 178 · prototype

```
UE_API inja::json FRigVMCodeEnvironment::ToJson(const FName & InName)
```

[Разбор связанной реализации](symbols-0734.md#sym-733716)

Комментарий исходника

```
Converts FName to inja::json.
```

<a id="sym-736547"></a>

## FRigVMCodeEnvironment::ToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeEnvironment.h, строка 181 · prototype

```
UE_API inja::json FRigVMCodeEnvironment::ToJson(const FText & InText)
```

[Разбор связанной реализации](symbols-0734.md#sym-733717)

Комментарий исходника

```
Converts FText to inja::json.
```

<a id="sym-736548"></a>

## FRigVMCodeEnvironment::FromJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeEnvironment.h, строка 184 · prototype

```
UE_API FString FRigVMCodeEnvironment::FromJson(const inja::json & InJson)
```

[Разбор связанной реализации](symbols-0734.md#sym-733718)

Комментарий исходника

```
Converts inja::json to FString.
```

<a id="sym-736549"></a>

## FRigVMCodeEnvironment::FromJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeEnvironment.h, строка 187 · prototype

```
UE_API FString FRigVMCodeEnvironment::FromJson(const std::string & InJson)
```

[Разбор связанной реализации](symbols-0734.md#sym-733719)

Комментарий исходника

```
Converts std::string to FString.
```

<a id="sym-736550"></a>

## FRigVMCodeGenerator::FRigVMCodeGenerator

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeGenerator.h, строка 62 · prototype

```
UE_API FRigVMCodeGenerator::FRigVMCodeGenerator(ERigVMCodeLanguage::Type InLanguage)
```

[Разбор связанной реализации](symbols-0734.md#sym-733722)

Комментарий исходника

```
Constructs a generator and discovers all templates for the specified language.

Templates are loaded from: Content/CodeGeneration/{LanguageName}/{FileName}.template
For C++, this is: Content/CodeGeneration/CPlusPlus/{FileName}.template

@param InLanguage The target language for code generation.
```

<a id="sym-736551"></a>

## FRigVMCodeGenerator::NumTemplates

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeGenerator.h, строка 65 · prototype

```
UE_API int32 FRigVMCodeGenerator::NumTemplates() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733723)

Комментарий исходника

```
Returns the number of discovered templates.
```

<a id="sym-736552"></a>

## FRigVMCodeGenerator::GetTemplate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeGenerator.h, строка 73 · prototype

```
UE_API const TSharedPtr<FRigVMCodeTemplate> & FRigVMCodeGenerator::GetTemplate(const FString & InName) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733724)

Комментарий исходника

```
Retrieves a template by name.

@param InName Template name (e.g., "AssetNameVM.h.template").
@return The template, or an invalid shared pointer if not found.
```

<a id="sym-736553"></a>

## FRigVMCodeGenerator::Generate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeGenerator.h, строка 82 · prototype

```
UE_API TSharedPtr<FRigVMCodeOutput> FRigVMCodeGenerator::Generate(const TSharedPtr<FRigVMCodeConverter> & InConverter,const FString & InTemplateName) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733725)

Комментарий исходника

```
Generates output from a single template.

@param InConverter The converter containing parsed bytecode as JSON.
@param InTemplateName Name of the template to render.
@return The rendered output, or nullptr if the template was not found.
```

<a id="sym-736554"></a>

## FRigVMCodeGenerator::Generate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeGenerator.h, строка 91 · prototype

```
UE_API TSharedPtr<FRigVMCodeOutput> FRigVMCodeGenerator::Generate(const TSharedPtr<FRigVMCodeConverter> & InConverter,const TSharedPtr<FRigVMCodeTemplate> & InCodeTemplate)
```

[Разбор связанной реализации](symbols-0734.md#sym-733726)

Комментарий исходника

```
Generates output from a template (static version).

@param InConverter The converter containing parsed bytecode as JSON.
@param InCodeTemplate The template to render.
@return The rendered output.
```

<a id="sym-736555"></a>

## FRigVMCodeGenerator::GenerateAll

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeGenerator.h, строка 99 · prototype

```
UE_API TArray<TSharedPtr<FRigVMCodeOutput>> FRigVMCodeGenerator::GenerateAll(const TSharedPtr<FRigVMCodeConverter> & InConverter) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733727)

Комментарий исходника

```
Generates output from all discovered templates.

@param InConverter The converter containing parsed bytecode as JSON.
@return Array of rendered outputs, one per template.
```

<a id="sym-736556"></a>

## FRigVMCodeTemplate::Load

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeTemplate.h, строка 24 · prototype

```
UE_API void FRigVMCodeTemplate::Load()
```

[Разбор связанной реализации](symbols-0734.md#sym-733728)

Комментарий исходника

```
Loads the template content from disk. Called automatically by LoadIfRequired().
```

<a id="sym-736557"></a>

## FRigVMCodeTemplate::LoadIfRequired

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeTemplate.h, строка 27 · prototype

```
UE_API void FRigVMCodeTemplate::LoadIfRequired()
```

[Разбор связанной реализации](symbols-0734.md#sym-733729)

Комментарий исходника

```
Loads the template content if not already loaded. Thread-safe lazy initialization.
```

<a id="sym-736558"></a>

## FRigVMCodeTemplate::GetContent

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeTemplate.h, строка 30 · prototype

```
UE_API const FString & FRigVMCodeTemplate::GetContent() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733730)

Комментарий исходника

```
Returns the template content. Triggers lazy load if needed.
```

<a id="sym-736559"></a>

## FRigVMCodeOutput::Save

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCodeTemplate.h, строка 63 · prototype

```
UE_API bool FRigVMCodeOutput::Save() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733731)

Комментарий исходника

```
Writes the rendered content to disk.

Output path is: OutputFolder / Name
Sets bSaved to true on success, false on failure.

@return True if the file was written successfully.
```

<a id="sym-736560"></a>

## FRigVMCompileSettings::FRigVMCompileSettings

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 36 · prototype

```
UE_API FRigVMCompileSettings::FRigVMCompileSettings()
```

[Разбор связанной реализации](symbols-0734.md#sym-733734)

<a id="sym-736561"></a>

## FRigVMCompileSettings::FRigVMCompileSettings

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 38 · prototype

```
UE_API FRigVMCompileSettings::FRigVMCompileSettings(UScriptStruct * InExecuteContextScriptStruct)
```

[Разбор связанной реализации](symbols-0734.md#sym-733735)

<a id="sym-736562"></a>

## FRigVMCompileSettings::GetExecuteContextStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 40 · function

```
UScriptStruct * FRigVMCompileSettings::GetExecuteContextStruct() const
```

AST · строки 40–40

```
40 Возвращает ASTSettings.ExecuteContextStruct
```

<a id="sym-736563"></a>

## FRigVMCompileSettings::SetExecuteContextStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 41 · function

```
void FRigVMCompileSettings::SetExecuteContextStruct(UScriptStruct * InExecuteContextScriptStruct)
```

Выполняет присваивание ASTSettings.ExecuteContextStruct из InExecuteContextScriptStruct. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–41

```
41 Записывает в ASTSettings.ExecuteContextStruct значение InExecuteContextScriptStruct
```

<a id="sym-736564"></a>

## FRigVMCompileSettings::Fast

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 73 · function

```
FRigVMCompileSettings FRigVMCompileSettings::Fast(UScriptStruct * InExecuteContextStruct=nullptr)
```

AST · строки 73–80

```
75 Объявляет — FRigVMCompileSettings Settings(InExecuteContextStruct);
76 Записывает в Settings.EnablePinWatches значение true
77 Записывает в Settings.IsPreprocessorPhase значение false
78 Записывает в Settings.ASTSettings значение FRigVMParserASTSettings::Fast(InExecuteContextStruct)
79 Возвращает Settings
```

<a id="sym-736565"></a>

## FRigVMCompileSettings::Optimized

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 82 · function

```
FRigVMCompileSettings FRigVMCompileSettings::Optimized(UScriptStruct * InExecuteContextStruct=nullptr)
```

AST · строки 82–89

```
84 Объявляет — FRigVMCompileSettings Settings(InExecuteContextStruct);
85 Записывает в Settings.EnablePinWatches значение false
86 Записывает в Settings.IsPreprocessorPhase значение false
87 Записывает в Settings.ASTSettings значение FRigVMParserASTSettings::Optimized(InExecuteContextStruct)
88 Возвращает Settings
```

<a id="sym-736566"></a>

## FRigVMCompileSettings::ReportInfo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 91 · prototype

```
UE_API void FRigVMCompileSettings::ReportInfo(const FString & InMessage) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733736)

<a id="sym-736567"></a>

## FRigVMCompileSettings::ReportWarning

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 92 · prototype

```
UE_API void FRigVMCompileSettings::ReportWarning(const FString & InMessage) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733737)

<a id="sym-736568"></a>

## FRigVMCompileSettings::ReportError

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 93 · prototype

```
UE_API void FRigVMCompileSettings::ReportError(const FString & InMessage) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733738)

<a id="sym-736569"></a>

## FRigVMCompileSettings::ReportInfof

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 96 · function

```
void FRigVMCompileSettings::ReportInfof(UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Fmt,Types...Args) const
```

AST · строки 96–99

```
98 Вызывает ReportInfo(FString::Printf(Fmt, Args...))
```

<a id="sym-736570"></a>

## FRigVMCompileSettings::ReportWarningf

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 102 · function

```
void FRigVMCompileSettings::ReportWarningf(UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Fmt,Types...Args) const
```

AST · строки 102–105

```
104 Вызывает ReportWarning(FString::Printf(Fmt, Args...))
```

<a id="sym-736571"></a>

## FRigVMCompileSettings::ReportErrorf

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 108 · function

```
void FRigVMCompileSettings::ReportErrorf(UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Fmt,Types...Args) const
```

AST · строки 108–111

```
110 Вызывает ReportError(FString::Printf(Fmt, Args...))
```

<a id="sym-736572"></a>

## FRigVMCompileSettings::Report

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 113 · function

```
void FRigVMCompileSettings::Report(EMessageSeverity::Type InSeverity,UObject * InSubject,const FString & InMessage) const
```

Передаёт управление ASTSettings.Report с аргументами InSeverity, InSubject, InMessage. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает ASTSettings.Report(InSeverity, InSubject, InMessage)
```

<a id="sym-736573"></a>

## FRigVMCompileSettings::Reportf

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 119 · function

```
void FRigVMCompileSettings::Reportf(EMessageSeverity::Type InSeverity,UObject * InSubject,UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Fmt,Types...Args) const
```

AST · строки 119–125

```
124 Вызывает Report(InSeverity, InSubject, FString::Printf(Fmt, Args...))
```

<a id="sym-736574"></a>

## FRigVMCompileSettingsDuringLoadGuard::FRigVMCompileSettingsDuringLoadGuard

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 132 · function

```
FRigVMCompileSettingsDuringLoadGuard::FRigVMCompileSettingsDuringLoadGuard(FRigVMCompileSettings & InSettings)
```

AST · строки 132–134

```
133 Инициализирует — : ASTErrorsAsNotifications(InSettings.ASTErrorsAsNotifications, true)
134 Пустое тело функции.
```

<a id="sym-736575"></a>

## FRigVMCompilerWorkData::GetTypeHash

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 184 · function

```
uint32 FRigVMCompilerWorkData::GetTypeHash(const FFunctionRegisterData & Data)
```

AST · строки 184–188

```
186 Объявляет — uint32 Result = HashCombine(GetTypeHash(Data.ObjectId), GetTypeHash(Data.MemoryType));
187 Возвращает HashCombine(Result, GetTypeHash(Data.RegisterIndex))
```

<a id="sym-736576"></a>

## FRigVMCompilerWorkData::FFunctionRegisterData::operator ==

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 190 · function

```
bool FRigVMCompilerWorkData::FFunctionRegisterData::operator ==(const FFunctionRegisterData & Other) const
```

AST · строки 190–193

```
192 Возвращает ObjectId == Other.ObjectId && MemoryType == Other.MemoryType && RegisterIndex == Other.RegisterIndex
```

<a id="sym-736577"></a>

## FRigVMCompilerWorkData::AddProperty

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 208 · prototype

```
UE_API FRigVMOperand FRigVMCompilerWorkData::AddProperty(ERigVMMemoryType InMemoryType,const FName & InName,const FString & InCPPType,UObject * InCPPTypeObject,const FString & InDefaultValue=FString ())
```

[Разбор связанной реализации](symbols-0734.md#sym-733739)

<a id="sym-736578"></a>

## FRigVMCompilerWorkData::FindProperty

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 209 · prototype

```
UE_API FRigVMOperand FRigVMCompilerWorkData::FindProperty(ERigVMMemoryType InMemoryType,const FName & InName) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733740)

<a id="sym-736579"></a>

## FRigVMCompilerWorkData::FindOrAddProperty

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 210 · prototype

```
UE_API FRigVMOperand FRigVMCompilerWorkData::FindOrAddProperty(const ERigVMMemoryType InMemoryType,const FRigVMFunctionCompilationPropertyDescription & InProperty,const FString & InNewName,const bool bMakeUniqueProperty)
```

[Разбор связанной реализации](symbols-0734.md#sym-733741)

<a id="sym-736580"></a>

## FRigVMCompilerWorkData::FindOrAddProperty

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 211 · prototype

```
UE_API FRigVMOperand FRigVMCompilerWorkData::FindOrAddProperty(ERigVMMemoryType InMemoryType,const FName & InName,const FString & InCPPType,UObject * InCPPTypeObject,const FString & InDefaultValue,const bool bMakeUniqueProperty)
```

[Разбор связанной реализации](symbols-0734.md#sym-733742)

<a id="sym-736581"></a>

## FRigVMCompilerWorkData::GetProperty

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 212 · prototype

```
UE_API FRigVMPropertyDescription FRigVMCompilerWorkData::GetProperty(const FRigVMOperand & InOperand)
```

[Разбор связанной реализации](symbols-0734.md#sym-733743)

<a id="sym-736582"></a>

## FRigVMCompilerWorkData::FindOrAddPropertyPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 213 · prototype

```
UE_API int32 FRigVMCompilerWorkData::FindOrAddPropertyPath(const FRigVMOperand & InOperand,const FString & InHeadCPPType,const FString & InSegmentPath)
```

[Разбор связанной реализации](symbols-0734.md#sym-733744)

<a id="sym-736583"></a>

## FRigVMCompilerWorkData::GetPropertyForOperand

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 214 · prototype

```
UE_API const FProperty * FRigVMCompilerWorkData::GetPropertyForOperand(const FRigVMOperand & InOperand) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733745)

<a id="sym-736584"></a>

## FRigVMCompilerWorkData::GetTypeIndexForOperand

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 215 · prototype

```
UE_API TRigVMTypeIndex FRigVMCompilerWorkData::GetTypeIndexForOperand(const FRigVMOperand & InOperand) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733747)

<a id="sym-736585"></a>

## FRigVMCompilerWorkData::GetUniquePropertyName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 216 · prototype

```
UE_API FName FRigVMCompilerWorkData::GetUniquePropertyName(ERigVMMemoryType InMemoryType,const FName & InDesiredName) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733748)

<a id="sym-736586"></a>

## FRigVMCompilerWorkData::AddPropertiesForFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 217 · prototype

```
UE_API bool FRigVMCompilerWorkData::AddPropertiesForFunction(bool InIsCallable,const uint32 & InHash,const FRigVMGraphFunctionHeader & InHeader,const FRigVMFunctionCompilationData * InCompilationData,int32 InFirstInstruction,int32 InLastInstruction,const TArray<FRigVMOperand> & InInterfaceOperands,const TMap<FRigVMOperand,FRigVMOperand> & InForwardedHandleToInterfaceOperand,const URigVMFunctionReferenceNode * InFunctionReferenceNode=nullptr)
```

[Разбор связанной реализации](symbols-0734.md#sym-733749)

<a id="sym-736587"></a>

## FRigVMCompilerWorkData::SetupPropertyPathsForFoldedCopies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 226 · prototype

```
UE_API void FRigVMCompilerWorkData::SetupPropertyPathsForFoldedCopies(const FRigVMNodeExprAST * InExpr)
```

[Разбор связанной реализации](symbols-0734.md#sym-733753)

<a id="sym-736588"></a>

## FRigVMCompilerWorkData::RemapInstructionAt

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 228 · prototype

```
UE_API bool FRigVMCompilerWorkData::RemapInstructionAt(const FRigVMInstruction & InOldInstruction,const FString & InFunctionIdentifier,const FRigVMFunctionCompilationData * InCompilationData,FRigVMByteCode & InNewByteCode,const FRigVMInstructionArray & InNewInstructions,const URigVMFunctionReferenceNode * InFunctionReferenceNode,const TFunction<int32 (const int32 &)> & InRemapInstructionIndex,const TFunction<FRigVMOperand (const FRigVMOperand &)> & InRemapOperand,const TFunction<int32 (const int32 &)> & InRemapBranchIndex,const TFunction<int32 (const int32 &)> & InRemapCallableIndex)
```

[Разбор связанной реализации](symbols-0734.md#sym-733754)

<a id="sym-736589"></a>

## FRigVMCompilerWorkData::FLazyBlockInfo::FLazyBlockInfo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 255 · function

```
FRigVMCompilerWorkData::FLazyBlockInfo::FLazyBlockInfo()
```

AST · строки 255–259

```
256 Инициализирует — : StartInstruction(INDEX_NONE) , EndInstruction(INDEX_NONE) , bProcessed(false)
259 Пустое тело функции.
```

<a id="sym-736590"></a>

## FRigVMCompilerWorkData::ReportInfo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 292 · prototype

```
UE_API void FRigVMCompilerWorkData::ReportInfo(const FString & InMessage) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733755)

<a id="sym-736591"></a>

## FRigVMCompilerWorkData::ReportWarning

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 293 · prototype

```
UE_API void FRigVMCompilerWorkData::ReportWarning(const FString & InMessage) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733756)

<a id="sym-736592"></a>

## FRigVMCompilerWorkData::ReportError

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 294 · prototype

```
UE_API void FRigVMCompilerWorkData::ReportError(const FString & InMessage) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733757)

<a id="sym-736593"></a>

## FRigVMCompilerWorkData::ReportInfof

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 297 · function

```
void FRigVMCompilerWorkData::ReportInfof(UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Fmt,Types...Args) const
```

AST · строки 297–300

```
299 Вызывает ReportInfo(FString::Printf(Fmt, Args...))
```

<a id="sym-736594"></a>

## FRigVMCompilerWorkData::ReportWarningf

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 303 · function

```
void FRigVMCompilerWorkData::ReportWarningf(UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Fmt,Types...Args) const
```

AST · строки 303–306

```
305 Вызывает ReportWarning(FString::Printf(Fmt, Args...))
```

<a id="sym-736595"></a>

## FRigVMCompilerWorkData::ReportErrorf

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 309 · function

```
void FRigVMCompilerWorkData::ReportErrorf(UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Fmt,Types...Args) const
```

AST · строки 309–312

```
311 Вызывает ReportError(FString::Printf(Fmt, Args...))
```

<a id="sym-736596"></a>

## FRigVMCompilerWorkData::OverrideReportDelegate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 315 · prototype

```
UE_API void FRigVMCompilerWorkData::OverrideReportDelegate(bool & bEncounteredASTError,bool & bSurpressedASTError)
```

[Разбор связанной реализации](symbols-0734.md#sym-733758)

<a id="sym-736597"></a>

## FRigVMCompilerWorkData::RemoveOverrideReportDelegate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 316 · prototype

```
UE_API void FRigVMCompilerWorkData::RemoveOverrideReportDelegate()
```

[Разбор связанной реализации](symbols-0734.md#sym-733760)

<a id="sym-736598"></a>

## FRigVMCompilerWorkData::Clear

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 318 · function

```
void FRigVMCompilerWorkData::Clear()
```

AST · строки 318–350

```
320 Если (VM)
322   Если (Context)
324     Вызывает VM->ClearMemory(*Context)
325     Вызывает VM->Reset(*Context)
327   Иначе
329     Вызывает VM->Reset_Internal()
332 Вызывает Graphs.Reset()
333 Если (PinPathToOperand)
335   Вызывает PinPathToOperand->Reset()
337 Вызывает ExprToOperand.Reset()
338 Вызывает ExprComplete.Reset()
339 Вызывает ExprToSkip.Reset()
340 Вызывает ProcessedLinks.Reset()
341 Вызывает CachedProxiesWithSharedOperand.Reset()
342 Вызывает ProxyTargets.Reset()
343 Вызывает BranchInfos.Reset()
344 Вызывает FunctionRegisterToOperand.Reset()
345 Вызывает WatchedPins.Reset()
346 Вызывает PropertyDescriptions.Reset()
347 Вызывает PropertyPathDescriptions.Reset()
348 Вызывает DeferredCopyOps.Reset()
349 Вызывает PendingLoopJumps.Reset()
```

<a id="sym-736599"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 353 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(const FRigVMFunctionCompilationData *,FRigVMCompiler_GetFunctionCompilationData,const FRigVMGraphFunctionHeader & Header)
```

Явное объявление · строки 353–353

```
Объявляет одноадресный делегат. Аргументы объявления — (const FRigVMFunctionCompilationData *,FRigVMCompiler_GetFunctionCompilationData,const FRigVMGraphFunctionHeader & Header). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-736600"></a>

## URigVMCompiler::URigVMCompiler

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 362 · prototype

```
UE_API URigVMCompiler::URigVMCompiler()
```

[Разбор связанной реализации](symbols-0734.md#sym-733761)

<a id="sym-736601"></a>

## URigVMCompiler::Compile

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 368 · function

```
bool URigVMCompiler::Compile(TArray<URigVMGraph * > InGraphs,URigVMController * InController,URigVM * OutVM)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 368–368

```
368 Возвращает false
```

<a id="sym-736602"></a>

## URigVMCompiler::CompileVM

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 371 · function

```
bool URigVMCompiler::CompileVM(TArray<URigVMGraph * > InGraphs,URigVMController * InController,URigVM * OutVM,FRigVMExtendedExecuteContext & Context)
```

AST · строки 371–374

```
373 Возвращает Compile(Settings_DEPRECATED, InGraphs, InController, OutVM, Context, TArray<FRigVMExternalVariable>(), nullptr)
```

<a id="sym-736603"></a>

## URigVMCompiler::Compile

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 376 · prototype

```
UE_API bool URigVMCompiler::Compile(const FRigVMCompileSettings & InSettings,TArray<URigVMGraph * > InGraphs,URigVMController * InController,URigVM * OutVM,FRigVMExtendedExecuteContext & OutVMContext,const TArray<FRigVMExternalVariable> & InExternalVariables,TMap<FString,FRigVMOperand> * OutOperands,TSharedPtr<FRigVMParserAST> InAST=TSharedPtr<FRigVMParserAST> (),FRigVMFunctionCompilationData * OutFunctionCompilationData=nullptr)
```

[Разбор связанной реализации](symbols-0734.md#sym-733762)

<a id="sym-736604"></a>

## URigVMCompiler::CompileFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 378 · prototype

```
UE_API bool URigVMCompiler::CompileFunction(const FRigVMCompileSettings & InSettings,const URigVMLibraryNode * InLibraryNode,URigVMController * InController,const TArray<FRigVMExternalVariable> & InExternalVariables,FRigVMFunctionCompilationData * OutFunctionCompilationData,FRigVMExtendedExecuteContext & OutVMContext)
```

[Разбор связанной реализации](symbols-0734.md#sym-733771)

<a id="sym-736605"></a>

## URigVMCompiler::CompileCallable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 380 · prototype

```
UE_API bool URigVMCompiler::CompileCallable(FRigVMCompilerWorkData & WorkData,URigVM * OutVM,FRigVMExtendedExecuteContext & OutVMContext,const FRigVMCallableInfo * InCallable,const FRigVMGraphFunctionHeader & InHeader,const FRigVMFunctionCompilationData * InFunctionCompilationData,const URigVMFunctionReferenceNode * InFunctionReferenceNode=nullptr)
```

[Разбор связанной реализации](symbols-0734.md#sym-733772)

<a id="sym-736606"></a>

## URigVMCompiler::GetScriptStructForCPPType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 392 · prototype

```
UE_API UScriptStruct * URigVMCompiler::GetScriptStructForCPPType(const FString & InCPPType)
```

[Разбор связанной реализации](symbols-0734.md#sym-733812)

<a id="sym-736607"></a>

## URigVMCompiler::GetPinHash

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 393 · prototype

```
UE_API FString URigVMCompiler::GetPinHash(const URigVMPin * InPin,const FRigVMVarExprAST * InVarExpr,const URigVMLibraryNode * FunctionCompiling=nullptr,const FRigVMASTProxy & InPinProxy=FRigVMASTProxy ())
```

[Разбор связанной реализации](symbols-0734.md#sym-733809)

<a id="sym-736608"></a>

## URigVMCompiler::GetSourceVarExpr

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 398 · prototype

```
UE_API const FRigVMVarExprAST * URigVMCompiler::GetSourceVarExpr(const FRigVMExprAST * InExpr)
```

[Разбор связанной реализации](symbols-0734.md#sym-733810)

Комментарий исходника

```
follows assignment expressions to find the source ref counted containers
since ref counted containers are not copied for assignments.
this is currently only used for arrays.
```

<a id="sym-736609"></a>

## URigVMCompiler::MarkDebugWatch

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 400 · prototype

```
UE_API void URigVMCompiler::MarkDebugWatch(FRigVMExtendedExecuteContext & Context,bool bRequired,URigVMPin * InPin,URigVM * OutVM,TMap<FString,FRigVMOperand> * OutOperands,TSharedPtr<FRigVMParserAST> InRuntimeAST)
```

[Разбор связанной реализации](symbols-0734.md#sym-733811)

<a id="sym-736610"></a>

## URigVMCompiler::GetLinkedPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 407 · prototype

```
UE_API TArray<URigVMPin * > URigVMCompiler::GetLinkedPins(URigVMPin * InPin,bool bInputs=true,bool bOutputs=true,bool bRecursive=true)
```

[Разбор связанной реализации](symbols-0734.md#sym-733813)

<a id="sym-736611"></a>

## URigVMCompiler::GetElementSizeFromCPPType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 408 · prototype

```
UE_API int32 URigVMCompiler::GetElementSizeFromCPPType(const FString & InCPPType,UScriptStruct * InScriptStruct)
```

[Разбор связанной реализации](symbols-0734.md#sym-733814)

<a id="sym-736612"></a>

## URigVMCompiler::GetPinHashImpl

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 410 · prototype

```
UE_API FString URigVMCompiler::GetPinHashImpl(const URigVMPin * InPin,const FRigVMVarExprAST * InVarExpr,const URigVMLibraryNode * FunctionCompiling=nullptr,const FRigVMASTProxy & InPinProxy=FRigVMASTProxy ())
```

[Разбор связанной реализации](symbols-0734.md#sym-733808)

<a id="sym-736613"></a>

## URigVMCompiler::TraverseExpression

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 412 · prototype

```
UE_API bool URigVMCompiler::TraverseExpression(const FRigVMExprAST * InExpr,FRigVMCompilerWorkData & WorkData)
```

[Разбор связанной реализации](symbols-0734.md#sym-733778)

<a id="sym-736614"></a>

## URigVMCompiler::TraverseChildren

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 413 · prototype

```
UE_API bool URigVMCompiler::TraverseChildren(const FRigVMExprAST * InExpr,FRigVMCompilerWorkData & WorkData)
```

[Разбор связанной реализации](symbols-0734.md#sym-733781)

<a id="sym-736615"></a>

## URigVMCompiler::TraverseBlock

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 414 · prototype

```
UE_API bool URigVMCompiler::TraverseBlock(const FRigVMBlockExprAST * InExpr,FRigVMCompilerWorkData & WorkData)
```

[Разбор связанной реализации](symbols-0734.md#sym-733782)

<a id="sym-736616"></a>

## URigVMCompiler::TraverseEntry

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 415 · prototype

```
UE_API bool URigVMCompiler::TraverseEntry(const FRigVMEntryExprAST * InExpr,FRigVMCompilerWorkData & WorkData)
```

[Разбор связанной реализации](symbols-0734.md#sym-733783)

<a id="sym-736617"></a>

## URigVMCompiler::TraverseCallExtern

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 416 · prototype

```
UE_API bool URigVMCompiler::TraverseCallExtern(const FRigVMCallExternExprAST * InExpr,FRigVMCompilerWorkData & WorkData)
```

[Разбор связанной реализации](symbols-0734.md#sym-733785)

<a id="sym-736618"></a>

## URigVMCompiler::TraverseInlineFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 417 · prototype

```
UE_API bool URigVMCompiler::TraverseInlineFunction(const FRigVMInlineFunctionExprAST * InExpr,FRigVMCompilerWorkData & WorkData)
```

[Разбор связанной реализации](symbols-0734.md#sym-733790)

<a id="sym-736619"></a>

## URigVMCompiler::TraverseCallableFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 418 · prototype

```
UE_API bool URigVMCompiler::TraverseCallableFunction(const FRigVMInlineFunctionExprAST * InExpr,const uint32 InCallableHash,FRigVMCompilerWorkData & WorkData)
```

[Разбор связанной реализации](symbols-0734.md#sym-733796)

<a id="sym-736620"></a>

## URigVMCompiler::TraverseNoOp

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 419 · prototype

```
UE_API bool URigVMCompiler::TraverseNoOp(const FRigVMNoOpExprAST * InExpr,FRigVMCompilerWorkData & WorkData)
```

[Разбор связанной реализации](symbols-0734.md#sym-733797)

<a id="sym-736621"></a>

## URigVMCompiler::TraverseVar

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 420 · prototype

```
UE_API bool URigVMCompiler::TraverseVar(const FRigVMVarExprAST * InExpr,FRigVMCompilerWorkData & WorkData)
```

[Разбор связанной реализации](symbols-0734.md#sym-733798)

<a id="sym-736622"></a>

## URigVMCompiler::TraverseLiteral

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 421 · prototype

```
UE_API bool URigVMCompiler::TraverseLiteral(const FRigVMVarExprAST * InExpr,FRigVMCompilerWorkData & WorkData)
```

[Разбор связанной реализации](symbols-0734.md#sym-733799)

<a id="sym-736623"></a>

## URigVMCompiler::TraverseAssign

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 422 · prototype

```
UE_API bool URigVMCompiler::TraverseAssign(const FRigVMAssignExprAST * InExpr,FRigVMCompilerWorkData & WorkData)
```

[Разбор связанной реализации](symbols-0734.md#sym-733800)

<a id="sym-736624"></a>

## URigVMCompiler::TraverseCopy

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 423 · prototype

```
UE_API bool URigVMCompiler::TraverseCopy(const FRigVMCopyExprAST * InExpr,FRigVMCompilerWorkData & WorkData)
```

[Разбор связанной реализации](symbols-0734.md#sym-733802)

<a id="sym-736625"></a>

## URigVMCompiler::TraverseCachedValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 424 · prototype

```
UE_API bool URigVMCompiler::TraverseCachedValue(const FRigVMCachedValueExprAST * InExpr,FRigVMCompilerWorkData & WorkData)
```

[Разбор связанной реализации](symbols-0734.md#sym-733803)

<a id="sym-736626"></a>

## URigVMCompiler::TraverseExit

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 425 · prototype

```
UE_API bool URigVMCompiler::TraverseExit(const FRigVMExitExprAST * InExpr,FRigVMCompilerWorkData & WorkData)
```

[Разбор связанной реализации](symbols-0734.md#sym-733804)

<a id="sym-736627"></a>

## URigVMCompiler::TraverseInvokeEntry

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 426 · prototype

```
UE_API bool URigVMCompiler::TraverseInvokeEntry(const FRigVMInvokeEntryExprAST * InExpr,FRigVMCompilerWorkData & WorkData)
```

[Разбор связанной реализации](symbols-0734.md#sym-733805)

<a id="sym-736628"></a>

## URigVMCompiler::AddCopyOperator

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 428 · prototype

```
UE_API void URigVMCompiler::AddCopyOperator(const FRigVMCopyOp & InOp,const FRigVMAssignExprAST * InAssignExpr,const FRigVMVarExprAST * InSourceExpr,const FRigVMVarExprAST * InTargetExpr,FRigVMCompilerWorkData & WorkData,bool bDelayCopyOperations=true)
```

[Разбор связанной реализации](symbols-0734.md#sym-733806)

<a id="sym-736629"></a>

## URigVMCompiler::AddCopyOperator

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 436 · prototype

```
UE_API void URigVMCompiler::AddCopyOperator(const FRigVMCompilerWorkData::FCopyOpInfo & CopyOpInfo,FRigVMCompilerWorkData & WorkData,bool bDelayCopyOperations=true)
```

[Разбор связанной реализации](symbols-0734.md#sym-733807)

<a id="sym-736630"></a>

## URigVMCompiler::FindOrAddRegister

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 441 · prototype

```
UE_API FRigVMOperand URigVMCompiler::FindOrAddRegister(const FRigVMVarExprAST * InVarExpr,FRigVMCompilerWorkData & WorkData)
```

[Разбор связанной реализации](symbols-0734.md#sym-733815)

<a id="sym-736631"></a>

## URigVMCompiler::FindProxiesWithSharedOperand

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 442 · prototype

```
UE_API const FRigVMCompilerWorkData::FRigVMASTProxyArray & URigVMCompiler::FindProxiesWithSharedOperand(const FRigVMVarExprAST * InVarExpr,FRigVMCompilerWorkData & WorkData)
```

[Разбор связанной реализации](symbols-0734.md#sym-733816)

<a id="sym-736632"></a>

## URigVMCompiler::GetPinNameWithDirectionPrefix

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 444 · prototype

```
UE_API FString URigVMCompiler::GetPinNameWithDirectionPrefix(const URigVMPin * Pin)
```

[Разбор связанной реализации](symbols-0734.md#sym-733817)

<a id="sym-736633"></a>

## URigVMCompiler::GetOperandFunctionInterfaceParameterIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 445 · prototype

```
UE_API int32 URigVMCompiler::GetOperandFunctionInterfaceParameterIndex(const TArray<FString> & OperandsPinNames,const FRigVMFunctionCompilationData * FunctionCompilationData,const FRigVMOperand & Operand)
```

[Разбор связанной реализации](symbols-0734.md#sym-733818)

<a id="sym-736634"></a>

## URigVMCompiler::ValidateNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 447 · prototype

```
UE_API bool URigVMCompiler::ValidateNode(const FRigVMCompileSettings & InSettings,URigVMNode * InNode,bool bCheck=true)
```

[Разбор связанной реализации](symbols-0734.md#sym-733819)

<a id="sym-736635"></a>

## URigVMCompiler::ReportInfo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 449 · prototype

```
UE_API void URigVMCompiler::ReportInfo(const FRigVMCompileSettings & InSettings,const FString & InMessage)
```

[Разбор связанной реализации](symbols-0734.md#sym-733820)

<a id="sym-736636"></a>

## URigVMCompiler::ReportWarning

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 450 · prototype

```
UE_API void URigVMCompiler::ReportWarning(const FRigVMCompileSettings & InSettings,const FString & InMessage)
```

[Разбор связанной реализации](symbols-0734.md#sym-733821)

<a id="sym-736637"></a>

## URigVMCompiler::ReportError

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 451 · prototype

```
UE_API void URigVMCompiler::ReportError(const FRigVMCompileSettings & InSettings,const FString & InMessage)
```

[Разбор связанной реализации](symbols-0734.md#sym-733822)

<a id="sym-736638"></a>

## URigVMCompiler::ReportInfof

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 454 · function

```
void URigVMCompiler::ReportInfof(const FRigVMCompileSettings & InSettings,UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Fmt,Types...Args)
```

AST · строки 454–457

```
456 Вызывает ReportInfo(InSettings, FString::Printf(Fmt, Args...))
```

<a id="sym-736639"></a>

## URigVMCompiler::ReportWarningf

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 460 · function

```
void URigVMCompiler::ReportWarningf(const FRigVMCompileSettings & InSettings,UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Fmt,Types...Args)
```

AST · строки 460–463

```
462 Вызывает ReportWarning(InSettings, FString::Printf(Fmt, Args...))
```

<a id="sym-736640"></a>

## URigVMCompiler::ReportErrorf

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 466 · function

```
void URigVMCompiler::ReportErrorf(const FRigVMCompileSettings & InSettings,UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Fmt,Types...Args)
```

AST · строки 466–469

```
468 Вызывает ReportError(InSettings, FString::Printf(Fmt, Args...))
```

<a id="sym-736641"></a>

## FFunctionCompilationScope::FFunctionCompilationScope

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 479 · function

```
FFunctionCompilationScope::FFunctionCompilationScope(URigVMCompiler * InCompiler,const URigVMLibraryNode * InLibraryNode)
```

AST · строки 479–483

```
480 Инициализирует — : Compiler(InCompiler), LibraryNode(InLibraryNode)
482 Вызывает InCompiler->FunctionCompilationStack.Add(InLibraryNode)
```

<a id="sym-736642"></a>

## FFunctionCompilationScope::~FFunctionCompilationScope

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMCompiler/RigVMCompiler.h, строка 485 · function

```
FFunctionCompilationScope::~FFunctionCompilationScope()
```

Передаёт управление Compiler->FunctionCompilationStack.Remove с аргументами LibraryNode. Сам вызов записан как отдельная инструкция.

AST · строки 485–488

```
487 Вызывает Compiler->FunctionCompilationStack.Remove(LibraryNode)
```

<a id="sym-736643"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMDeveloperModule.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRigVMDeveloper,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-736644"></a>

## RigVMTypeUtils::PinTypeFromTypeIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMDeveloperTypeUtils.h, строка 17 · prototype

```
FEdGraphPinType RigVMTypeUtils::PinTypeFromTypeIndex(const TRigVMTypeIndex & InTypeIndex)
```

[Разбор связанной реализации](symbols-0734.md#sym-733831)

<a id="sym-736645"></a>

## RigVMTypeUtils::PinTypeFromCPPType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMDeveloperTypeUtils.h, строка 19 · prototype

```
FEdGraphPinType RigVMTypeUtils::PinTypeFromCPPType(const FName & InCPPType,UObject * InCPPTypeObject)
```

[Разбор связанной реализации](symbols-0734.md#sym-733832)

<a id="sym-736646"></a>

## RigVMTypeUtils::PinTypeFromExternalVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMDeveloperTypeUtils.h, строка 21 · prototype

```
FEdGraphPinType RigVMTypeUtils::PinTypeFromExternalVariable(const FRigVMExternalVariable & InExternalVariable)
```

[Разбор связанной реализации](symbols-0734.md#sym-733833)

<a id="sym-736647"></a>

## RigVMTypeUtils::PinTypeFromRigVMVariableDescription

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMDeveloperTypeUtils.h, строка 23 · prototype

```
FEdGraphPinType RigVMTypeUtils::PinTypeFromRigVMVariableDescription(const FRigVMGraphVariableDescription & InVariableDescription)
```

[Разбор связанной реализации](symbols-0734.md#sym-733834)

<a id="sym-736648"></a>

## RigVMTypeUtils::SubPinType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMDeveloperTypeUtils.h, строка 25 · prototype

```
FEdGraphPinType RigVMTypeUtils::SubPinType(const FEdGraphPinType & InPinType,const FString & SegmentPath)
```

[Разбор связанной реализации](symbols-0734.md#sym-733835)

<a id="sym-736649"></a>

## RigVMTypeUtils::CPPTypeFromPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMDeveloperTypeUtils.h, строка 27 · prototype

```
bool RigVMTypeUtils::CPPTypeFromPin(URigVMPin * InPin,FString & OutCPPType,UObject ** OutCPPTypeObject,bool bGetBaseCPPType=false)
```

[Разбор связанной реализации](symbols-0734.md#sym-733836)

<a id="sym-736650"></a>

## RigVMTypeUtils::CPPTypeFromPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMDeveloperTypeUtils.h, строка 29 · prototype

```
bool RigVMTypeUtils::CPPTypeFromPin(URigVMPin * InPin,FString & OutCPPType,FName & OutCPPTypeObjectPath,bool bGetBaseCPPType=false)
```

[Разбор связанной реализации](symbols-0734.md#sym-733837)

<a id="sym-736651"></a>

## RigVMTypeUtils::CPPTypeFromPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMDeveloperTypeUtils.h, строка 31 · prototype

```
bool RigVMTypeUtils::CPPTypeFromPin(URigVMPin * InPin,FString & OutCPPType,FString & OutCPPTypeObjectPath,bool bGetBaseCPPType=false)
```

[Разбор связанной реализации](symbols-0734.md#sym-733838)

<a id="sym-736652"></a>

## RigVMTypeUtils::CPPTypeFromPinType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMDeveloperTypeUtils.h, строка 33 · prototype

```
bool RigVMTypeUtils::CPPTypeFromPinType(const FEdGraphPinType & InPinType,FString & OutCPPType,UObject ** OutCPPTypeObject)
```

[Разбор связанной реализации](symbols-0734.md#sym-733839)

<a id="sym-736653"></a>

## RigVMTypeUtils::CPPTypeFromPinType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMDeveloperTypeUtils.h, строка 35 · prototype

```
bool RigVMTypeUtils::CPPTypeFromPinType(const FEdGraphPinType & InPinType,FString & OutCPPType,FName & OutCPPTypeObjectPath)
```

[Разбор связанной реализации](symbols-0734.md#sym-733840)

<a id="sym-736654"></a>

## RigVMTypeUtils::CPPTypeFromPinType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMDeveloperTypeUtils.h, строка 37 · prototype

```
bool RigVMTypeUtils::CPPTypeFromPinType(const FEdGraphPinType & InPinType,FString & OutCPPType,FString & OutCPPTypeObjectPath)
```

[Разбор связанной реализации](symbols-0734.md#sym-733841)

<a id="sym-736655"></a>

## RigVMTypeUtils::TypeIndexFromPinType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMDeveloperTypeUtils.h, строка 39 · prototype

```
TRigVMTypeIndex RigVMTypeUtils::TypeIndexFromPinType(const FEdGraphPinType & InPinType)
```

[Разбор связанной реализации](symbols-0734.md#sym-733842)

<a id="sym-736656"></a>

## RigVMTypeUtils::AreCompatible

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMDeveloperTypeUtils.h, строка 41 · prototype

```
bool RigVMTypeUtils::AreCompatible(const FName & InCPPTypeA,UObject * InCPPTypeObjectA,const FName & InCPPTypeB,UObject * InCPPTypeObjectB)
```

[Разбор связанной реализации](symbols-0734.md#sym-733843)

<a id="sym-736657"></a>

## RigVMTypeUtils::AreCompatible

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMDeveloperTypeUtils.h, строка 43 · prototype

```
bool RigVMTypeUtils::AreCompatible(const FRigVMExternalVariable & InTypeA,const FRigVMExternalVariable & InTypeB,const FString & InSegmentPathA=FString (),const FString & InSegmentPathB=FString ())
```

[Разбор связанной реализации](symbols-0734.md#sym-733844)

<a id="sym-736658"></a>

## RigVMTypeUtils::AreCompatible

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMDeveloperTypeUtils.h, строка 45 · prototype

```
bool RigVMTypeUtils::AreCompatible(const FEdGraphPinType & InTypeA,const FEdGraphPinType & InTypeB,const FString & InSegmentPathA=FString (),const FString & InSegmentPathB=FString ())
```

[Разбор связанной реализации](symbols-0734.md#sym-733845)

<a id="sym-736659"></a>

## RigVMTypeUtils::GetAvailableCasts

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMDeveloperTypeUtils.h, строка 47 · prototype

```
const TArray<TRigVMTypeIndex> & RigVMTypeUtils::GetAvailableCasts(const TRigVMTypeIndex & InTypeIndex,bool bAsInput)
```

[Разбор связанной реализации](symbols-0734.md#sym-733846)

<a id="sym-736660"></a>

## RigVMTypeUtils::CanCastTypes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMDeveloperTypeUtils.h, строка 49 · prototype

```
bool RigVMTypeUtils::CanCastTypes(const TRigVMTypeIndex & InSourceTypeIndex,const TRigVMTypeIndex & InTargetTypeIndex)
```

[Разбор связанной реализации](symbols-0734.md#sym-733848)

<a id="sym-736661"></a>

## RigVMTypeUtils::GetCastForTypeIndices

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMDeveloperTypeUtils.h, строка 51 · prototype

```
const FRigVMFunction * RigVMTypeUtils::GetCastForTypeIndices(const TRigVMTypeIndex & InSourceTypeIndex,const TRigVMTypeIndex & InTargetTypeIndex)
```

[Разбор связанной реализации](symbols-0734.md#sym-733849)

<a id="sym-736662"></a>

## RigVMTypeUtils::GetCastTemplateValueName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMDeveloperTypeUtils.h, строка 53 · prototype

```
const FLazyName & RigVMTypeUtils::GetCastTemplateValueName()
```

[Разбор связанной реализации](symbols-0734.md#sym-733850)

<a id="sym-736663"></a>

## RigVMTypeUtils::GetCastTemplateResultName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMDeveloperTypeUtils.h, строка 55 · prototype

```
const FLazyName & RigVMTypeUtils::GetCastTemplateResultName()
```

[Разбор связанной реализации](symbols-0734.md#sym-733851)

<a id="sym-736664"></a>

## RigVMTypeUtils::GetCastTemplateNotation

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMDeveloperTypeUtils.h, строка 57 · prototype

```
const FLazyName & RigVMTypeUtils::GetCastTemplateNotation()
```

[Разбор связанной реализации](symbols-0734.md#sym-733852)

<a id="sym-736665"></a>

## RigVMTypeUtils::GetDisplayTextForArgumentType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMDeveloperTypeUtils.h, строка 60 · prototype

```
FText RigVMTypeUtils::GetDisplayTextForArgumentType(const FRigVMTemplateArgumentType & InType)
```

[Разбор связанной реализации](symbols-0734.md#sym-733853)

Комментарий исходника

```
Get a user-facing name for an argument type
```

<a id="sym-736666"></a>

## DECLARE_EVENT_ThreeParams

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 46 · prototype

```
DECLARE_EVENT_ThreeParams(IRigVMEditorAssetInterface,FOnRigVMCompiledEvent,UObject *,URigVM *,FRigVMExtendedExecuteContext &)
```

Явное объявление · строки 46–46

```
Объявляет событие. Аргументы объявления — (IRigVMEditorAssetInterface,FOnRigVMCompiledEvent,UObject *,URigVM *,FRigVMExtendedExecuteContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-736667"></a>

## DECLARE_EVENT_OneParam

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 47 · prototype

```
DECLARE_EVENT_OneParam(IRigVMEditorAssetInterface,FOnRigVMRefreshEditorEvent,FRigVMEditorAssetInterfacePtr)
```

Явное объявление · строки 47–47

```
Объявляет событие. Аргументы объявления — (IRigVMEditorAssetInterface,FOnRigVMRefreshEditorEvent,FRigVMEditorAssetInterfacePtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-736668"></a>

## DECLARE_EVENT_FourParams

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 48 · prototype

```
DECLARE_EVENT_FourParams(IRigVMEditorAssetInterface,FOnRigVMVariableDroppedEvent,UObject *,FProperty *,const FVector2D &,const FVector2D &)
```

Явное объявление · строки 48–48

```
Объявляет событие. Аргументы объявления — (IRigVMEditorAssetInterface,FOnRigVMVariableDroppedEvent,UObject *,FProperty *,const FVector2D &,const FVector2D &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:78  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-736669"></a>

## DECLARE_EVENT_OneParam

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 49 · prototype

```
DECLARE_EVENT_OneParam(IRigVMEditorAssetInterface,FOnRigVMExternalVariablesChanged,const TArray<FRigVMExternalVariable> &)
```

Явное объявление · строки 49–49

```
Объявляет событие. Аргументы объявления — (IRigVMEditorAssetInterface,FOnRigVMExternalVariablesChanged,const TArray<FRigVMExternalVariable> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-736670"></a>

## DECLARE_EVENT_TwoParams

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 50 · prototype

```
DECLARE_EVENT_TwoParams(IRigVMEditorAssetInterface,FOnRigVMNodeDoubleClicked,FRigVMEditorAssetInterfacePtr,URigVMNode *)
```

Явное объявление · строки 50–50

```
Объявляет событие. Аргументы объявления — (IRigVMEditorAssetInterface,FOnRigVMNodeDoubleClicked,FRigVMEditorAssetInterfacePtr,URigVMNode *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-736671"></a>

## DECLARE_EVENT_OneParam

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 51 · prototype

```
DECLARE_EVENT_OneParam(IRigVMEditorAssetInterface,FOnRigVMGraphImported,UEdGraph *)
```

Явное объявление · строки 51–51

```
Объявляет событие. Аргументы объявления — (IRigVMEditorAssetInterface,FOnRigVMGraphImported,UEdGraph *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-736672"></a>

## DECLARE_EVENT_OneParam

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 52 · prototype

```
DECLARE_EVENT_OneParam(IRigVMEditorAssetInterface,FOnRigVMPostEditChangeChainProperty,FPropertyChangedChainEvent &)
```

Явное объявление · строки 52–52

```
Объявляет событие. Аргументы объявления — (IRigVMEditorAssetInterface,FOnRigVMPostEditChangeChainProperty,FPropertyChangedChainEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-736673"></a>

## DECLARE_EVENT_FourParams

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 53 · prototype

```
DECLARE_EVENT_FourParams(IRigVMEditorAssetInterface,FOnRigVMLocalizeFunctionDialogRequested,FRigVMGraphFunctionIdentifier &,URigVMController *,IRigVMGraphFunctionHost *,bool)
```

Явное объявление · строки 53–53

```
Объявляет событие. Аргументы объявления — (IRigVMEditorAssetInterface,FOnRigVMLocalizeFunctionDialogRequested,FRigVMGraphFunctionIdentifier &,URigVMController *,IRigVMGraphFunctionHost *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:78  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-736674"></a>

## DECLARE_EVENT_ThreeParams

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 54 · prototype

```
DECLARE_EVENT_ThreeParams(IRigVMEditorAssetInterface,FOnRigVMReportCompilerMessage,EMessageSeverity::Type,UObject *,const FString &)
```

Явное объявление · строки 54–54

```
Объявляет событие. Аргументы объявления — (IRigVMEditorAssetInterface,FOnRigVMReportCompilerMessage,EMessageSeverity::Type,UObject *,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-736675"></a>

## DECLARE_DELEGATE_RetVal_FourParams

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 55 · prototype

```
DECLARE_DELEGATE_RetVal_FourParams(FRigVMController_BulkEditResult,FRigVMOnBulkEditDialogRequestedDelegate,FRigVMEditorAssetInterfacePtr,URigVMController *,URigVMLibraryNode *,ERigVMControllerBulkEditType)
```

Явное объявление · строки 55–55

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigVMController_BulkEditResult,FRigVMOnBulkEditDialogRequestedDelegate,FRigVMEditorAssetInterfacePtr,URigVMController *,URigVMLibraryNode *,ERigVMControllerBulkEditType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:81  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-736676"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 56 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FRigVMOnBreakLinksDialogRequestedDelegate,TArray<URigVMLink * >)
```

Явное объявление · строки 56–56

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRigVMOnBreakLinksDialogRequestedDelegate,TArray<URigVMLink * >). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-736677"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 57 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TRigVMTypeIndex,FRigVMOnPinTypeSelectionRequestedDelegate,const TArray<TRigVMTypeIndex> &)
```

Явное объявление · строки 57–57

```
Объявляет одноадресный делегат. Аргументы объявления — (TRigVMTypeIndex,FRigVMOnPinTypeSelectionRequestedDelegate,const TArray<TRigVMTypeIndex> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-736678"></a>

## DECLARE_EVENT

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 58 · prototype

```
DECLARE_EVENT(IRigVMEditorAssetInterface,FOnRigVMBreakpointAdded)
```

Явное объявление · строки 58–58

```
Объявляет событие. Аргументы объявления — (IRigVMEditorAssetInterface,FOnRigVMBreakpointAdded). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-736679"></a>

## DECLARE_EVENT_OneParam

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 59 · prototype

```
DECLARE_EVENT_OneParam(IRigVMEditorAssetInterface,FOnRigVMRequestInspectObject,const TArray<UObject * > &)
```

Явное объявление · строки 59–59

```
Объявляет событие. Аргументы объявления — (IRigVMEditorAssetInterface,FOnRigVMRequestInspectObject,const TArray<UObject * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-736680"></a>

## DECLARE_EVENT_OneParam

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 60 · prototype

```
DECLARE_EVENT_OneParam(IRigVMEditorAssetInterface,FOnRigVMRequestInspectMemoryStorage,const TArray<FRigVMMemoryStorageStruct * > &)
```

Явное объявление · строки 60–60

```
Объявляет событие. Аргументы объявления — (IRigVMEditorAssetInterface,FOnRigVMRequestInspectMemoryStorage,const TArray<FRigVMMemoryStorageStruct * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-736681"></a>

## DECLARE_EVENT_OneParam

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 61 · prototype

```
DECLARE_EVENT_OneParam(IRigVMEditorAssetInterface,FOnRigVMAssetChangedEvent,class UObject *)
```

Явное объявление · строки 61–61

```
Объявляет событие. Аргументы объявления — (IRigVMEditorAssetInterface,FOnRigVMAssetChangedEvent,class UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-736682"></a>

## DECLARE_EVENT_OneParam

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 62 · prototype

```
DECLARE_EVENT_OneParam(IRigVMEditorAssetInterface,FOnRigVMSetObjectBeingDebugged,UObject *)
```

Явное объявление · строки 62–62

```
Объявляет событие. Аргументы объявления — (IRigVMEditorAssetInterface,FOnRigVMSetObjectBeingDebugged,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-736683"></a>

## FRigVMPythonSettings::FRigVMPythonSettings

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 69 · function

```
FRigVMPythonSettings::FRigVMPythonSettings()
```

AST · строки 69–71

```
70 Пустое тело функции.
```

<a id="sym-736684"></a>

## FRigVMEdGraphDisplaySettings::FRigVMEdGraphDisplaySettings

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 88 · prototype

```
UE_API FRigVMEdGraphDisplaySettings::FRigVMEdGraphDisplaySettings()
```

[Разбор связанной реализации](symbols-0734.md#sym-733855)

<a id="sym-736685"></a>

## FRigVMEdGraphDisplaySettings::~FRigVMEdGraphDisplaySettings

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 89 · prototype

```
UE_API FRigVMEdGraphDisplaySettings::~FRigVMEdGraphDisplaySettings()
```

[Разбор связанной реализации](symbols-0734.md#sym-733856)

<a id="sym-736686"></a>

## FRigVMEdGraphDisplaySettings::SetTotalMicroSeconds

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 159 · prototype

```
UE_API void FRigVMEdGraphDisplaySettings::SetTotalMicroSeconds(double InTotalMicroSeconds)
```

[Разбор связанной реализации](symbols-0734.md#sym-733857)

<a id="sym-736687"></a>

## FRigVMEdGraphDisplaySettings::SetLastMinMicroSeconds

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 160 · prototype

```
UE_API void FRigVMEdGraphDisplaySettings::SetLastMinMicroSeconds(double InMinMicroSeconds)
```

[Разбор связанной реализации](symbols-0734.md#sym-733858)

<a id="sym-736688"></a>

## FRigVMEdGraphDisplaySettings::SetLastMaxMicroSeconds

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 161 · prototype

```
UE_API void FRigVMEdGraphDisplaySettings::SetLastMaxMicroSeconds(double InMaxMicroSeconds)
```

[Разбор связанной реализации](symbols-0734.md#sym-733859)

<a id="sym-736689"></a>

## FRigVMEdGraphDisplaySettings::AggregateAverage

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 162 · prototype

```
UE_API double FRigVMEdGraphDisplaySettings::AggregateAverage(TArray<double> & InFrames,double InPrevious,double InNext) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733860)

<a id="sym-736690"></a>

## IRigVMEditorAssetInterface::GetInterfaceOuter

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 178 · prototype

```
UE_API FRigVMEditorAssetInterfacePtr IRigVMEditorAssetInterface::GetInterfaceOuter(const UObject * InObject)
```

[Разбор связанной реализации](symbols-0734.md#sym-733861)

<a id="sym-736691"></a>

## IRigVMEditorAssetInterface::GetRuntimeAssetInterface

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 180 · prototype

```
UE_API TScriptInterface<IRigVMRuntimeAssetInterface> IRigVMEditorAssetInterface::GetRuntimeAssetInterface() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733862)

<a id="sym-736692"></a>

## IRigVMEditorAssetInterface::GetRuntimeAssetClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 181 · prototype

```
UClass * IRigVMEditorAssetInterface::GetRuntimeAssetClass() const
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736693"></a>

## IRigVMEditorAssetInterface::GetAssetObjectForEditor

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 182 · prototype

```
UObject * IRigVMEditorAssetInterface::GetAssetObjectForEditor()
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736694"></a>

## IRigVMEditorAssetInterface::GetObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 184 · prototype

```
UObject * IRigVMEditorAssetInterface::GetObject()
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736695"></a>

## IRigVMEditorAssetInterface::GetObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 185 · function

```
const UObject * IRigVMEditorAssetInterface::GetObject() const
```

AST · строки 185–185

```
185 Возвращает const_cast<IRigVMEditorAssetInterface*>(this)->GetObject()
```

<a id="sym-736696"></a>

## IRigVMEditorAssetInterface::IsBlueprintAsset

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 186 · prototype

```
UE_API bool IRigVMEditorAssetInterface::IsBlueprintAsset() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733864)

<a id="sym-736697"></a>

## IRigVMEditorAssetInterface::BeginDestroy

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 187 · prototype

```
UE_API void IRigVMEditorAssetInterface::BeginDestroy()
```

[Разбор связанной реализации](symbols-0734.md#sym-733865)

<a id="sym-736698"></a>

## IRigVMEditorAssetInterface::GetRigVMClientHost

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 189 · prototype

```
UE_API TScriptInterface<IRigVMClientHost> IRigVMEditorAssetInterface::GetRigVMClientHost()
```

[Разбор связанной реализации](symbols-0734.md#sym-733866)

<a id="sym-736699"></a>

## IRigVMEditorAssetInterface::GetRigVMClientHost

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 190 · function

```
const TScriptInterface<IRigVMClientHost> IRigVMEditorAssetInterface::GetRigVMClientHost() const
```

AST · строки 190–190

```
190 Возвращает const_cast<IRigVMEditorAssetInterface*>(this)->GetRigVMClientHost()
```

<a id="sym-736700"></a>

## IRigVMEditorAssetInterface::GetRigVMClient

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 192 · function

```
FRigVMClient * IRigVMEditorAssetInterface::GetRigVMClient()
```

AST · строки 192–192

```
192 Возвращает GetRigVMClientHost()->GetRigVMClient()
```

<a id="sym-736701"></a>

## IRigVMEditorAssetInterface::GetRigVMClient

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 193 · function

```
const FRigVMClient * IRigVMEditorAssetInterface::GetRigVMClient() const
```

AST · строки 193–193

```
193 Возвращает GetRigVMClientHost()->GetRigVMClient()
```

<a id="sym-736702"></a>

## IRigVMEditorAssetInterface::RequestClientHostRigVMInit

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 194 · prototype

```
UE_API void IRigVMEditorAssetInterface::RequestClientHostRigVMInit()
```

[Разбор связанной реализации](symbols-0734.md#sym-733867)

<a id="sym-736703"></a>

## IRigVMEditorAssetInterface::GetAllEdGraphs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 199 · prototype

```
void IRigVMEditorAssetInterface::GetAllEdGraphs(TArray<UEdGraph * > & Graphs) const
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736704"></a>

## IRigVMEditorAssetInterface::GetAssetVariables

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 200 · prototype

```
TArray<FRigVMGraphVariableDescription> IRigVMEditorAssetInterface::GetAssetVariables() const
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736705"></a>

## IRigVMEditorAssetInterface::FindAssetVariableByGuid

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 201 · prototype

```
UE_API FRigVMGraphVariableDescription IRigVMEditorAssetInterface::FindAssetVariableByGuid(const FGuid & InGuid) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733868)

<a id="sym-736706"></a>

## IRigVMEditorAssetInterface::IsRegeneratingOnLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 202 · prototype

```
bool IRigVMEditorAssetInterface::IsRegeneratingOnLoad() const
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736707"></a>

## IRigVMEditorAssetInterface::OnPreVariablesChanged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 204 · prototype

```
FOnRigVMPreVariablesChanged & IRigVMEditorAssetInterface::OnPreVariablesChanged()
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736708"></a>

## IRigVMEditorAssetInterface::OnPostVariablesChanged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 205 · prototype

```
FOnRigVMPostVariablesChanged & IRigVMEditorAssetInterface::OnPostVariablesChanged()
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736709"></a>

## IRigVMEditorAssetInterface::FindGeneratedPropertyByName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 206 · prototype

```
FProperty * IRigVMEditorAssetInterface::FindGeneratedPropertyByName(const FName & InName)
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736710"></a>

## IRigVMEditorAssetInterface::FindGeneratedPropertyByName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 207 · function

```
const FProperty * IRigVMEditorAssetInterface::FindGeneratedPropertyByName(const FName & InName) const
```

AST · строки 207–207

```
207 Возвращает const_cast<IRigVMEditorAssetInterface*>(this)->FindGeneratedPropertyByName(InName)
```

<a id="sym-736711"></a>

## IRigVMEditorAssetInterface::AddHostMemberVariableFromExternal

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 208 · prototype

```
FName IRigVMEditorAssetInterface::AddHostMemberVariableFromExternal(FRigVMExternalVariable InVariableToCreate,FString InDefaultValue=FString ())
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736712"></a>

## IRigVMEditorAssetInterface::AddMemberVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 209 · prototype

```
FName IRigVMEditorAssetInterface::AddMemberVariable(const FName & InName,const FString & InCPPType,bool bIsPublic=false,bool bIsReadOnly=false,FString InDefaultValue=TEXT (""))
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736713"></a>

## IRigVMEditorAssetInterface::RemoveMemberVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 210 · prototype

```
bool IRigVMEditorAssetInterface::RemoveMemberVariable(const FName & InName)
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736714"></a>

## IRigVMEditorAssetInterface::BulkRemoveMemberVariables

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 211 · prototype

```
bool IRigVMEditorAssetInterface::BulkRemoveMemberVariables(const TArray<FName> & InNames)
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736715"></a>

## IRigVMEditorAssetInterface::RenameMemberVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 212 · prototype

```
bool IRigVMEditorAssetInterface::RenameMemberVariable(const FName & InOldName,const FName & InNewName)
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736716"></a>

## IRigVMEditorAssetInterface::ChangeMemberVariableType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 213 · prototype

```
bool IRigVMEditorAssetInterface::ChangeMemberVariableType(const FName & InName,const FString & InCPPType,bool bIsPublic=false,bool bIsReadOnly=false,FString InDefaultValue=TEXT (""))
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736717"></a>

## IRigVMEditorAssetInterface::ChangeMemberVariableType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 214 · prototype

```
bool IRigVMEditorAssetInterface::ChangeMemberVariableType(const FName & InName,const FEdGraphPinType & InType)
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736718"></a>

## IRigVMEditorAssetInterface::SetVariableIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 215 · prototype

```
bool IRigVMEditorAssetInterface::SetVariableIndex(const FName & InName,int32 NewIndex)
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736719"></a>

## IRigVMEditorAssetInterface::GetVariableTooltip

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 216 · prototype

```
FText IRigVMEditorAssetInterface::GetVariableTooltip(const FName & InName) const
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736720"></a>

## IRigVMEditorAssetInterface::GetVariableCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 217 · prototype

```
FString IRigVMEditorAssetInterface::GetVariableCategory(const FName & InName)
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736721"></a>

## IRigVMEditorAssetInterface::GetVariableMetadataValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 218 · prototype

```
FString IRigVMEditorAssetInterface::GetVariableMetadataValue(const FName & InName,const FName & InKey)
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736722"></a>

## IRigVMEditorAssetInterface::SetVariableCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 219 · prototype

```
bool IRigVMEditorAssetInterface::SetVariableCategory(const FName & InName,const FString & InCategory)
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736723"></a>

## IRigVMEditorAssetInterface::SetVariableTooltip

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 220 · prototype

```
bool IRigVMEditorAssetInterface::SetVariableTooltip(const FName & InName,const FText & InTooltip)
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736724"></a>

## IRigVMEditorAssetInterface::SetVariableExposeOnSpawn

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 221 · prototype

```
bool IRigVMEditorAssetInterface::SetVariableExposeOnSpawn(const FName & InName,const bool bInExposeOnSpawn)
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736725"></a>

## IRigVMEditorAssetInterface::SetVariableExposeToCinematics

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 222 · prototype

```
bool IRigVMEditorAssetInterface::SetVariableExposeToCinematics(const FName & InName,const bool bInExposeToCinematics)
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736726"></a>

## IRigVMEditorAssetInterface::SetVariablePrivate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 223 · prototype

```
bool IRigVMEditorAssetInterface::SetVariablePrivate(const FName & InName,const bool bInPrivate)
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736727"></a>

## IRigVMEditorAssetInterface::SetVariablePublic

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 224 · prototype

```
bool IRigVMEditorAssetInterface::SetVariablePublic(const FName & InName,const bool bIsPublic)
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736728"></a>

## IRigVMEditorAssetInterface::OnCopyVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 225 · prototype

```
FString IRigVMEditorAssetInterface::OnCopyVariable(const FName & InName) const
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736729"></a>

## IRigVMEditorAssetInterface::OnPasteVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 226 · prototype

```
bool IRigVMEditorAssetInterface::OnPasteVariable(const FString & InText)
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736730"></a>

## IRigVMEditorAssetInterface::GetVariablesStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 227 · prototype

```
const UStruct * IRigVMEditorAssetInterface::GetVariablesStruct()
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736731"></a>

## IRigVMEditorAssetInterface::GetVariablesMemory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 228 · prototype

```
uint8 * IRigVMEditorAssetInterface::GetVariablesMemory()
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736732"></a>

## IRigVMEditorAssetInterface::GetObjectBeingDebugged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 230 · prototype

```
UObject * IRigVMEditorAssetInterface::GetObjectBeingDebugged(bool bEvenIfPendingKill=false)
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736733"></a>

## IRigVMEditorAssetInterface::GetObjectBeingDebugged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 231 · function

```
UObject * IRigVMEditorAssetInterface::GetObjectBeingDebugged(bool bEvenIfPendingKill=false) const
```

AST · строки 231–231

```
231 Возвращает const_cast<IRigVMEditorAssetInterface*>(this)->GetObjectBeingDebugged(bEvenIfPendingKill)
```

<a id="sym-736734"></a>

## IRigVMEditorAssetInterface::GetObjectBeingDebuggedPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 232 · prototype

```
const FString & IRigVMEditorAssetInterface::GetObjectBeingDebuggedPath() const
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736735"></a>

## IRigVMEditorAssetInterface::GetArchetypeInstances

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 233 · prototype

```
TArray<UObject * > IRigVMEditorAssetInterface::GetArchetypeInstances(bool bIncludeCDO,bool bIncludeDerivedClass) const
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736736"></a>

## IRigVMEditorAssetInterface::GetWorldBeingDebugged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 234 · prototype

```
UWorld * IRigVMEditorAssetInterface::GetWorldBeingDebugged() const
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736737"></a>

## IRigVMEditorAssetInterface::SetWorldBeingDebugged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 235 · prototype

```
void IRigVMEditorAssetInterface::SetWorldBeingDebugged(UWorld * NewWorld)
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736738"></a>

## IRigVMEditorAssetInterface::GetAssetStatus

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 236 · prototype

```
ERigVMAssetStatus IRigVMEditorAssetInterface::GetAssetStatus() const
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736739"></a>

## IRigVMEditorAssetInterface::IsUpToDate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 237 · prototype

```
bool IRigVMEditorAssetInterface::IsUpToDate() const
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736740"></a>

## IRigVMEditorAssetInterface::GetVM

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 238 · prototype

```
URigVM * IRigVMEditorAssetInterface::GetVM(bool bCreateIfNeeded) const
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736741"></a>

## IRigVMEditorAssetInterface::GetDrawContainer

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 239 · prototype

```
FRigVMDrawContainer & IRigVMEditorAssetInterface::GetDrawContainer()
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736742"></a>

## IRigVMEditorAssetInterface::GetDrawContainer

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 240 · function

```
const FRigVMDrawContainer & IRigVMEditorAssetInterface::GetDrawContainer() const
```

Границы Ctags · строки 240–240

```
240 Возвращает const_cast<IRigVMEditorAssetInterface*>(this)->GetDrawContainer()
```

<a id="sym-736743"></a>

## IRigVMEditorAssetInterface::ExportGraphToText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 242 · prototype

```
UE_API bool IRigVMEditorAssetInterface::ExportGraphToText(UEdGraph * InEdGraph,FString & OutText)
```

[Разбор связанной реализации](symbols-0734.md#sym-733882)

<a id="sym-736744"></a>

## IRigVMEditorAssetInterface::TryImportGraphFromText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 243 · prototype

```
UE_API bool IRigVMEditorAssetInterface::TryImportGraphFromText(const FString & InClipboardText,UEdGraph ** OutGraphPtr=nullptr)
```

[Разбор связанной реализации](symbols-0734.md#sym-733901)

<a id="sym-736745"></a>

## IRigVMEditorAssetInterface::CanImportGraphFromText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 244 · prototype

```
UE_API bool IRigVMEditorAssetInterface::CanImportGraphFromText(const FString & InClipboardText)
```

[Разбор связанной реализации](symbols-0734.md#sym-733883)

<a id="sym-736746"></a>

## IRigVMEditorAssetInterface::RefreshAllNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 246 · prototype

```
UE_API void IRigVMEditorAssetInterface::RefreshAllNodes()
```

[Разбор связанной реализации](symbols-0735.md#sym-734023)

<a id="sym-736747"></a>

## IRigVMEditorAssetInterface::RecompileVM

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 248 · prototype

```
UE_API void IRigVMEditorAssetInterface::RecompileVM()
```

[Разбор связанной реализации](symbols-0734.md#sym-733924)

<a id="sym-736748"></a>

## IRigVMEditorAssetInterface::RecompileVMIfRequired

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 249 · prototype

```
UE_API void IRigVMEditorAssetInterface::RecompileVMIfRequired()
```

[Разбор связанной реализации](symbols-0734.md#sym-733925)

<a id="sym-736749"></a>

## IRigVMEditorAssetInterface::RequestAutoVMRecompilation

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 250 · prototype

```
UE_API void IRigVMEditorAssetInterface::RequestAutoVMRecompilation()
```

[Разбор связанной реализации](symbols-0734.md#sym-733926)

<a id="sym-736750"></a>

## IRigVMEditorAssetInterface::SetAutoVMRecompile

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 251 · function

```
void IRigVMEditorAssetInterface::SetAutoVMRecompile(bool bAutoRecompile)
```

Выполняет присваивание bAutoRecompileVM из bAutoRecompile. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 251–251

```
251 Записывает в bAutoRecompileVM значение bAutoRecompile
```

<a id="sym-736751"></a>

## IRigVMEditorAssetInterface::GetAutoVMRecompile

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 252 · function

```
bool IRigVMEditorAssetInterface::GetAutoVMRecompile() const
```

AST · строки 252–252

```
252 Возвращает bAutoRecompileVM
```

<a id="sym-736752"></a>

## IRigVMEditorAssetInterface::IncrementVMRecompileBracket

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 253 · prototype

```
UE_API void IRigVMEditorAssetInterface::IncrementVMRecompileBracket()
```

[Разбор связанной реализации](symbols-0734.md#sym-733927)

<a id="sym-736753"></a>

## IRigVMEditorAssetInterface::DecrementVMRecompileBracket

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 254 · prototype

```
UE_API void IRigVMEditorAssetInterface::DecrementVMRecompileBracket()
```

[Разбор связанной реализации](symbols-0734.md#sym-733928)

<a id="sym-736754"></a>

## IRigVMEditorAssetInterface::SetEditingLocked

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 256 · prototype

```
UE_API void IRigVMEditorAssetInterface::SetEditingLocked(bool InEditingLocked)
```

[Разбор связанной реализации](symbols-0734.md#sym-733929)

<a id="sym-736755"></a>

## IRigVMEditorAssetInterface::IsEditingLocked

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 257 · prototype

```
UE_API bool IRigVMEditorAssetInterface::IsEditingLocked() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733930)

<a id="sym-736756"></a>

## IRigVMEditorAssetInterface::CanSetEditingLocked

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 258 · prototype

```
UE_API bool IRigVMEditorAssetInterface::CanSetEditingLocked() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733931)

<a id="sym-736757"></a>

## IRigVMEditorAssetInterface::IsEditingLockedVisible

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 259 · prototype

```
UE_API bool IRigVMEditorAssetInterface::IsEditingLockedVisible() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733932)

<a id="sym-736758"></a>

## IRigVMEditorAssetInterface::GetEditingLockedLabel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 260 · prototype

```
UE_API FText IRigVMEditorAssetInterface::GetEditingLockedLabel() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733933)

<a id="sym-736759"></a>

## IRigVMEditorAssetInterface::GetEditingLockedTooltip

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 261 · prototype

```
UE_API FText IRigVMEditorAssetInterface::GetEditingLockedTooltip() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733934)

<a id="sym-736760"></a>

## IRigVMEditorAssetInterface::SetObjectBeingDebugged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 263 · prototype

```
UE_API void IRigVMEditorAssetInterface::SetObjectBeingDebugged(UObject * NewObject)
```

[Разбор связанной реализации](symbols-0734.md#sym-733978)

<a id="sym-736761"></a>

## IRigVMEditorAssetInterface::OnSetObjectBeingDebugged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 264 · function

```
FOnRigVMSetObjectBeingDebugged & IRigVMEditorAssetInterface::OnSetObjectBeingDebugged()
```

Границы Ctags · строки 264–264

```
264 Возвращает SetObjectBeingDebuggedEvent
```

<a id="sym-736762"></a>

## IRigVMEditorAssetInterface::GetEditorModule

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 267 · prototype

```
UE_API IRigVMEditorModule * IRigVMEditorAssetInterface::GetEditorModule() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733913)

Комментарий исходника

```
Returns the editor module to be used for this blueprint
```

<a id="sym-736763"></a>

## IRigVMEditorAssetInterface::GetPanelNodeFactoryName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 270 · prototype

```
UE_API const FLazyName & IRigVMEditorAssetInterface::GetPanelNodeFactoryName() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733904)

Комментарий исходника

```
Returns true if a given panel node factory is compatible this blueprint
```

<a id="sym-736764"></a>

## IRigVMEditorAssetInterface::GetVMRuntimeSettings

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 272 · prototype

```
FRigVMRuntimeSettings & IRigVMEditorAssetInterface::GetVMRuntimeSettings()
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736765"></a>

## IRigVMEditorAssetInterface::GetVMRuntimeSettings

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 273 · function

```
const FRigVMRuntimeSettings & IRigVMEditorAssetInterface::GetVMRuntimeSettings() const
```

Границы Ctags · строки 273–273

```
273 Возвращает const_cast<IRigVMEditorAssetInterface*>(this)->GetVMRuntimeSettings()
```

<a id="sym-736766"></a>

## IRigVMEditorAssetInterface::QueueCompilerMessageDelegate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 276 · prototype

```
UE_API void IRigVMEditorAssetInterface::QueueCompilerMessageDelegate(const FOnRigVMReportCompilerMessage::FDelegate & InDelegate)
```

[Разбор связанной реализации](symbols-0735.md#sym-734035)

<a id="sym-736767"></a>

## IRigVMEditorAssetInterface::ClearQueuedCompilerMessageDelegates

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 277 · prototype

```
UE_API void IRigVMEditorAssetInterface::ClearQueuedCompilerMessageDelegates()
```

[Разбор связанной реализации](symbols-0735.md#sym-734036)

<a id="sym-736768"></a>

## IRigVMEditorAssetInterface::OnModified

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 279 · prototype

```
UE_API FRigVMGraphModifiedEvent & IRigVMEditorAssetInterface::OnModified()
```

[Разбор связанной реализации](symbols-0734.md#sym-733988)

<a id="sym-736769"></a>

## IRigVMEditorAssetInterface::OnVMCompiled

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 280 · prototype

```
UE_API FOnRigVMCompiledEvent & IRigVMEditorAssetInterface::OnVMCompiled()
```

[Разбор связанной реализации](symbols-0734.md#sym-733989)

<a id="sym-736770"></a>

## IRigVMEditorAssetInterface::OnReportCompilerMessage

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 282 · function

```
FOnRigVMReportCompilerMessage & IRigVMEditorAssetInterface::OnReportCompilerMessage()
```

Границы Ctags · строки 282–282

```
282 Возвращает ReportCompilerMessageEvent
```

<a id="sym-736771"></a>

## IRigVMEditorAssetInterface::GetPanelPinFactoryName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 285 · prototype

```
UE_API const FLazyName & IRigVMEditorAssetInterface::GetPanelPinFactoryName() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733905)

Комментарий исходника

```
Returns true if a given panel pin factory is compatible this blueprint
```

<a id="sym-736772"></a>

## IRigVMEditorAssetInterface::AddPinWatch

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 287 · prototype

```
void IRigVMEditorAssetInterface::AddPinWatch(UEdGraphPin * InPin)
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736773"></a>

## IRigVMEditorAssetInterface::IsPinBeingWatched

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 288 · prototype

```
bool IRigVMEditorAssetInterface::IsPinBeingWatched(const UEdGraphPin * InPin) const
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736774"></a>

## IRigVMEditorAssetInterface::NodeContainsWatchedPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 289 · prototype

```
bool IRigVMEditorAssetInterface::NodeContainsWatchedPins(const UEdGraphNode * InNode) const
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736775"></a>

## IRigVMEditorAssetInterface::SetEarlyExitInstruction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 296 · prototype

```
UE_API bool IRigVMEditorAssetInterface::SetEarlyExitInstruction(URigVMNode * InNodeToExitEarlyAfter,int32 InInstruction=INDEX_NONE,bool bRequestHyperLink=false)
```

[Разбор связанной реализации](symbols-0734.md#sym-733906)

Комментарий исходника

```
Sets the instruction index to exit early on
```

<a id="sym-736776"></a>

## IRigVMEditorAssetInterface::ResetEarlyExitInstruction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 301 · prototype

```
UE_API bool IRigVMEditorAssetInterface::ResetEarlyExitInstruction(bool bResetCallstack=true)
```

[Разбор связанной реализации](symbols-0734.md#sym-733907)

Комментарий исходника

```
Resets / removes the instruction index to exit early on
```

<a id="sym-736777"></a>

## IRigVMEditorAssetInterface::TogglePreviewHere

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 306 · prototype

```
UE_API void IRigVMEditorAssetInterface::TogglePreviewHere(const URigVMGraph * InGraph)
```

[Разбор связанной реализации](symbols-0734.md#sym-733908)

Комментарий исходника

```
Toggles the preview here functionality based on the selection
```

<a id="sym-736778"></a>

## IRigVMEditorAssetInterface::PreviewHereStepForward

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 311 · prototype

```
UE_API void IRigVMEditorAssetInterface::PreviewHereStepForward()
```

[Разбор связанной реализации](symbols-0734.md#sym-733909)

Комментарий исходника

```
Steps forward in a preview here session
```

<a id="sym-736779"></a>

## IRigVMEditorAssetInterface::CanPreviewHereStepForward

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 316 · prototype

```
UE_API bool IRigVMEditorAssetInterface::CanPreviewHereStepForward() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733910)

Комментарий исходника

```
Returns true if we can step forward in a preview here session
```

<a id="sym-736780"></a>

## IRigVMEditorAssetInterface::MarkNodeForPreviewHere

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 321 · prototype

```
UE_API bool IRigVMEditorAssetInterface::MarkNodeForPreviewHere(URigVMNode * InNode,int32 InInstructionIndex,bool bRequestHyperLink)
```

[Разбор связанной реализации](symbols-0734.md#sym-733911)

Комментарий исходника

```
Returns true if we can step forward in a preview here session
```

<a id="sym-736781"></a>

## IRigVMEditorAssetInterface::GetPreviewNodeInstructionIndexFromSelection

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 326 · prototype

```
UE_API int32 IRigVMEditorAssetInterface::GetPreviewNodeInstructionIndexFromSelection(const URigVMGraph * InGraph) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733912)

Комментарий исходника

```
Returns the instruction index of the currently selected node
```

<a id="sym-736782"></a>

## IRigVMEditorAssetInterface::OnRequestJumpToHyperlink

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 328 · function

```
FRigVMController_RequestJumpToHyperlinkDelegate & IRigVMEditorAssetInterface::OnRequestJumpToHyperlink()
```

Границы Ctags · строки 328–328

```
328 Возвращает RequestJumpToHyperlink
```

<a id="sym-736783"></a>

## IRigVMEditorAssetInterface::GetRigVMEditorSettings

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 331 · prototype

```
UE_API URigVMEditorSettings * IRigVMEditorAssetInterface::GetRigVMEditorSettings() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733903)

Комментарий исходника

```
Returns the settings defaults for this blueprint
```

<a id="sym-736784"></a>

## IRigVMEditorAssetInterface::GetEdGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 333 · prototype

```
UE_API UEdGraph * IRigVMEditorAssetInterface::GetEdGraph(const URigVMGraph * InModel) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733968)

<a id="sym-736785"></a>

## IRigVMEditorAssetInterface::GetEdGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 334 · prototype

```
UE_API UEdGraph * IRigVMEditorAssetInterface::GetEdGraph(const FString & InNodePath) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733969)

<a id="sym-736786"></a>

## IRigVMEditorAssetInterface::AddVariableSearchMetaDataInfo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 336 · prototype

```
UE_API void IRigVMEditorAssetInterface::AddVariableSearchMetaDataInfo(const FName InVariableName,TArray<UBlueprintExtension::FSearchTagDataPair> & OutTaggedMetaData) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733965)

<a id="sym-736787"></a>

## IRigVMEditorAssetInterface::GetRigGraphDisplaySettings

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 338 · prototype

```
FRigVMEdGraphDisplaySettings & IRigVMEditorAssetInterface::GetRigGraphDisplaySettings()
```

Явное объявление · строки 338–338

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736788"></a>

## IRigVMEditorAssetInterface::GetRigGraphDisplaySettings

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 339 · function

```
const FRigVMEdGraphDisplaySettings & IRigVMEditorAssetInterface::GetRigGraphDisplaySettings() const
```

Границы Ctags · строки 339–339

```
339 Возвращает const_cast<IRigVMEditorAssetInterface*>(this)->GetRigGraphDisplaySettings()
```

<a id="sym-736789"></a>

## IRigVMEditorAssetInterface::GetVMCompileSettings

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 340 · prototype

```
FRigVMCompileSettings & IRigVMEditorAssetInterface::GetVMCompileSettings()
```

Явное объявление · строки 340–340

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736790"></a>

## IRigVMEditorAssetInterface::GetVMCompileSettings

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 341 · function

```
const FRigVMCompileSettings & IRigVMEditorAssetInterface::GetVMCompileSettings() const
```

Границы Ctags · строки 341–341

```
341 Возвращает const_cast<IRigVMEditorAssetInterface*>(this)->GetVMCompileSettings()
```

<a id="sym-736791"></a>

## IRigVMEditorAssetInterface::GetDebuggedRigVMHost

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 344 · prototype

```
UE_API URigVMHost * IRigVMEditorAssetInterface::GetDebuggedRigVMHost()
```

[Разбор связанной реализации](symbols-0734.md#sym-733955)

<a id="sym-736792"></a>

## IRigVMEditorAssetInterface::GetFocusedModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 346 · prototype

```
UE_API URigVMGraph * IRigVMEditorAssetInterface::GetFocusedModel() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733956)

<a id="sym-736793"></a>

## IRigVMEditorAssetInterface::GetAllModels

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 347 · prototype

```
UE_API TArray<URigVMGraph * > IRigVMEditorAssetInterface::GetAllModels() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733948)

<a id="sym-736794"></a>

## IRigVMEditorAssetInterface::GetLocalFunctionLibrary

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 348 · prototype

```
UE_API URigVMFunctionLibrary * IRigVMEditorAssetInterface::GetLocalFunctionLibrary() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733949)

<a id="sym-736795"></a>

## IRigVMEditorAssetInterface::GetModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 349 · prototype

```
UE_API URigVMGraph * IRigVMEditorAssetInterface::GetModel(const UEdGraph * InEdGraph=nullptr) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733945)

<a id="sym-736796"></a>

## IRigVMEditorAssetInterface::GetModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 350 · prototype

```
UE_API URigVMGraph * IRigVMEditorAssetInterface::GetModel(const FString & InNodePath) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733946)

<a id="sym-736797"></a>

## IRigVMEditorAssetInterface::GetControllerByName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 351 · prototype

```
UE_API URigVMController * IRigVMEditorAssetInterface::GetControllerByName(const FString InGraphName=TEXT ("")) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733958)

<a id="sym-736798"></a>

## IRigVMEditorAssetInterface::GetOrCreateController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 352 · prototype

```
UE_API URigVMController * IRigVMEditorAssetInterface::GetOrCreateController(URigVMGraph * InGraph=nullptr)
```

[Разбор связанной реализации](symbols-0734.md#sym-733959)

<a id="sym-736799"></a>

## IRigVMEditorAssetInterface::GetController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 353 · prototype

```
UE_API URigVMController * IRigVMEditorAssetInterface::GetController(const UEdGraph * InEdGraph) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733960)

<a id="sym-736800"></a>

## IRigVMEditorAssetInterface::GetOrCreateController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 354 · prototype

```
UE_API URigVMController * IRigVMEditorAssetInterface::GetOrCreateController(const UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-0734.md#sym-733961)

<a id="sym-736801"></a>

## IRigVMEditorAssetInterface::GetController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 355 · prototype

```
UE_API URigVMController * IRigVMEditorAssetInterface::GetController(const URigVMGraph * InGraph=nullptr) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733957)

<a id="sym-736802"></a>

## IRigVMEditorAssetInterface::OnRequestLocalizeFunctionDialog

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 357 · function

```
FOnRigVMLocalizeFunctionDialogRequested & IRigVMEditorAssetInterface::OnRequestLocalizeFunctionDialog()
```

Границы Ctags · строки 357–357

```
357 Возвращает RequestLocalizeFunctionDialog
```

<a id="sym-736803"></a>

## IRigVMEditorAssetInterface::BroadcastRequestLocalizeFunctionDialog

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 358 · prototype

```
UE_API void IRigVMEditorAssetInterface::BroadcastRequestLocalizeFunctionDialog(FRigVMGraphFunctionIdentifier InFunction,bool bForce=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734024)

<a id="sym-736804"></a>

## IRigVMEditorAssetInterface::GetCompileLog

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 360 · prototype

```
UE_API const FCompilerResultsLog & IRigVMEditorAssetInterface::GetCompileLog() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734025)

<a id="sym-736805"></a>

## IRigVMEditorAssetInterface::GetCompileLog

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 361 · prototype

```
UE_API FCompilerResultsLog & IRigVMEditorAssetInterface::GetCompileLog()
```

[Разбор связанной реализации](symbols-0735.md#sym-734026)

<a id="sym-736806"></a>

## IRigVMEditorAssetInterface::HandleReportFromCompiler

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 362 · prototype

```
UE_API void IRigVMEditorAssetInterface::HandleReportFromCompiler(EMessageSeverity::Type InSeverity,UObject * InSubject,const FString & InMessage)
```

[Разбор связанной реализации](symbols-0734.md#sym-733937)

<a id="sym-736807"></a>

## IRigVMEditorAssetInterface::GetDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 366 · prototype

```
UE_API TArray<IRigVMEditorAssetInterface * > IRigVMEditorAssetInterface::GetDependencies(bool bRecursive=false) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733972)

Комментарий исходника

```
Returns a list of dependencies of this blueprint.
Dependencies are blueprints that contain functions used in this blueprint
```

<a id="sym-736808"></a>

## IRigVMEditorAssetInterface::GetDependentAssets

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 372 · prototype

```
UE_API TArray<FAssetData> IRigVMEditorAssetInterface::GetDependentAssets() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733973)

Комментарий исходника

```
Returns a list of dependents as unresolved soft object pointers.
A dependent is a blueprint which uses a function defined in this blueprint.
This function is not recursive, since it avoids opening the asset.
Use GetDependentBlueprints as an alternative.
```

<a id="sym-736809"></a>

## IRigVMEditorAssetInterface::GetDependentResolvedAssets

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 378 · prototype

```
UE_API TArray<IRigVMEditorAssetInterface * > IRigVMEditorAssetInterface::GetDependentResolvedAssets(bool bRecursive=false,bool bOnlyLoaded=false) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733974)

Комментарий исходника

```
Returns a list of dependents as resolved blueprints.
A dependent is a blueprint which uses a function defined in this blueprint.
If bOnlyLoaded is false, this function loads the dependent assets and can introduce a large cost
depending on the size / count of assets in the project.
```

<a id="sym-736810"></a>

## IRigVMEditorAssetInterface::BroadcastRefreshEditor

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 380 · prototype

```
UE_API void IRigVMEditorAssetInterface::BroadcastRefreshEditor()
```

[Разбор связанной реализации](symbols-0734.md#sym-733975)

<a id="sym-736811"></a>

## IRigVMEditorAssetInterface::OnRefreshEditor

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 381 · function

```
FOnRigVMRefreshEditorEvent & IRigVMEditorAssetInterface::OnRefreshEditor()
```

Границы Ctags · строки 381–381

```
381 Возвращает RefreshEditorEvent
```

<a id="sym-736812"></a>

## IRigVMEditorAssetInterface::OnRequestInspectMemoryStorage

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 383 · prototype

```
UE_API FOnRigVMRequestInspectMemoryStorage & IRigVMEditorAssetInterface::OnRequestInspectMemoryStorage()
```

[Разбор связанной реализации](symbols-0734.md#sym-733976)

<a id="sym-736813"></a>

## IRigVMEditorAssetInterface::RequestInspectMemoryStorage

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 384 · prototype

```
UE_API void IRigVMEditorAssetInterface::RequestInspectMemoryStorage(const TArray<FRigVMMemoryStorageStruct * > & InMemoryStorageStructs) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733977)

<a id="sym-736814"></a>

## IRigVMEditorAssetInterface::OnPostEditChangeChainProperty

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 386 · function

```
FOnRigVMPostEditChangeChainProperty & IRigVMEditorAssetInterface::OnPostEditChangeChainProperty()
```

Границы Ctags · строки 386–386

```
386 Возвращает PostEditChangeChainPropertyEvent
```

<a id="sym-736815"></a>

## IRigVMEditorAssetInterface::BroadcastPostEditChangeChainProperty

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 387 · prototype

```
UE_API void IRigVMEditorAssetInterface::BroadcastPostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

[Разбор связанной реализации](symbols-0735.md#sym-734021)

<a id="sym-736816"></a>

## IRigVMEditorAssetInterface::MarkAssetAsStructurallyModified

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 388 · prototype

```
void IRigVMEditorAssetInterface::MarkAssetAsStructurallyModified(bool bSkipDirtyAssetStatus=false)
```

Явное объявление · строки 388–388

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736817"></a>

## IRigVMEditorAssetInterface::MarkAssetAsModified

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 389 · prototype

```
void IRigVMEditorAssetInterface::MarkAssetAsModified(FPropertyChangedEvent PropertyChangedEvent=FPropertyChangedEvent (nullptr))
```

Явное объявление · строки 389–389

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736818"></a>

## IRigVMEditorAssetInterface::GetDefaultModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 391 · prototype

```
UE_API URigVMGraph * IRigVMEditorAssetInterface::GetDefaultModel() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733947)

<a id="sym-736819"></a>

## IRigVMEditorAssetInterface::GetUberGraphs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 392 · prototype

```
TArray<TObjectPtr<UEdGraph>> & IRigVMEditorAssetInterface::GetUberGraphs()
```

Явное объявление · строки 392–392

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736820"></a>

## IRigVMEditorAssetInterface::GetUberGraphs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 393 · function

```
const TArray<TObjectPtr<UEdGraph>> & IRigVMEditorAssetInterface::GetUberGraphs() const
```

Границы Ctags · строки 393–393

```
393 Возвращает const_cast<IRigVMEditorAssetInterface*>(this)->GetUberGraphs()
```

<a id="sym-736821"></a>

## IRigVMEditorAssetInterface::SetProfilingEnabled

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 396 · prototype

```
UE_API void IRigVMEditorAssetInterface::SetProfilingEnabled(const bool bEnabled)
```

[Разбор связанной реализации](symbols-0735.md#sym-734022)

Комментарий исходника

```
Enables or disables profiling for this asset
```

<a id="sym-736822"></a>

## IRigVMEditorAssetInterface::GetRequiredPlugins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 399 · prototype

```
const TArray<FString> & IRigVMEditorAssetInterface::GetRequiredPlugins(bool bRefresh=true) const
```

Явное объявление · строки 399–399

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736823"></a>

## IRigVMEditorAssetInterface::GetLastEditedDocuments

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 400 · prototype

```
TArray<struct FEditedDocumentInfo> & IRigVMEditorAssetInterface::GetLastEditedDocuments()
```

Явное объявление · строки 400–400

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736824"></a>

## IRigVMEditorAssetInterface::GetVariablesPropertyBag

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 401 · prototype

```
FRigVMPropertyBag * IRigVMEditorAssetInterface::GetVariablesPropertyBag()
```

Явное объявление · строки 401–401

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736825"></a>

## IRigVMEditorAssetInterface::GetAssetVariant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 403 · prototype

```
FRigVMVariant & IRigVMEditorAssetInterface::GetAssetVariant()
```

Явное объявление · строки 403–403

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736826"></a>

## IRigVMEditorAssetInterface::GetAssetVariant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 404 · function

```
const FRigVMVariant & IRigVMEditorAssetInterface::GetAssetVariant() const
```

Границы Ctags · строки 404–404

```
404 Возвращает const_cast<IRigVMEditorAssetInterface*>(this)->GetAssetVariant()
```

<a id="sym-736827"></a>

## IRigVMEditorAssetInterface::GetAssetVariantRef

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 405 · prototype

```
FRigVMVariantRef IRigVMEditorAssetInterface::GetAssetVariantRef() const
```

Явное объявление · строки 405–405

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736828"></a>

## IRigVMEditorAssetInterface::SetAssetStatus

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 406 · prototype

```
void IRigVMEditorAssetInterface::SetAssetStatus(const ERigVMAssetStatus & InStatus)
```

Явное объявление · строки 406–406

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736829"></a>

## IRigVMEditorAssetInterface::IRigVMEditorAssetInterface

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 409 · function

```
IRigVMEditorAssetInterface::IRigVMEditorAssetInterface()
```

AST · строки 409–409

```
409 Пустое тело функции.
```

<a id="sym-736830"></a>

## IRigVMEditorAssetInterface::IRigVMEditorAssetInterface

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 410 · prototype

```
UE_API IRigVMEditorAssetInterface::IRigVMEditorAssetInterface(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0734.md#sym-733863)

<a id="sym-736831"></a>

## IRigVMEditorAssetInterface::GetPublicGraphFunctions

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 412 · prototype

```
const TArray<FRigVMGraphFunctionHeader> & IRigVMEditorAssetInterface::GetPublicGraphFunctions() const
```

Явное объявление · строки 412–412

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736832"></a>

## IRigVMEditorAssetInterface::SetPublicGraphFunctions

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 413 · prototype

```
void IRigVMEditorAssetInterface::SetPublicGraphFunctions(const TArray<FRigVMGraphFunctionHeader> & InHeaders)
```

Явное объявление · строки 413–413

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736833"></a>

## IRigVMEditorAssetInterface::RemovePinWatch

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 415 · prototype

```
void IRigVMEditorAssetInterface::RemovePinWatch(UEdGraphPin * InPin)
```

Явное объявление · строки 415–415

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736834"></a>

## IRigVMEditorAssetInterface::ClearPinWatches

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 416 · prototype

```
void IRigVMEditorAssetInterface::ClearPinWatches()
```

Явное объявление · строки 416–416

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736835"></a>

## IRigVMEditorAssetInterface::ForeachPinWatch

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 417 · prototype

```
void IRigVMEditorAssetInterface::ForeachPinWatch(TFunctionRef<void (UEdGraphPin *)> Task)
```

Явное объявление · строки 417–417

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736836"></a>

## IRigVMEditorAssetInterface::GetRigVMGeneratedClassPrototype

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 420 · prototype

```
UClass * IRigVMEditorAssetInterface::GetRigVMGeneratedClassPrototype() const
```

Явное объявление · строки 420–420

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736837"></a>

## IRigVMEditorAssetInterface::GetDefaultsObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 421 · prototype

```
UObject * IRigVMEditorAssetInterface::GetDefaultsObject()
```

Явное объявление · строки 421–421

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736838"></a>

## IRigVMEditorAssetInterface::SetObjectBeingDebuggedSuper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 422 · prototype

```
void IRigVMEditorAssetInterface::SetObjectBeingDebuggedSuper(UObject * NewObject)
```

Явное объявление · строки 422–422

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736839"></a>

## IRigVMEditorAssetInterface::SetUberGraphs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 423 · prototype

```
void IRigVMEditorAssetInterface::SetUberGraphs(const TArray<TObjectPtr<UEdGraph>> & InGraphs)
```

Явное объявление · строки 423–423

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736840"></a>

## IRigVMEditorAssetInterface::PostTransactedSuper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 424 · prototype

```
void IRigVMEditorAssetInterface::PostTransactedSuper(const FTransactionObjectEvent & TransactionEvent)
```

Явное объявление · строки 424–424

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736841"></a>

## IRigVMEditorAssetInterface::ReplaceDeprecatedNodesSuper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 425 · prototype

```
void IRigVMEditorAssetInterface::ReplaceDeprecatedNodesSuper()
```

Явное объявление · строки 425–425

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736842"></a>

## IRigVMEditorAssetInterface::PreDuplicateSuper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 426 · prototype

```
void IRigVMEditorAssetInterface::PreDuplicateSuper(FObjectDuplicationParameters & DupParams)
```

Явное объявление · строки 426–426

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736843"></a>

## IRigVMEditorAssetInterface::PostDuplicateSuper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 427 · prototype

```
void IRigVMEditorAssetInterface::PostDuplicateSuper(bool bDuplicateForPIE)
```

Явное объявление · строки 427–427

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736844"></a>

## IRigVMEditorAssetInterface::GetAssetRegistryTagsSuper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 428 · prototype

```
void IRigVMEditorAssetInterface::GetAssetRegistryTagsSuper(FAssetRegistryTagsContext Context) const
```

Явное объявление · строки 428–428

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736845"></a>

## IRigVMEditorAssetInterface::RequiresForceLoadMembersSuper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 429 · prototype

```
bool IRigVMEditorAssetInterface::RequiresForceLoadMembersSuper(UObject * InObject) const
```

Явное объявление · строки 429–429

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736846"></a>

## IRigVMEditorAssetInterface::GetExternalVariables

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 430 · prototype

```
TArray<FRigVMExternalVariable> IRigVMEditorAssetInterface::GetExternalVariables(bool bFallbackToBlueprint) const
```

Явное объявление · строки 430–430

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736847"></a>

## IRigVMEditorAssetInterface::GetVariableDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 431 · prototype

```
FString IRigVMEditorAssetInterface::GetVariableDefaultValue(const FName & InName,bool bFromDebuggedObject) const
```

Явное объявление · строки 431–431

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736848"></a>

## IRigVMEditorAssetInterface::GetRigVMExtendedExecuteContext

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 432 · prototype

```
FRigVMExtendedExecuteContext * IRigVMEditorAssetInterface::GetRigVMExtendedExecuteContext()
```

Явное объявление · строки 432–432

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736849"></a>

## IRigVMEditorAssetInterface::PreCompile

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 433 · prototype

```
void IRigVMEditorAssetInterface::PreCompile()
```

Явное объявление · строки 433–433

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736850"></a>

## IRigVMEditorAssetInterface::GetUserDefinedStructGuidToPathName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 434 · prototype

```
TMap<FString,FSoftObjectPath> & IRigVMEditorAssetInterface::GetUserDefinedStructGuidToPathName(bool bFromCDO)
```

Явное объявление · строки 434–434

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736851"></a>

## IRigVMEditorAssetInterface::GetUserDefinedStructGuidToPathName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 435 · function

```
const TMap<FString,FSoftObjectPath> & IRigVMEditorAssetInterface::GetUserDefinedStructGuidToPathName(bool bFromCDO) const
```

Границы Ctags · строки 435–435

```
435 Возвращает const_cast<IRigVMEditorAssetInterface*>(this)->GetUserDefinedStructGuidToPathName(bFromCDO)
```

<a id="sym-736852"></a>

## IRigVMEditorAssetInterface::GetUserDefinedEnumToPathName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 436 · prototype

```
TMap<FString,FSoftObjectPath> & IRigVMEditorAssetInterface::GetUserDefinedEnumToPathName(bool bFromCDO)
```

Явное объявление · строки 436–436

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736853"></a>

## IRigVMEditorAssetInterface::GetUserDefinedEnumToPathName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 437 · function

```
const TMap<FString,FSoftObjectPath> & IRigVMEditorAssetInterface::GetUserDefinedEnumToPathName(bool bFromCDO) const
```

Границы Ctags · строки 437–437

```
437 Возвращает const_cast<IRigVMEditorAssetInterface*>(this)->GetUserDefinedEnumToPathName(bFromCDO)
```

<a id="sym-736854"></a>

## IRigVMEditorAssetInterface::GetUserDefinedTypesInUse

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 438 · prototype

```
TSet<TObjectPtr<UObject>> & IRigVMEditorAssetInterface::GetUserDefinedTypesInUse(bool bFromCDO)
```

Явное объявление · строки 438–438

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736855"></a>

## IRigVMEditorAssetInterface::GetCurrentMessageLog

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 439 · prototype

```
FCompilerResultsLog * IRigVMEditorAssetInterface::GetCurrentMessageLog() const
```

Явное объявление · строки 439–439

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736856"></a>

## IRigVMEditorAssetInterface::GetDebugInfo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 440 · prototype

```
FRigVMDebugInfo & IRigVMEditorAssetInterface::GetDebugInfo()
```

Явное объявление · строки 440–440

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736857"></a>

## IRigVMEditorAssetInterface::GetFunctionLibraryEdGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 441 · prototype

```
TObjectPtr<URigVMEdGraph> & IRigVMEditorAssetInterface::GetFunctionLibraryEdGraph()
```

Явное объявление · строки 441–441

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736858"></a>

## IRigVMEditorAssetInterface::GetFunctionLibraryEdGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 442 · function

```
const TObjectPtr<URigVMEdGraph> & IRigVMEditorAssetInterface::GetFunctionLibraryEdGraph() const
```

Границы Ctags · строки 442–442

```
442 Возвращает const_cast<IRigVMEditorAssetInterface*>(this)->GetFunctionLibraryEdGraph()
```

<a id="sym-736859"></a>

## IRigVMEditorAssetInterface::GetFunctionGraphs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 443 · prototype

```
TArray<TObjectPtr<UEdGraph>> & IRigVMEditorAssetInterface::GetFunctionGraphs()
```

Явное объявление · строки 443–443

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736860"></a>

## IRigVMEditorAssetInterface::GetFunctionGraphs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 444 · function

```
const TArray<TObjectPtr<UEdGraph>> & IRigVMEditorAssetInterface::GetFunctionGraphs() const
```

Границы Ctags · строки 444–444

```
444 Возвращает const_cast<IRigVMEditorAssetInterface*>(this)->GetFunctionGraphs()
```

<a id="sym-736861"></a>

## IRigVMEditorAssetInterface::IsReferencedObjectPathsStored

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 445 · prototype

```
bool & IRigVMEditorAssetInterface::IsReferencedObjectPathsStored()
```

Явное объявление · строки 445–445

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736862"></a>

## IRigVMEditorAssetInterface::SetReferencedObjectPathsStored

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 446 · function

```
void IRigVMEditorAssetInterface::SetReferencedObjectPathsStored(bool bValue)
```

AST · строки 446–446

```
446 Записывает в IsReferencedObjectPathsStored() значение bValue
```

<a id="sym-736863"></a>

## IRigVMEditorAssetInterface::GetReferencedObjectPaths

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 447 · prototype

```
TArray<FSoftObjectPath> & IRigVMEditorAssetInterface::GetReferencedObjectPaths()
```

Явное объявление · строки 447–447

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736864"></a>

## IRigVMEditorAssetInterface::GetSupportedEventNames

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 448 · prototype

```
TArray<FName> & IRigVMEditorAssetInterface::GetSupportedEventNames()
```

Явное объявление · строки 448–448

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736865"></a>

## IRigVMEditorAssetInterface::UpdateSupportedEventNames

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 449 · prototype

```
void IRigVMEditorAssetInterface::UpdateSupportedEventNames()
```

Явное объявление · строки 449–449

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736866"></a>

## IRigVMEditorAssetInterface::GetFunctionReferenceNodeData

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 450 · prototype

```
TArray<FRigVMReferenceNodeData> & IRigVMEditorAssetInterface::GetFunctionReferenceNodeData()
```

Явное объявление · строки 450–450

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736867"></a>

## IRigVMEditorAssetInterface::NotifyGraphRenamedSuper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 451 · prototype

```
void IRigVMEditorAssetInterface::NotifyGraphRenamedSuper(class UEdGraph * Graph,FName OldName,FName NewName)
```

Явное объявление · строки 451–451

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736868"></a>

## IRigVMEditorAssetInterface::CreateRigVMHostSuper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 452 · prototype

```
URigVMHost * IRigVMEditorAssetInterface::CreateRigVMHostSuper(UObject * InOuter,FName InName=NAME_None,EObjectFlags InFlags=RF_NoFlags)
```

Явное объявление · строки 452–452

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736869"></a>

## IRigVMEditorAssetInterface::AddUbergraphPage

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 453 · prototype

```
void IRigVMEditorAssetInterface::AddUbergraphPage(URigVMEdGraph * RigVMEdGraph)
```

Явное объявление · строки 453–453

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736870"></a>

## IRigVMEditorAssetInterface::AddLastEditedDocument

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 454 · prototype

```
void IRigVMEditorAssetInterface::AddLastEditedDocument(URigVMEdGraph * RigVMEdGraph)
```

Явное объявление · строки 454–454

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736871"></a>

## IRigVMEditorAssetInterface::Compile

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 455 · prototype

```
void IRigVMEditorAssetInterface::Compile()
```

Явное объявление · строки 455–455

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736872"></a>

## IRigVMEditorAssetInterface::CompileBlueprint

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 456 · prototype

```
FCompilerResultsLog IRigVMEditorAssetInterface::CompileBlueprint()
```

Явное объявление · строки 456–456

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736873"></a>

## IRigVMEditorAssetInterface::PostEditChangeBlueprintActors

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 457 · prototype

```
void IRigVMEditorAssetInterface::PostEditChangeBlueprintActors()
```

Явное объявление · строки 457–457

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736874"></a>

## IRigVMEditorAssetInterface::SplitAssetVariant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 458 · prototype

```
bool IRigVMEditorAssetInterface::SplitAssetVariant()
```

Явное объявление · строки 458–458

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736875"></a>

## IRigVMEditorAssetInterface::JoinAssetVariant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 459 · prototype

```
bool IRigVMEditorAssetInterface::JoinAssetVariant(const FGuid & InGuid)
```

Явное объявление · строки 459–459

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736876"></a>

## IRigVMEditorAssetInterface::GetMatchingVariants

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 460 · prototype

```
TArray<FRigVMVariantRef> IRigVMEditorAssetInterface::GetMatchingVariants() const
```

Явное объявление · строки 460–460

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736877"></a>

## IRigVMEditorAssetInterface::SerializeSuper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 461 · prototype

```
void IRigVMEditorAssetInterface::SerializeSuper(FArchive & Ar)
```

Явное объявление · строки 461–461

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736878"></a>

## IRigVMEditorAssetInterface::PostSerialize

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 462 · prototype

```
void IRigVMEditorAssetInterface::PostSerialize(FArchive & Ar)
```

Явное объявление · строки 462–462

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736879"></a>

## IRigVMEditorAssetInterface::CollectExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 466 · prototype

```
UE_API void IRigVMEditorAssetInterface::CollectExternalDependencies(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const FRigVMClient * InClient) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733869)

Комментарий исходника

```
Interface to URigVMExternalDependencyManager
```

<a id="sym-736880"></a>

## IRigVMEditorAssetInterface::CollectExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 467 · prototype

```
UE_API void IRigVMEditorAssetInterface::CollectExternalDependencies(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const FRigVMGraphFunctionStore * InFunctionStore) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733870)

<a id="sym-736881"></a>

## IRigVMEditorAssetInterface::CollectExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 468 · prototype

```
UE_API void IRigVMEditorAssetInterface::CollectExternalDependencies(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const FRigVMGraphFunctionData * InFunction) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733871)

<a id="sym-736882"></a>

## IRigVMEditorAssetInterface::CollectExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 469 · prototype

```
UE_API void IRigVMEditorAssetInterface::CollectExternalDependencies(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const FRigVMGraphFunctionHeader * InHeader) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733872)

<a id="sym-736883"></a>

## IRigVMEditorAssetInterface::CollectExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 470 · prototype

```
UE_API void IRigVMEditorAssetInterface::CollectExternalDependencies(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const FRigVMFunctionCompilationData * InCompilationData) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733873)

<a id="sym-736884"></a>

## IRigVMEditorAssetInterface::CollectExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 471 · prototype

```
UE_API void IRigVMEditorAssetInterface::CollectExternalDependencies(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const URigVMGraph * InGraph) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733874)

<a id="sym-736885"></a>

## IRigVMEditorAssetInterface::CollectExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 472 · prototype

```
UE_API void IRigVMEditorAssetInterface::CollectExternalDependencies(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const URigVMNode * InNode) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733875)

<a id="sym-736886"></a>

## IRigVMEditorAssetInterface::CollectExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 473 · prototype

```
UE_API void IRigVMEditorAssetInterface::CollectExternalDependencies(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const URigVMPin * InPin) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733876)

<a id="sym-736887"></a>

## IRigVMEditorAssetInterface::CollectExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 474 · prototype

```
UE_API void IRigVMEditorAssetInterface::CollectExternalDependencies(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const UStruct * InStruct) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733877)

<a id="sym-736888"></a>

## IRigVMEditorAssetInterface::CollectExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 475 · prototype

```
UE_API void IRigVMEditorAssetInterface::CollectExternalDependencies(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const UEnum * InEnum) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733878)

<a id="sym-736889"></a>

## IRigVMEditorAssetInterface::CollectExternalDependenciesForCPPTypeObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 476 · prototype

```
UE_API void IRigVMEditorAssetInterface::CollectExternalDependenciesForCPPTypeObject(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const UObject * InObject) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733879)

<a id="sym-736890"></a>

## IRigVMEditorAssetInterface::CommonInitialization

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 479 · prototype

```
UE_API void IRigVMEditorAssetInterface::CommonInitialization(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0734.md#sym-733880)

<a id="sym-736891"></a>

## IRigVMEditorAssetInterface::InitializeModelIfRequired

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 481 · prototype

```
UE_API void IRigVMEditorAssetInterface::InitializeModelIfRequired(bool bRecompileVM=true)
```

[Разбор связанной реализации](symbols-0734.md#sym-733881)

<a id="sym-736892"></a>

## IRigVMEditorAssetInterface::SerializeImpl

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 484 · prototype

```
UE_API void IRigVMEditorAssetInterface::SerializeImpl(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0734.md#sym-733914)

<a id="sym-736893"></a>

## IRigVMEditorAssetInterface::PreSave

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 488 · prototype

```
UE_API void IRigVMEditorAssetInterface::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0734.md#sym-733916)

<a id="sym-736894"></a>

## IRigVMEditorAssetInterface::PostLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 489 · prototype

```
UE_API void IRigVMEditorAssetInterface::PostLoad()
```

[Разбор связанной реализации](symbols-0734.md#sym-733917)

<a id="sym-736895"></a>

## IRigVMEditorAssetInterface::DeclareConstructClasses

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 490 · prototype

```
UE_API void IRigVMEditorAssetInterface::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-0734.md#sym-733918)

<a id="sym-736896"></a>

## IRigVMEditorAssetInterface::IsPostLoadThreadSafe

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 491 · function

```
bool IRigVMEditorAssetInterface::IsPostLoadThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 491–491

```
491 Возвращает false
```

<a id="sym-736897"></a>

## IRigVMEditorAssetInterface::PostTransacted

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 492 · prototype

```
UE_API void IRigVMEditorAssetInterface::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0734.md#sym-733979)

<a id="sym-736898"></a>

## IRigVMEditorAssetInterface::ReplaceDeprecatedNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 493 · prototype

```
UE_API void IRigVMEditorAssetInterface::ReplaceDeprecatedNodes()
```

[Разбор связанной реализации](symbols-0734.md#sym-733981)

<a id="sym-736899"></a>

## IRigVMEditorAssetInterface::PreDuplicate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 494 · prototype

```
UE_API void IRigVMEditorAssetInterface::PreDuplicate(FObjectDuplicationParameters & DupParams)
```

[Разбор связанной реализации](symbols-0734.md#sym-733982)

<a id="sym-736900"></a>

## IRigVMEditorAssetInterface::PostDuplicate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 495 · prototype

```
UE_API void IRigVMEditorAssetInterface::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0734.md#sym-733985)

<a id="sym-736901"></a>

## IRigVMEditorAssetInterface::GetAssetRegistryTags

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 496 · prototype

```
UE_API void IRigVMEditorAssetInterface::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733986)

<a id="sym-736902"></a>

## IRigVMEditorAssetInterface::RequiresForceLoadMembers

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 499 · prototype

```
UE_API bool IRigVMEditorAssetInterface::RequiresForceLoadMembers(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733884)

<a id="sym-736903"></a>

## IRigVMEditorAssetInterface::PostEditChangeChainProperty

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 502 · prototype

```
UE_API void IRigVMEditorAssetInterface::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0734.md#sym-733885)

Комментарий исходника

```
UObject interface
```

<a id="sym-736904"></a>

## IRigVMEditorAssetInterface::GetPreloadDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 504 · prototype

```
UE_API void IRigVMEditorAssetInterface::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-0734.md#sym-733886)

Комментарий исходника

```
Called during cooking. Must return all objects that will be Preload()ed when this is serialized at load time.
```

<a id="sym-736905"></a>

## IRigVMEditorAssetInterface::GetEditorObjectForRigVMGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 507 · prototype

```
UE_API UObject * IRigVMEditorAssetInterface::GetEditorObjectForRigVMGraph(const URigVMGraph * InVMGraph) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733887)

Комментарий исходника

```
--- IRigVMClientHost interface Start---
```

<a id="sym-736906"></a>

## IRigVMEditorAssetInterface::GetRigVMGraphForEditorObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 508 · prototype

```
UE_API URigVMGraph * IRigVMEditorAssetInterface::GetRigVMGraphForEditorObject(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733888)

<a id="sym-736907"></a>

## IRigVMEditorAssetInterface::HandleRigVMGraphAdded

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 509 · prototype

```
UE_API void IRigVMEditorAssetInterface::HandleRigVMGraphAdded(const FRigVMClient * InClient,const FString & InNodePath)
```

[Разбор связанной реализации](symbols-0734.md#sym-733889)

<a id="sym-736908"></a>

## IRigVMEditorAssetInterface::HandleRigVMGraphRemoved

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 510 · prototype

```
UE_API void IRigVMEditorAssetInterface::HandleRigVMGraphRemoved(const FRigVMClient * InClient,const FString & InNodePath)
```

[Разбор связанной реализации](symbols-0734.md#sym-733890)

<a id="sym-736909"></a>

## IRigVMEditorAssetInterface::HandleRigVMGraphRenamed

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 511 · prototype

```
UE_API void IRigVMEditorAssetInterface::HandleRigVMGraphRenamed(const FRigVMClient * InClient,const FString & InOldNodePath,const FString & InNewNodePath)
```

[Разбор связанной реализации](symbols-0734.md#sym-733891)

<a id="sym-736910"></a>

## IRigVMEditorAssetInterface::HandleConfigureRigVMController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 512 · prototype

```
UE_API void IRigVMEditorAssetInterface::HandleConfigureRigVMController(const FRigVMClient * InClient,URigVMController * InControllerToConfigure)
```

[Разбор связанной реализации](symbols-0734.md#sym-733892)

<a id="sym-736911"></a>

## IRigVMEditorAssetInterface::GenerateUserDefinedDependenciesData

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 515 · prototype

```
UE_API void IRigVMEditorAssetInterface::GenerateUserDefinedDependenciesData(FRigVMExtendedExecuteContext & Context)
```

[Разбор связанной реализации](symbols-0734.md#sym-733923)

<a id="sym-736912"></a>

## IRigVMEditorAssetInterface::RefreshAllModels

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 523 · prototype

```
UE_API void IRigVMEditorAssetInterface::RefreshAllModels(ERigVMLoadType InLoadType=ERigVMLoadType::PostLoad)
```

[Разбор связанной реализации](symbols-0734.md#sym-733935)

Комментарий исходника

```
this is needed since even after load
model data can change while the RigVM BP is not opened
for example, if a user defined struct changed after BP load,
any pin that references the struct needs to be regenerated
```

<a id="sym-736913"></a>

## IRigVMEditorAssetInterface::OnRigVMRegistryChanged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 527 · prototype

```
UE_API void IRigVMEditorAssetInterface::OnRigVMRegistryChanged()
```

[Разбор связанной реализации](symbols-0734.md#sym-733936)

Комментарий исходника

```
RigVMRegistry changes can be triggered when new user defined types(structs/enums) are added/removed
in which case we have to refresh the model
```

<a id="sym-736914"></a>

## IRigVMEditorAssetInterface::RequestRigVMInit

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 529 · prototype

```
UE_API void IRigVMEditorAssetInterface::RequestRigVMInit() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733944)

<a id="sym-736915"></a>

## IRigVMEditorAssetInterface::GetOrCreateLocalFunctionLibrary

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 532 · prototype

```
UE_API URigVMFunctionLibrary * IRigVMEditorAssetInterface::GetOrCreateLocalFunctionLibrary(bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0734.md#sym-733950)

<a id="sym-736916"></a>

## IRigVMEditorAssetInterface::AddModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 534 · prototype

```
UE_API URigVMGraph * IRigVMEditorAssetInterface::AddModel(FString InName=TEXT ("Rig Graph"),bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0734.md#sym-733951)

<a id="sym-736917"></a>

## IRigVMEditorAssetInterface::RemoveModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 536 · prototype

```
UE_API bool IRigVMEditorAssetInterface::RemoveModel(FString InName=TEXT ("Rig Graph"),bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0734.md#sym-733952)

<a id="sym-736918"></a>

## IRigVMEditorAssetInterface::OnGetFocusedGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 538 · prototype

```
UE_API FRigVMGetFocusedGraph & IRigVMEditorAssetInterface::OnGetFocusedGraph()
```

[Разбор связанной реализации](symbols-0734.md#sym-733953)

<a id="sym-736919"></a>

## IRigVMEditorAssetInterface::OnGetFocusedGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 539 · prototype

```
UE_API const FRigVMGetFocusedGraph & IRigVMEditorAssetInterface::OnGetFocusedGraph() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733954)

<a id="sym-736920"></a>

## IRigVMEditorAssetInterface::GeneratePythonCommands

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 542 · prototype

```
UE_API TArray<FString> IRigVMEditorAssetInterface::GeneratePythonCommands()
```

[Разбор связанной реализации](symbols-0734.md#sym-733962)

<a id="sym-736921"></a>

## IRigVMEditorAssetInterface::GeneratePythonContextCommands

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 543 · prototype

```
TArray<FString> IRigVMEditorAssetInterface::GeneratePythonContextCommands(const FString InNewBlueprintName,bool bCreateAsset)
```

Явное объявление · строки 543–543

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736922"></a>

## IRigVMEditorAssetInterface::SetupPinRedirectorsForBackwardsCompatibility

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 545 · function

```
void IRigVMEditorAssetInterface::SetupPinRedirectorsForBackwardsCompatibility()
```

Границы Ctags · строки 545–545

```
545 Пустое тело функции.
```

<a id="sym-736923"></a>

## IRigVMEditorAssetInterface::IsFunctionPublic

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 549 · prototype

```
UE_API bool IRigVMEditorAssetInterface::IsFunctionPublic(const FName & InFunctionName) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733970)

<a id="sym-736924"></a>

## IRigVMEditorAssetInterface::MarkFunctionPublic

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 550 · prototype

```
UE_API void IRigVMEditorAssetInterface::MarkFunctionPublic(const FName & InFunctionName,bool bIsPublic=true)
```

[Разбор связанной реализации](symbols-0734.md#sym-733971)

<a id="sym-736925"></a>

## IRigVMEditorAssetInterface::RenameGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 552 · prototype

```
UE_API void IRigVMEditorAssetInterface::RenameGraph(const FString & InNodePath,const FName & InNewName)
```

[Разбор связанной реализации](symbols-0735.md#sym-734031)

<a id="sym-736926"></a>

## IRigVMEditorAssetInterface::GetExternalDependenciesForCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 558 · prototype

```
UE_API TArray<FRigVMExternalDependency> IRigVMEditorAssetInterface::GetExternalDependenciesForCategory(const FName & InCategory) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733964)

<a id="sym-736927"></a>

## IRigVMEditorAssetInterface::OnRequestInspectObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 563 · function

```
FOnRigVMRequestInspectObject & IRigVMEditorAssetInterface::OnRequestInspectObject()
```

Границы Ctags · строки 563–563

```
563 Возвращает OnRequestInspectObjectEvent
```

<a id="sym-736928"></a>

## IRigVMEditorAssetInterface::RequestInspectObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 564 · function

```
void IRigVMEditorAssetInterface::RequestInspectObject(const TArray<UObject * > & InObjects)
```

Передаёт управление OnRequestInspectObjectEvent.Broadcast с аргументами InObjects. Сам вызов записан как отдельная инструкция.

AST · строки 564–564

```
564 Вызывает OnRequestInspectObjectEvent.Broadcast(InObjects)
```

<a id="sym-736929"></a>

## IRigVMEditorAssetInterface::GetTemplateModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 568 · prototype

```
UE_API URigVMGraph * IRigVMEditorAssetInterface::GetTemplateModel(bool bIsFunctionLibrary=false)
```

[Разбор связанной реализации](symbols-0734.md#sym-733966)

<a id="sym-736930"></a>

## IRigVMEditorAssetInterface::GetTemplateController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 569 · prototype

```
UE_API URigVMController * IRigVMEditorAssetInterface::GetTemplateController(bool bIsFunctionLibrary=false)
```

[Разбор связанной реализации](symbols-0734.md#sym-733967)

<a id="sym-736931"></a>

## IRigVMEditorAssetInterface::RebuildGraphFromModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 583 · prototype

```
UE_API void IRigVMEditorAssetInterface::RebuildGraphFromModel()
```

[Разбор связанной реализации](symbols-0734.md#sym-733997)

<a id="sym-736932"></a>

## IRigVMEditorAssetInterface::CreateRigVMHostImpl

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 585 · prototype

```
UE_API URigVMHost * IRigVMEditorAssetInterface::CreateRigVMHostImpl()
```

[Разбор связанной реализации](symbols-0734.md#sym-733990)

<a id="sym-736933"></a>

## IRigVMEditorAssetInterface::GetAvailableRigVMStructs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 587 · prototype

```
UE_API TArray<UStruct * > IRigVMEditorAssetInterface::GetAvailableRigVMStructs() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733991)

<a id="sym-736934"></a>

## IRigVMEditorAssetInterface::GetAssetVariantRefImpl

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 589 · prototype

```
UE_API FRigVMVariantRef IRigVMEditorAssetInterface::GetAssetVariantRefImpl() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733992)

<a id="sym-736935"></a>

## IRigVMEditorAssetInterface::SplitAssetVariantImpl

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 592 · prototype

```
UE_API bool IRigVMEditorAssetInterface::SplitAssetVariantImpl()
```

[Разбор связанной реализации](symbols-0734.md#sym-733993)

Комментарий исходника

```
Resets the asset's guid to a new one and splits it from the former variant set
```

<a id="sym-736936"></a>

## IRigVMEditorAssetInterface::JoinAssetVariantImpl

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 595 · prototype

```
UE_API bool IRigVMEditorAssetInterface::JoinAssetVariantImpl(const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-0734.md#sym-733994)

Комментарий исходника

```
Merges the asset's guid with a provided one to join the variant set
```

<a id="sym-736937"></a>

## IRigVMEditorAssetInterface::GetMatchingVariantsImpl

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 597 · prototype

```
UE_API TArray<FRigVMVariantRef> IRigVMEditorAssetInterface::GetMatchingVariantsImpl() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733995)

<a id="sym-736938"></a>

## IRigVMEditorAssetInterface::Notify

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 612 · prototype

```
UE_API void IRigVMEditorAssetInterface::Notify(ERigVMGraphNotifType InNotifType,UObject * InSubject)
```

[Разбор связанной реализации](symbols-0734.md#sym-733998)

<a id="sym-736939"></a>

## IRigVMEditorAssetInterface::HandleModifiedEvent

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 613 · prototype

```
UE_API void IRigVMEditorAssetInterface::HandleModifiedEvent(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

[Разбор связанной реализации](symbols-0734.md#sym-733999)

<a id="sym-736940"></a>

## IRigVMEditorAssetInterface::OnChanged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 616 · function

```
FOnRigVMAssetChangedEvent & IRigVMEditorAssetInterface::OnChanged()
```

Границы Ctags · строки 616–616

```
616 Возвращает ChangedEvent
```

<a id="sym-736941"></a>

## IRigVMEditorAssetInterface::ReplaceFunctionIdentifiers

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 621 · prototype

```
UE_API void IRigVMEditorAssetInterface::ReplaceFunctionIdentifiers(const FString & OldFunctionHostPath,const FString & NewFunctionHostPath,const FString & OldFunctionLibraryPath,const FString & NewFunctionLibraryPath)
```

[Разбор связанной реализации](symbols-0734.md#sym-733983)

<a id="sym-736942"></a>

## IRigVMEditorAssetInterface::SuspendNotifications

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 626 · prototype

```
UE_API void IRigVMEditorAssetInterface::SuspendNotifications(bool bSuspendNotifs)
```

[Разбор связанной реализации](symbols-0735.md#sym-734002)

<a id="sym-736943"></a>

## IRigVMEditorAssetInterface::OnVariableDropped

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 628 · function

```
FOnRigVMVariableDroppedEvent & IRigVMEditorAssetInterface::OnVariableDropped()
```

Границы Ctags · строки 628–628

```
628 Возвращает VariableDroppedEvent
```

<a id="sym-736944"></a>

## IRigVMEditorAssetInterface::PathDomainSpecificContentOnLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 633 · function

```
void IRigVMEditorAssetInterface::PathDomainSpecificContentOnLoad()
```

AST · строки 633–633

```
633 Пустое тело функции.
```

<a id="sym-736945"></a>

## IRigVMEditorAssetInterface::PatchBoundVariables

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 634 · prototype

```
UE_API void IRigVMEditorAssetInterface::PatchBoundVariables()
```

[Разбор связанной реализации](symbols-0735.md#sym-734005)

<a id="sym-736946"></a>

## IRigVMEditorAssetInterface::PatchVariableNodesWithIncorrectType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 635 · prototype

```
UE_API void IRigVMEditorAssetInterface::PatchVariableNodesWithIncorrectType()
```

[Разбор связанной реализации](symbols-0735.md#sym-734006)

<a id="sym-736947"></a>

## IRigVMEditorAssetInterface::PatchParameterNodesOnLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 636 · function

```
void IRigVMEditorAssetInterface::PatchParameterNodesOnLoad()
```

AST · строки 636–636

```
636 Пустое тело функции.
```

<a id="sym-736948"></a>

## IRigVMEditorAssetInterface::PatchLinksWithCast

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 637 · prototype

```
UE_API void IRigVMEditorAssetInterface::PatchLinksWithCast()
```

[Разбор связанной реализации](symbols-0735.md#sym-734009)

<a id="sym-736949"></a>

## IRigVMEditorAssetInterface::GetBackwardsCompatibilityPublicFunctions

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 638 · prototype

```
UE_API void IRigVMEditorAssetInterface::GetBackwardsCompatibilityPublicFunctions(TArray<FName> & BackwardsCompatiblePublicFunctions,TMap<URigVMLibraryNode *,FRigVMGraphFunctionHeader> & OldHeaders)
```

[Разбор связанной реализации](symbols-0735.md#sym-734010)

<a id="sym-736950"></a>

## IRigVMEditorAssetInterface::CreateMemberVariablesOnLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 640 · prototype

```
UE_API void IRigVMEditorAssetInterface::CreateMemberVariablesOnLoad()
```

[Разбор связанной реализации](symbols-0735.md#sym-734003)

<a id="sym-736951"></a>

## IRigVMEditorAssetInterface::PatchVariableNodesOnLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 641 · prototype

```
UE_API void IRigVMEditorAssetInterface::PatchVariableNodesOnLoad()
```

[Разбор связанной реализации](symbols-0735.md#sym-734004)

<a id="sym-736952"></a>

## IRigVMEditorAssetInterface::RepairDuplicateVariableGuidsOnLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 652 · prototype

```
UE_API void IRigVMEditorAssetInterface::RepairDuplicateVariableGuidsOnLoad()
```

[Разбор связанной реализации](symbols-0735.md#sym-734008)

Комментарий исходника

```
[GuidDedupe] One-shot recovery for the corrupted-state where two member variables in the
bag ended up with identical FGuids (a real bug: AddHostMemberVariableFromExternal used to
accept whatever Guid the caller passed, so duplicate-paste of a variable carried the source's
Guid forward). Detect duplicates, regenerate Guids on later occurrences, and rewrite any
variable node that was pointing at the now-old Guid for the regenerated variable.
The Guid is the ground truth of variable identity; variable Name is used here ONLY as the
disambiguator at the point of corruption (i.e. "of the nodes referencing the duplicate Guid,
the ones whose Name pin equals the regenerated variable's name belonged to that variable").
Idempotent: detection scans (a TSet<FGuid> for the asset bag and one per graph) always run,
but no writes occur on a healthy asset and bDirtyDuringLoad is left untouched.
```

<a id="sym-736953"></a>

## IRigVMEditorAssetInterface::PropagateRuntimeSettingsFromBPToInstances

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 655 · prototype

```
UE_API void IRigVMEditorAssetInterface::PropagateRuntimeSettingsFromBPToInstances()
```

[Разбор связанной реализации](symbols-0735.md#sym-734011)

<a id="sym-736954"></a>

## IRigVMEditorAssetInterface::InitializeArchetypeInstances

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 656 · prototype

```
UE_API void IRigVMEditorAssetInterface::InitializeArchetypeInstances()
```

[Разбор связанной реализации](symbols-0735.md#sym-734012)

<a id="sym-736955"></a>

## IRigVMEditorAssetInterface::HandlePackageDone

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 658 · prototype

```
UE_API void IRigVMEditorAssetInterface::HandlePackageDone(const FEndLoadPackageContext & Context)
```

[Разбор связанной реализации](symbols-0734.md#sym-733919)

<a id="sym-736956"></a>

## IRigVMEditorAssetInterface::HandlePackageDone

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 660 · prototype

```
UE_API void IRigVMEditorAssetInterface::HandlePackageDone()
```

[Разбор связанной реализации](symbols-0734.md#sym-733920)

<a id="sym-736957"></a>

## IRigVMEditorAssetInterface::GetEditorHost

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 663 · prototype

```
TObjectPtr<URigVMHost> & IRigVMEditorAssetInterface::GetEditorHost()
```

Явное объявление · строки 663–663

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-736958"></a>

## IRigVMEditorAssetInterface::BroadcastRigVMPackageDone

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 666 · prototype

```
UE_API void IRigVMEditorAssetInterface::BroadcastRigVMPackageDone()
```

[Разбор связанной реализации](symbols-0734.md#sym-733921)

Комментарий исходника

```
RigVMBP, once end-loaded, will inform other RigVM-Dependent systems that Host instances are ready.
```

<a id="sym-736959"></a>

## IRigVMEditorAssetInterface::RemoveDeprecatedVMMemoryClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 674 · prototype

```
UE_API void IRigVMEditorAssetInterface::RemoveDeprecatedVMMemoryClass()
```

[Разбор связанной реализации](symbols-0734.md#sym-733922)

Комментарий исходника

```
Previously some memory classes were parented to the asset object
however it is no longer supported since classes are now identified
with only package name + class name, see FTopLevelAssetPath
this function removes those deprecated class.
new classes should be created by RecompileVM and parented to the Package
during PostLoad
```

<a id="sym-736960"></a>

## IRigVMEditorAssetInterface::OnExternalVariablesChanged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 681 · function

```
FOnRigVMExternalVariablesChanged & IRigVMEditorAssetInterface::OnExternalVariablesChanged()
```

Границы Ctags · строки 681–681

```
681 Возвращает ExternalVariablesChangedEvent
```

<a id="sym-736961"></a>

## IRigVMEditorAssetInterface::OnVariableAdded

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 683 · prototype

```
UE_API void IRigVMEditorAssetInterface::OnVariableAdded(const FName & InVarName)
```

[Разбор связанной реализации](symbols-0735.md#sym-734013)

<a id="sym-736962"></a>

## IRigVMEditorAssetInterface::OnVariableRemoved

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 684 · prototype

```
UE_API void IRigVMEditorAssetInterface::OnVariableRemoved(const FGuid & InVarGuid)
```

[Разбор связанной реализации](symbols-0735.md#sym-734014)

<a id="sym-736963"></a>

## IRigVMEditorAssetInterface::OnVariableRenamed

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 685 · prototype

```
UE_API void IRigVMEditorAssetInterface::OnVariableRenamed(const FGuid & InVarGuid,const FName & InNewVarName)
```

[Разбор связанной реализации](symbols-0735.md#sym-734015)

<a id="sym-736964"></a>

## IRigVMEditorAssetInterface::OnVariableTypeChanged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 686 · prototype

```
UE_API void IRigVMEditorAssetInterface::OnVariableTypeChanged(const FGuid & InVarGuid,FEdGraphPinType InOldPinType,FEdGraphPinType InNewPinType)
```

[Разбор связанной реализации](symbols-0735.md#sym-734016)

<a id="sym-736965"></a>

## IRigVMEditorAssetInterface::AddAssetVariableFromPinType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 688 · prototype

```
UE_API FName IRigVMEditorAssetInterface::AddAssetVariableFromPinType(const FName & InName,const FEdGraphPinType & InType,bool bIsPublic=false,bool bIsReadOnly=false,FString InDefaultValue=FString ())
```

[Разбор связанной реализации](symbols-0735.md#sym-734017)

<a id="sym-736966"></a>

## IRigVMEditorAssetInterface::OnNodeDoubleClicked

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 690 · function

```
FOnRigVMNodeDoubleClicked & IRigVMEditorAssetInterface::OnNodeDoubleClicked()
```

Границы Ctags · строки 690–690

```
690 Возвращает NodeDoubleClickedEvent
```

<a id="sym-736967"></a>

## IRigVMEditorAssetInterface::BroadcastNodeDoubleClicked

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 691 · prototype

```
UE_API void IRigVMEditorAssetInterface::BroadcastNodeDoubleClicked(URigVMNode * InNode)
```

[Разбор связанной реализации](symbols-0735.md#sym-734019)

<a id="sym-736968"></a>

## IRigVMEditorAssetInterface::OnGraphImported

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 693 · function

```
FOnRigVMGraphImported & IRigVMEditorAssetInterface::OnGraphImported()
```

Границы Ctags · строки 693–693

```
693 Возвращает GraphImportedEvent
```

<a id="sym-736969"></a>

## IRigVMEditorAssetInterface::BroadcastGraphImported

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 694 · prototype

```
UE_API void IRigVMEditorAssetInterface::BroadcastGraphImported(UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-0735.md#sym-734020)

<a id="sym-736970"></a>

## IRigVMEditorAssetInterface::OnRequestBulkEditDialog

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 699 · function

```
FRigVMOnBulkEditDialogRequestedDelegate & IRigVMEditorAssetInterface::OnRequestBulkEditDialog()
```

Границы Ctags · строки 699–699

```
699 Возвращает RequestBulkEditDialog
```

<a id="sym-736971"></a>

## IRigVMEditorAssetInterface::OnRequestBreakLinksDialog

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 701 · function

```
FRigVMOnBreakLinksDialogRequestedDelegate & IRigVMEditorAssetInterface::OnRequestBreakLinksDialog()
```

Границы Ctags · строки 701–701

```
701 Возвращает RequestBreakLinksDialog
```

<a id="sym-736972"></a>

## IRigVMEditorAssetInterface::OnRequestPinTypeSelectionDialog

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 703 · function

```
FRigVMOnPinTypeSelectionRequestedDelegate & IRigVMEditorAssetInterface::OnRequestPinTypeSelectionDialog()
```

Границы Ctags · строки 703–703

```
703 Возвращает RequestPinTypeSelectionDialog
```

<a id="sym-736973"></a>

## IRigVMEditorAssetInterface::BroadCastReportCompilerMessage

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 708 · prototype

```
UE_API void IRigVMEditorAssetInterface::BroadCastReportCompilerMessage(EMessageSeverity::Type InSeverity,UObject * InSubject,const FString & InMessage)
```

[Разбор связанной реализации](symbols-0735.md#sym-734027)

<a id="sym-736974"></a>

## IRigVMEditorAssetInterface::BroadcastExternalVariablesChangedEvent

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 712 · prototype

```
UE_API void IRigVMEditorAssetInterface::BroadcastExternalVariablesChangedEvent()
```

[Разбор связанной реализации](symbols-0735.md#sym-734018)

<a id="sym-736975"></a>

## IRigVMEditorAssetInterface::CreateEdGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 724 · prototype

```
UE_API UEdGraph * IRigVMEditorAssetInterface::CreateEdGraph(URigVMGraph * InModel,bool bForce=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734028)

<a id="sym-736976"></a>

## IRigVMEditorAssetInterface::RemoveEdGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 725 · prototype

```
UE_API bool IRigVMEditorAssetInterface::RemoveEdGraph(URigVMGraph * InModel)
```

[Разбор связанной реализации](symbols-0735.md#sym-734029)

<a id="sym-736977"></a>

## IRigVMEditorAssetInterface::DestroyObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 726 · prototype

```
UE_API void IRigVMEditorAssetInterface::DestroyObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-0735.md#sym-734030)

<a id="sym-736978"></a>

## IRigVMEditorAssetInterface::CreateEdGraphForCollapseNodeIfNeeded

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 727 · prototype

```
UE_API void IRigVMEditorAssetInterface::CreateEdGraphForCollapseNodeIfNeeded(URigVMCollapseNode * InNode,bool bForce=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734032)

<a id="sym-736979"></a>

## IRigVMEditorAssetInterface::RemoveEdGraphForCollapseNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 728 · prototype

```
UE_API bool IRigVMEditorAssetInterface::RemoveEdGraphForCollapseNode(URigVMCollapseNode * InNode,bool bNotify=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734034)

<a id="sym-736980"></a>

## IRigVMEditorAssetInterface::GetReferencedFunctionHosts

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 732 · prototype

```
UE_API TArray<TScriptInterface<IRigVMGraphFunctionHost>> IRigVMEditorAssetInterface::GetReferencedFunctionHosts(bool bForceLoad) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733938)

<a id="sym-736981"></a>

## IRigVMEditorAssetInterface::GetReferenceNodeData

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 737 · prototype

```
UE_API TArray<FRigVMReferenceNodeData> IRigVMEditorAssetInterface::GetReferenceNodeData() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733939)

<a id="sym-736982"></a>

## IRigVMEditorAssetInterface::SetupDefaultObjectDuringCompilation

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 738 · prototype

```
UE_API void IRigVMEditorAssetInterface::SetupDefaultObjectDuringCompilation(URigVMHost * InCDO)
```

[Разбор связанной реализации](symbols-0734.md#sym-733940)

<a id="sym-736983"></a>

## IRigVMEditorAssetInterface::MarkDirtyDuringLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 745 · prototype

```
UE_API void IRigVMEditorAssetInterface::MarkDirtyDuringLoad()
```

[Разбор связанной реализации](symbols-0734.md#sym-733941)

<a id="sym-736984"></a>

## IRigVMEditorAssetInterface::IsMarkedDirtyDuringLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 747 · prototype

```
UE_API bool IRigVMEditorAssetInterface::IsMarkedDirtyDuringLoad() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733942)

<a id="sym-736985"></a>

## IRigVMEditorAssetInterface::UpdateDebugMemoryOnHost

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 754 · prototype

```
UE_API void IRigVMEditorAssetInterface::UpdateDebugMemoryOnHost(URigVMHost * InHost)
```

[Разбор связанной реализации](symbols-0734.md#sym-733943)

<a id="sym-736986"></a>

## URigVMEditorAsset::URigVMEditorAsset

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 839 · prototype

```
UE_API URigVMEditorAsset::URigVMEditorAsset()
```

[Разбор связанной реализации](symbols-0735.md#sym-734037)

<a id="sym-736987"></a>

## URigVMEditorAsset::GetRuntimeAssetClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 841 · function

```
UClass * URigVMEditorAsset::GetRuntimeAssetClass() const
```

Возвращает результат URigVMRuntimeAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 841–841

```
841 Возвращает URigVMRuntimeAsset::StaticClass()
```

<a id="sym-736988"></a>

## URigVMEditorAsset::GetRuntimeAsset

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 842 · prototype

```
UE_API URigVMRuntimeAsset * URigVMEditorAsset::GetRuntimeAsset() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734038)

<a id="sym-736989"></a>

## URigVMEditorAsset::GetAssetObjectForEditor

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 843 · function

```
UObject * URigVMEditorAsset::GetAssetObjectForEditor()
```

Возвращает результат GetRuntimeAsset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 843–843

```
843 Возвращает GetRuntimeAsset()
```

<a id="sym-736990"></a>

## URigVMEditorAsset::PreSave

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 845 · prototype

```
UE_API void URigVMEditorAsset::PreSave(FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-0735.md#sym-734039)

<a id="sym-736991"></a>

## URigVMEditorAsset::PostLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 846 · prototype

```
UE_API void URigVMEditorAsset::PostLoad()
```

[Разбор связанной реализации](symbols-0735.md#sym-734040)

<a id="sym-736992"></a>

## URigVMEditorAsset::IsPostLoadThreadSafe

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 847 · function

```
bool URigVMEditorAsset::IsPostLoadThreadSafe() const
```

Возвращает результат IRigVMEditorAssetInterface::IsPostLoadThreadSafe без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 847–847

```
847 Возвращает IRigVMEditorAssetInterface::IsPostLoadThreadSafe()
```

<a id="sym-736993"></a>

## URigVMEditorAsset::PostTransacted

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 848 · prototype

```
UE_API void URigVMEditorAsset::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0735.md#sym-734041)

<a id="sym-736994"></a>

## URigVMEditorAsset::PreDuplicate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 849 · prototype

```
UE_API void URigVMEditorAsset::PreDuplicate(FObjectDuplicationParameters & DupParams)
```

[Разбор связанной реализации](symbols-0735.md#sym-734042)

<a id="sym-736995"></a>

## URigVMEditorAsset::PostDuplicate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 850 · prototype

```
UE_API void URigVMEditorAsset::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0735.md#sym-734043)

<a id="sym-736996"></a>

## URigVMEditorAsset::PostRename

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 851 · prototype

```
UE_API void URigVMEditorAsset::PostRename(UObject * OldOuter,const FName OldName)
```

[Разбор связанной реализации](symbols-0735.md#sym-734044)

<a id="sym-736997"></a>

## URigVMEditorAsset::BeginDestroy

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 852 · prototype

```
UE_API void URigVMEditorAsset::BeginDestroy()
```

[Разбор связанной реализации](symbols-0735.md#sym-734045)

<a id="sym-736998"></a>

## URigVMEditorAsset::DeclareConstructClasses

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 855 · function

```
void URigVMEditorAsset::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

Передаёт управление IRigVMEditorAssetInterface::DeclareConstructClasses с аргументами OutConstructClasses, SpecificSubclass. Сам вызов записан как отдельная инструкция.

AST · строки 855–855

```
855 Вызывает IRigVMEditorAssetInterface::DeclareConstructClasses(OutConstructClasses, SpecificSubclass)
```

<a id="sym-736999"></a>

## URigVMEditorAsset::GetObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 858 · function

```
UObject * URigVMEditorAsset::GetObject()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 858–858

```
858 Возвращает this
```

<a id="sym-737000"></a>

## URigVMEditorAsset::GetAllEdGraphs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 859 · prototype

```
UE_API void URigVMEditorAsset::GetAllEdGraphs(TArray<UEdGraph * > & Graphs) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734047)

