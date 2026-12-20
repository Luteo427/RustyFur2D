# Записи 737001–738000

[По модулям](README.md) · [Предыдущий том](symbols-0737.md) · [Следующий том](symbols-0739.md)

<a id="sym-737001"></a>

## URigVMEditorAsset::GetAssetVariables

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 861 · prototype

```
UE_API TArray<FRigVMGraphVariableDescription> URigVMEditorAsset::GetAssetVariables() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734048)

<a id="sym-737002"></a>

## URigVMEditorAsset::IsRegeneratingOnLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 862 · function

```
bool URigVMEditorAsset::IsRegeneratingOnLoad() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 862–862

```
862 Возвращает false
```

<a id="sym-737003"></a>

## URigVMEditorAsset::OnPreVariablesChanged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 863 · prototype

```
UE_API FOnRigVMPreVariablesChanged & URigVMEditorAsset::OnPreVariablesChanged()
```

[Разбор связанной реализации](symbols-0735.md#sym-734049)

<a id="sym-737004"></a>

## URigVMEditorAsset::OnPostVariablesChanged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 864 · prototype

```
UE_API FOnRigVMPostVariablesChanged & URigVMEditorAsset::OnPostVariablesChanged()
```

[Разбор связанной реализации](symbols-0735.md#sym-734050)

<a id="sym-737005"></a>

## URigVMEditorAsset::FindGeneratedPropertyByName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 865 · prototype

```
UE_API FProperty * URigVMEditorAsset::FindGeneratedPropertyByName(const FName & InName)
```

[Разбор связанной реализации](symbols-0735.md#sym-734051)

<a id="sym-737006"></a>

## URigVMEditorAsset::AddHostMemberVariableFromExternal

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 866 · prototype

```
UE_API FName URigVMEditorAsset::AddHostMemberVariableFromExternal(FRigVMExternalVariable InVariableToCreate,FString InDefaultValue=FString ())
```

[Разбор связанной реализации](symbols-0735.md#sym-734052)

<a id="sym-737007"></a>

## URigVMEditorAsset::AddMemberVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 868 · prototype

```
UE_API FName URigVMEditorAsset::AddMemberVariable(const FName & InName,const FString & InCPPType,bool bIsPublic=false,bool bIsReadOnly=false,FString InDefaultValue=TEXT (""))
```

[Разбор связанной реализации](symbols-0735.md#sym-734053)

<a id="sym-737008"></a>

## URigVMEditorAsset::RemoveMemberVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 870 · prototype

```
UE_API bool URigVMEditorAsset::RemoveMemberVariable(const FName & InName)
```

[Разбор связанной реализации](symbols-0735.md#sym-734054)

<a id="sym-737009"></a>

## URigVMEditorAsset::BulkRemoveMemberVariables

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 872 · prototype

```
UE_API bool URigVMEditorAsset::BulkRemoveMemberVariables(const TArray<FName> & InNames)
```

[Разбор связанной реализации](symbols-0735.md#sym-734055)

<a id="sym-737010"></a>

## URigVMEditorAsset::RenameMemberVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 874 · prototype

```
UE_API bool URigVMEditorAsset::RenameMemberVariable(const FName & InOldName,const FName & InNewName)
```

[Разбор связанной реализации](symbols-0735.md#sym-734056)

<a id="sym-737011"></a>

## URigVMEditorAsset::ChangeMemberVariableType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 875 · prototype

```
UE_API bool URigVMEditorAsset::ChangeMemberVariableType(const FName & InName,const FEdGraphPinType & InType)
```

[Разбор связанной реализации](symbols-0735.md#sym-734057)

<a id="sym-737012"></a>

## URigVMEditorAsset::ChangeMemberVariableType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 877 · prototype

```
UE_API bool URigVMEditorAsset::ChangeMemberVariableType(const FName & InName,const FString & InCPPType,bool bIsPublic=false,bool bIsReadOnly=false,FString InDefaultValue=TEXT (""))
```

[Разбор связанной реализации](symbols-0735.md#sym-734058)

<a id="sym-737013"></a>

## URigVMEditorAsset::SetVariableIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 879 · prototype

```
UE_API bool URigVMEditorAsset::SetVariableIndex(const FName & InName,int32 NewIndex)
```

[Разбор связанной реализации](symbols-0735.md#sym-734059)

<a id="sym-737014"></a>

## URigVMEditorAsset::SetVariableIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 880 · prototype

```
UE_API bool URigVMEditorAsset::SetVariableIndex(const FGuid & InVariableGuid,int32 NewIndex)
```

[Разбор связанной реализации](symbols-0735.md#sym-734060)

<a id="sym-737015"></a>

## URigVMEditorAsset::GetVariableTooltip

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 881 · prototype

```
UE_API FText URigVMEditorAsset::GetVariableTooltip(const FName & InName) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734061)

<a id="sym-737016"></a>

## URigVMEditorAsset::GetVariableCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 882 · prototype

```
UE_API FString URigVMEditorAsset::GetVariableCategory(const FName & InName)
```

[Разбор связанной реализации](symbols-0735.md#sym-734062)

<a id="sym-737017"></a>

## URigVMEditorAsset::GetVariableMetadataValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 883 · prototype

```
UE_API FString URigVMEditorAsset::GetVariableMetadataValue(const FName & InName,const FName & InKey)
```

[Разбор связанной реализации](symbols-0735.md#sym-734063)

<a id="sym-737018"></a>

## URigVMEditorAsset::SetVariableCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 884 · prototype

```
UE_API bool URigVMEditorAsset::SetVariableCategory(const FName & InName,const FString & InCategory)
```

[Разбор связанной реализации](symbols-0735.md#sym-734064)

<a id="sym-737019"></a>

## URigVMEditorAsset::SetVariableTooltip

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 885 · prototype

```
UE_API bool URigVMEditorAsset::SetVariableTooltip(const FName & InName,const FText & InTooltip)
```

[Разбор связанной реализации](symbols-0735.md#sym-734065)

<a id="sym-737020"></a>

## URigVMEditorAsset::SetVariableExposeOnSpawn

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 886 · prototype

```
UE_API bool URigVMEditorAsset::SetVariableExposeOnSpawn(const FName & InName,const bool bInExposeOnSpawn)
```

[Разбор связанной реализации](symbols-0735.md#sym-734066)

<a id="sym-737021"></a>

## URigVMEditorAsset::SetVariableExposeToCinematics

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 887 · prototype

```
UE_API bool URigVMEditorAsset::SetVariableExposeToCinematics(const FName & InName,const bool bInExposeToCinematics)
```

[Разбор связанной реализации](symbols-0735.md#sym-734067)

<a id="sym-737022"></a>

## URigVMEditorAsset::SetVariablePrivate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 888 · prototype

```
UE_API bool URigVMEditorAsset::SetVariablePrivate(const FName & InName,const bool bInPrivate)
```

[Разбор связанной реализации](symbols-0735.md#sym-734068)

<a id="sym-737023"></a>

## URigVMEditorAsset::SetVariablePublic

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 889 · prototype

```
UE_API bool URigVMEditorAsset::SetVariablePublic(const FName & InName,const bool bIsPublic)
```

[Разбор связанной реализации](symbols-0735.md#sym-734069)

<a id="sym-737024"></a>

## URigVMEditorAsset::OnCopyVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 890 · prototype

```
UE_API FString URigVMEditorAsset::OnCopyVariable(const FName & InName) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734070)

<a id="sym-737025"></a>

## URigVMEditorAsset::OnPasteVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 891 · prototype

```
UE_API bool URigVMEditorAsset::OnPasteVariable(const FString & InText)
```

[Разбор связанной реализации](symbols-0735.md#sym-734071)

<a id="sym-737026"></a>

## URigVMEditorAsset::GetObjectBeingDebugged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 892 · prototype

```
UE_API UObject * URigVMEditorAsset::GetObjectBeingDebugged(bool bEvenIfPendingKill=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734072)

<a id="sym-737027"></a>

## URigVMEditorAsset::GetObjectBeingDebugged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 893 · function

```
UObject * URigVMEditorAsset::GetObjectBeingDebugged(bool bEvenIfPendingKill=false) const
```

AST · строки 893–893

```
893 Возвращает const_cast<URigVMEditorAsset*>(this)->GetObjectBeingDebugged(bEvenIfPendingKill)
```

<a id="sym-737028"></a>

## URigVMEditorAsset::GetObjectBeingDebuggedPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 894 · prototype

```
UE_API const FString & URigVMEditorAsset::GetObjectBeingDebuggedPath() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734073)

<a id="sym-737029"></a>

## URigVMEditorAsset::GetWorldBeingDebugged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 895 · prototype

```
UE_API UWorld * URigVMEditorAsset::GetWorldBeingDebugged() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734074)

<a id="sym-737030"></a>

## URigVMEditorAsset::SetWorldBeingDebugged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 896 · prototype

```
UE_API void URigVMEditorAsset::SetWorldBeingDebugged(UWorld * NewWorld)
```

[Разбор связанной реализации](symbols-0735.md#sym-734075)

<a id="sym-737031"></a>

## URigVMEditorAsset::GetArchetypeInstances

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 897 · prototype

```
UE_API TArray<UObject * > URigVMEditorAsset::GetArchetypeInstances(bool bIncludeCDO,bool bIncludeDerivedClass) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734076)

<a id="sym-737032"></a>

## URigVMEditorAsset::GetAssetStatus

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 898 · prototype

```
UE_API ERigVMAssetStatus URigVMEditorAsset::GetAssetStatus() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734077)

<a id="sym-737033"></a>

## URigVMEditorAsset::SetAssetStatus

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 899 · prototype

```
UE_API void URigVMEditorAsset::SetAssetStatus(const ERigVMAssetStatus & InStatus)
```

[Разбор связанной реализации](symbols-0735.md#sym-734078)

<a id="sym-737034"></a>

## URigVMEditorAsset::IsUpToDate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 900 · prototype

```
UE_API bool URigVMEditorAsset::IsUpToDate() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734079)

<a id="sym-737035"></a>

## URigVMEditorAsset::GetVM

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 902 · prototype

```
UE_API URigVM * URigVMEditorAsset::GetVM(bool bCreateIfNeeded) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734080)

Комментарий исходника

```
virtual UClass* GetRigVMGeneratedClass() override { return nullptr; }
```

<a id="sym-737036"></a>

## URigVMEditorAsset::GetVMRuntimeSettings

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 903 · prototype

```
UE_API FRigVMRuntimeSettings & URigVMEditorAsset::GetVMRuntimeSettings()
```

[Разбор связанной реализации](symbols-0735.md#sym-734081)

<a id="sym-737037"></a>

## URigVMEditorAsset::AddPinWatch

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 904 · prototype

```
UE_API void URigVMEditorAsset::AddPinWatch(UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0735.md#sym-734082)

<a id="sym-737038"></a>

## URigVMEditorAsset::RemovePinWatch

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 905 · prototype

```
UE_API void URigVMEditorAsset::RemovePinWatch(UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0735.md#sym-734083)

<a id="sym-737039"></a>

## URigVMEditorAsset::IsPinBeingWatched

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 906 · prototype

```
UE_API bool URigVMEditorAsset::IsPinBeingWatched(const UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734084)

<a id="sym-737040"></a>

## URigVMEditorAsset::NodeContainsWatchedPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 907 · prototype

```
UE_API bool URigVMEditorAsset::NodeContainsWatchedPins(const UEdGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734085)

<a id="sym-737041"></a>

## URigVMEditorAsset::ClearPinWatches

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 908 · prototype

```
UE_API void URigVMEditorAsset::ClearPinWatches()
```

[Разбор связанной реализации](symbols-0735.md#sym-734086)

<a id="sym-737042"></a>

## URigVMEditorAsset::ForeachPinWatch

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 909 · prototype

```
UE_API void URigVMEditorAsset::ForeachPinWatch(TFunctionRef<void (UEdGraphPin *)> Task)
```

[Разбор связанной реализации](symbols-0735.md#sym-734087)

<a id="sym-737043"></a>

## URigVMEditorAsset::GetRigGraphDisplaySettings

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 910 · function

```
FRigVMEdGraphDisplaySettings & URigVMEditorAsset::GetRigGraphDisplaySettings()
```

Границы Ctags · строки 910–910

```
910 Возвращает GraphDisplaySettings
```

<a id="sym-737044"></a>

## URigVMEditorAsset::GetVMCompileSettings

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 911 · function

```
FRigVMCompileSettings & URigVMEditorAsset::GetVMCompileSettings()
```

Границы Ctags · строки 911–911

```
911 Возвращает CompileSettings
```

<a id="sym-737045"></a>

## URigVMEditorAsset::MarkAssetAsStructurallyModified

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 912 · prototype

```
UE_API void URigVMEditorAsset::MarkAssetAsStructurallyModified(bool bSkipDirtyAssetStatus=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734088)

<a id="sym-737046"></a>

## URigVMEditorAsset::MarkAssetAsModified

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 913 · prototype

```
UE_API void URigVMEditorAsset::MarkAssetAsModified(FPropertyChangedEvent PropertyChangedEvent=FPropertyChangedEvent (nullptr))
```

[Разбор связанной реализации](symbols-0735.md#sym-734089)

<a id="sym-737047"></a>

## URigVMEditorAsset::GetUberGraphs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 914 · function

```
TArray<TObjectPtr<UEdGraph>> & URigVMEditorAsset::GetUberGraphs()
```

Границы Ctags · строки 914–914

```
914 Возвращает RootEdGraphs
```

<a id="sym-737048"></a>

## URigVMEditorAsset::GetAssetVariant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 916 · prototype

```
UE_API FRigVMVariant & URigVMEditorAsset::GetAssetVariant()
```

[Разбор связанной реализации](symbols-0735.md#sym-734090)

<a id="sym-737049"></a>

## URigVMEditorAsset::GetAssetVariantRef

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 918 · prototype

```
UE_API FRigVMVariantRef URigVMEditorAsset::GetAssetVariantRef() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734091)

<a id="sym-737050"></a>

## URigVMEditorAsset::GetPublicGraphFunctions

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 919 · prototype

```
UE_API const TArray<FRigVMGraphFunctionHeader> & URigVMEditorAsset::GetPublicGraphFunctions() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734092)

<a id="sym-737051"></a>

## URigVMEditorAsset::SetPublicGraphFunctions

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 920 · prototype

```
UE_API void URigVMEditorAsset::SetPublicGraphFunctions(const TArray<FRigVMGraphFunctionHeader> & InHeaders)
```

[Разбор связанной реализации](symbols-0735.md#sym-734093)

<a id="sym-737052"></a>

## URigVMEditorAsset::GetRigVMGeneratedClassPrototype

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 921 · function

```
UClass * URigVMEditorAsset::GetRigVMGeneratedClassPrototype() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 921–921

```
921 Возвращает nullptr
```

<a id="sym-737053"></a>

## URigVMEditorAsset::GetLastEditedDocuments

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 922 · function

```
TArray<struct FEditedDocumentInfo> & URigVMEditorAsset::GetLastEditedDocuments()
```

Границы Ctags · строки 922–922

```
922 Возвращает LastEditedDocuments
```

<a id="sym-737054"></a>

## URigVMEditorAsset::GetDefaultsObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 923 · function

```
UObject * URigVMEditorAsset::GetDefaultsObject()
```

AST · строки 923–923

```
923 Возвращает GetRuntimeAssetInterface().GetObject()
```

<a id="sym-737055"></a>

## URigVMEditorAsset::DebuggingWorldRegistrationHelper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 924 · prototype

```
UE_API void URigVMEditorAsset::DebuggingWorldRegistrationHelper(UObject * ObjectProvidingWorld,UObject * ValueToRegister)
```

[Разбор связанной реализации](symbols-0735.md#sym-734094)

<a id="sym-737056"></a>

## URigVMEditorAsset::SetObjectBeingDebuggedSuper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 925 · prototype

```
UE_API void URigVMEditorAsset::SetObjectBeingDebuggedSuper(UObject * NewObject)
```

[Разбор связанной реализации](symbols-0735.md#sym-734095)

<a id="sym-737057"></a>

## URigVMEditorAsset::SetUberGraphs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 926 · function

```
void URigVMEditorAsset::SetUberGraphs(const TArray<TObjectPtr<UEdGraph>> & InGraphs)
```

Выполняет присваивание RootEdGraphs из InGraphs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 926–926

```
926 Записывает в RootEdGraphs значение InGraphs
```

<a id="sym-737058"></a>

## URigVMEditorAsset::PostTransactedSuper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 927 · function

```
void URigVMEditorAsset::PostTransactedSuper(const FTransactionObjectEvent & TransactionEvent)
```

Передаёт управление UObject::PostTransacted с аргументами TransactionEvent. Сам вызов записан как отдельная инструкция.

AST · строки 927–927

```
927 Вызывает UObject::PostTransacted(TransactionEvent)
```

<a id="sym-737059"></a>

## URigVMEditorAsset::ReplaceDeprecatedNodesSuper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 928 · function

```
void URigVMEditorAsset::ReplaceDeprecatedNodesSuper()
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 928–928

```
928 Вызывает ensure(false)
```

<a id="sym-737060"></a>

## URigVMEditorAsset::PreDuplicateSuper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 929 · function

```
void URigVMEditorAsset::PreDuplicateSuper(FObjectDuplicationParameters & DupParams)
```

Передаёт управление UObject::PreDuplicate с аргументами DupParams. Сам вызов записан как отдельная инструкция.

AST · строки 929–929

```
929 Вызывает UObject::PreDuplicate(DupParams)
```

<a id="sym-737061"></a>

## URigVMEditorAsset::PostDuplicateSuper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 930 · prototype

```
UE_API void URigVMEditorAsset::PostDuplicateSuper(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0735.md#sym-734096)

<a id="sym-737062"></a>

## URigVMEditorAsset::GetAssetRegistryTagsSuper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 931 · function

```
void URigVMEditorAsset::GetAssetRegistryTagsSuper(FAssetRegistryTagsContext Context) const
```

Передаёт управление UObject::GetAssetRegistryTags с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 931–931

```
931 Вызывает UObject::GetAssetRegistryTags(Context)
```

<a id="sym-737063"></a>

## URigVMEditorAsset::RequiresForceLoadMembersSuper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 932 · function

```
bool URigVMEditorAsset::RequiresForceLoadMembersSuper(UObject * InObject) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 932–932

```
932 Возвращает true
```

<a id="sym-737064"></a>

## URigVMEditorAsset::GetExternalVariables

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 933 · prototype

```
UE_API TArray<FRigVMExternalVariable> URigVMEditorAsset::GetExternalVariables(bool bFallbackToBlueprint) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734097)

<a id="sym-737065"></a>

## URigVMEditorAsset::GetVariablesStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 934 · prototype

```
UE_API const UStruct * URigVMEditorAsset::GetVariablesStruct()
```

[Разбор связанной реализации](symbols-0735.md#sym-734098)

<a id="sym-737066"></a>

## URigVMEditorAsset::GetVariablesMemory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 935 · prototype

```
UE_API uint8 * URigVMEditorAsset::GetVariablesMemory()
```

[Разбор связанной реализации](symbols-0735.md#sym-734099)

<a id="sym-737067"></a>

## URigVMEditorAsset::GetVariableDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 936 · prototype

```
UE_API FString URigVMEditorAsset::GetVariableDefaultValue(const FName & InName,bool bFromDebuggedObject) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734100)

<a id="sym-737068"></a>

## URigVMEditorAsset::GetRigVMExtendedExecuteContext

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 937 · prototype

```
UE_API FRigVMExtendedExecuteContext * URigVMEditorAsset::GetRigVMExtendedExecuteContext()
```

[Разбор связанной реализации](symbols-0735.md#sym-734101)

<a id="sym-737069"></a>

## URigVMEditorAsset::PreCompile

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 938 · function

```
void URigVMEditorAsset::PreCompile()
```

AST · строки 938–938

```
938 Пустое тело функции.
```

<a id="sym-737070"></a>

## URigVMEditorAsset::GetUserDefinedStructGuidToPathName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 939 · prototype

```
UE_API TMap<FString,FSoftObjectPath> & URigVMEditorAsset::GetUserDefinedStructGuidToPathName(bool bFromCDO)
```

[Разбор связанной реализации](symbols-0735.md#sym-734102)

<a id="sym-737071"></a>

## URigVMEditorAsset::GetUserDefinedEnumToPathName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 940 · prototype

```
UE_API TMap<FString,FSoftObjectPath> & URigVMEditorAsset::GetUserDefinedEnumToPathName(bool bFromCDO)
```

[Разбор связанной реализации](symbols-0735.md#sym-734103)

<a id="sym-737072"></a>

## URigVMEditorAsset::GetUserDefinedTypesInUse

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 941 · prototype

```
UE_API TSet<TObjectPtr<UObject>> & URigVMEditorAsset::GetUserDefinedTypesInUse(bool bFromCDO)
```

[Разбор связанной реализации](symbols-0735.md#sym-734104)

<a id="sym-737073"></a>

## URigVMEditorAsset::GetCurrentMessageLog

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 942 · function

```
FCompilerResultsLog * URigVMEditorAsset::GetCurrentMessageLog() const
```

Возвращает результат CurrentMessageLog.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 942–942

```
942 Возвращает CurrentMessageLog.Get()
```

<a id="sym-737074"></a>

## URigVMEditorAsset::GetDebugInfo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 943 · prototype

```
UE_API FRigVMDebugInfo & URigVMEditorAsset::GetDebugInfo()
```

[Разбор связанной реализации](symbols-0735.md#sym-734105)

<a id="sym-737075"></a>

## URigVMEditorAsset::GetFunctionLibraryEdGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 944 · function

```
TObjectPtr<URigVMEdGraph> & URigVMEditorAsset::GetFunctionLibraryEdGraph()
```

Границы Ctags · строки 944–944

```
944 Возвращает FunctionLibraryEdGraph
```

<a id="sym-737076"></a>

## URigVMEditorAsset::GetFunctionGraphs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 945 · function

```
TArray<TObjectPtr<UEdGraph>> & URigVMEditorAsset::GetFunctionGraphs()
```

Границы Ctags · строки 945–945

```
945 Возвращает FunctionGraphs
```

<a id="sym-737077"></a>

## URigVMEditorAsset::IsReferencedObjectPathsStored

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 946 · function

```
bool & URigVMEditorAsset::IsReferencedObjectPathsStored()
```

Границы Ctags · строки 946–946

```
946 Возвращает bReferencedObjectPathsStored
```

<a id="sym-737078"></a>

## URigVMEditorAsset::GetReferencedObjectPaths

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 947 · function

```
TArray<FSoftObjectPath> & URigVMEditorAsset::GetReferencedObjectPaths()
```

Границы Ctags · строки 947–947

```
947 Возвращает ReferencedObjectPaths
```

<a id="sym-737079"></a>

## URigVMEditorAsset::GetSupportedEventNames

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 948 · prototype

```
UE_API TArray<FName> & URigVMEditorAsset::GetSupportedEventNames()
```

[Разбор связанной реализации](symbols-0735.md#sym-734106)

<a id="sym-737080"></a>

## URigVMEditorAsset::UpdateSupportedEventNames

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 949 · prototype

```
UE_API void URigVMEditorAsset::UpdateSupportedEventNames()
```

[Разбор связанной реализации](symbols-0735.md#sym-734107)

<a id="sym-737081"></a>

## URigVMEditorAsset::GetFunctionReferenceNodeData

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 950 · prototype

```
UE_API TArray<FRigVMReferenceNodeData> & URigVMEditorAsset::GetFunctionReferenceNodeData()
```

[Разбор связанной реализации](symbols-0735.md#sym-734108)

<a id="sym-737082"></a>

## URigVMEditorAsset::NotifyGraphRenamedSuper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 951 · function

```
void URigVMEditorAsset::NotifyGraphRenamedSuper(class UEdGraph * Graph,FName OldName,FName NewName)
```

AST · строки 951–951

```
951 Пустое тело функции.
```

<a id="sym-737083"></a>

## URigVMEditorAsset::CreateRigVMHost

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 953 · function

```
URigVMHost * URigVMEditorAsset::CreateRigVMHost()
```

Возвращает результат IRigVMEditorAssetInterface::CreateRigVMHostImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 953–953

```
953 Возвращает IRigVMEditorAssetInterface::CreateRigVMHostImpl()
```

<a id="sym-737084"></a>

## URigVMEditorAsset::CreateRigVMHostSuper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 954 · prototype

```
UE_API URigVMHost * URigVMEditorAsset::CreateRigVMHostSuper(UObject * InOuter,FName InName=NAME_None,EObjectFlags InFlags=RF_NoFlags)
```

[Разбор связанной реализации](symbols-0735.md#sym-734109)

<a id="sym-737085"></a>

## URigVMEditorAsset::AddUbergraphPage

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 955 · prototype

```
UE_API void URigVMEditorAsset::AddUbergraphPage(URigVMEdGraph * RigVMEdGraph)
```

[Разбор связанной реализации](symbols-0735.md#sym-734110)

<a id="sym-737086"></a>

## URigVMEditorAsset::AddLastEditedDocument

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 956 · prototype

```
UE_API void URigVMEditorAsset::AddLastEditedDocument(URigVMEdGraph * RigVMEdGraph)
```

[Разбор связанной реализации](symbols-0735.md#sym-734111)

<a id="sym-737087"></a>

## URigVMEditorAsset::Compile

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 957 · function

```
void URigVMEditorAsset::Compile()
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 957–957

```
957 Вызывает ensure(false)
```

<a id="sym-737088"></a>

## URigVMEditorAsset::CompileBlueprint

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 958 · prototype

```
UE_API FCompilerResultsLog URigVMEditorAsset::CompileBlueprint()
```

[Разбор связанной реализации](symbols-0735.md#sym-734112)

<a id="sym-737089"></a>

## URigVMEditorAsset::PostEditChangeBlueprintActors

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 959 · function

```
void URigVMEditorAsset::PostEditChangeBlueprintActors()
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 959–959

```
959 Вызывает ensure(false)
```

<a id="sym-737090"></a>

## URigVMEditorAsset::SplitAssetVariant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 961 · function

```
bool URigVMEditorAsset::SplitAssetVariant()
```

Возвращает результат IRigVMEditorAssetInterface::SplitAssetVariantImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 961–961

```
961 Возвращает IRigVMEditorAssetInterface::SplitAssetVariantImpl()
```

<a id="sym-737091"></a>

## URigVMEditorAsset::JoinAssetVariant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 963 · function

```
bool URigVMEditorAsset::JoinAssetVariant(const FGuid & InGuid)
```

Возвращает результат IRigVMEditorAssetInterface::JoinAssetVariantImpl с аргументами InGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 963–963

```
963 Возвращает IRigVMEditorAssetInterface::JoinAssetVariantImpl(InGuid)
```

<a id="sym-737092"></a>

## URigVMEditorAsset::GetMatchingVariants

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 965 · function

```
TArray<FRigVMVariantRef> URigVMEditorAsset::GetMatchingVariants() const
```

Возвращает результат IRigVMEditorAssetInterface::GetMatchingVariantsImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 965–965

```
965 Возвращает IRigVMEditorAssetInterface::GetMatchingVariantsImpl()
```

<a id="sym-737093"></a>

## URigVMEditorAsset::Serialize

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 966 · function

```
void URigVMEditorAsset::Serialize(FArchive & Ar)
```

Передаёт управление IRigVMEditorAssetInterface::SerializeImpl с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 966–966

```
966 Вызывает IRigVMEditorAssetInterface::SerializeImpl(Ar)
```

<a id="sym-737094"></a>

## URigVMEditorAsset::SerializeSuper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 967 · function

```
void URigVMEditorAsset::SerializeSuper(FArchive & Ar)
```

Передаёт управление UObject::Serialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 967–967

```
967 Вызывает UObject::Serialize(Ar)
```

<a id="sym-737095"></a>

## URigVMEditorAsset::PostSerialize

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 968 · prototype

```
UE_API void URigVMEditorAsset::PostSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0735.md#sym-734113)

<a id="sym-737096"></a>

## URigVMEditorAsset::GetEditorHost

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 969 · function

```
TObjectPtr<URigVMHost> & URigVMEditorAsset::GetEditorHost()
```

Границы Ctags · строки 969–969

```
969 Возвращает EditorHost
```

<a id="sym-737097"></a>

## URigVMEditorAsset::GetAssetName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 970 · function

```
FString URigVMEditorAsset::GetAssetName() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 970–970

```
970 Возвращает GetName()
```

<a id="sym-737098"></a>

## URigVMEditorAsset::GetRigVMSchemaClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 971 · function

```
UClass * URigVMEditorAsset::GetRigVMSchemaClass() const
```

Возвращает результат URigVMSchema::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 971–971

```
971 Возвращает URigVMSchema::StaticClass()
```

<a id="sym-737099"></a>

## URigVMEditorAsset::GetRigVMExecuteContextStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 972 · function

```
UScriptStruct * URigVMEditorAsset::GetRigVMExecuteContextStruct() const
```

Возвращает результат FRigVMExecuteContext::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 972–972

```
972 Возвращает FRigVMExecuteContext::StaticStruct()
```

<a id="sym-737100"></a>

## URigVMEditorAsset::GetRigVMEdGraphClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 973 · prototype

```
UE_API UClass * URigVMEditorAsset::GetRigVMEdGraphClass() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734114)

<a id="sym-737101"></a>

## URigVMEditorAsset::GetRigVMEdGraphNodeClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 974 · prototype

```
UE_API UClass * URigVMEditorAsset::GetRigVMEdGraphNodeClass() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734115)

<a id="sym-737102"></a>

## URigVMEditorAsset::GetRigVMEdGraphSchemaClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 975 · prototype

```
UE_API UClass * URigVMEditorAsset::GetRigVMEdGraphSchemaClass() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734116)

<a id="sym-737103"></a>

## URigVMEditorAsset::GetRigVMEditorSettingsClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 976 · prototype

```
UE_API UClass * URigVMEditorAsset::GetRigVMEditorSettingsClass() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734117)

<a id="sym-737104"></a>

## URigVMEditorAsset::GetRigVMClient

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 977 · function

```
FRigVMClient * URigVMEditorAsset::GetRigVMClient()
```

Применяет унарный оператор & к RigVMClient и возвращает результат.

AST · строки 977–977

```
977 Возвращает &RigVMClient
```

<a id="sym-737105"></a>

## URigVMEditorAsset::GetRigVMClient

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 978 · function

```
const FRigVMClient * URigVMEditorAsset::GetRigVMClient() const
```

Применяет унарный оператор & к RigVMClient и возвращает результат.

AST · строки 978–978

```
978 Возвращает &RigVMClient
```

<a id="sym-737106"></a>

## URigVMEditorAsset::GetRigVMGraphFunctionHost

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 979 · function

```
TScriptInterface<IRigVMGraphFunctionHost> URigVMEditorAsset::GetRigVMGraphFunctionHost()
```

AST · строки 979–979

```
979 Возвращает GetRuntimeAssetInterface().GetObject()
```

<a id="sym-737107"></a>

## URigVMEditorAsset::GetRigVMGraphFunctionHost

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 980 · function

```
TScriptInterface<const IRigVMGraphFunctionHost> URigVMEditorAsset::GetRigVMGraphFunctionHost() const
```

AST · строки 980–980

```
980 Возвращает GetRuntimeAssetInterface().GetObject()
```

<a id="sym-737108"></a>

## URigVMEditorAsset::GetEditorObjectForRigVMGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 981 · function

```
UObject * URigVMEditorAsset::GetEditorObjectForRigVMGraph(const URigVMGraph * InVMGraph) const
```

Возвращает результат IRigVMEditorAssetInterface::GetEditorObjectForRigVMGraph с аргументами InVMGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 981–981

```
981 Возвращает IRigVMEditorAssetInterface::GetEditorObjectForRigVMGraph(InVMGraph)
```

<a id="sym-737109"></a>

## URigVMEditorAsset::GetRigVMGraphForEditorObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 982 · function

```
URigVMGraph * URigVMEditorAsset::GetRigVMGraphForEditorObject(UObject * InObject) const
```

Возвращает результат IRigVMEditorAssetInterface::GetRigVMGraphForEditorObject с аргументами InObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 982–982

```
982 Возвращает IRigVMEditorAssetInterface::GetRigVMGraphForEditorObject(InObject)
```

<a id="sym-737110"></a>

## URigVMEditorAsset::HandleRigVMGraphAdded

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 983 · function

```
void URigVMEditorAsset::HandleRigVMGraphAdded(const FRigVMClient * InClient,const FString & InNodePath)
```

Возвращает результат IRigVMEditorAssetInterface::HandleRigVMGraphAdded с аргументами InClient, InNodePath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 983–983

```
983 Возвращает IRigVMEditorAssetInterface::HandleRigVMGraphAdded(InClient, InNodePath)
```

<a id="sym-737111"></a>

## URigVMEditorAsset::HandleRigVMGraphRemoved

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 984 · function

```
void URigVMEditorAsset::HandleRigVMGraphRemoved(const FRigVMClient * InClient,const FString & InNodePath)
```

Возвращает результат IRigVMEditorAssetInterface::HandleRigVMGraphRemoved с аргументами InClient, InNodePath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 984–984

```
984 Возвращает IRigVMEditorAssetInterface::HandleRigVMGraphRemoved(InClient, InNodePath)
```

<a id="sym-737112"></a>

## URigVMEditorAsset::HandleRigVMGraphRenamed

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 985 · function

```
void URigVMEditorAsset::HandleRigVMGraphRenamed(const FRigVMClient * InClient,const FString & InOldNodePath,const FString & InNewNodePath)
```

Возвращает результат IRigVMEditorAssetInterface::HandleRigVMGraphRenamed с аргументами InClient, InOldNodePath, InNewNodePath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 985–985

```
985 Возвращает IRigVMEditorAssetInterface::HandleRigVMGraphRenamed(InClient, InOldNodePath, InNewNodePath)
```

<a id="sym-737113"></a>

## URigVMEditorAsset::HandleConfigureRigVMController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 986 · function

```
void URigVMEditorAsset::HandleConfigureRigVMController(const FRigVMClient * InClient,URigVMController * InControllerToConfigure)
```

Возвращает результат IRigVMEditorAssetInterface::HandleConfigureRigVMController с аргументами InClient, InControllerToConfigure. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 986–986

```
986 Возвращает IRigVMEditorAssetInterface::HandleConfigureRigVMController(InClient, InControllerToConfigure)
```

<a id="sym-737114"></a>

## URigVMEditorAsset::IncrementVMRecompileBracket

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 987 · function

```
void URigVMEditorAsset::IncrementVMRecompileBracket()
```

Возвращает результат IRigVMEditorAssetInterface::IncrementVMRecompileBracket без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 987–987

```
987 Возвращает IRigVMEditorAssetInterface::IncrementVMRecompileBracket()
```

<a id="sym-737115"></a>

## URigVMEditorAsset::DecrementVMRecompileBracket

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 988 · function

```
void URigVMEditorAsset::DecrementVMRecompileBracket()
```

Возвращает результат IRigVMEditorAssetInterface::DecrementVMRecompileBracket без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 988–988

```
988 Возвращает IRigVMEditorAssetInterface::DecrementVMRecompileBracket()
```

<a id="sym-737116"></a>

## URigVMEditorAsset::RefreshAllModels

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 989 · function

```
void URigVMEditorAsset::RefreshAllModels(ERigVMLoadType InLoadType=ERigVMLoadType::PostLoad)
```

Возвращает результат IRigVMEditorAssetInterface::RefreshAllModels с аргументами InLoadType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 989–989

```
989 Возвращает IRigVMEditorAssetInterface::RefreshAllModels(InLoadType)
```

<a id="sym-737117"></a>

## URigVMEditorAsset::OnRigVMRegistryChanged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 990 · function

```
void URigVMEditorAsset::OnRigVMRegistryChanged()
```

Возвращает результат IRigVMEditorAssetInterface::OnRigVMRegistryChanged без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 990–990

```
990 Возвращает IRigVMEditorAssetInterface::OnRigVMRegistryChanged()
```

<a id="sym-737118"></a>

## URigVMEditorAsset::GetModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 991 · function

```
URigVMGraph * URigVMEditorAsset::GetModel(const FString & InNodePath) const
```

Возвращает результат IRigVMEditorAssetInterface::GetModel с аргументами InNodePath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 991–991

```
991 Возвращает IRigVMEditorAssetInterface::GetModel(InNodePath)
```

<a id="sym-737119"></a>

## URigVMEditorAsset::OnGetFocusedGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 992 · function

```
FRigVMGetFocusedGraph & URigVMEditorAsset::OnGetFocusedGraph()
```

Возвращает результат IRigVMEditorAssetInterface::OnGetFocusedGraph без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 992–992

```
992 Возвращает IRigVMEditorAssetInterface::OnGetFocusedGraph()
```

<a id="sym-737120"></a>

## URigVMEditorAsset::OnGetFocusedGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 993 · function

```
const FRigVMGetFocusedGraph & URigVMEditorAsset::OnGetFocusedGraph() const
```

Возвращает результат IRigVMEditorAssetInterface::OnGetFocusedGraph без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 993–993

```
993 Возвращает IRigVMEditorAssetInterface::OnGetFocusedGraph()
```

<a id="sym-737121"></a>

## URigVMEditorAsset::SetupPinRedirectorsForBackwardsCompatibility

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 994 · function

```
void URigVMEditorAsset::SetupPinRedirectorsForBackwardsCompatibility()
```

Возвращает результат IRigVMEditorAssetInterface::SetupPinRedirectorsForBackwardsCompatibility без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 994–994

```
994 Возвращает IRigVMEditorAssetInterface::SetupPinRedirectorsForBackwardsCompatibility()
```

<a id="sym-737122"></a>

## URigVMEditorAsset::OnModified

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 995 · function

```
FRigVMGraphModifiedEvent & URigVMEditorAsset::OnModified()
```

Возвращает результат IRigVMEditorAssetInterface::OnModified без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 995–995

```
995 Возвращает IRigVMEditorAssetInterface::OnModified()
```

<a id="sym-737123"></a>

## URigVMEditorAsset::IsFunctionPublic

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 996 · function

```
bool URigVMEditorAsset::IsFunctionPublic(const FName & InFunctionName) const
```

Возвращает результат IRigVMEditorAssetInterface::IsFunctionPublic с аргументами InFunctionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 996–996

```
996 Возвращает IRigVMEditorAssetInterface::IsFunctionPublic(InFunctionName)
```

<a id="sym-737124"></a>

## URigVMEditorAsset::MarkFunctionPublic

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 997 · function

```
void URigVMEditorAsset::MarkFunctionPublic(const FName & InFunctionName,bool bIsPublic=true)
```

Возвращает результат IRigVMEditorAssetInterface::MarkFunctionPublic с аргументами InFunctionName, bIsPublic. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 997–997

```
997 Возвращает IRigVMEditorAssetInterface::MarkFunctionPublic(InFunctionName, bIsPublic)
```

<a id="sym-737125"></a>

## URigVMEditorAsset::RenameGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 998 · function

```
void URigVMEditorAsset::RenameGraph(const FString & InNodePath,const FName & InNewName)
```

Возвращает результат IRigVMEditorAssetInterface::RenameGraph с аргументами InNodePath, InNewName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 998–998

```
998 Возвращает IRigVMEditorAssetInterface::RenameGraph(InNodePath, InNewName)
```

<a id="sym-737126"></a>

## URigVMEditorAsset::RecompileVM

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 1001 · prototype

```
UE_API void URigVMEditorAsset::RecompileVM()
```

[Разбор связанной реализации](symbols-0735.md#sym-734118)

<a id="sym-737127"></a>

## URigVMEditorAsset::RecompileVMIfRequired

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 1003 · function

```
void URigVMEditorAsset::RecompileVMIfRequired()
```

Передаёт управление IRigVMEditorAssetInterface::RecompileVMIfRequired без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1003–1003

```
1003 Вызывает IRigVMEditorAssetInterface::RecompileVMIfRequired()
```

<a id="sym-737128"></a>

## URigVMEditorAsset::RequestAutoVMRecompilation

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 1005 · function

```
void URigVMEditorAsset::RequestAutoVMRecompilation()
```

Передаёт управление IRigVMEditorAssetInterface::RequestAutoVMRecompilation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1005–1005

```
1005 Вызывает IRigVMEditorAssetInterface::RequestAutoVMRecompilation()
```

<a id="sym-737129"></a>

## URigVMEditorAsset::SetAutoVMRecompile

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 1007 · function

```
void URigVMEditorAsset::SetAutoVMRecompile(bool bAutoRecompile)
```

Передаёт управление IRigVMEditorAssetInterface::SetAutoVMRecompile с аргументами bAutoRecompile. Сам вызов записан как отдельная инструкция.

AST · строки 1007–1007

```
1007 Вызывает IRigVMEditorAssetInterface::SetAutoVMRecompile(bAutoRecompile)
```

<a id="sym-737130"></a>

## URigVMEditorAsset::GetAutoVMRecompile

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 1009 · function

```
bool URigVMEditorAsset::GetAutoVMRecompile() const
```

Возвращает результат IRigVMEditorAssetInterface::GetAutoVMRecompile без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1009–1009

```
1009 Возвращает IRigVMEditorAssetInterface::GetAutoVMRecompile()
```

<a id="sym-737131"></a>

## URigVMEditorAsset::RequestRigVMInit

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 1011 · function

```
void URigVMEditorAsset::RequestRigVMInit()
```

Передаёт управление IRigVMEditorAssetInterface::RequestRigVMInit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1011–1011

```
1011 Вызывает IRigVMEditorAssetInterface::RequestRigVMInit()
```

<a id="sym-737132"></a>

## URigVMEditorAsset::GetModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 1013 · function

```
URigVMGraph * URigVMEditorAsset::GetModel(const UEdGraph * InEdGraph=nullptr) const
```

Возвращает результат IRigVMEditorAssetInterface::GetModel с аргументами InEdGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1013–1013

```
1013 Возвращает IRigVMEditorAssetInterface::GetModel(InEdGraph)
```

<a id="sym-737133"></a>

## URigVMEditorAsset::GetDefaultModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 1015 · function

```
URigVMGraph * URigVMEditorAsset::GetDefaultModel() const
```

Возвращает результат IRigVMEditorAssetInterface::GetDefaultModel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1015–1015

```
1015 Возвращает IRigVMEditorAssetInterface::GetDefaultModel()
```

<a id="sym-737134"></a>

## URigVMEditorAsset::GetAllModels

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 1017 · function

```
TArray<URigVMGraph * > URigVMEditorAsset::GetAllModels() const
```

Возвращает результат IRigVMEditorAssetInterface::GetAllModels без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1017–1017

```
1017 Возвращает IRigVMEditorAssetInterface::GetAllModels()
```

<a id="sym-737135"></a>

## URigVMEditorAsset::GetLocalFunctionLibrary

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 1019 · function

```
URigVMFunctionLibrary * URigVMEditorAsset::GetLocalFunctionLibrary() const
```

Возвращает результат IRigVMEditorAssetInterface::GetLocalFunctionLibrary без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1019–1019

```
1019 Возвращает IRigVMEditorAssetInterface::GetLocalFunctionLibrary()
```

<a id="sym-737136"></a>

## URigVMEditorAsset::GetOrCreateLocalFunctionLibrary

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 1021 · function

```
URigVMFunctionLibrary * URigVMEditorAsset::GetOrCreateLocalFunctionLibrary(bool bSetupUndoRedo=true)
```

Возвращает результат IRigVMEditorAssetInterface::GetOrCreateLocalFunctionLibrary с аргументами bSetupUndoRedo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1021–1021

```
1021 Возвращает IRigVMEditorAssetInterface::GetOrCreateLocalFunctionLibrary(bSetupUndoRedo)
```

<a id="sym-737137"></a>

## URigVMEditorAsset::AddModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 1023 · function

```
URigVMGraph * URigVMEditorAsset::AddModel(FString InName=TEXT ("Rig Graph"),bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

Возвращает результат IRigVMEditorAssetInterface::AddModel с аргументами InName, bSetupUndoRedo, bPrintPythonCommand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1023–1023

```
1023 Возвращает IRigVMEditorAssetInterface::AddModel(InName, bSetupUndoRedo, bPrintPythonCommand)
```

<a id="sym-737138"></a>

## URigVMEditorAsset::RemoveModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 1025 · function

```
bool URigVMEditorAsset::RemoveModel(FString InName=TEXT ("Rig Graph"),bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

Возвращает результат IRigVMEditorAssetInterface::RemoveModel с аргументами InName, bSetupUndoRedo, bPrintPythonCommand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1025–1025

```
1025 Возвращает IRigVMEditorAssetInterface::RemoveModel(InName, bSetupUndoRedo, bPrintPythonCommand)
```

<a id="sym-737139"></a>

## URigVMEditorAsset::GetFocusedModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 1027 · function

```
URigVMGraph * URigVMEditorAsset::GetFocusedModel() const
```

Возвращает результат IRigVMEditorAssetInterface::GetFocusedModel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1027–1027

```
1027 Возвращает IRigVMEditorAssetInterface::GetFocusedModel()
```

<a id="sym-737140"></a>

## URigVMEditorAsset::GetController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 1029 · function

```
URigVMController * URigVMEditorAsset::GetController(const URigVMGraph * InGraph=nullptr) const
```

Возвращает результат IRigVMEditorAssetInterface::GetController с аргументами InGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1029–1029

```
1029 Возвращает IRigVMEditorAssetInterface::GetController(InGraph)
```

<a id="sym-737141"></a>

## URigVMEditorAsset::GetController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 1030 · function

```
URigVMController * URigVMEditorAsset::GetController(const UEdGraph * InGraph) const
```

Возвращает результат IRigVMEditorAssetInterface::GetController с аргументами InGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1030–1030

```
1030 Возвращает IRigVMEditorAssetInterface::GetController(InGraph)
```

<a id="sym-737142"></a>

## URigVMEditorAsset::GetControllerByName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 1032 · function

```
URigVMController * URigVMEditorAsset::GetControllerByName(const FString InGraphName=TEXT ("")) const
```

Возвращает результат IRigVMEditorAssetInterface::GetControllerByName с аргументами InGraphName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1032–1032

```
1032 Возвращает IRigVMEditorAssetInterface::GetControllerByName(InGraphName)
```

<a id="sym-737143"></a>

## URigVMEditorAsset::GetOrCreateController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 1034 · function

```
URigVMController * URigVMEditorAsset::GetOrCreateController(URigVMGraph * InGraph=nullptr)
```

Возвращает результат IRigVMEditorAssetInterface::GetOrCreateController с аргументами InGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1034–1034

```
1034 Возвращает IRigVMEditorAssetInterface::GetOrCreateController(InGraph)
```

<a id="sym-737144"></a>

## URigVMEditorAsset::GetOrCreateController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 1035 · function

```
URigVMController * URigVMEditorAsset::GetOrCreateController(const UEdGraph * InGraph)
```

Возвращает результат IRigVMEditorAssetInterface::GetOrCreateController с аргументами InGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1035–1035

```
1035 Возвращает IRigVMEditorAssetInterface::GetOrCreateController(InGraph)
```

<a id="sym-737145"></a>

## URigVMEditorAsset::GeneratePythonCommands

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 1037 · function

```
TArray<FString> URigVMEditorAsset::GeneratePythonCommands()
```

Возвращает результат IRigVMEditorAssetInterface::GeneratePythonCommands без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1037–1037

```
1037 Возвращает IRigVMEditorAssetInterface::GeneratePythonCommands()
```

<a id="sym-737146"></a>

## URigVMEditorAsset::GeneratePythonCommands

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 1039 · function

```
TArray<FString> URigVMEditorAsset::GeneratePythonCommands(const FString InNewBlueprintName)
```

AST · строки 1039–1039

```
1039 Возвращает TArray<FString>()
```

<a id="sym-737147"></a>

## URigVMEditorAsset::GetRequiredPlugins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 1040 · prototype

```
UE_API const TArray<FString> & URigVMEditorAsset::GetRequiredPlugins(bool bRefresh=true) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734119)

<a id="sym-737148"></a>

## URigVMEditorAsset::GetVariablesPropertyBag

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 1041 · prototype

```
UE_API FRigVMPropertyBag * URigVMEditorAsset::GetVariablesPropertyBag()
```

[Разбор связанной реализации](symbols-0735.md#sym-734120)

<a id="sym-737149"></a>

## URigVMEditorAsset::GetDrawContainer

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 1042 · prototype

```
UE_API FRigVMDrawContainer & URigVMEditorAsset::GetDrawContainer()
```

[Разбор связанной реализации](symbols-0735.md#sym-734121)

<a id="sym-737150"></a>

## URigVMEditorAsset::GetPanelNodeFactoryName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 1043 · function

```
const FLazyName & URigVMEditorAsset::GetPanelNodeFactoryName() const
```

Возвращает результат IRigVMEditorAssetInterface::GetPanelNodeFactoryName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1043–1043

```
1043 Возвращает IRigVMEditorAssetInterface::GetPanelNodeFactoryName()
```

<a id="sym-737151"></a>

## URigVMEditorAsset::GetPanelPinFactoryName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 1044 · function

```
const FLazyName & URigVMEditorAsset::GetPanelPinFactoryName() const
```

Возвращает результат IRigVMEditorAssetInterface::GetPanelPinFactoryName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1044–1044

```
1044 Возвращает IRigVMEditorAssetInterface::GetPanelPinFactoryName()
```

<a id="sym-737152"></a>

## URigVMEditorAsset::GeneratePythonContextCommands

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 1047 · prototype

```
UE_API TArray<FString> URigVMEditorAsset::GeneratePythonContextCommands(const FString InNewBlueprintName,bool bCreateAsset)
```

[Разбор связанной реализации](symbols-0735.md#sym-734122)

<a id="sym-737153"></a>

## FRigVMBlueprintCompileScope::FRigVMBlueprintCompileScope

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 1058 · prototype

```
UE_API FRigVMBlueprintCompileScope::FRigVMBlueprintCompileScope(FRigVMEditorAssetInterfacePtr InBlueprint)
```

[Разбор связанной реализации](symbols-0735.md#sym-734123)

<a id="sym-737154"></a>

## FRigVMBlueprintCompileScope::~FRigVMBlueprintCompileScope

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 1060 · prototype

```
UE_API FRigVMBlueprintCompileScope::~FRigVMBlueprintCompileScope()
```

[Разбор связанной реализации](symbols-0735.md#sym-734124)

<a id="sym-737155"></a>

## FGuardSkipDirtyBlueprintStatus::FGuardSkipDirtyBlueprintStatus

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 1069 · function

```
FGuardSkipDirtyBlueprintStatus::FGuardSkipDirtyBlueprintStatus(FRigVMEditorAssetInterfacePtr InBlueprint,bool bNewValue)
```

AST · строки 1069–1077

```
1071 Если (InBlueprint)
1073   Записывает в WeakBlueprint значение InBlueprint
1074   Записывает в bOldValue значение InBlueprint->bSkipDirtyBlueprintStatus
1075   Записывает в InBlueprint->bSkipDirtyBlueprintStatus значение bNewValue
```

<a id="sym-737156"></a>

## FGuardSkipDirtyBlueprintStatus::~FGuardSkipDirtyBlueprintStatus

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMEditorAsset.h, строка 1078 · function

```
FGuardSkipDirtyBlueprintStatus::~FGuardSkipDirtyBlueprintStatus()
```

AST · строки 1078–1087

```
1080 Если (UObject* Asset = WeakBlueprint.GetWeakObjectPtr().Get())
1082   Если (FRigVMEditorAssetInterfacePtr Interface = Asset)
1084     Записывает в Interface->bSkipDirtyBlueprintStatus значение bOldValue
```

<a id="sym-737157"></a>

## RigVMJsonUtils::MakeJsonWriter

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMJsonUtils.h, строка 34 · prototype

```
FJsonWriterRef RigVMJsonUtils::MakeJsonWriter(FString & OutJsonText)
```

[Разбор связанной реализации](symbols-0735.md#sym-734132)

<a id="sym-737158"></a>

## RigVMJsonUtils::FIntrospectionSettings::FIntrospectionSettings

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMJsonUtils.h, строка 38 · prototype

```
RigVMJsonUtils::FIntrospectionSettings::FIntrospectionSettings(FRigVMRegistryHandle & InRegistry)
```

[Разбор связанной реализации](symbols-0735.md#sym-734130)

<a id="sym-737159"></a>

## RigVMJsonUtils::FIntrospectionSettings::AddDiscoveredType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMJsonUtils.h, строка 40 · prototype

```
void RigVMJsonUtils::FIntrospectionSettings::AddDiscoveredType(const TRigVMTypeIndex & InTypeIndex)
```

[Разбор связанной реализации](symbols-0735.md#sym-734131)

<a id="sym-737160"></a>

## RigVMJsonUtils::AvailableNodesToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMJsonUtils.h, строка 56 · prototype

```
TSharedPtr<FJsonObject> RigVMJsonUtils::AvailableNodesToJson(FIntrospectionSettings & InSettings,TFunction<bool (const UScriptStruct *)> InFilterCallback)
```

[Разбор связанной реализации](symbols-0735.md#sym-734133)

Комментарий исходника

```
introspection for the registry
```

<a id="sym-737161"></a>

## RigVMJsonUtils::ToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMJsonUtils.h, строка 57 · prototype

```
TSharedPtr<FJsonObject> RigVMJsonUtils::ToJson(FIntrospectionSettings & InSettings,const FRigVMFunction * InFunction)
```

[Разбор связанной реализации](symbols-0735.md#sym-734134)

<a id="sym-737162"></a>

## RigVMJsonUtils::ToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMJsonUtils.h, строка 58 · prototype

```
TSharedPtr<FJsonObject> RigVMJsonUtils::ToJson(FIntrospectionSettings & InSettings,const FRigVMDispatchFactory * InFactory)
```

[Разбор связанной реализации](symbols-0735.md#sym-734136)

<a id="sym-737163"></a>

## RigVMJsonUtils::ToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMJsonUtils.h, строка 59 · prototype

```
TSharedPtr<FJsonObject> RigVMJsonUtils::ToJson(FIntrospectionSettings & InSettings,const TRigVMTypeIndex & InTypeIndex)
```

[Разбор связанной реализации](symbols-0735.md#sym-734137)

<a id="sym-737164"></a>

## RigVMJsonUtils::GenericStructAttributesToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMJsonUtils.h, строка 60 · prototype

```
bool RigVMJsonUtils::GenericStructAttributesToJson(FIntrospectionSettings & InSettings,const UScriptStruct * InStruct,FJsonObject * OutJsonObject)
```

[Разбор связанной реализации](symbols-0735.md#sym-734138)

<a id="sym-737165"></a>

## RigVMJsonUtils::ToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMJsonUtils.h, строка 63 · prototype

```
TSharedPtr<FJsonObject> RigVMJsonUtils::ToJson(FIntrospectionSettings & InSettings,const IRigVMEditorAssetInterface * InAsset)
```

[Разбор связанной реализации](symbols-0735.md#sym-734139)

Комментарий исходника

```
introspection for existing graphs
```

<a id="sym-737166"></a>

## RigVMJsonUtils::ToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMJsonUtils.h, строка 64 · prototype

```
TSharedPtr<FJsonObject> RigVMJsonUtils::ToJson(FIntrospectionSettings & InSettings,const URigVMGraph * InGraph,bool bOnlySelection=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734140)

<a id="sym-737167"></a>

## RigVMJsonUtils::ToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMJsonUtils.h, строка 65 · prototype

```
TSharedPtr<FJsonObject> RigVMJsonUtils::ToJson(FIntrospectionSettings & InSettings,const URigVMNode * InNode)
```

[Разбор связанной реализации](symbols-0735.md#sym-734141)

<a id="sym-737168"></a>

## RigVMJsonUtils::ToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMJsonUtils.h, строка 66 · prototype

```
TSharedPtr<FJsonObject> RigVMJsonUtils::ToJson(FIntrospectionSettings & InSettings,const URigVMPin * InPin)
```

[Разбор связанной реализации](symbols-0735.md#sym-734142)

<a id="sym-737169"></a>

## RigVMJsonUtils::ToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMJsonUtils.h, строка 67 · prototype

```
TSharedPtr<FJsonObject> RigVMJsonUtils::ToJson(FIntrospectionSettings & InSettings,const URigVMLink * InLink)
```

[Разбор связанной реализации](symbols-0735.md#sym-734143)

<a id="sym-737170"></a>

## RigVMJsonUtils::ToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMJsonUtils.h, строка 68 · prototype

```
TSharedPtr<FJsonObject> RigVMJsonUtils::ToJson(FIntrospectionSettings & InSettings,const FRigVMGraphVariableDescription & InVariable)
```

[Разбор связанной реализации](symbols-0735.md#sym-734144)

<a id="sym-737171"></a>

## RigVMJsonUtils::StructValueToJson

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMJsonUtils.h, строка 71 · prototype

```
FString RigVMJsonUtils::StructValueToJson(const UScriptStruct * InScriptStruct,const void * InMemory)
```

[Разбор связанной реализации](symbols-0735.md#sym-734145)

Комментарий исходника

```
string conversion
```

<a id="sym-737172"></a>

## URigVMAggregateNode::URigVMAggregateNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMAggregateNode.h, строка 26 · prototype

```
UE_API URigVMAggregateNode::URigVMAggregateNode()
```

[Разбор связанной реализации](symbols-0735.md#sym-734146)

Комментарий исходника

```
default constructor
```

<a id="sym-737173"></a>

## URigVMAggregateNode::GetNodeTitle

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMAggregateNode.h, строка 29 · prototype

```
UE_API FString URigVMAggregateNode::GetNodeTitle() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734157)

Комментарий исходника

```
URigVMUnitNode interface
```

<a id="sym-737174"></a>

## URigVMAggregateNode::GetNodeColor

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMAggregateNode.h, строка 30 · prototype

```
UE_API FLinearColor URigVMAggregateNode::GetNodeColor() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734158)

<a id="sym-737175"></a>

## URigVMAggregateNode::GetMethodName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMAggregateNode.h, строка 31 · prototype

```
UE_API FName URigVMAggregateNode::GetMethodName() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734159)

<a id="sym-737176"></a>

## URigVMAggregateNode::GetToolTipText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMAggregateNode.h, строка 32 · prototype

```
UE_API FText URigVMAggregateNode::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734160)

<a id="sym-737177"></a>

## URigVMAggregateNode::GetToolTipTextForPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMAggregateNode.h, строка 33 · prototype

```
UE_API FText URigVMAggregateNode::GetToolTipTextForPin(const URigVMPin * InPin) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734161)

<a id="sym-737178"></a>

## URigVMAggregateNode::IsAggregate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMAggregateNode.h, строка 36 · function

```
bool URigVMAggregateNode::IsAggregate() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-737179"></a>

## URigVMAggregateNode::IsInputAggregate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMAggregateNode.h, строка 38 · prototype

```
UE_API bool URigVMAggregateNode::IsInputAggregate() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734147)

<a id="sym-737180"></a>

## URigVMAggregateNode::GetFirstInnerNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMAggregateNode.h, строка 40 · prototype

```
UE_API URigVMNode * URigVMAggregateNode::GetFirstInnerNode() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734148)

<a id="sym-737181"></a>

## URigVMAggregateNode::GetLastInnerNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMAggregateNode.h, строка 41 · prototype

```
UE_API URigVMNode * URigVMAggregateNode::GetLastInnerNode() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734149)

<a id="sym-737182"></a>

## URigVMAggregateNode::GetFirstAggregatePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMAggregateNode.h, строка 43 · prototype

```
UE_API URigVMPin * URigVMAggregateNode::GetFirstAggregatePin() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734150)

<a id="sym-737183"></a>

## URigVMAggregateNode::GetSecondAggregatePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMAggregateNode.h, строка 44 · prototype

```
UE_API URigVMPin * URigVMAggregateNode::GetSecondAggregatePin() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734151)

<a id="sym-737184"></a>

## URigVMAggregateNode::GetOppositeAggregatePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMAggregateNode.h, строка 45 · prototype

```
UE_API URigVMPin * URigVMAggregateNode::GetOppositeAggregatePin() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734152)

<a id="sym-737185"></a>

## URigVMAggregateNode::GetAggregateInputs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMAggregateNode.h, строка 46 · prototype

```
UE_API TArray<URigVMPin * > URigVMAggregateNode::GetAggregateInputs() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734153)

<a id="sym-737186"></a>

## URigVMAggregateNode::GetAggregateOutputs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMAggregateNode.h, строка 47 · prototype

```
UE_API TArray<URigVMPin * > URigVMAggregateNode::GetAggregateOutputs() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734154)

<a id="sym-737187"></a>

## URigVMAggregateNode::GetOriginalDefaultValueForRootPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMAggregateNode.h, строка 51 · prototype

```
UE_API FString URigVMAggregateNode::GetOriginalDefaultValueForRootPin(const URigVMPin * InRootPin) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734155)

<a id="sym-737188"></a>

## URigVMAggregateNode::InvalidateCache

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMAggregateNode.h, строка 55 · prototype

```
UE_API void URigVMAggregateNode::InvalidateCache()
```

[Разбор связанной реализации](symbols-0735.md#sym-734156)

<a id="sym-737189"></a>

## UDEPRECATED_RigVMArrayNode::UDEPRECATED_RigVMArrayNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMArrayNode.h, строка 22 · prototype

```
UE_API UDEPRECATED_RigVMArrayNode::UDEPRECATED_RigVMArrayNode()
```

[Разбор связанной реализации](symbols-0735.md#sym-734162)

Комментарий исходника

```
Default constructor
```

<a id="sym-737190"></a>

## UDEPRECATED_RigVMArrayNode::GetOpCode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMArrayNode.h, строка 26 · prototype

```
UE_API ERigVMOpCode UDEPRECATED_RigVMArrayNode::GetOpCode() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734163)

Комментарий исходника

```
Returns the op code of this node
```

<a id="sym-737191"></a>

## UDEPRECATED_RigVMArrayNode::GetCPPType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMArrayNode.h, строка 30 · prototype

```
UE_API FString UDEPRECATED_RigVMArrayNode::GetCPPType() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734164)

Комментарий исходника

```
Returns the C++ data type of the element
```

<a id="sym-737192"></a>

## UDEPRECATED_RigVMArrayNode::GetCPPTypeObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMArrayNode.h, строка 34 · prototype

```
UE_API UObject * UDEPRECATED_RigVMArrayNode::GetCPPTypeObject() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734165)

Комментарий исходника

```
Returns the C++ data type struct of the array (or nullptr)
```

<a id="sym-737193"></a>

## URigVMCollapseNode::URigVMCollapseNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMCollapseNode.h, строка 22 · prototype

```
UE_API URigVMCollapseNode::URigVMCollapseNode()
```

[Разбор связанной реализации](symbols-0735.md#sym-734166)

<a id="sym-737194"></a>

## URigVMCollapseNode::GetToolTipText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMCollapseNode.h, строка 25 · prototype

```
UE_API FText URigVMCollapseNode::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734167)

Комментарий исходника

```
RigVM node interface
```

<a id="sym-737195"></a>

## URigVMCollapseNode::GetNodeCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMCollapseNode.h, строка 28 · function

```
FString URigVMCollapseNode::GetNodeCategory() const
```

AST · строки 28–28

```
28 Возвращает NodeCategory
```

<a id="sym-737196"></a>

## URigVMCollapseNode::GetNodeKeywords

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMCollapseNode.h, строка 29 · function

```
FString URigVMCollapseNode::GetNodeKeywords() const
```

AST · строки 29–29

```
29 Возвращает NodeKeywords
```

<a id="sym-737197"></a>

## URigVMCollapseNode::GetNodeDescription

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMCollapseNode.h, строка 30 · function

```
FString URigVMCollapseNode::GetNodeDescription() const
```

AST · строки 30–30

```
30 Возвращает NodeDescription
```

<a id="sym-737198"></a>

## URigVMCollapseNode::GetLibrary

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMCollapseNode.h, строка 31 · prototype

```
UE_API URigVMFunctionLibrary * URigVMCollapseNode::GetLibrary() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734168)

<a id="sym-737199"></a>

## URigVMCollapseNode::IsGraphFunctionDefinition

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMCollapseNode.h, строка 32 · function

```
bool URigVMCollapseNode::IsGraphFunctionDefinition() const
```

AST · строки 32–32

```
32 Возвращает GetLibrary() != nullptr
```

<a id="sym-737200"></a>

## URigVMCollapseNode::GetContainedGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMCollapseNode.h, строка 33 · function

```
URigVMGraph * URigVMCollapseNode::GetContainedGraph() const
```

AST · строки 33–33

```
33 Возвращает ContainedGraph
```

<a id="sym-737201"></a>

## URigVMCollapseNode::GetExternalVariables

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMCollapseNode.h, строка 34 · prototype

```
UE_API TArray<FRigVMExternalVariable> URigVMCollapseNode::GetExternalVariables() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734170)

<a id="sym-737202"></a>

## URigVMCollapseNode::IsPure

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMCollapseNode.h, строка 35 · prototype

```
UE_API bool URigVMCollapseNode::IsPure() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734169)

<a id="sym-737203"></a>

## URigVMCollapseNode::GetEditorSubGraphName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMCollapseNode.h, строка 37 · prototype

```
UE_API FString URigVMCollapseNode::GetEditorSubGraphName() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734171)

<a id="sym-737204"></a>

## URigVMCollapseNode::FindPinGuid

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMCollapseNode.h, строка 39 · prototype

```
UE_API FGuid URigVMCollapseNode::FindPinGuid(const URigVMPin * InPin) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734172)

<a id="sym-737205"></a>

## URigVMCommentNode::URigVMCommentNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMCommentNode.h, строка 32 · prototype

```
UE_API URigVMCommentNode::URigVMCommentNode()
```

[Разбор связанной реализации](symbols-0735.md#sym-734173)

Комментарий исходника

```
Default constructor
```

<a id="sym-737206"></a>

## URigVMCommentNode::GetNodeTitle

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMCommentNode.h, строка 35 · function

```
FString URigVMCommentNode::GetNodeTitle() const
```

Возвращает результат GetCommentText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает GetCommentText()
```

<a id="sym-737207"></a>

## URigVMCommentNode::GetCommentText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMCommentNode.h, строка 39 · prototype

```
UE_API FString URigVMCommentNode::GetCommentText() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734174)

Комментарий исходника

```
Returns the current user provided text of this comment.
```

<a id="sym-737208"></a>

## URigVMCommentNode::GetCommentFontSize

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMCommentNode.h, строка 43 · prototype

```
UE_API int32 URigVMCommentNode::GetCommentFontSize() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734175)

Комментарий исходника

```
Returns the current user provided font size of this comment.
```

<a id="sym-737209"></a>

## URigVMCommentNode::GetCommentBubbleVisible

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMCommentNode.h, строка 47 · prototype

```
UE_API bool URigVMCommentNode::GetCommentBubbleVisible() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734176)

Комментарий исходника

```
Returns the current user provided bubble visibility of this comment.
```

<a id="sym-737210"></a>

## URigVMCommentNode::GetCommentColorBubble

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMCommentNode.h, строка 51 · prototype

```
UE_API bool URigVMCommentNode::GetCommentColorBubble() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734177)

Комментарий исходника

```
Returns the current user provided bubble color inheritance of this comment.
```

<a id="sym-737211"></a>

## URigVMDispatchNode::GetNodeTitle

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMDispatchNode.h, строка 39 · prototype

```
UE_API FString URigVMDispatchNode::GetNodeTitle() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734178)

Комментарий исходника

```
Override node functions
```

<a id="sym-737212"></a>

## URigVMDispatchNode::SupportsRenaming

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMDispatchNode.h, строка 40 · prototype

```
UE_API bool URigVMDispatchNode::SupportsRenaming() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734179)

<a id="sym-737213"></a>

## URigVMDispatchNode::GetToolTipText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMDispatchNode.h, строка 41 · prototype

```
UE_API FText URigVMDispatchNode::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734180)

<a id="sym-737214"></a>

## URigVMDispatchNode::GetNodeColor

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMDispatchNode.h, строка 42 · prototype

```
UE_API FLinearColor URigVMDispatchNode::GetNodeColor() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734181)

<a id="sym-737215"></a>

## URigVMDispatchNode::IsDefinedAsConstant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMDispatchNode.h, строка 43 · prototype

```
UE_API bool URigVMDispatchNode::IsDefinedAsConstant() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734182)

<a id="sym-737216"></a>

## URigVMDispatchNode::IsDefinedAsVarying

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMDispatchNode.h, строка 44 · prototype

```
UE_API bool URigVMDispatchNode::IsDefinedAsVarying() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734183)

<a id="sym-737217"></a>

## URigVMDispatchNode::IsPure

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMDispatchNode.h, строка 45 · prototype

```
UE_API bool URigVMDispatchNode::IsPure() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734184)

<a id="sym-737218"></a>

## URigVMDispatchNode::GetControlFlowBlocks

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMDispatchNode.h, строка 46 · prototype

```
UE_API const TArray<FName> & URigVMDispatchNode::GetControlFlowBlocks() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734185)

<a id="sym-737219"></a>

## URigVMDispatchNode::IsControlFlowBlockSliced

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMDispatchNode.h, строка 47 · prototype

```
UE_API const bool URigVMDispatchNode::IsControlFlowBlockSliced(const FName & InBlockName) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734186)

<a id="sym-737220"></a>

## URigVMDispatchNode::GetAggregateInputs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMDispatchNode.h, строка 48 · prototype

```
UE_API TArray<URigVMPin * > URigVMDispatchNode::GetAggregateInputs() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734192)

<a id="sym-737221"></a>

## URigVMDispatchNode::GetAggregateOutputs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMDispatchNode.h, строка 49 · prototype

```
UE_API TArray<URigVMPin * > URigVMDispatchNode::GetAggregateOutputs() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734193)

<a id="sym-737222"></a>

## URigVMDispatchNode::GetNextAggregateName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMDispatchNode.h, строка 50 · prototype

```
UE_API FName URigVMDispatchNode::GetNextAggregateName(const FName & InLastAggregatePinName) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734194)

<a id="sym-737223"></a>

## URigVMDispatchNode::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMDispatchNode.h, строка 51 · prototype

```
UE_API FRigVMStructUpgradeInfo URigVMDispatchNode::GetUpgradeInfo() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734202)

<a id="sym-737224"></a>

## URigVMDispatchNode::GetDisplayNameForPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMDispatchNode.h, строка 52 · prototype

```
UE_API FName URigVMDispatchNode::GetDisplayNameForPin(const URigVMPin * InPin) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734203)

<a id="sym-737225"></a>

## URigVMDispatchNode::GetFactory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMDispatchNode.h, строка 54 · prototype

```
UE_API const FRigVMDispatchFactory * URigVMDispatchNode::GetFactory() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734195)

<a id="sym-737226"></a>

## URigVMDispatchNode::IsOutDated

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMDispatchNode.h, строка 55 · prototype

```
UE_API bool URigVMDispatchNode::IsOutDated() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734188)

<a id="sym-737227"></a>

## URigVMDispatchNode::GetDeprecatedMetadata

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMDispatchNode.h, строка 56 · prototype

```
UE_API FString URigVMDispatchNode::GetDeprecatedMetadata() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734189)

<a id="sym-737228"></a>

## URigVMDispatchNode::GetDispatchContext

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMDispatchNode.h, строка 58 · prototype

```
UE_API FRigVMDispatchContext URigVMDispatchNode::GetDispatchContext() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734190)

<a id="sym-737229"></a>

## URigVMDispatchNode::ConstructFactoryInstance

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMDispatchNode.h, строка 62 · prototype

```
UE_API TSharedPtr<FStructOnScope> URigVMDispatchNode::ConstructFactoryInstance(bool bUseDefault=false,FString * OutFactoryDefault=nullptr) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734191)

Комментарий исходника

```
Returns an instance of the factory with the current values.
@param bUseDefault If set to true the default struct will be created - otherwise the struct will contains the values from the node
```

<a id="sym-737230"></a>

## URigVMDispatchNode::ConstructFactoryInstance

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMDispatchNode.h, строка 69 · function

```
T URigVMDispatchNode::ConstructFactoryInstance() const
```

AST · строки 69–79

```
71 Если (!ensure(T::StaticStruct() == GetFactoryStruct()))
73   Возвращает T()
76 Объявляет — TSharedPtr<FStructOnScope> Instance = ConstructFactoryInstance(false);
77 Объявляет — const T& InstanceRef = *(const T*)Instance->GetStructMemory();
78 Возвращает InstanceRef
```

<a id="sym-737231"></a>

## URigVMDispatchNode::GetToolTipTextForPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMDispatchNode.h, строка 83 · prototype

```
UE_API FText URigVMDispatchNode::GetToolTipTextForPin(const URigVMPin * InPin) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734187)

<a id="sym-737232"></a>

## URigVMDispatchNode::GetFactoryStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMDispatchNode.h, строка 84 · prototype

```
UE_API const UScriptStruct * URigVMDispatchNode::GetFactoryStruct() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734196)

<a id="sym-737233"></a>

## URigVMDispatchNode::InvalidateCache

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMDispatchNode.h, строка 85 · prototype

```
UE_API void URigVMDispatchNode::InvalidateCache()
```

[Разбор связанной реализации](symbols-0735.md#sym-734197)

<a id="sym-737234"></a>

## URigVMDispatchNode::ShouldInputPinComputeLazily

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMDispatchNode.h, строка 86 · prototype

```
UE_API bool URigVMDispatchNode::ShouldInputPinComputeLazily(const URigVMPin * InPin) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734198)

<a id="sym-737235"></a>

## URigVMDispatchNode::IsPinConstant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMDispatchNode.h, строка 87 · prototype

```
UE_API bool URigVMDispatchNode::IsPinConstant(const URigVMPin * InPin) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734199)

<a id="sym-737236"></a>

## URigVMDispatchNode::GetOriginalDefaultValueForRootPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMDispatchNode.h, строка 88 · prototype

```
UE_API FString URigVMDispatchNode::GetOriginalDefaultValueForRootPin(const URigVMPin * InRootPin) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734200)

<a id="sym-737237"></a>

## URigVMDispatchNode::GetFactoryDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMDispatchNode.h, строка 89 · prototype

```
UE_API FString URigVMDispatchNode::GetFactoryDefaultValue() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734201)

<a id="sym-737238"></a>

## URigVMEnumNode::URigVMEnumNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMEnumNode.h, строка 31 · prototype

```
UE_API URigVMEnumNode::URigVMEnumNode()
```

[Разбор связанной реализации](symbols-0735.md#sym-734204)

Комментарий исходника

```
Default constructor
```

<a id="sym-737239"></a>

## URigVMEnumNode::GetNodeTitle

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMEnumNode.h, строка 34 · prototype

```
UE_API FString URigVMEnumNode::GetNodeTitle() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734205)

Комментарий исходника

```
Override of node title
```

<a id="sym-737240"></a>

## URigVMEnumNode::GetEnum

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMEnumNode.h, строка 38 · prototype

```
UE_API UEnum * URigVMEnumNode::GetEnum() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734206)

Комментарий исходника

```
Returns the enum itself
```

<a id="sym-737241"></a>

## URigVMEnumNode::GetCPPType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMEnumNode.h, строка 42 · prototype

```
UE_API FString URigVMEnumNode::GetCPPType() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734207)

Комментарий исходника

```
Returns the C++ data type of the parameter
```

<a id="sym-737242"></a>

## URigVMEnumNode::GetCPPTypeObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMEnumNode.h, строка 46 · prototype

```
UE_API UObject * URigVMEnumNode::GetCPPTypeObject() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734208)

Комментарий исходника

```
Returns the C++ data type struct of the parameter (or nullptr)
```

<a id="sym-737243"></a>

## URigVMEnumNode::GetDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMEnumNode.h, строка 49 · prototype

```
UE_API FString URigVMEnumNode::GetDefaultValue(const URigVMPin::FPinOverride & InOverride=URigVMPin::EmptyPinOverride) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734209)

Комментарий исходника

```
Returns the default value of the parameter as a string
```

<a id="sym-737244"></a>

## URigVMEnumNode::GetNodeColor

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMEnumNode.h, строка 52 · function

```
FLinearColor URigVMEnumNode::GetNodeColor() const
```

AST · строки 52–52

```
52 Возвращает FLinearColor::Blue
```

<a id="sym-737245"></a>

## URigVMEnumNode::IsDefinedAsVarying

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMEnumNode.h, строка 54 · function

```
bool URigVMEnumNode::IsDefinedAsVarying() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-737246"></a>

## URigVMFunctionEntryNode::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionEntryNode.h, строка 22 · function

```
UScriptStruct * URigVMFunctionEntryNode::GetScriptStruct() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 22–22

```
22 Возвращает nullptr
```

<a id="sym-737247"></a>

## URigVMFunctionEntryNode::GetTemplate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionEntryNode.h, строка 23 · function

```
const FRigVMTemplate * URigVMFunctionEntryNode::GetTemplate() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 23–23

```
23 Возвращает nullptr
```

<a id="sym-737248"></a>

## URigVMFunctionEntryNode::GetNotation

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionEntryNode.h, строка 24 · function

```
FName URigVMFunctionEntryNode::GetNotation() const
```

AST · строки 24–24

```
24 Возвращает NAME_None
```

<a id="sym-737249"></a>

## URigVMFunctionEntryNode::IsWithinLoop

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionEntryNode.h, строка 27 · prototype

```
UE_API bool URigVMFunctionEntryNode::IsWithinLoop() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734210)

Комментарий исходника

```
Override node functions
```

<a id="sym-737250"></a>

## URigVMFunctionEntryNode::GetNodeTitle

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionEntryNode.h, строка 30 · prototype

```
UE_API FString URigVMFunctionEntryNode::GetNodeTitle() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734211)

Комментарий исходника

```
URigVMNode interface
```

<a id="sym-737251"></a>

## URigVMFunctionInterfaceNode::GetStructureHash

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionInterfaceNode.h, строка 24 · prototype

```
UE_API uint32 URigVMFunctionInterfaceNode::GetStructureHash() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734212)

Комментарий исходника

```
Override template node functions
```

<a id="sym-737252"></a>

## URigVMFunctionInterfaceNode::GetNodeColor

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionInterfaceNode.h, строка 27 · prototype

```
UE_API FLinearColor URigVMFunctionInterfaceNode::GetNodeColor() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734213)

Комментарий исходника

```
Override node functions
```

<a id="sym-737253"></a>

## URigVMFunctionInterfaceNode::IsDefinedAsVarying

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionInterfaceNode.h, строка 28 · prototype

```
UE_API bool URigVMFunctionInterfaceNode::IsDefinedAsVarying() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734214)

<a id="sym-737254"></a>

## URigVMFunctionInterfaceNode::GetToolTipText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionInterfaceNode.h, строка 31 · prototype

```
UE_API FText URigVMFunctionInterfaceNode::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734215)

Комментарий исходника

```
URigVMNode interface
```

<a id="sym-737255"></a>

## URigVMFunctionInterfaceNode::GetToolTipTextForPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionInterfaceNode.h, строка 32 · prototype

```
UE_API FText URigVMFunctionInterfaceNode::GetToolTipTextForPin(const URigVMPin * InPin) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734216)

<a id="sym-737256"></a>

## URigVMFunctionInterfaceNode::IsInterfacePinUsed

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionInterfaceNode.h, строка 35 · prototype

```
UE_API bool URigVMFunctionInterfaceNode::IsInterfacePinUsed(const FName & InInterfacePinName) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734217)

Комментарий исходника

```
returns true if the interface pin is used for anything within the function / collapse graph
```

<a id="sym-737257"></a>

## URigVMFunctionInterfaceNode::FindReferencedNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionInterfaceNode.h, строка 38 · prototype

```
UE_API const URigVMCollapseNode * URigVMFunctionInterfaceNode::FindReferencedNode() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734218)

Комментарий исходника

```
find outer node which contains this interface node in its graph
```

<a id="sym-737258"></a>

## URigVMFunctionInterfaceNode::FindReferencedPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionInterfaceNode.h, строка 41 · prototype

```
UE_API const URigVMPin * URigVMFunctionInterfaceNode::FindReferencedPin(const URigVMPin * InPin) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734219)

Комментарий исходника

```
find pin in referenced node that represents this inner pin
```

<a id="sym-737259"></a>

## URigVMFunctionInterfaceNode::FindReferencedPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionInterfaceNode.h, строка 42 · prototype

```
UE_API const URigVMPin * URigVMFunctionInterfaceNode::FindReferencedPin(const FString & InPinPath) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734220)

<a id="sym-737260"></a>

## URigVMFunctionReferenceNode::GetNodeTitle

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 26 · prototype

```
UE_API FString URigVMFunctionReferenceNode::GetNodeTitle() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734221)

Комментарий исходника

```
URigVMNode interface
```

<a id="sym-737261"></a>

## URigVMFunctionReferenceNode::GetNodeColor

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 27 · prototype

```
UE_API FLinearColor URigVMFunctionReferenceNode::GetNodeColor() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734222)

<a id="sym-737262"></a>

## URigVMFunctionReferenceNode::GetToolTipText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 28 · prototype

```
UE_API FText URigVMFunctionReferenceNode::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734223)

<a id="sym-737263"></a>

## URigVMFunctionReferenceNode::GetDisplayNameForPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 29 · prototype

```
UE_API FName URigVMFunctionReferenceNode::GetDisplayNameForPin(const URigVMPin * InPin) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734224)

<a id="sym-737264"></a>

## URigVMFunctionReferenceNode::GetCategoryForPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 30 · prototype

```
UE_API FString URigVMFunctionReferenceNode::GetCategoryForPin(const FString & InPinPath) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734226)

<a id="sym-737265"></a>

## URigVMFunctionReferenceNode::GetIndexInCategoryForPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 31 · prototype

```
UE_API int32 URigVMFunctionReferenceNode::GetIndexInCategoryForPin(const FString & InPinPath) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734227)

<a id="sym-737266"></a>

## URigVMFunctionReferenceNode::GetToolTipTextForPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 32 · prototype

```
UE_API FText URigVMFunctionReferenceNode::GetToolTipTextForPin(const URigVMPin * InPin) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734248)

<a id="sym-737267"></a>

## URigVMFunctionReferenceNode::GetPinCategories

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 33 · prototype

```
UE_API TArray<FString> URigVMFunctionReferenceNode::GetPinCategories() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734250)

<a id="sym-737268"></a>

## URigVMFunctionReferenceNode::GetNodeLayout

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 34 · prototype

```
UE_API FRigVMNodeLayout URigVMFunctionReferenceNode::GetNodeLayout(bool bIncludeEmptyCategories) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734251)

<a id="sym-737269"></a>

## URigVMFunctionReferenceNode::GetNodeCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 38 · prototype

```
UE_API FString URigVMFunctionReferenceNode::GetNodeCategory() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734228)

Комментарий исходника

```
URigVMLibraryNode interface
```

<a id="sym-737270"></a>

## URigVMFunctionReferenceNode::GetNodeKeywords

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 39 · prototype

```
UE_API FString URigVMFunctionReferenceNode::GetNodeKeywords() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734229)

<a id="sym-737271"></a>

## URigVMFunctionReferenceNode::GetExternalVariables

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 40 · prototype

```
UE_API TArray<FRigVMExternalVariable> URigVMFunctionReferenceNode::GetExternalVariables() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734234)

<a id="sym-737272"></a>

## URigVMFunctionReferenceNode::GetTemplate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 41 · function

```
const FRigVMTemplate * URigVMFunctionReferenceNode::GetTemplate() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 41–41

```
41 Возвращает nullptr
```

<a id="sym-737273"></a>

## URigVMFunctionReferenceNode::GetFunctionIdentifier

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 42 · prototype

```
UE_API FRigVMGraphFunctionIdentifier URigVMFunctionReferenceNode::GetFunctionIdentifier() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734252)

<a id="sym-737274"></a>

## URigVMFunctionReferenceNode::IsReferencedFunctionHostLoaded

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 45 · prototype

```
UE_API bool URigVMFunctionReferenceNode::IsReferencedFunctionHostLoaded() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734253)

<a id="sym-737275"></a>

## URigVMFunctionReferenceNode::IsReferencedNodeLoaded

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 46 · prototype

```
UE_API bool URigVMFunctionReferenceNode::IsReferencedNodeLoaded() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734254)

<a id="sym-737276"></a>

## URigVMFunctionReferenceNode::LoadReferencedNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 47 · prototype

```
UE_API URigVMLibraryNode * URigVMFunctionReferenceNode::LoadReferencedNode() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734255)

<a id="sym-737277"></a>

## URigVMFunctionReferenceNode::ReferencesFunctionInSamePackage

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 50 · prototype

```
UE_API bool URigVMFunctionReferenceNode::ReferencesFunctionInSamePackage() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734230)

Комментарий исходника

```
Variable remapping
```

<a id="sym-737278"></a>

## URigVMFunctionReferenceNode::RequiresVariableRemapping

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 51 · prototype

```
UE_API bool URigVMFunctionReferenceNode::RequiresVariableRemapping() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734231)

<a id="sym-737279"></a>

## URigVMFunctionReferenceNode::IsFullyRemapped

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 52 · prototype

```
UE_API bool URigVMFunctionReferenceNode::IsFullyRemapped() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734233)

<a id="sym-737280"></a>

## URigVMFunctionReferenceNode::GetVariableMap

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 53 · prototype

```
UE_API const TMap<FName,FName> URigVMFunctionReferenceNode::GetVariableMap() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734235)

<a id="sym-737281"></a>

## URigVMFunctionReferenceNode::GetOuterVariableName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 54 · prototype

```
UE_API FName URigVMFunctionReferenceNode::GetOuterVariableName(const FName & InInnerVariableName) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734236)

<a id="sym-737282"></a>

## URigVMFunctionReferenceNode::GetOuterVariablePath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 55 · prototype

```
UE_API FString URigVMFunctionReferenceNode::GetOuterVariablePath(const FName & InInnerVariableName) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734237)

<a id="sym-737283"></a>

## URigVMFunctionReferenceNode::GetStructureHash

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 58 · prototype

```
UE_API uint32 URigVMFunctionReferenceNode::GetStructureHash() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734239)

<a id="sym-737284"></a>

## URigVMFunctionReferenceNode::GetReferencedFunctionHeader_ForBlueprint

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 61 · function

```
FRigVMGraphFunctionHeader URigVMFunctionReferenceNode::GetReferencedFunctionHeader_ForBlueprint() const
```

Возвращает результат GetReferencedFunctionHeader без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает GetReferencedFunctionHeader()
```

<a id="sym-737285"></a>

## URigVMFunctionReferenceNode::GetReferencedFunctionHeader

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 63 · function

```
const FRigVMGraphFunctionHeader & URigVMFunctionReferenceNode::GetReferencedFunctionHeader() const
```

Границы Ctags · строки 63–63

```
63 Возвращает ReferencedFunctionHeader
```

<a id="sym-737286"></a>

## URigVMFunctionReferenceNode::UpdateFunctionHeaderFromHost

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 65 · prototype

```
UE_API void URigVMFunctionReferenceNode::UpdateFunctionHeaderFromHost()
```

[Разбор связанной реализации](symbols-0735.md#sym-734240)

<a id="sym-737287"></a>

## URigVMFunctionReferenceNode::GetReferencedFunctionData

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 67 · prototype

```
UE_API const FRigVMGraphFunctionData * URigVMFunctionReferenceNode::GetReferencedFunctionData(bool bLoadIfNecessary=true) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734241)

<a id="sym-737288"></a>

## URigVMFunctionReferenceNode::SupportsCallable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 68 · prototype

```
UE_API bool URigVMFunctionReferenceNode::SupportsCallable() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734242)

<a id="sym-737289"></a>

## URigVMFunctionReferenceNode::GetVariantTags

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 70 · prototype

```
UE_API TArray<FRigVMTag> URigVMFunctionReferenceNode::GetVariantTags() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734243)

<a id="sym-737290"></a>

## URigVMFunctionReferenceNode::GetReferenceNodeData

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 72 · prototype

```
UE_API FRigVMReferenceNodeData URigVMFunctionReferenceNode::GetReferenceNodeData() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734244)

<a id="sym-737291"></a>

## URigVMFunctionReferenceNode::GetOriginalDefaultValueForRootPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 76 · prototype

```
UE_API FString URigVMFunctionReferenceNode::GetOriginalDefaultValueForRootPin(const URigVMPin * InRootPin) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734245)

<a id="sym-737292"></a>

## URigVMFunctionReferenceNode::GetAssetExternalVariables

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 77 · prototype

```
UE_API TArray<FRigVMExternalVariable> URigVMFunctionReferenceNode::GetAssetExternalVariables() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734247)

<a id="sym-737293"></a>

## URigVMFunctionReferenceNode::GetInstructionsForVMImpl

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 81 · prototype

```
UE_API TArray<int32> URigVMFunctionReferenceNode::GetInstructionsForVMImpl(const FRigVMExtendedExecuteContext & Context,URigVM * InVM,const FRigVMASTProxy & InProxy=FRigVMASTProxy ()) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734256)

<a id="sym-737294"></a>

## URigVMFunctionReferenceNode::FindReferencedPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 82 · prototype

```
UE_API const URigVMPin * URigVMFunctionReferenceNode::FindReferencedPin(const URigVMPin * InPin) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734257)

<a id="sym-737295"></a>

## URigVMFunctionReferenceNode::FindReferencedPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReferenceNode.h, строка 83 · prototype

```
UE_API const URigVMPin * URigVMFunctionReferenceNode::FindReferencedPin(const FString & InPinPath) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734258)

<a id="sym-737296"></a>

## URigVMFunctionReturnNode::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReturnNode.h, строка 22 · function

```
UScriptStruct * URigVMFunctionReturnNode::GetScriptStruct() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 22–22

```
22 Возвращает nullptr
```

<a id="sym-737297"></a>

## URigVMFunctionReturnNode::GetTemplate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReturnNode.h, строка 23 · function

```
const FRigVMTemplate * URigVMFunctionReturnNode::GetTemplate() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 23–23

```
23 Возвращает nullptr
```

<a id="sym-737298"></a>

## URigVMFunctionReturnNode::GetNotation

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReturnNode.h, строка 24 · function

```
FName URigVMFunctionReturnNode::GetNotation() const
```

AST · строки 24–24

```
24 Возвращает NAME_None
```

<a id="sym-737299"></a>

## URigVMFunctionReturnNode::GetNodeTitle

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMFunctionReturnNode.h, строка 27 · prototype

```
UE_API FString URigVMFunctionReturnNode::GetNodeTitle() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734259)

Комментарий исходника

```
URigVMNode interface
```

<a id="sym-737300"></a>

## UDEPRECATED_RigVMIfNode::GetNotation

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMIfNode.h, строка 30 · prototype

```
UE_API FName UDEPRECATED_RigVMIfNode::GetNotation() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734260)

Комментарий исходника

```
Override from URigVMTemplateNode
```

<a id="sym-737301"></a>

## UDEPRECATED_RigVMIfNode::GetTemplate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMIfNode.h, строка 31 · prototype

```
UE_API const FRigVMTemplate * UDEPRECATED_RigVMIfNode::GetTemplate() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734261)

<a id="sym-737302"></a>

## UDEPRECATED_RigVMIfNode::IsSingleton

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMIfNode.h, строка 32 · function

```
bool UDEPRECATED_RigVMIfNode::IsSingleton() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-737303"></a>

## UDEPRECATED_RigVMIfNode::GetNodeTitle

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMIfNode.h, строка 35 · function

```
FString UDEPRECATED_RigVMIfNode::GetNodeTitle() const
```

AST · строки 35–35

```
35 Возвращает IfName
```

<a id="sym-737304"></a>

## UDEPRECATED_RigVMIfNode::GetNodeColor

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMIfNode.h, строка 36 · function

```
FLinearColor UDEPRECATED_RigVMIfNode::GetNodeColor() const
```

AST · строки 36–36

```
36 Возвращает FLinearColor::Black
```

<a id="sym-737305"></a>

## URigVMInvokeEntryNode::URigVMInvokeEntryNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMInvokeEntryNode.h, строка 22 · prototype

```
UE_API URigVMInvokeEntryNode::URigVMInvokeEntryNode()
```

[Разбор связанной реализации](symbols-0735.md#sym-734263)

Комментарий исходника

```
Default constructor
```

<a id="sym-737306"></a>

## URigVMInvokeEntryNode::GetNodeTitle

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMInvokeEntryNode.h, строка 25 · prototype

```
UE_API FString URigVMInvokeEntryNode::GetNodeTitle() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734264)

Комментарий исходника

```
Override of node title
```

<a id="sym-737307"></a>

## URigVMInvokeEntryNode::GetEntryName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMInvokeEntryNode.h, строка 29 · prototype

```
UE_API FName URigVMInvokeEntryNode::GetEntryName() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734265)

Комментарий исходника

```
Returns the name of the entry to run
```

<a id="sym-737308"></a>

## URigVMInvokeEntryNode::GetNodeColor

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMInvokeEntryNode.h, строка 32 · function

```
FLinearColor URigVMInvokeEntryNode::GetNodeColor() const
```

AST · строки 32–32

```
32 Возвращает FLinearColor::Red
```

<a id="sym-737309"></a>

## URigVMInvokeEntryNode::IsDefinedAsVarying

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMInvokeEntryNode.h, строка 33 · function

```
bool URigVMInvokeEntryNode::IsDefinedAsVarying() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-737310"></a>

## URigVMInvokeEntryNode::GetEntryNamePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMInvokeEntryNode.h, строка 39 · prototype

```
UE_API URigVMPin * URigVMInvokeEntryNode::GetEntryNamePin() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734266)

<a id="sym-737311"></a>

## URigVMLibraryNode::IsDefinedAsConstant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMLibraryNode.h, строка 31 · prototype

```
UE_API bool URigVMLibraryNode::IsDefinedAsConstant() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734267)

Комментарий исходника

```
Override node functions
```

<a id="sym-737312"></a>

## URigVMLibraryNode::IsDefinedAsVarying

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMLibraryNode.h, строка 32 · prototype

```
UE_API bool URigVMLibraryNode::IsDefinedAsVarying() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734268)

<a id="sym-737313"></a>

## URigVMLibraryNode::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMLibraryNode.h, строка 36 · function

```
UScriptStruct * URigVMLibraryNode::GetScriptStruct() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 36–36

```
36 Возвращает nullptr
```

<a id="sym-737314"></a>

## URigVMLibraryNode::GetTemplate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMLibraryNode.h, строка 37 · function

```
const FRigVMTemplate * URigVMLibraryNode::GetTemplate() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 37–37

```
37 Возвращает nullptr
```

<a id="sym-737315"></a>

## URigVMLibraryNode::GetNotation

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMLibraryNode.h, строка 38 · function

```
FName URigVMLibraryNode::GetNotation() const
```

AST · строки 38–38

```
38 Возвращает NAME_None
```

<a id="sym-737316"></a>

## URigVMLibraryNode::GetStructureHash

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMLibraryNode.h, строка 39 · prototype

```
UE_API uint32 URigVMLibraryNode::GetStructureHash() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734269)

<a id="sym-737317"></a>

## URigVMLibraryNode::GetToolTipText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMLibraryNode.h, строка 42 · prototype

```
UE_API FText URigVMLibraryNode::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734270)

Комментарий исходника

```
URigVMNode interface
```

<a id="sym-737318"></a>

## URigVMLibraryNode::GetNodeCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMLibraryNode.h, строка 45 · function

```
FString URigVMLibraryNode::GetNodeCategory() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает FString()
```

<a id="sym-737319"></a>

## URigVMLibraryNode::GetNodeKeywords

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMLibraryNode.h, строка 46 · function

```
FString URigVMLibraryNode::GetNodeKeywords() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает FString()
```

<a id="sym-737320"></a>

## URigVMLibraryNode::GetNodeDescription

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMLibraryNode.h, строка 47 · function

```
FString URigVMLibraryNode::GetNodeDescription() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает FString()
```

<a id="sym-737321"></a>

## URigVMLibraryNode::GetLibrary

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMLibraryNode.h, строка 50 · function

```
URigVMFunctionLibrary * URigVMLibraryNode::GetLibrary() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 50–50

```
50 Возвращает nullptr
```

<a id="sym-737322"></a>

## URigVMLibraryNode::GetContainedGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMLibraryNode.h, строка 53 · function

```
URigVMGraph * URigVMLibraryNode::GetContainedGraph() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 53–53

```
53 Возвращает nullptr
```

<a id="sym-737323"></a>

## URigVMLibraryNode::GetContainedNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMLibraryNode.h, строка 55 · prototype

```
UE_API const TArray<URigVMNode * > & URigVMLibraryNode::GetContainedNodes() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734272)

<a id="sym-737324"></a>

## URigVMLibraryNode::GetContainedLinks

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMLibraryNode.h, строка 56 · prototype

```
UE_API const TArray<URigVMLink * > & URigVMLibraryNode::GetContainedLinks() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734273)

<a id="sym-737325"></a>

## URigVMLibraryNode::GetEntryNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMLibraryNode.h, строка 57 · prototype

```
UE_API URigVMFunctionEntryNode * URigVMLibraryNode::GetEntryNode() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734274)

<a id="sym-737326"></a>

## URigVMLibraryNode::GetReturnNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMLibraryNode.h, строка 58 · prototype

```
UE_API URigVMFunctionReturnNode * URigVMLibraryNode::GetReturnNode() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734275)

<a id="sym-737327"></a>

## URigVMLibraryNode::Contains

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMLibraryNode.h, строка 59 · prototype

```
UE_API bool URigVMLibraryNode::Contains(URigVMLibraryNode * InContainedNode,bool bRecursive=true) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734276)

<a id="sym-737328"></a>

## URigVMLibraryNode::GetExternalVariables

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMLibraryNode.h, строка 60 · prototype

```
UE_API TArray<FRigVMExternalVariable> URigVMLibraryNode::GetExternalVariables() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734277)

<a id="sym-737329"></a>

## URigVMLibraryNode::GetDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMLibraryNode.h, строка 61 · prototype

```
UE_API TMap<FRigVMGraphFunctionIdentifier,uint32> URigVMLibraryNode::GetDependencies() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734278)

<a id="sym-737330"></a>

## URigVMLibraryNode::GetFunctionIdentifier

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMLibraryNode.h, строка 63 · prototype

```
UE_API FRigVMGraphFunctionIdentifier URigVMLibraryNode::GetFunctionIdentifier() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734279)

<a id="sym-737331"></a>

## URigVMLibraryNode::GetFunctionHeader

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMLibraryNode.h, строка 64 · prototype

```
UE_API FRigVMGraphFunctionHeader URigVMLibraryNode::GetFunctionHeader(IRigVMGraphFunctionHost * InHostObject=nullptr) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734280)

<a id="sym-737332"></a>

## URigVMLibraryNode::GetFunctionVariant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMLibraryNode.h, строка 67 · prototype

```
UE_API FRigVMVariant URigVMLibraryNode::GetFunctionVariant() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734281)

<a id="sym-737333"></a>

## URigVMLibraryNode::GetFunctionVariantRef

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMLibraryNode.h, строка 70 · prototype

```
UE_API FRigVMVariantRef URigVMLibraryNode::GetFunctionVariantRef() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734282)

<a id="sym-737334"></a>

## URigVMLibraryNode::GetMatchingVariants

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMLibraryNode.h, строка 73 · prototype

```
UE_API TArray<FRigVMVariantRef> URigVMLibraryNode::GetMatchingVariants() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734283)

<a id="sym-737335"></a>

## URigVMLibraryNode::ContainsLocalVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMLibraryNode.h, строка 76 · prototype

```
bool URigVMLibraryNode::ContainsLocalVariable(const FName & InVariableName) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734284)

<a id="sym-737336"></a>

## URigVMLibraryNode::GetInstructionsForVMImpl

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMLibraryNode.h, строка 80 · prototype

```
UE_API TArray<int32> URigVMLibraryNode::GetInstructionsForVMImpl(const FRigVMExtendedExecuteContext & Context,URigVM * InVM,const FRigVMASTProxy & InProxy=FRigVMASTProxy ()) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734271)

<a id="sym-737337"></a>

## FRigVMGraphParameterDescription::operator ==

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMParameterNode.h, строка 36 · function

```
bool FRigVMGraphParameterDescription::operator ==(const FRigVMGraphParameterDescription & Other) const
```

Результат определяет оператор == для левого операнда Name и правого операнда Other.Name.

AST · строки 36–39

```
38 Возвращает Name == Other.Name
```

<a id="sym-737338"></a>

## FRigVMGraphParameterDescription::ToExternalVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMParameterNode.h, строка 62 · function

```
FRigVMExternalVariable FRigVMGraphParameterDescription::ToExternalVariable() const
```

AST · строки 62–65

```
64 Возвращает FRigVMExternalVariable::Make(FGuid(), Name, CPPType, CPPTypeObject, false, false)
```

<a id="sym-737339"></a>

## URigVMParameterNode::URigVMParameterNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMParameterNode.h, строка 80 · prototype

```
UE_API URigVMParameterNode::URigVMParameterNode()
```

[Разбор связанной реализации](symbols-0735.md#sym-734286)

Комментарий исходника

```
Default constructor
```

<a id="sym-737340"></a>

## URigVMParameterNode::GetNodeTitle

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMParameterNode.h, строка 83 · prototype

```
UE_API FString URigVMParameterNode::GetNodeTitle() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734287)

Комментарий исходника

```
Override of node title
```

<a id="sym-737341"></a>

## URigVMParameterNode::GetParameterName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMParameterNode.h, строка 87 · prototype

```
UE_API FName URigVMParameterNode::GetParameterName() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734288)

Комментарий исходника

```
Returns the name of the parameter
```

<a id="sym-737342"></a>

## URigVMParameterNode::IsInput

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMParameterNode.h, строка 91 · prototype

```
UE_API bool URigVMParameterNode::IsInput() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734289)

Комментарий исходника

```
Returns true if this node is an input
```

<a id="sym-737343"></a>

## URigVMParameterNode::GetCPPType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMParameterNode.h, строка 95 · prototype

```
UE_API FString URigVMParameterNode::GetCPPType() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734290)

Комментарий исходника

```
Returns the C++ data type of the parameter
```

<a id="sym-737344"></a>

## URigVMParameterNode::GetCPPTypeObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMParameterNode.h, строка 99 · prototype

```
UE_API UObject * URigVMParameterNode::GetCPPTypeObject() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734291)

Комментарий исходника

```
Returns the C++ data type struct of the parameter (or nullptr)
```

<a id="sym-737345"></a>

## URigVMParameterNode::GetDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMParameterNode.h, строка 103 · prototype

```
UE_API FString URigVMParameterNode::GetDefaultValue() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734292)

Комментарий исходника

```
Returns the default value of the parameter as a string
```

<a id="sym-737346"></a>

## URigVMParameterNode::GetParameterDescription

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMParameterNode.h, строка 107 · prototype

```
UE_API FRigVMGraphParameterDescription URigVMParameterNode::GetParameterDescription() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734293)

Комментарий исходника

```
Returns this parameter node's parameter description
```

<a id="sym-737347"></a>

## URigVMParameterNode::GetNodeColor

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMParameterNode.h, строка 110 · function

```
FLinearColor URigVMParameterNode::GetNodeColor() const
```

AST · строки 110–110

```
110 Возвращает FLinearColor::Green
```

<a id="sym-737348"></a>

## URigVMParameterNode::IsDefinedAsVarying

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMParameterNode.h, строка 112 · function

```
bool URigVMParameterNode::IsDefinedAsVarying() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 112–112

```
112 Возвращает true
```

<a id="sym-737349"></a>

## URigVMParameterNode::ContributesToResult

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMParameterNode.h, строка 116 · function

```
bool URigVMParameterNode::ContributesToResult() const
```

AST · строки 116–116

```
116 Возвращает !IsInput()
```

<a id="sym-737350"></a>

## URigVMRerouteNode::URigVMRerouteNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMRerouteNode.h, строка 25 · prototype

```
UE_API URigVMRerouteNode::URigVMRerouteNode()
```

[Разбор связанной реализации](symbols-0735.md#sym-734294)

Комментарий исходника

```
Default constructor
```

<a id="sym-737351"></a>

## URigVMRerouteNode::GetNodeTitle

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMRerouteNode.h, строка 28 · prototype

```
UE_API FString URigVMRerouteNode::GetNodeTitle() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734295)

Комментарий исходника

```
Override of node title
```

<a id="sym-737352"></a>

## URigVMRerouteNode::GetNodeColor

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMRerouteNode.h, строка 30 · prototype

```
UE_API FLinearColor URigVMRerouteNode::GetNodeColor() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734296)

<a id="sym-737353"></a>

## URigVMRerouteNode::GetToolTipText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMRerouteNode.h, строка 32 · prototype

```
UE_API FText URigVMRerouteNode::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734297)

<a id="sym-737354"></a>

## URigVMRerouteNode::IsLiteral

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMRerouteNode.h, строка 35 · prototype

```
UE_API bool URigVMRerouteNode::IsLiteral() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734298)

Комментарий исходника

```
Has no source connections
```

<a id="sym-737355"></a>

## URigVMRerouteNode::IsPure

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMRerouteNode.h, строка 37 · function

```
bool URigVMRerouteNode::IsPure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-737356"></a>

## UDEPRECATED_RigVMSelectNode::GetNotation

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMSelectNode.h, строка 31 · prototype

```
UE_API FName UDEPRECATED_RigVMSelectNode::GetNotation() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734300)

Комментарий исходника

```
Override from URigVMTemplateNode
```

<a id="sym-737357"></a>

## UDEPRECATED_RigVMSelectNode::GetTemplate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMSelectNode.h, строка 32 · prototype

```
UE_API const FRigVMTemplate * UDEPRECATED_RigVMSelectNode::GetTemplate() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734301)

<a id="sym-737358"></a>

## UDEPRECATED_RigVMSelectNode::IsSingleton

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMSelectNode.h, строка 33 · function

```
bool UDEPRECATED_RigVMSelectNode::IsSingleton() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-737359"></a>

## UDEPRECATED_RigVMSelectNode::GetNodeTitle

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMSelectNode.h, строка 36 · function

```
FString UDEPRECATED_RigVMSelectNode::GetNodeTitle() const
```

AST · строки 36–36

```
36 Возвращает SelectName
```

<a id="sym-737360"></a>

## UDEPRECATED_RigVMSelectNode::GetNodeColor

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMSelectNode.h, строка 37 · function

```
FLinearColor UDEPRECATED_RigVMSelectNode::GetNodeColor() const
```

AST · строки 37–37

```
37 Возвращает FLinearColor::Black
```

<a id="sym-737361"></a>

## UDEPRECATED_RigVMSelectNode::AllowsLinksOn

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMSelectNode.h, строка 41 · prototype

```
UE_API bool UDEPRECATED_RigVMSelectNode::AllowsLinksOn(const URigVMPin * InPin) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734299)

<a id="sym-737362"></a>

## FRigVMTemplatePreferredType::FRigVMTemplatePreferredType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 19 · function

```
FRigVMTemplatePreferredType::FRigVMTemplatePreferredType()
```

AST · строки 19–22

```
20 Инициализирует — : Argument(NAME_None) , TypeIndex(INDEX_NONE)
22 Пустое тело функции.
```

<a id="sym-737363"></a>

## FRigVMTemplatePreferredType::FRigVMTemplatePreferredType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 24 · function

```
FRigVMTemplatePreferredType::FRigVMTemplatePreferredType(const FName & InArgument,TRigVMTypeIndex InTypeIndex)
```

AST · строки 24–31

```
25 Инициализирует — : Argument(InArgument) , TypeIndex(InTypeIndex)
28 Ветка препроцессора — #if UE_RIGVM_DEBUG_TYPEINDEX
29   Вызывает UpdateStringFromIndex()
```

<a id="sym-737364"></a>

## FRigVMTemplatePreferredType::GetArgument

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 33 · function

```
const FName & FRigVMTemplatePreferredType::GetArgument() const
```

Границы Ctags · строки 33–33

```
33 Возвращает Argument
```

<a id="sym-737365"></a>

## FRigVMTemplatePreferredType::GetTypeIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 34 · function

```
TRigVMTypeIndex FRigVMTemplatePreferredType::GetTypeIndex() const
```

AST · строки 34–42

```
36 Ветка препроцессора — #if UE_RIGVM_DEBUG_TYPEINDEX
37   Объявляет — const FRigVMTemplateArgumentType& Type = FRigVMRegistry::Get().GetType(TypeIndex);
38   Возвращает FRigVMRegistry::Get().GetTypeIndex(Type)
39   Ветка препроцессора — #else
40     Возвращает TypeIndex
```

<a id="sym-737366"></a>

## FRigVMTemplatePreferredType::operator ==

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 44 · function

```
bool FRigVMTemplatePreferredType::operator ==(const FRigVMTemplatePreferredType & Other) const
```

AST · строки 44–47

```
46 Возвращает Argument == Other.Argument && TypeIndex == Other.TypeIndex
```

<a id="sym-737367"></a>

## FRigVMTemplatePreferredType::UpdateStringFromIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 49 · prototype

```
UE_API void FRigVMTemplatePreferredType::UpdateStringFromIndex()
```

[Разбор связанной реализации](symbols-0735.md#sym-734303)

<a id="sym-737368"></a>

## FRigVMTemplatePreferredType::UpdateIndexFromString

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 50 · prototype

```
UE_API void FRigVMTemplatePreferredType::UpdateIndexFromString()
```

[Разбор связанной реализации](symbols-0735.md#sym-734304)

<a id="sym-737369"></a>

## URigVMTemplateNode::URigVMTemplateNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 80 · prototype

```
UE_API URigVMTemplateNode::URigVMTemplateNode()
```

[Разбор связанной реализации](symbols-0735.md#sym-734305)

Комментарий исходника

```
default constructor
```

<a id="sym-737370"></a>

## URigVMTemplateNode::PreSave

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 83 · prototype

```
UE_API void URigVMTemplateNode::PreSave(FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-0735.md#sym-734306)

Комментарий исходника

```
UObject interface
```

<a id="sym-737371"></a>

## URigVMTemplateNode::PostLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 84 · prototype

```
UE_API void URigVMTemplateNode::PostLoad()
```

[Разбор связанной реализации](symbols-0735.md#sym-734307)

<a id="sym-737372"></a>

## URigVMTemplateNode::GetNodeTitle

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 87 · prototype

```
UE_API FString URigVMTemplateNode::GetNodeTitle() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734310)

Комментарий исходника

```
URigVMNode interface
```

<a id="sym-737373"></a>

## URigVMTemplateNode::GetMethodName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 88 · prototype

```
UE_API FName URigVMTemplateNode::GetMethodName() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734311)

<a id="sym-737374"></a>

## URigVMTemplateNode::GetToolTipText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 89 · prototype

```
UE_API FText URigVMTemplateNode::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734312)

<a id="sym-737375"></a>

## URigVMTemplateNode::GetToolTipTextForPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 90 · prototype

```
UE_API FText URigVMTemplateNode::GetToolTipTextForPin(const URigVMPin * InPin) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734313)

<a id="sym-737376"></a>

## URigVMTemplateNode::GetAggregateInputs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 91 · prototype

```
UE_API TArray<URigVMPin * > URigVMTemplateNode::GetAggregateInputs() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734314)

<a id="sym-737377"></a>

## URigVMTemplateNode::GetAggregateOutputs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 92 · prototype

```
UE_API TArray<URigVMPin * > URigVMTemplateNode::GetAggregateOutputs() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734315)

<a id="sym-737378"></a>

## URigVMTemplateNode::GetAggregatePins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 93 · prototype

```
UE_API TArray<URigVMPin * > URigVMTemplateNode::GetAggregatePins(const ERigVMPinDirection & InDirection) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734316)

<a id="sym-737379"></a>

## URigVMTemplateNode::GetNextAggregateName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 94 · prototype

```
UE_API FName URigVMTemplateNode::GetNextAggregateName(const FName & InLastAggregatePinName) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734319)

<a id="sym-737380"></a>

## URigVMTemplateNode::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 99 · prototype

```
UE_API UScriptStruct * URigVMTemplateNode::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734309)

Комментарий исходника

```
Returns the UStruct for this unit node
(the struct declaring the RIGVM_METHOD)
```

<a id="sym-737381"></a>

## URigVMTemplateNode::GetNotation

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 103 · prototype

```
UE_API FName URigVMTemplateNode::GetNotation() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734320)

Комментарий исходника

```
Returns the notation of the node
```

<a id="sym-737382"></a>

## URigVMTemplateNode::IsSingleton

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 106 · prototype

```
UE_API bool URigVMTemplateNode::IsSingleton() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734321)

<a id="sym-737383"></a>

## URigVMTemplateNode::SupportsType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 109 · prototype

```
UE_API bool URigVMTemplateNode::SupportsType(const URigVMPin * InPin,TRigVMTypeIndex InTypeIndex,TRigVMTypeIndex * OutTypeIndex=nullptr)
```

[Разбор связанной реализации](symbols-0735.md#sym-734322)

Комментарий исходника

```
returns true if a pin supports a given type
```

<a id="sym-737384"></a>

## URigVMTemplateNode::GetResolvedPermutations

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 112 · prototype

```
UE_API TArray<const FRigVMFunction * > URigVMTemplateNode::GetResolvedPermutations() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734323)

Комментарий исходника

```
returns the resolved functions for the template
```

<a id="sym-737385"></a>

## URigVMTemplateNode::GetResolvedPermutationIndices

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 115 · prototype

```
UE_API TArray<int32> URigVMTemplateNode::GetResolvedPermutationIndices(bool bAllowFloatingPointCasts) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734324)

Комментарий исходника

```
returns the resolved permutation indices for the template
```

<a id="sym-737386"></a>

## URigVMTemplateNode::GetTemplatePinTypeMap

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 118 · prototype

```
UE_API FRigVMTemplateTypeMap URigVMTemplateNode::GetTemplatePinTypeMap(bool bIncludeHiddenPins=false,bool bIncludeExecutePins=false) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734325)

Комментарий исходника

```
Returns a map of the resolved pin types
```

<a id="sym-737387"></a>

## URigVMTemplateNode::GetTemplate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 121 · prototype

```
UE_API const FRigVMTemplate * URigVMTemplateNode::GetTemplate() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734326)

Комментарий исходника

```
returns the template used for this node
```

<a id="sym-737388"></a>

## URigVMTemplateNode::GetResolvedFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 124 · prototype

```
UE_API const FRigVMFunction * URigVMTemplateNode::GetResolvedFunction() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734327)

Комментарий исходника

```
returns the resolved function or nullptr if there are still unresolved pins left
```

<a id="sym-737389"></a>

## URigVMTemplateNode::IsResolved

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 128 · prototype

```
UE_API bool URigVMTemplateNode::IsResolved() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734328)

Комментарий исходника

```
returns true if the template node is resolved
```

<a id="sym-737390"></a>

## URigVMTemplateNode::IsFullyUnresolved

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 132 · prototype

```
UE_API bool URigVMTemplateNode::IsFullyUnresolved() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734329)

Комментарий исходника

```
returns true if the template is fully unresolved
```

<a id="sym-737391"></a>

## URigVMTemplateNode::GetInitialDefaultValueForPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 135 · prototype

```
UE_API FString URigVMTemplateNode::GetInitialDefaultValueForPin(const FName & InRootPinName,const TArray<int32> & InPermutationIndices=TArray<int32> ()) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734330)

Комментарий исходника

```
returns a default value for pin if it is known
```

<a id="sym-737392"></a>

## URigVMTemplateNode::GetDisplayNameForPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 138 · prototype

```
UE_API FName URigVMTemplateNode::GetDisplayNameForPin(const URigVMPin * InPin) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734332)

Комментарий исходника

```
returns the display name for a pin
```

<a id="sym-737393"></a>

## URigVMTemplateNode::GetDisplayNameForPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 139 · prototype

```
UE_API FName URigVMTemplateNode::GetDisplayNameForPin(const URigVMPin * InPin,const TArray<int32> & InPermutationIndices) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734331)

<a id="sym-737394"></a>

## URigVMTemplateNode::TryReduceTypesToSingle

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 143 · prototype

```
UE_API TRigVMTypeIndex URigVMTemplateNode::TryReduceTypesToSingle(const TArray<TRigVMTypeIndex> & InTypes,const TRigVMTypeIndex PreferredType=TRigVMTypeIndex ()) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734333)

Комментарий исходника

```
Tries to reduce the input types to a single type, if all are compatible
Will prioritize the InPreferredType if available
```

<a id="sym-737395"></a>

## URigVMTemplateNode::TryReduceTypesToSingle_NoLock

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 144 · prototype

```
UE_API TRigVMTypeIndex URigVMTemplateNode::TryReduceTypesToSingle_NoLock(const TArray<TRigVMTypeIndex> & InTypes,const FRigVMRegistryHandle & InRegistry,const TRigVMTypeIndex PreferredType=TRigVMTypeIndex ()) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734334)

<a id="sym-737396"></a>

## URigVMTemplateNode::GetStructureHash

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 146 · prototype

```
UE_API uint32 URigVMTemplateNode::GetStructureHash() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734308)

<a id="sym-737397"></a>

## URigVMTemplateNode::InvalidateCache

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 150 · prototype

```
UE_API void URigVMTemplateNode::InvalidateCache()
```

[Разбор связанной реализации](symbols-0735.md#sym-734337)

<a id="sym-737398"></a>

## URigVMTemplateNode::FindPermutationsForTypes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 152 · prototype

```
UE_API TArray<int32> URigVMTemplateNode::FindPermutationsForTypes(const TArray<FRigVMTemplatePreferredType> & ArgumentTypes,bool bAllowCasting=false) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734335)

<a id="sym-737399"></a>

## URigVMTemplateNode::GetTypesForPermutation

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMTemplateNode.h, строка 153 · prototype

```
UE_API FRigVMTemplateTypeMap URigVMTemplateNode::GetTypesForPermutation(const int32 InPermutationIndex) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734336)

<a id="sym-737400"></a>

## URigVMUnitNode::PostLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 28 · prototype

```
UE_API void URigVMUnitNode::PostLoad()
```

[Разбор связанной реализации](symbols-0735.md#sym-734338)

Комментарий исходника

```
UObject interface
```

<a id="sym-737401"></a>

## URigVMUnitNode::GetNodeTitle

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 31 · prototype

```
UE_API FString URigVMUnitNode::GetNodeTitle() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734339)

Комментарий исходника

```
Override node functions
```

<a id="sym-737402"></a>

## URigVMUnitNode::GetNodeSubTitle

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 32 · prototype

```
UE_API FString URigVMUnitNode::GetNodeSubTitle() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734340)

<a id="sym-737403"></a>

## URigVMUnitNode::GetToolTipText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 33 · prototype

```
UE_API FText URigVMUnitNode::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734341)

<a id="sym-737404"></a>

## URigVMUnitNode::IsDefinedAsConstant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 34 · prototype

```
UE_API bool URigVMUnitNode::IsDefinedAsConstant() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734342)

<a id="sym-737405"></a>

## URigVMUnitNode::IsDefinedAsVarying

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 35 · prototype

```
UE_API bool URigVMUnitNode::IsDefinedAsVarying() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734343)

<a id="sym-737406"></a>

## URigVMUnitNode::IsPure

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 36 · prototype

```
UE_API bool URigVMUnitNode::IsPure() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734344)

<a id="sym-737407"></a>

## URigVMUnitNode::GetEventName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 37 · prototype

```
UE_API FName URigVMUnitNode::GetEventName() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734345)

<a id="sym-737408"></a>

## URigVMUnitNode::CanOnlyExistOnce

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 38 · prototype

```
UE_API bool URigVMUnitNode::CanOnlyExistOnce() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734346)

<a id="sym-737409"></a>

## URigVMUnitNode::GetControlFlowBlocks

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 39 · prototype

```
UE_API const TArray<FName> & URigVMUnitNode::GetControlFlowBlocks() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734347)

<a id="sym-737410"></a>

## URigVMUnitNode::IsControlFlowBlockSliced

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 40 · prototype

```
UE_API const bool URigVMUnitNode::IsControlFlowBlockSliced(const FName & InBlockName) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734348)

<a id="sym-737411"></a>

## URigVMUnitNode::GetSupportedWorkflows

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 41 · prototype

```
UE_API TArray<FRigVMUserWorkflow> URigVMUnitNode::GetSupportedWorkflows(ERigVMUserWorkflowType InType,const UObject * InSubject) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734356)

<a id="sym-737412"></a>

## URigVMUnitNode::GetAggregateInputs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 42 · prototype

```
UE_API TArray<URigVMPin * > URigVMUnitNode::GetAggregateInputs() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734357)

<a id="sym-737413"></a>

## URigVMUnitNode::GetAggregateOutputs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 43 · prototype

```
UE_API TArray<URigVMPin * > URigVMUnitNode::GetAggregateOutputs() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734358)

<a id="sym-737414"></a>

## URigVMUnitNode::GetNextAggregateName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 44 · prototype

```
UE_API FName URigVMUnitNode::GetNextAggregateName(const FName & InLastAggregatePinName) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734359)

<a id="sym-737415"></a>

## URigVMUnitNode::GetDisplayNameForPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 45 · prototype

```
UE_API FName URigVMUnitNode::GetDisplayNameForPin(const URigVMPin * InPin) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734360)

<a id="sym-737416"></a>

## URigVMUnitNode::IsOutDated

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 47 · prototype

```
UE_API bool URigVMUnitNode::IsOutDated() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734354)

<a id="sym-737417"></a>

## URigVMUnitNode::GetDeprecatedMetadata

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 48 · prototype

```
UE_API FString URigVMUnitNode::GetDeprecatedMetadata() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734355)

<a id="sym-737418"></a>

## URigVMUnitNode::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 51 · prototype

```
UE_API UScriptStruct * URigVMUnitNode::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734361)

Комментарий исходника

```
URigVMTemplateNode interface
```

<a id="sym-737419"></a>

## URigVMUnitNode::GetMethodName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 55 · prototype

```
UE_API FName URigVMUnitNode::GetMethodName() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734362)

Комментарий исходника

```
Returns the name of the declared RIGVM_METHOD
```

<a id="sym-737420"></a>

## URigVMUnitNode::GetStructDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 59 · prototype

```
UE_API FString URigVMUnitNode::GetStructDefaultValue() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734363)

Комментарий исходника

```
Returns the default value for the struct as text
```

<a id="sym-737421"></a>

## URigVMUnitNode::ConstructStructInstance

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 63 · prototype

```
UE_API TSharedPtr<FStructOnScope> URigVMUnitNode::ConstructStructInstance(bool bUseDefault=false) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734364)

Комментарий исходника

```
Returns an instance of the struct with the current values.
@param bUseDefault If set to true the default struct will be created - otherwise the struct will contains the values from the node
```

<a id="sym-737422"></a>

## URigVMUnitNode::ConstructLiveStructInstance

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 66 · prototype

```
UE_API TSharedPtr<FStructOnScope> URigVMUnitNode::ConstructLiveStructInstance(URigVMHost * InHost,int32 InSliceIndex=0) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734366)

Комментарий исходника

```
Returns an instance of the struct with values backed by the memory of a currently running host
```

<a id="sym-737423"></a>

## URigVMUnitNode::UpdateHostFromStructInstance

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 69 · prototype

```
UE_API bool URigVMUnitNode::UpdateHostFromStructInstance(URigVMHost * InHost,TSharedPtr<FStructOnScope> InInstance,int32 InSliceIndex=0) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734368)

Комментарий исходника

```
Updates the memory of a host to match a specific struct instance
```

<a id="sym-737424"></a>

## URigVMUnitNode::ComputePinValueDifferences

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 72 · prototype

```
UE_API void URigVMUnitNode::ComputePinValueDifferences(TSharedPtr<FStructOnScope> InCurrentInstance,TSharedPtr<FStructOnScope> InDesiredInstance,TMap<FString,FString> & OutNewPinDefaultValues) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734370)

Комментарий исходника

```
Compares two struct instances and returns differences in pin values
```

<a id="sym-737425"></a>

## URigVMUnitNode::ComputePinValueDifferences

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 75 · prototype

```
UE_API void URigVMUnitNode::ComputePinValueDifferences(TSharedPtr<FStructOnScope> InDesiredInstance,TMap<FString,FString> & OutNewPinDefaultValues) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734371)

Комментарий исходника

```
Compares a desired struct instance with the node's default and returns differences in pin values
```

<a id="sym-737426"></a>

## URigVMUnitNode::IsPartOfRuntime

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 78 · prototype

```
UE_API bool URigVMUnitNode::IsPartOfRuntime() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734372)

Комментарий исходника

```
Returns true if the node is part of the debugged runtime rig
```

<a id="sym-737427"></a>

## URigVMUnitNode::IsPartOfRuntime

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 81 · prototype

```
UE_API bool URigVMUnitNode::IsPartOfRuntime(URigVMHost * InHost) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734373)

Комментарий исходника

```
Returns true if the node is part of the debugged runtime rig
```

<a id="sym-737428"></a>

## URigVMUnitNode::ConstructStructInstance

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 88 · function

```
T URigVMUnitNode::ConstructStructInstance() const
```

AST · строки 88–98

```
90 Если (!ensure(T::StaticStruct() == GetScriptStruct()))
92   Возвращает T()
95 Объявляет — TSharedPtr<FStructOnScope> Instance = ConstructStructInstance(false);
96 Объявляет — const T& InstanceRef = *(const T*)Instance->GetStructMemory();
97 Возвращает InstanceRef
```

<a id="sym-737429"></a>

## URigVMUnitNode::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 100 · prototype

```
UE_API FRigVMStructUpgradeInfo URigVMUnitNode::GetUpgradeInfo() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734374)

<a id="sym-737430"></a>

## URigVMUnitNode::GetStructureHash

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 102 · prototype

```
UE_API uint32 URigVMUnitNode::GetStructureHash() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734375)

<a id="sym-737431"></a>

## URigVMUnitNode::GetToolTipTextForPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 106 · prototype

```
UE_API FText URigVMUnitNode::GetToolTipTextForPin(const URigVMPin * InPin) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734349)

<a id="sym-737432"></a>

## URigVMUnitNode::ShouldInputPinComputeLazily

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 107 · prototype

```
UE_API bool URigVMUnitNode::ShouldInputPinComputeLazily(const URigVMPin * InPin) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734351)

<a id="sym-737433"></a>

## URigVMUnitNode::IsPinConstant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 108 · prototype

```
UE_API bool URigVMUnitNode::IsPinConstant(const URigVMPin * InPin) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734352)

<a id="sym-737434"></a>

## URigVMUnitNode::GetOriginalDefaultValueForRootPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 109 · prototype

```
UE_API FString URigVMUnitNode::GetOriginalDefaultValueForRootPin(const URigVMPin * InRootPin) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734353)

<a id="sym-737435"></a>

## URigVMUnitNode::EnumeratePropertiesOnHostAndStructInstance

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMUnitNode.h, строка 110 · prototype

```
UE_API void URigVMUnitNode::EnumeratePropertiesOnHostAndStructInstance(URigVMHost * InHost,TSharedPtr<FStructOnScope> InInstance,bool bPreferLiterals,TFunction<void (const URigVMPin *,const FProperty *,uint8 *,const FProperty *,uint8 *)> InEnumerationFunction,int32 InSliceIndex=0) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734365)

<a id="sym-737436"></a>

## URigVMVariableNode::URigVMVariableNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMVariableNode.h, строка 26 · prototype

```
UE_API URigVMVariableNode::URigVMVariableNode()
```

[Разбор связанной реализации](symbols-0735.md#sym-734376)

Комментарий исходника

```
Default constructor
```

<a id="sym-737437"></a>

## URigVMVariableNode::GetNodeTitle

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMVariableNode.h, строка 29 · prototype

```
UE_API FString URigVMVariableNode::GetNodeTitle() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734377)

Комментарий исходника

```
Override of node title
```

<a id="sym-737438"></a>

## URigVMVariableNode::GetVariableName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMVariableNode.h, строка 33 · prototype

```
UE_API FName URigVMVariableNode::GetVariableName() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734378)

Комментарий исходника

```
Returns the name of the variable
```

<a id="sym-737439"></a>

## URigVMVariableNode::IsGetter

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMVariableNode.h, строка 37 · prototype

```
UE_API bool URigVMVariableNode::IsGetter() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734379)

Комментарий исходника

```
Returns true if this node is a variable getter
```

<a id="sym-737440"></a>

## URigVMVariableNode::IsExternalVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMVariableNode.h, строка 41 · prototype

```
UE_API bool URigVMVariableNode::IsExternalVariable() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734380)

Комментарий исходника

```
Returns true if this variable is an external variable
```

<a id="sym-737441"></a>

## URigVMVariableNode::IsLocalVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMVariableNode.h, строка 45 · prototype

```
UE_API bool URigVMVariableNode::IsLocalVariable() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734381)

Комментарий исходника

```
Returns true if this variable is a local variable
```

<a id="sym-737442"></a>

## URigVMVariableNode::IsInputArgument

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMVariableNode.h, строка 49 · prototype

```
UE_API bool URigVMVariableNode::IsInputArgument() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734382)

Комментарий исходника

```
Returns true if this variable is an input argument
```

<a id="sym-737443"></a>

## URigVMVariableNode::IsInputVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMVariableNode.h, строка 53 · prototype

```
UE_API bool URigVMVariableNode::IsInputVariable() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734383)

Комментарий исходника

```
Returns true if this variable is related to an input variable
```

<a id="sym-737444"></a>

## URigVMVariableNode::GetCPPType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMVariableNode.h, строка 57 · prototype

```
UE_API FString URigVMVariableNode::GetCPPType() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734384)

Комментарий исходника

```
Returns the C++ data type of the variable
```

<a id="sym-737445"></a>

## URigVMVariableNode::GetCPPTypeObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMVariableNode.h, строка 61 · prototype

```
UE_API UObject * URigVMVariableNode::GetCPPTypeObject() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734385)

Комментарий исходника

```
Returns the C++ data type struct of the variable (or nullptr)
```

<a id="sym-737446"></a>

## URigVMVariableNode::GetDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMVariableNode.h, строка 65 · prototype

```
UE_API FString URigVMVariableNode::GetDefaultValue() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734386)

Комментарий исходника

```
Returns the default value of the variable as a string
```

<a id="sym-737447"></a>

## URigVMVariableNode::GetVariableDescription

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMVariableNode.h, строка 69 · prototype

```
UE_API FRigVMGraphVariableDescription URigVMVariableNode::GetVariableDescription() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734387)

Комментарий исходника

```
Returns this variable node's variable description
```

<a id="sym-737448"></a>

## URigVMVariableNode::GetNodeColor

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMVariableNode.h, строка 72 · function

```
FLinearColor URigVMVariableNode::GetNodeColor() const
```

AST · строки 72–72

```
72 Возвращает FLinearColor::Blue
```

<a id="sym-737449"></a>

## URigVMVariableNode::IsDefinedAsVarying

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMVariableNode.h, строка 74 · function

```
bool URigVMVariableNode::IsDefinedAsVarying() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 74–74

```
74 Возвращает true
```

<a id="sym-737450"></a>

## URigVMVariableNode::IsPure

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMVariableNode.h, строка 75 · prototype

```
UE_API bool URigVMVariableNode::IsPure() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734388)

<a id="sym-737451"></a>

## URigVMVariableNode::GetVariableNamePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMVariableNode.h, строка 78 · prototype

```
UE_API URigVMPin * URigVMVariableNode::GetVariableNamePin() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734389)

Комментарий исходника

```
Get the variable name pin
```

<a id="sym-737452"></a>

## URigVMVariableNode::GetValuePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMVariableNode.h, строка 81 · prototype

```
UE_API URigVMPin * URigVMVariableNode::GetValuePin() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734390)

Комментарий исходника

```
Get the value pin
```

<a id="sym-737453"></a>

## URigVMVariableNode::GetNodeSubTitle

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMVariableNode.h, строка 84 · prototype

```
FString URigVMVariableNode::GetNodeSubTitle() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734391)

Комментарий исходника

```
Get the subtitle of the node
```

<a id="sym-737454"></a>

## URigVMVariableNode::GetVariableGuid

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/Nodes/RigVMVariableNode.h, строка 87 · function

```
FGuid URigVMVariableNode::GetVariableGuid() const
```

AST · строки 87–87

```
87 Возвращает VariableGuid
```

<a id="sym-737455"></a>

## FRigVMFunctionReferenceArray::Reset

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 16 · function

```
void FRigVMFunctionReferenceArray::Reset()
```

Передаёт управление FunctionReferences.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–16

```
16 Вызывает FunctionReferences.Reset()
```

<a id="sym-737456"></a>

## FRigVMFunctionReferenceArray::IsValidIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 19 · function

```
bool FRigVMFunctionReferenceArray::IsValidIndex(int32 InIndex) const
```

Возвращает результат FunctionReferences.IsValidIndex с аргументами InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает FunctionReferences.IsValidIndex(InIndex)
```

<a id="sym-737457"></a>

## FRigVMFunctionReferenceArray::Num

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 22 · function

```
int32 FRigVMFunctionReferenceArray::Num() const
```

Возвращает результат FunctionReferences.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает FunctionReferences.Num()
```

<a id="sym-737458"></a>

## FRigVMFunctionReferenceArray::operator []

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 25 · function

```
const TSoftObjectPtr<URigVMFunctionReferenceNode> & FRigVMFunctionReferenceArray::operator [](int32 InIndex) const
```

Возвращает результат индексирования FunctionReferences значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа FunctionReferences.

Границы Ctags · строки 25–25

```
25 Возвращает FunctionReferences[InIndex]
```

<a id="sym-737459"></a>

## URigVMBuildData::Get

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 45 · prototype

```
UE_API URigVMBuildData * URigVMBuildData::Get()
```

[Разбор связанной реализации](symbols-0735.md#sym-734402)

Комментарий исходника

```
Returns the singleton build data
```

<a id="sym-737460"></a>

## URigVMBuildData::InitializeIfNeeded

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 48 · prototype

```
UE_API void URigVMBuildData::InitializeIfNeeded()
```

[Разбор связанной реализации](symbols-0735.md#sym-734403)

Комментарий исходника

```
Looks for all function references and public functions (in RigVMClientHost metadata) and initializes the URigVMBuildData
```

<a id="sym-737461"></a>

## URigVMBuildData::RegisterReferencesFromAsset

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 50 · prototype

```
UE_API void URigVMBuildData::RegisterReferencesFromAsset(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0735.md#sym-734404)

<a id="sym-737462"></a>

## URigVMBuildData::RegisterPublicFunctionsFromAsset

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 51 · prototype

```
UE_API void URigVMBuildData::RegisterPublicFunctionsFromAsset(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0735.md#sym-734405)

<a id="sym-737463"></a>

## URigVMBuildData::FindFunctionReferences

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 54 · prototype

```
UE_API const FRigVMFunctionReferenceArray * URigVMBuildData::FindFunctionReferences(const FRigVMGraphFunctionIdentifier & InFunction) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734406)

Комментарий исходника

```
Returns the list of references for a given function definition
```

<a id="sym-737464"></a>

## URigVMBuildData::ForEachFunctionReference

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 62 · prototype

```
UE_API void URigVMBuildData::ForEachFunctionReference(const FRigVMGraphFunctionIdentifier & InFunction,TFunction<void (URigVMFunctionReferenceNode *)> PerReferenceFunction,bool bLoadIfNecessary=true) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734407)

Комментарий исходника

```
Iterator function to invoke a lambda / TFunction for each reference of a function
@param InFunction The function to iterate all references for
@param PerReferenceFunction The function to invoke for each reference
@param bLoadIfNecessary If true, will load packages if necessary
```

<a id="sym-737465"></a>

## URigVMBuildData::ForEachFunctionReferenceSoftPtr

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 69 · prototype

```
UE_API void URigVMBuildData::ForEachFunctionReferenceSoftPtr(const FRigVMGraphFunctionIdentifier & InFunction,TFunction<void (TSoftObjectPtr<URigVMFunctionReferenceNode>)> PerReferenceFunction) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734408)

Комментарий исходника

```
Iterator function to invoke a lambda / TFunction for each reference of a function
@param InFunction The function to iterate all references for
@param PerReferenceFunction The function to invoke for each reference
```

<a id="sym-737466"></a>

## URigVMBuildData::RegisterFunctionReference

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 73 · prototype

```
UE_API void URigVMBuildData::RegisterFunctionReference(const FRigVMGraphFunctionIdentifier & InFunction,URigVMFunctionReferenceNode * InReference)
```

[Разбор связанной реализации](symbols-0735.md#sym-734409)

Комментарий исходника

```
registers a new reference node for a given function
```

<a id="sym-737467"></a>

## URigVMBuildData::RegisterFunctionReference

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 76 · prototype

```
UE_API void URigVMBuildData::RegisterFunctionReference(const FRigVMGraphFunctionIdentifier & InFunction,TSoftObjectPtr<URigVMFunctionReferenceNode> InReference)
```

[Разбор связанной реализации](symbols-0735.md#sym-734410)

Комментарий исходника

```
registers a new reference node for a given function
```

<a id="sym-737468"></a>

## URigVMBuildData::RegisterFunctionReference

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 79 · prototype

```
UE_API void URigVMBuildData::RegisterFunctionReference(FRigVMReferenceNodeData InReferenceNodeData)
```

[Разбор связанной реализации](symbols-0735.md#sym-734411)

Комментарий исходника

```
registers a new reference node for a given function
```

<a id="sym-737469"></a>

## URigVMBuildData::UnregisterFunctionReference

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 82 · prototype

```
UE_API void URigVMBuildData::UnregisterFunctionReference(const FRigVMGraphFunctionIdentifier & InFunction,URigVMFunctionReferenceNode * InReference)
```

[Разбор связанной реализации](symbols-0735.md#sym-734412)

Комментарий исходника

```
unregisters a new reference node for a given function
```

<a id="sym-737470"></a>

## URigVMBuildData::UnregisterFunctionReference

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 85 · prototype

```
UE_API void URigVMBuildData::UnregisterFunctionReference(const FRigVMGraphFunctionIdentifier & InFunction,TSoftObjectPtr<URigVMFunctionReferenceNode> InReference)
```

[Разбор связанной реализации](symbols-0735.md#sym-734413)

Комментарий исходника

```
unregisters a new reference node for a given function
```

<a id="sym-737471"></a>

## URigVMBuildData::ClearInvalidReferences

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 88 · prototype

```
UE_API void URigVMBuildData::ClearInvalidReferences()
```

[Разбор связанной реализации](symbols-0735.md#sym-734414)

Комментарий исходника

```
Clear references to temp assets
```

<a id="sym-737472"></a>

## URigVMBuildData::RegisterPublicFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 91 · prototype

```
UE_API void URigVMBuildData::RegisterPublicFunction(const FRigVMGraphFunctionIdentifier & InFunction,const FRigVMGraphFunctionHeader & InHeader)
```

[Разбор связанной реализации](symbols-0735.md#sym-734416)

Комментарий исходника

```
Register a new public function with its header
```

<a id="sym-737473"></a>

## URigVMBuildData::UnregisterPublicFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 94 · prototype

```
UE_API void URigVMBuildData::UnregisterPublicFunction(const FRigVMGraphFunctionIdentifier & InFunction)
```

[Разбор связанной реализации](symbols-0735.md#sym-734417)

Комментарий исходника

```
Unregisters a public function
```

<a id="sym-737474"></a>

## URigVMBuildData::UpdatePublicFunctionHeader

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 97 · prototype

```
UE_API void URigVMBuildData::UpdatePublicFunctionHeader(const FRigVMGraphFunctionIdentifier & InFunction,const FRigVMGraphFunctionHeader & InHeader)
```

[Разбор связанной реализации](symbols-0735.md#sym-734418)

Комментарий исходника

```
Updates the header of a public function
```

<a id="sym-737475"></a>

## URigVMBuildData::FindFunctionHeader

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 100 · prototype

```
UE_API const FRigVMGraphFunctionHeader & URigVMBuildData::FindFunctionHeader(const FRigVMGraphFunctionIdentifier & InFunction)
```

[Разбор связанной реализации](symbols-0735.md#sym-734419)

Комментарий исходника

```
Get header from function identifier
```

<a id="sym-737476"></a>

## URigVMBuildData::SetIsRunningUnitTest

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 103 · function

```
void URigVMBuildData::SetIsRunningUnitTest(bool bIsRunning)
```

Выполняет присваивание bIsRunningUnitTest из bIsRunning. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–103

```
103 Записывает в bIsRunningUnitTest значение bIsRunning
```

<a id="sym-737477"></a>

## URigVMBuildData::GatherAllFunctionVariantRefs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 107 · prototype

```
UE_API TArray<FRigVMVariantRef> URigVMBuildData::GatherAllFunctionVariantRefs() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734420)

Комментарий исходника

```
Will find all public function variant refs, and private function variant refs from loaded assets
```

<a id="sym-737478"></a>

## URigVMBuildData::GatherFunctionVariantRefsForAsset

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 111 · prototype

```
UE_API TArray<FRigVMVariantRef> URigVMBuildData::GatherFunctionVariantRefsForAsset(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734421)

Комментарий исходника

```
Will find the public function variant refs inside this asset, and private function variant refs if the asset is loaded
```

<a id="sym-737479"></a>

## URigVMBuildData::FindFunctionVariantRefs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 115 · prototype

```
UE_API TArray<FRigVMVariantRef> URigVMBuildData::FindFunctionVariantRefs(const FGuid & InGuid) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734422)

Комментарий исходника

```
Will find all the function variants matching the given variant guid
```

<a id="sym-737480"></a>

## URigVMBuildData::GetFunctionIdentifierForVariant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 119 · prototype

```
UE_API FRigVMGraphFunctionIdentifier URigVMBuildData::GetFunctionIdentifierForVariant(const FRigVMVariantRef & InVariantRef) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734424)

Комментарий исходника

```
Returns the function identifier given a variant reference
```

<a id="sym-737481"></a>

## URigVMBuildData::CreateFunctionVariant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 123 · prototype

```
UE_API FRigVMVariantRef URigVMBuildData::CreateFunctionVariant(const FRigVMGraphFunctionIdentifier & InFunctionIdentifier,FName InName=NAME_None)
```

[Разбор связанной реализации](symbols-0735.md#sym-734425)

Комментарий исходника

```
Creates a new variant of a graph function within the same asset
```

<a id="sym-737482"></a>

## URigVMBuildData::GatherAllAssetVariantRefs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 127 · prototype

```
UE_API TArray<FRigVMVariantRef> URigVMBuildData::GatherAllAssetVariantRefs() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734426)

Комментарий исходника

```
Will find all asset variant refs
```

<a id="sym-737483"></a>

## URigVMBuildData::FindAssetVariantRefs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 131 · prototype

```
UE_API TArray<FRigVMVariantRef> URigVMBuildData::FindAssetVariantRefs(const FGuid & InGuid) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734427)

Комментарий исходника

```
Will find all the asset variants matching the given variant guid
```

<a id="sym-737484"></a>

## URigVMBuildData::CreateAssetVariant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 135 · prototype

```
UE_API FRigVMVariantRef URigVMBuildData::CreateAssetVariant(const FAssetData & InAssetData,FName InName=NAME_None)
```

[Разбор связанной реализации](symbols-0735.md#sym-734429)

Комментарий исходника

```
Creates a new variant of an asset
```

<a id="sym-737485"></a>

## URigVMBuildData::GetAssetDataForPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 139 · prototype

```
UE_API FAssetData URigVMBuildData::GetAssetDataForPath(const FSoftObjectPath & InObjectPath) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734430)

Комментарий исходника

```
Returns the asset data given an object path
```

<a id="sym-737486"></a>

## URigVMBuildData::GetVariantRefForAsset

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 143 · prototype

```
UE_API FRigVMVariantRef URigVMBuildData::GetVariantRefForAsset(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734431)

Комментарий исходника

```
Returns the asset data given a variant reference
```

<a id="sym-737487"></a>

## URigVMBuildData::GetAssetDataForVariant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 147 · prototype

```
UE_API FAssetData URigVMBuildData::GetAssetDataForVariant(const FRigVMVariantRef & InVariantRef) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734432)

Комментарий исходника

```
Returns the asset data given a variant reference
```

<a id="sym-737488"></a>

## URigVMBuildData::SplitVariantFromSet

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 151 · prototype

```
UE_API FRigVMVariantRef URigVMBuildData::SplitVariantFromSet(const FRigVMVariantRef & InVariantRef)
```

[Разбор связанной реализации](symbols-0735.md#sym-734433)

Комментарий исходника

```
Splits a variant from its variant set (by assigning a new, unique guid
```

<a id="sym-737489"></a>

## URigVMBuildData::JoinVariantSet

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 155 · prototype

```
UE_API FRigVMVariantRef URigVMBuildData::JoinVariantSet(const FRigVMVariantRef & InVariantRef,const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-0735.md#sym-734434)

Комментарий исходника

```
Joins a variant with another variant's set
```

<a id="sym-737490"></a>

## URigVMBuildData::GetAllFunctionIdentifiers

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 160 · prototype

```
UE_API TArray<FRigVMGraphFunctionIdentifier> URigVMBuildData::GetAllFunctionIdentifiers(bool bOnlyPublic=true) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734435)

Комментарий исходника

```
Returns all known public function identifiers used in the project
```

<a id="sym-737491"></a>

## URigVMBuildData::GetUsedFunctionIdentifiers

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 165 · prototype

```
UE_API TArray<FRigVMGraphFunctionIdentifier> URigVMBuildData::GetUsedFunctionIdentifiers(bool bOnlyPublic=true) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734436)

Комментарий исходника

```
Returns all known public function identifiers used in the project
```

<a id="sym-737492"></a>

## URigVMBuildData::GetAllFunctionReferences

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 168 · prototype

```
UE_API FRigVMFunctionReferenceArray URigVMBuildData::GetAllFunctionReferences() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734438)

Комментарий исходника

```
Returns all known function references
```

<a id="sym-737493"></a>

## URigVMBuildData::Reset

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 171 · prototype

```
UE_API void URigVMBuildData::Reset()
```

[Разбор связанной реализации](symbols-0735.md#sym-734439)

Комментарий исходника

```
Remove all data, and mark that initialization is needed
```

<a id="sym-737494"></a>

## URigVMBuildData::URigVMBuildData

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 176 · prototype

```
UE_API URigVMBuildData::URigVMBuildData()
```

[Разбор связанной реализации](symbols-0735.md#sym-734394)

Комментарий исходника

```
disable default constructor
```

<a id="sym-737495"></a>

## URigVMBuildData::FindAllRigVMAssetClasses

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 178 · prototype

```
UE_API TArray<UClass * > URigVMBuildData::FindAllRigVMAssetClasses()
```

[Разбор связанной реализации](symbols-0735.md#sym-734395)

<a id="sym-737496"></a>

## URigVMBuildData::SetupRigVMGraphFunctionPointers

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 180 · prototype

```
UE_API void URigVMBuildData::SetupRigVMGraphFunctionPointers()
```

[Разбор связанной реализации](symbols-0735.md#sym-734396)

<a id="sym-737497"></a>

## URigVMBuildData::TearDownRigVMGraphFunctionPointers

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 181 · prototype

```
UE_API void URigVMBuildData::TearDownRigVMGraphFunctionPointers()
```

[Разбор связанной реализации](symbols-0735.md#sym-734400)

<a id="sym-737498"></a>

## URigVMBuildData::GetFunctionHeadersForAsset

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMBuildData.h, строка 182 · prototype

```
UE_API TArray<FRigVMGraphFunctionHeader> URigVMBuildData::GetFunctionHeadersForAsset(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0735.md#sym-734401)

<a id="sym-737499"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 29 · prototype

```
DECLARE_DELEGATE_RetVal(URigVMGraph *,FRigVMGetFocusedGraph)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (URigVMGraph *,FRigVMGetFocusedGraph). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-737500"></a>

## IRigVMClientHost::GetAssetName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 39 · prototype

```
FString IRigVMClientHost::GetAssetName() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737501"></a>

## IRigVMClientHost::GetRigVMSchemaClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 42 · prototype

```
UClass * IRigVMClientHost::GetRigVMSchemaClass() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737502"></a>

## IRigVMClientHost::GetRigVMExecuteContextStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 45 · prototype

```
UScriptStruct * IRigVMClientHost::GetRigVMExecuteContextStruct() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737503"></a>

## IRigVMClientHost::GetRigVMEdGraphClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 48 · prototype

```
UClass * IRigVMClientHost::GetRigVMEdGraphClass() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737504"></a>

## IRigVMClientHost::GetRigVMEdGraphNodeClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 51 · prototype

```
UClass * IRigVMClientHost::GetRigVMEdGraphNodeClass() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737505"></a>

## IRigVMClientHost::GetRigVMEdGraphSchemaClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 54 · prototype

```
UClass * IRigVMClientHost::GetRigVMEdGraphSchemaClass() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737506"></a>

## IRigVMClientHost::GetRigVMEditorSettingsClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 57 · prototype

```
UClass * IRigVMClientHost::GetRigVMEditorSettingsClass() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737507"></a>

## IRigVMClientHost::GetRigVMClient

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 60 · prototype

```
FRigVMClient * IRigVMClientHost::GetRigVMClient()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737508"></a>

## IRigVMClientHost::GetRigVMClient

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 63 · prototype

```
const FRigVMClient * IRigVMClientHost::GetRigVMClient() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737509"></a>

## IRigVMClientHost::GetRigVMGraphFunctionHost

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 66 · prototype

```
TScriptInterface<IRigVMGraphFunctionHost> IRigVMClientHost::GetRigVMGraphFunctionHost()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737510"></a>

## IRigVMClientHost::GetRigVMGraphFunctionHost

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 69 · prototype

```
TScriptInterface<const IRigVMGraphFunctionHost> IRigVMClientHost::GetRigVMGraphFunctionHost() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737511"></a>

## IRigVMClientHost::GetEditorObjectForRigVMGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 72 · prototype

```
UObject * IRigVMClientHost::GetEditorObjectForRigVMGraph(const URigVMGraph * InVMGraph) const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737512"></a>

## IRigVMClientHost::GetRigVMGraphForEditorObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 75 · prototype

```
URigVMGraph * IRigVMClientHost::GetRigVMGraphForEditorObject(UObject * InObject) const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737513"></a>

## IRigVMClientHost::HandleRigVMGraphAdded

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 78 · prototype

```
void IRigVMClientHost::HandleRigVMGraphAdded(const FRigVMClient * InClient,const FString & InNodePathOrName)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737514"></a>

## IRigVMClientHost::HandleRigVMGraphRemoved

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 81 · prototype

```
void IRigVMClientHost::HandleRigVMGraphRemoved(const FRigVMClient * InClient,const FString & InNodePathOrName)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737515"></a>

## IRigVMClientHost::HandleRigVMGraphRenamed

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 84 · prototype

```
void IRigVMClientHost::HandleRigVMGraphRenamed(const FRigVMClient * InClient,const FString & InOldNodePath,const FString & InNewNodePath)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737516"></a>

## IRigVMClientHost::HandleConfigureRigVMController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 87 · prototype

```
void IRigVMClientHost::HandleConfigureRigVMController(const FRigVMClient * InClient,URigVMController * InControllerToConfigure)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737517"></a>

## IRigVMClientHost::ResolveUserDefinedTypeById

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 91 · prototype

```
UE_API UObject * IRigVMClientHost::ResolveUserDefinedTypeById(const FString & InTypeName) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734440)

Комментарий исходника

```
Given a type name for a user-defined type, either struct or an enum, returns a pointer to the object definition
or nullptr if the client host has no knowledge of such a type.
```

<a id="sym-737518"></a>

## IRigVMClientHost::RecompileVM

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 94 · prototype

```
void IRigVMClientHost::RecompileVM()
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737519"></a>

## IRigVMClientHost::RecompileVMIfRequired

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 97 · prototype

```
void IRigVMClientHost::RecompileVMIfRequired()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737520"></a>

## IRigVMClientHost::RequestAutoVMRecompilation

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 100 · prototype

```
void IRigVMClientHost::RequestAutoVMRecompilation()
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737521"></a>

## IRigVMClientHost::SetAutoVMRecompile

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 103 · prototype

```
void IRigVMClientHost::SetAutoVMRecompile(bool bAutoRecompile)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737522"></a>

## IRigVMClientHost::GetAutoVMRecompile

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 106 · prototype

```
bool IRigVMClientHost::GetAutoVMRecompile() const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737523"></a>

## IRigVMClientHost::IncrementVMRecompileBracket

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 109 · prototype

```
void IRigVMClientHost::IncrementVMRecompileBracket()
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737524"></a>

## IRigVMClientHost::DecrementVMRecompileBracket

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 112 · prototype

```
void IRigVMClientHost::DecrementVMRecompileBracket()
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737525"></a>

## IRigVMClientHost::RefreshAllModels

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 115 · prototype

```
void IRigVMClientHost::RefreshAllModels(ERigVMLoadType InLoadType)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737526"></a>

## IRigVMClientHost::OnRigVMRegistryChanged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 117 · prototype

```
void IRigVMClientHost::OnRigVMRegistryChanged()
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737527"></a>

## IRigVMClientHost::RequestRigVMInit

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 119 · prototype

```
void IRigVMClientHost::RequestRigVMInit()
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737528"></a>

## IRigVMClientHost::GetModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 121 · prototype

```
URigVMGraph * IRigVMClientHost::GetModel(const UEdGraph * InEdGraph=nullptr) const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737529"></a>

## IRigVMClientHost::GetModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 122 · prototype

```
URigVMGraph * IRigVMClientHost::GetModel(const FString & InNodePath) const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737530"></a>

## IRigVMClientHost::GetDefaultModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 124 · prototype

```
URigVMGraph * IRigVMClientHost::GetDefaultModel() const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737531"></a>

## IRigVMClientHost::GetAllModels

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 126 · prototype

```
TArray<URigVMGraph * > IRigVMClientHost::GetAllModels() const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737532"></a>

## IRigVMClientHost::GetLocalFunctionLibrary

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 128 · prototype

```
URigVMFunctionLibrary * IRigVMClientHost::GetLocalFunctionLibrary() const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737533"></a>

## IRigVMClientHost::GetOrCreateLocalFunctionLibrary

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 130 · prototype

```
URigVMFunctionLibrary * IRigVMClientHost::GetOrCreateLocalFunctionLibrary(bool bSetupUndoRedo=true)
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737534"></a>

## IRigVMClientHost::AddModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 132 · prototype

```
URigVMGraph * IRigVMClientHost::AddModel(FString InName=TEXT ("Rig Graph"),bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737535"></a>

## IRigVMClientHost::RemoveModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 134 · prototype

```
bool IRigVMClientHost::RemoveModel(FString InName=TEXT ("Rig Graph"),bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737536"></a>

## IRigVMClientHost::OnGetFocusedGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 136 · prototype

```
FRigVMGetFocusedGraph & IRigVMClientHost::OnGetFocusedGraph()
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737537"></a>

## IRigVMClientHost::OnGetFocusedGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 137 · prototype

```
const FRigVMGetFocusedGraph & IRigVMClientHost::OnGetFocusedGraph() const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737538"></a>

## IRigVMClientHost::GetFocusedModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 139 · prototype

```
URigVMGraph * IRigVMClientHost::GetFocusedModel() const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737539"></a>

## IRigVMClientHost::GetController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 141 · prototype

```
URigVMController * IRigVMClientHost::GetController(const URigVMGraph * InGraph=nullptr) const
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737540"></a>

## IRigVMClientHost::GetControllerByName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 143 · prototype

```
URigVMController * IRigVMClientHost::GetControllerByName(const FString InGraphName=TEXT ("")) const
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737541"></a>

## IRigVMClientHost::GetOrCreateController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 145 · prototype

```
URigVMController * IRigVMClientHost::GetOrCreateController(URigVMGraph * InGraph=nullptr)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737542"></a>

## IRigVMClientHost::GetController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 147 · prototype

```
URigVMController * IRigVMClientHost::GetController(const UEdGraph * InEdGraph) const
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737543"></a>

## IRigVMClientHost::GetOrCreateController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 148 · prototype

```
URigVMController * IRigVMClientHost::GetOrCreateController(const UEdGraph * InGraph)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737544"></a>

## IRigVMClientHost::GeneratePythonCommands

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 151 · prototype

```
TArray<FString> IRigVMClientHost::GeneratePythonCommands(const FString InNewBlueprintName)
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737545"></a>

## IRigVMClientHost::GeneratePythonCommands

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 152 · prototype

```
TArray<FString> IRigVMClientHost::GeneratePythonCommands()
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737546"></a>

## IRigVMClientHost::SetupPinRedirectorsForBackwardsCompatibility

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 154 · prototype

```
void IRigVMClientHost::SetupPinRedirectorsForBackwardsCompatibility()
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737547"></a>

## IRigVMClientHost::OnModified

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 156 · prototype

```
FRigVMGraphModifiedEvent & IRigVMClientHost::OnModified()
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737548"></a>

## IRigVMClientHost::IsFunctionPublic

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 158 · prototype

```
bool IRigVMClientHost::IsFunctionPublic(const FName & InFunctionName) const
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737549"></a>

## IRigVMClientHost::MarkFunctionPublic

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 159 · prototype

```
void IRigVMClientHost::MarkFunctionPublic(const FName & InFunctionName,bool bIsPublic=true)
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737550"></a>

## IRigVMClientHost::RenameGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 161 · prototype

```
void IRigVMClientHost::RenameGraph(const FString & InNodePath,const FName & InNewName)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737551"></a>

## IRigVMEditorSideObject::GetRigVMClient

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 178 · prototype

```
FRigVMClient * IRigVMEditorSideObject::GetRigVMClient() const
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737552"></a>

## IRigVMEditorSideObject::GetRigVMNodePath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 181 · prototype

```
FString IRigVMEditorSideObject::GetRigVMNodePath() const
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737553"></a>

## IRigVMEditorSideObject::HandleRigVMGraphRenamed

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 184 · prototype

```
void IRigVMEditorSideObject::HandleRigVMGraphRenamed(const FString & InOldNodePath,const FString & InNewNodePath)
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737554"></a>

## IRigVMClientExternalModelHost::GetExternalModels

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 201 · prototype

```
const TArray<TObjectPtr<URigVMGraph>> & IRigVMClientExternalModelHost::GetExternalModels() const
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737555"></a>

## IRigVMClientExternalModelHost::CreateContainedGraphModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 204 · prototype

```
TObjectPtr<URigVMGraph> IRigVMClientExternalModelHost::CreateContainedGraphModel(URigVMCollapseNode * CollapseNode,const FName & Name)
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-737556"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 208 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FRigVMClientPostGraphModified,ERigVMGraphNotifType,URigVMGraph *,UObject *)
```

Явное объявление · строки 208–208

```
Объявляет многоадресный делегат. Аргументы объявления — (FRigVMClientPostGraphModified,ERigVMGraphNotifType,URigVMGraph *,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-737557"></a>

## FRigVMClient::FRigVMClient

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 219 · function

```
FRigVMClient::FRigVMClient()
```

AST · строки 219–232

```
220 Инициализирует — : DefaultSchemaClass(nullptr) , ControllerClass(URigVMController::StaticClass()) , FunctionLibrary(nullptr) , ActionStack(nullptr) , bSuspendNotifications(false) , bIgnoreModelNotifications(false) , bDefaultModelCanBeRemoved(false) , bSuspendModelNotificationsForOthers(false) , OuterClientHost(nullptr) , OuterClientPropertyName(NAME_None) , ExternalModelHost(nullptr)
231 Пустое тело функции.
```

<a id="sym-737558"></a>

## FRigVMClient::SetDefaultSchemaClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 234 · prototype

```
UE_API void FRigVMClient::SetDefaultSchemaClass(TSubclassOf<URigVMSchema> InSchemaClass)
```

[Разбор связанной реализации](symbols-0735.md#sym-734441)

<a id="sym-737559"></a>

## FRigVMClient::SetControllerClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 235 · prototype

```
UE_API void FRigVMClient::SetControllerClass(TSubclassOf<URigVMController> InControllerClass)
```

[Разбор связанной реализации](symbols-0735.md#sym-734442)

<a id="sym-737560"></a>

## FRigVMClient::SetOuterClientHost

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 236 · prototype

```
UE_API void FRigVMClient::SetOuterClientHost(UObject * InOuterClientHost,const FName & InOuterClientHostPropertyName)
```

[Разбор связанной реализации](symbols-0735.md#sym-734443)

<a id="sym-737561"></a>

## FRigVMClient::SetFromDeprecatedData

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 237 · prototype

```
UE_API void FRigVMClient::SetFromDeprecatedData(URigVMGraph * InDefaultGraph,URigVMFunctionLibrary * InFunctionLibrary)
```

[Разбор связанной реализации](symbols-0735.md#sym-734444)

<a id="sym-737562"></a>

## FRigVMClient::SetExternalModelHost

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 238 · prototype

```
UE_API void FRigVMClient::SetExternalModelHost(IRigVMClientExternalModelHost * InExternalModelHost)
```

[Разбор связанной реализации](symbols-0735.md#sym-734445)

<a id="sym-737563"></a>

## FRigVMClient::operator =

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 240 · prototype

```
UE_API FRigVMClient & FRigVMClient::operator =(const FRigVMClient & InOther)
```

[Разбор связанной реализации](symbols-0735.md#sym-734446)

<a id="sym-737564"></a>

## FRigVMClient::Reset

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 242 · prototype

```
UE_API void FRigVMClient::Reset()
```

[Разбор связанной реализации](symbols-0735.md#sym-734447)

<a id="sym-737565"></a>

## FRigVMClient::Num

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 243 · function

```
int32 FRigVMClient::Num() const
```

AST · строки 243–243

```
243 Возвращает GetModels().Num()
```

<a id="sym-737566"></a>

## FRigVMClient::GetDefaultSchema

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 244 · prototype

```
UE_API URigVMSchema * FRigVMClient::GetDefaultSchema() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734448)

<a id="sym-737567"></a>

## FRigVMClient::GetDefaultSchemaClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 245 · function

```
TSubclassOf<URigVMSchema> FRigVMClient::GetDefaultSchemaClass() const
```

AST · строки 245–245

```
245 Возвращает DefaultSchemaClass
```

<a id="sym-737568"></a>

## FRigVMClient::GetDefaultModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 246 · prototype

```
UE_API URigVMGraph * FRigVMClient::GetDefaultModel() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734449)

<a id="sym-737569"></a>

## FRigVMClient::GetModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 247 · prototype

```
UE_API URigVMGraph * FRigVMClient::GetModel(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734450)

<a id="sym-737570"></a>

## FRigVMClient::GetModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 248 · prototype

```
UE_API URigVMGraph * FRigVMClient::GetModel(const UEdGraph * InEdGraph=nullptr) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734451)

<a id="sym-737571"></a>

## FRigVMClient::GetModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 249 · prototype

```
UE_API URigVMGraph * FRigVMClient::GetModel(const FString & InNodePathOrName) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734452)

<a id="sym-737572"></a>

## FRigVMClient::GetModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 250 · prototype

```
UE_API URigVMGraph * FRigVMClient::GetModel(const UObject * InEditorSideObject) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734453)

<a id="sym-737573"></a>

## FRigVMClient::RefreshAllModels

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 251 · prototype

```
UE_API void FRigVMClient::RefreshAllModels(ERigVMLoadType InLoadType,bool bEnablePostLoadHashing,bool & bIsCompiling)
```

[Разбор связанной реализации](symbols-0735.md#sym-734454)

<a id="sym-737574"></a>

## FRigVMClient::RefreshVariableNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 252 · prototype

```
UE_API void FRigVMClient::RefreshVariableNodes(const TArray<FRigVMExternalVariable> InPublicVariables)
```

[Разбор связанной реализации](symbols-0735.md#sym-734455)

<a id="sym-737575"></a>

## FRigVMClient::GetModels

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 253 · prototype

```
UE_API const TArray<TObjectPtr<URigVMGraph>> & FRigVMClient::GetModels() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734456)

<a id="sym-737576"></a>

## FRigVMClient::GetAllModels

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 254 · prototype

```
UE_API TArray<URigVMGraph * > FRigVMClient::GetAllModels(bool bIncludeFunctionLibrary,bool bRecursive) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734457)

<a id="sym-737577"></a>

## FRigVMClient::GetAllModelsLeavesFirst

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 255 · prototype

```
UE_API TArray<URigVMGraph * > FRigVMClient::GetAllModelsLeavesFirst(bool bIncludeFunctionLibrary) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734458)

<a id="sym-737578"></a>

## FRigVMClient::GetController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 256 · prototype

```
UE_API URigVMController * FRigVMClient::GetController(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734459)

<a id="sym-737579"></a>

## FRigVMClient::GetController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 257 · prototype

```
UE_API URigVMController * FRigVMClient::GetController(const FString & InNodePathOrName) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734460)

<a id="sym-737580"></a>

## FRigVMClient::GetController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 258 · prototype

```
UE_API URigVMController * FRigVMClient::GetController(const URigVMGraph * InModel) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734461)

<a id="sym-737581"></a>

## FRigVMClient::GetController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 259 · prototype

```
UE_API URigVMController * FRigVMClient::GetController(const UObject * InEditorSideObject) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734462)

<a id="sym-737582"></a>

## FRigVMClient::GetOrCreateController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 260 · prototype

```
UE_API URigVMController * FRigVMClient::GetOrCreateController(int32 InIndex)
```

[Разбор связанной реализации](symbols-0735.md#sym-734463)

<a id="sym-737583"></a>

## FRigVMClient::GetOrCreateController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 261 · prototype

```
UE_API URigVMController * FRigVMClient::GetOrCreateController(const FString & InNodePathOrName)
```

[Разбор связанной реализации](symbols-0735.md#sym-734464)

<a id="sym-737584"></a>

## FRigVMClient::GetOrCreateController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 262 · prototype

```
UE_API URigVMController * FRigVMClient::GetOrCreateController(const URigVMGraph * InModel)
```

[Разбор связанной реализации](symbols-0735.md#sym-734465)

<a id="sym-737585"></a>

## FRigVMClient::GetOrCreateController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 263 · prototype

```
UE_API URigVMController * FRigVMClient::GetOrCreateController(const UObject * InEditorSideObject)
```

[Разбор связанной реализации](symbols-0735.md#sym-734466)

<a id="sym-737586"></a>

## FRigVMClient::GetControllerByName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 264 · prototype

```
UE_API URigVMController * FRigVMClient::GetControllerByName(const FString InGraphName) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734467)

<a id="sym-737587"></a>

## FRigVMClient::RemoveController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 265 · prototype

```
UE_API bool FRigVMClient::RemoveController(const URigVMGraph * InModel)
```

[Разбор связанной реализации](symbols-0735.md#sym-734468)

<a id="sym-737588"></a>

## FRigVMClient::GetFunctionLibrary

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 266 · function

```
URigVMFunctionLibrary * FRigVMClient::GetFunctionLibrary() const
```

AST · строки 266–266

```
266 Возвращает FunctionLibrary
```

<a id="sym-737589"></a>

## FRigVMClient::SetGetFunctionHostObjectPathDelegate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 267 · prototype

```
UE_API void FRigVMClient::SetGetFunctionHostObjectPathDelegate(URigVMFunctionLibrary * FunctionLibrary)
```

[Разбор связанной реализации](symbols-0735.md#sym-734477)

<a id="sym-737590"></a>

## FRigVMClient::GetOrCreateFunctionLibrary

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 268 · prototype

```
UE_API URigVMFunctionLibrary * FRigVMClient::GetOrCreateFunctionLibrary(bool bSetupUndoRedo,const FObjectInitializer * ObjectInitializer=nullptr,bool bCreateController=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734476)

<a id="sym-737591"></a>

## FRigVMClient::GetOrCreateFunctionLibrary

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 269 · prototype

```
UE_API URigVMFunctionLibrary * FRigVMClient::GetOrCreateFunctionLibrary(TSubclassOf<URigVMSchema> InSchemaClass,bool bSetupUndoRedo,const FObjectInitializer * ObjectInitializer=nullptr,bool bCreateController=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734479)

<a id="sym-737592"></a>

## FRigVMClient::GetEntryNames

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 270 · prototype

```
UE_API TArray<FName> FRigVMClient::GetEntryNames(UScriptStruct * InUnitScriptStructFilter=nullptr) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734480)

<a id="sym-737593"></a>

## FRigVMClient::GetDefaultExecuteContextStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 271 · prototype

```
UE_API UScriptStruct * FRigVMClient::GetDefaultExecuteContextStruct() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734481)

<a id="sym-737594"></a>

## FRigVMClient::SetDefaultExecuteContextStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 272 · prototype

```
UE_API void FRigVMClient::SetDefaultExecuteContextStruct(UScriptStruct * InExecuteContextStruct)
```

[Разбор связанной реализации](symbols-0735.md#sym-734482)

<a id="sym-737595"></a>

## FRigVMClient::OnGetFocusedGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 274 · function

```
FRigVMGetFocusedGraph & FRigVMClient::OnGetFocusedGraph()
```

Границы Ctags · строки 274–274

```
274 Возвращает OnGetFocusedGraphDelegate
```

<a id="sym-737596"></a>

## FRigVMClient::OnGetFocusedGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 275 · function

```
const FRigVMGetFocusedGraph & FRigVMClient::OnGetFocusedGraph() const
```

Границы Ctags · строки 275–275

```
275 Возвращает OnGetFocusedGraphDelegate
```

<a id="sym-737597"></a>

## FRigVMClient::GetFocusedModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 276 · prototype

```
UE_API URigVMGraph * FRigVMClient::GetFocusedModel() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734483)

<a id="sym-737598"></a>

## FRigVMClient::AddModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 277 · prototype

```
UE_API URigVMGraph * FRigVMClient::AddModel(const FString InName,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

[Разбор связанной реализации](symbols-0735.md#sym-734470)

<a id="sym-737599"></a>

## FRigVMClient::AddModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 278 · prototype

```
UE_API URigVMGraph * FRigVMClient::AddModel(const FName & InName,bool bSetupUndoRedo,const FObjectInitializer * ObjectInitializer=nullptr,bool bCreateController=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734471)

<a id="sym-737600"></a>

## FRigVMClient::AddModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 279 · prototype

```
UE_API URigVMGraph * FRigVMClient::AddModel(const FName & InName,TSubclassOf<URigVMSchema> InSchemaClass,bool bSetupUndoRedo,const FObjectInitializer * ObjectInitializer=nullptr,bool bCreateController=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734472)

<a id="sym-737601"></a>

## FRigVMClient::CreateModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 281 · prototype

```
UE_API URigVMGraph * FRigVMClient::CreateModel(const FName & InName,TSubclassOf<URigVMSchema> InSchemaClass,bool bSetupUndoRedo,UObject * InOuter,const FObjectInitializer * ObjectInitializer=nullptr,bool bCreateController=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734473)

<a id="sym-737602"></a>

## FRigVMClient::CreateContainedGraphModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 282 · prototype

```
UE_API TObjectPtr<URigVMGraph> FRigVMClient::CreateContainedGraphModel(URigVMCollapseNode * CollapseNode,const FName & Name)
```

[Разбор связанной реализации](symbols-0735.md#sym-734474)

<a id="sym-737603"></a>

## FRigVMClient::AddModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 284 · prototype

```
UE_API void FRigVMClient::AddModel(URigVMGraph * InModel,bool bCreateController)
```

[Разбор связанной реализации](symbols-0735.md#sym-734475)

<a id="sym-737604"></a>

## FRigVMClient::RemoveModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 285 · prototype

```
UE_API bool FRigVMClient::RemoveModel(FString InName,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

[Разбор связанной реализации](symbols-0735.md#sym-734484)

<a id="sym-737605"></a>

## FRigVMClient::RemoveModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 286 · prototype

```
UE_API bool FRigVMClient::RemoveModel(const FString & InNodePathOrName,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734485)

<a id="sym-737606"></a>

## FRigVMClient::RenameModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 287 · prototype

```
UE_API FName FRigVMClient::RenameModel(const FString & InNodePathOrName,const FName & InNewName,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734486)

<a id="sym-737607"></a>

## FRigVMClient::PostTransacted

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 288 · prototype

```
UE_API void FRigVMClient::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0735.md#sym-734487)

<a id="sym-737608"></a>

## FRigVMClient::OnCollapseNodeRenamed

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 289 · prototype

```
UE_API void FRigVMClient::OnCollapseNodeRenamed(const URigVMCollapseNode * InCollapseNode)
```

[Разбор связанной реализации](symbols-0735.md#sym-734489)

<a id="sym-737609"></a>

## FRigVMClient::OnCollapseNodeRemoved

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 290 · prototype

```
UE_API void FRigVMClient::OnCollapseNodeRemoved(const URigVMCollapseNode * InCollapseNode)
```

[Разбор связанной реализации](symbols-0735.md#sym-734490)

<a id="sym-737610"></a>

## FRigVMClient::FindNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 292 · prototype

```
UE_API URigVMNode * FRigVMClient::FindNode(const FString & InNodePathOrName) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734491)

<a id="sym-737611"></a>

## FRigVMClient::FindPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 293 · prototype

```
UE_API URigVMPin * FRigVMClient::FindPin(const FString & InPinPath) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734492)

<a id="sym-737612"></a>

## FRigVMClient::begin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 295 · function

```
TArray<TObjectPtr<URigVMGraph>>::RangedForIteratorType FRigVMClient::begin()
```

AST · строки 295–295

```
295 Возвращает const_cast<TArray<TObjectPtr<URigVMGraph>>&>(GetModels()).begin()
```

<a id="sym-737613"></a>

## FRigVMClient::begin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 296 · function

```
TArray<TObjectPtr<URigVMGraph>>::RangedForConstIteratorType FRigVMClient::begin() const
```

AST · строки 296–296

```
296 Возвращает GetModels().begin()
```

<a id="sym-737614"></a>

## FRigVMClient::end

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 297 · function

```
TArray<TObjectPtr<URigVMGraph>>::RangedForIteratorType FRigVMClient::end()
```

AST · строки 297–297

```
297 Возвращает const_cast<TArray<TObjectPtr<URigVMGraph>>&>(GetModels()).end()
```

<a id="sym-737615"></a>

## FRigVMClient::end

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 298 · function

```
TArray<TObjectPtr<URigVMGraph>>::RangedForConstIteratorType FRigVMClient::end() const
```

AST · строки 298–298

```
298 Возвращает GetModels().end()
```

<a id="sym-737616"></a>

## FRigVMClient::GetOuter

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 300 · prototype

```
UE_API UObject * FRigVMClient::GetOuter() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734493)

<a id="sym-737617"></a>

## FRigVMClient::GetOuterClientProperty

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 301 · prototype

```
UE_API FProperty * FRigVMClient::GetOuterClientProperty() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734494)

<a id="sym-737618"></a>

## FRigVMClient::NotifyOuterOfPropertyChange

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 302 · prototype

```
UE_API void FRigVMClient::NotifyOuterOfPropertyChange(EPropertyChangeType::Type ChangeType=EPropertyChangeType::Interactive) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734495)

<a id="sym-737619"></a>

## FRigVMClient::GetUniqueName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 303 · prototype

```
UE_API FName FRigVMClient::GetUniqueName(const FName & InDesiredName) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734500)

<a id="sym-737620"></a>

## FRigVMClient::GetUniqueName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 304 · prototype

```
UE_API FName FRigVMClient::GetUniqueName(UObject * InOuter,const FName & InDesiredName)
```

[Разбор связанной реализации](symbols-0735.md#sym-734501)

<a id="sym-737621"></a>

## FRigVMClient::DestroyObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 305 · prototype

```
UE_API void FRigVMClient::DestroyObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-0735.md#sym-734503)

<a id="sym-737622"></a>

## FRigVMClient::GetStructureHash

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 307 · prototype

```
UE_API uint32 FRigVMClient::GetStructureHash() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734504)

<a id="sym-737623"></a>

## FRigVMClient::GetSerializedStructureHash

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 308 · prototype

```
UE_API uint32 FRigVMClient::GetSerializedStructureHash() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734505)

<a id="sym-737624"></a>

## FRigVMClient::PatchModelsOnLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 311 · prototype

```
UE_API FRigVMClientPatchResult FRigVMClient::PatchModelsOnLoad()
```

[Разбор связанной реализации](symbols-0735.md#sym-734506)

Комментарий исходника

```
backwards compatibility
```

<a id="sym-737625"></a>

## FRigVMClient::PatchFunctionReferencesOnLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 312 · prototype

```
UE_API void FRigVMClient::PatchFunctionReferencesOnLoad()
```

[Разбор связанной реализации](symbols-0735.md#sym-734507)

<a id="sym-737626"></a>

## FRigVMClient::PatchFunctionsOnLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 313 · prototype

```
UE_API void FRigVMClient::PatchFunctionsOnLoad(IRigVMGraphFunctionHost * FunctionHost,TArray<FName> & BackwardsCompatiblePublicFunctions,TMap<URigVMLibraryNode *,FRigVMGraphFunctionHeader> & OldHeaders)
```

[Разбор связанной реализации](symbols-0735.md#sym-734508)

<a id="sym-737627"></a>

## FRigVMClient::PatchPinDefaultValues

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 314 · prototype

```
UE_API FRigVMClientPatchResult FRigVMClient::PatchPinDefaultValues()
```

[Разбор связанной реализации](symbols-0735.md#sym-734509)

<a id="sym-737628"></a>

## FRigVMClient::ProcessDetachedLinks

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 317 · prototype

```
UE_API void FRigVMClient::ProcessDetachedLinks()
```

[Разбор связанной реализации](symbols-0735.md#sym-734510)

Комментарий исходника

```
try to reattach detached links and delete remaining ones
```

<a id="sym-737629"></a>

## FRigVMClient::PreSave

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 320 · prototype

```
UE_API void FRigVMClient::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0735.md#sym-734511)

Комментарий исходника

```
work to be done before saving
```

<a id="sym-737630"></a>

## FRigVMClient::HandleGraphModifiedEvent

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 322 · prototype

```
UE_API void FRigVMClient::HandleGraphModifiedEvent(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

[Разбор связанной реализации](symbols-0735.md#sym-734512)

<a id="sym-737631"></a>

## FRigVMClient::FindFunctionStore

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 324 · prototype

```
UE_API FRigVMGraphFunctionStore * FRigVMClient::FindFunctionStore(const URigVMLibraryNode * InLibraryNode)
```

[Разбор связанной реализации](symbols-0735.md#sym-734513)

<a id="sym-737632"></a>

## FRigVMClient::UpdateGraphFunctionData

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 325 · prototype

```
UE_API bool FRigVMClient::UpdateGraphFunctionData(const URigVMLibraryNode * InLibraryNode)
```

[Разбор связанной реализации](symbols-0735.md#sym-734515)

<a id="sym-737633"></a>

## FRigVMClient::UpdateExternalVariablesForFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 326 · prototype

```
UE_API bool FRigVMClient::UpdateExternalVariablesForFunction(const URigVMLibraryNode * InLibraryNode)
```

[Разбор связанной реализации](symbols-0735.md#sym-734516)

<a id="sym-737634"></a>

## FRigVMClient::UpdateDependenciesForFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 327 · prototype

```
UE_API bool FRigVMClient::UpdateDependenciesForFunction(const URigVMLibraryNode * InLibraryNode)
```

[Разбор связанной реализации](symbols-0735.md#sym-734517)

<a id="sym-737635"></a>

## FRigVMClient::UpdateFunctionReferences

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 328 · prototype

```
UE_API bool FRigVMClient::UpdateFunctionReferences(const FRigVMGraphFunctionHeader & InHeader,bool bUpdateDependencies,bool bUpdateExternalVariables)
```

[Разбор связанной реализации](symbols-0735.md#sym-734514)

<a id="sym-737636"></a>

## FRigVMClient::DirtyGraphFunctionCompilationData

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 329 · prototype

```
UE_API bool FRigVMClient::DirtyGraphFunctionCompilationData(URigVMLibraryNode * InLibraryNode)
```

[Разбор связанной реализации](symbols-0735.md#sym-734518)

<a id="sym-737637"></a>

## FRigVMClient::UpdateGraphFunctionSerializedGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 330 · prototype

```
UE_API bool FRigVMClient::UpdateGraphFunctionSerializedGraph(URigVMLibraryNode * InLibraryNode)
```

[Разбор связанной реализации](symbols-0735.md#sym-734519)

<a id="sym-737638"></a>

## FRigVMClient::IsFunctionPublic

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 331 · prototype

```
UE_API bool FRigVMClient::IsFunctionPublic(URigVMLibraryNode * InLibraryNode)
```

[Разбор связанной реализации](symbols-0735.md#sym-734520)

<a id="sym-737639"></a>

## FRigVMClient::UpgradeAllOccurencesOfNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 334 · prototype

```
UE_API bool FRigVMClient::UpgradeAllOccurencesOfNodes(const TArray<URigVMNode * > & InNodesToUpgrade,UObject * InOuter,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734521)

<a id="sym-737640"></a>

## FRigVMClient::GetPostGraphModified

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 337 · function

```
FRigVMClientPostGraphModified & FRigVMClient::GetPostGraphModified()
```

Границы Ctags · строки 337–337

```
337 Возвращает PostGraphModifiedDelegate
```

<a id="sym-737641"></a>

## FRigVMClient::CreateController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 365 · prototype

```
UE_API URigVMController * FRigVMClient::CreateController(const URigVMGraph * InModel)
```

[Разбор связанной реализации](symbols-0735.md#sym-734496)

<a id="sym-737642"></a>

## FRigVMClient::GetOrCreateActionStack

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 366 · prototype

```
UE_API URigVMActionStack * FRigVMClient::GetOrCreateActionStack()
```

[Разбор связанной реализации](symbols-0735.md#sym-734498)

<a id="sym-737643"></a>

## FRigVMClient::ResetActionStack

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 367 · prototype

```
UE_API void FRigVMClient::ResetActionStack()
```

[Разбор связанной реализации](symbols-0735.md#sym-734499)

<a id="sym-737644"></a>

## FRigVMClient::PurgeStaleController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMClient.h, строка 394 · prototype

```
void FRigVMClient::PurgeStaleController(const FSoftObjectPath & Key,URigVMController * StaleController) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734469)

Комментарий исходника

```
Evicts the slot at Key from Controllers and tears down the supplied controller if it is alive.
Caller MUST hold ControllersLock. The slot is removed first so any reentrant lookup during teardown
misses cleanly. StaleController may be nullptr or already-garbage — both are handled here so callers
can pass any controller pointer without pre-checking. When non-null and not garbage, the controller's
OnModified delegate is cleared, its action stack is detached, and it is renamed into the transient
package, removed from root, and marked garbage (matching the teardown done by RemoveController).
```

<a id="sym-737645"></a>

## FRigVMController_BulkEditResult::FRigVMController_BulkEditResult

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 65 · function

```
FRigVMController_BulkEditResult::FRigVMController_BulkEditResult()
```

AST · строки 65–68

```
66 Инициализирует — : bCanceled(false) , bSetupUndoRedo(true)
68 Пустое тело функции.
```

<a id="sym-737646"></a>

## FRigVMControllerCompileBracketScope::FRigVMControllerCompileBracketScope

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 75 · prototype

```
UE_API FRigVMControllerCompileBracketScope::FRigVMControllerCompileBracketScope(URigVMController * InController)
```

[Разбор связанной реализации](symbols-0735.md#sym-734522)

<a id="sym-737647"></a>

## FRigVMControllerCompileBracketScope::~FRigVMControllerCompileBracketScope

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 77 · prototype

```
UE_API FRigVMControllerCompileBracketScope::~FRigVMControllerCompileBracketScope()
```

[Разбор связанной реализации](symbols-0735.md#sym-734523)

<a id="sym-737648"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 85 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FRigVMController_ShouldStructUnfoldDelegate,const UStruct *)
```

Явное объявление · строки 85–85

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRigVMController_ShouldStructUnfoldDelegate,const UStruct *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-737649"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 90 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FRigVMController_IsDependencyCyclicDelegate,const FRigVMGraphFunctionHeader & Dependent,const FRigVMGraphFunctionHeader & Dependency)
```

Явное объявление · строки 90–90

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRigVMController_IsDependencyCyclicDelegate,const FRigVMGraphFunctionHeader & Dependent,const FRigVMGraphFunctionHeader & Dependency). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-737650"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 96 · prototype

```
DECLARE_DELEGATE_OneParam(FRigVMController_RequestJumpToHyperlinkDelegate,const UObject * InSubject)
```

Явное объявление · строки 96–96

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigVMController_RequestJumpToHyperlinkDelegate,const UObject * InSubject). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-737651"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 97 · prototype

```
DECLARE_DELEGATE_OneParam(FRigVMController_ConfigureWorkflowOptionsDelegate,URigVMUserWorkflowOptions * InOutOptions)
```

Явное объявление · строки 97–97

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigVMController_ConfigureWorkflowOptionsDelegate,URigVMUserWorkflowOptions * InOutOptions). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-737652"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 98 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FRigVMController_CheckPinCompatibilityDelegate,URigVMPin *,URigVMPin *)
```

Явное объявление · строки 98–98

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRigVMController_CheckPinCompatibilityDelegate,URigVMPin *,URigVMPin *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-737653"></a>

## FRigStructScope::FRigStructScope

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 107 · function

```
FRigStructScope::FRigStructScope()
```

AST · строки 107–110

```
108 Инициализирует — : ScriptStruct(nullptr) , Memory(nullptr)
110 Пустое тело функции.
```

<a id="sym-737654"></a>

## FRigStructScope::FRigStructScope

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 116 · function

```
FRigStructScope::FRigStructScope(const T & InInstance)
```

AST · строки 116–119

```
117 Инициализирует — : ScriptStruct(T::StaticStruct()) , Memory((const uint8*)&InInstance)
119 Пустое тело функции.
```

<a id="sym-737655"></a>

## FRigStructScope::FRigStructScope

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 121 · function

```
FRigStructScope::FRigStructScope(const FStructOnScope & InScope)
```

AST · строки 121–124

```
122 Инициализирует — : ScriptStruct(Cast<UScriptStruct>(InScope.GetStruct())) , Memory(InScope.GetStructMemory())
124 Пустое тело функции.
```

<a id="sym-737656"></a>

## FRigStructScope::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 126 · function

```
const UScriptStruct * FRigStructScope::GetScriptStruct() const
```

AST · строки 126–126

```
126 Возвращает ScriptStruct
```

<a id="sym-737657"></a>

## FRigStructScope::GetMemory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 127 · function

```
const uint8 * FRigStructScope::GetMemory() const
```

AST · строки 127–127

```
127 Возвращает Memory
```

<a id="sym-737658"></a>

## FRigStructScope::IsValid

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 128 · function

```
bool FRigStructScope::IsValid() const
```

AST · строки 128–128

```
128 Возвращает ScriptStruct != nullptr && Memory != nullptr
```

<a id="sym-737659"></a>

## FRigVMClientPatchResult::FRigVMClientPatchResult

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 144 · function

```
FRigVMClientPatchResult::FRigVMClientPatchResult()
```

AST · строки 144–148

```
145 Инициализирует — : bSucceeded(true) , bChangedContent(false) , bRequiresToMarkPackageDirty(false)
148 Пустое тело функции.
```

<a id="sym-737660"></a>

## FRigVMClientPatchResult::Succeeded

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 150 · function

```
bool FRigVMClientPatchResult::Succeeded() const
```

AST · строки 150–150

```
150 Возвращает bSucceeded
```

<a id="sym-737661"></a>

## FRigVMClientPatchResult::ChangedContent

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 151 · function

```
bool FRigVMClientPatchResult::ChangedContent() const
```

AST · строки 151–151

```
151 Возвращает bChangedContent
```

<a id="sym-737662"></a>

## FRigVMClientPatchResult::RequiresToMarkPackageDirty

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 152 · function

```
bool FRigVMClientPatchResult::RequiresToMarkPackageDirty() const
```

AST · строки 152–152

```
152 Возвращает bRequiresToMarkPackageDirty
```

<a id="sym-737663"></a>

## FRigVMClientPatchResult::GetErrorMessages

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 154 · function

```
const TArray<FString> & FRigVMClientPatchResult::GetErrorMessages() const
```

Границы Ctags · строки 154–154

```
154 Возвращает ErrorMessages
```

<a id="sym-737664"></a>

## FRigVMClientPatchResult::GetRemovedNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 155 · function

```
const TArray<FString> & FRigVMClientPatchResult::GetRemovedNodes() const
```

Границы Ctags · строки 155–155

```
155 Возвращает RemovedNodes
```

<a id="sym-737665"></a>

## FRigVMClientPatchResult::GetAddedNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 156 · function

```
const TArray<TWeakObjectPtr<const URigVMNode>> & FRigVMClientPatchResult::GetAddedNodes() const
```

Границы Ctags · строки 156–156

```
156 Возвращает AddedNodes
```

<a id="sym-737666"></a>

## FRigVMClientPatchResult::Merge

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 160 · prototype

```
UE_API void FRigVMClientPatchResult::Merge(const FRigVMClientPatchResult & InOther)
```

[Разбор связанной реализации](symbols-0735.md#sym-734524)

<a id="sym-737667"></a>

## FRigVMPinInfo::FRigVMPinInfo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 176 · prototype

```
UE_API FRigVMPinInfo::FRigVMPinInfo()
```

[Разбор связанной реализации](symbols-0735.md#sym-734543)

<a id="sym-737668"></a>

## FRigVMPinInfo::FRigVMPinInfo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 177 · prototype

```
UE_API FRigVMPinInfo::FRigVMPinInfo(const URigVMPin * InPin,int32 InParentIndex,ERigVMPinDirection InDirection,ERigVMPinDefaultValueType InDefaultValueType)
```

[Разбор связанной реализации](symbols-0735.md#sym-734544)

<a id="sym-737669"></a>

## FRigVMPinInfo::FRigVMPinInfo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 178 · prototype

```
UE_API FRigVMPinInfo::FRigVMPinInfo(FProperty * InProperty,ERigVMPinDirection InDirection,int32 InParentIndex,ERigVMPinDefaultValueType InDefaultValueType,const uint8 * InDefaultValueMemory)
```

[Разбор связанной реализации](symbols-0735.md#sym-734545)

<a id="sym-737670"></a>

## FRigVMPinInfo::CorrectExecuteTypeIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 180 · prototype

```
UE_API void FRigVMPinInfo::CorrectExecuteTypeIndex()
```

[Разбор связанной реализации](symbols-0735.md#sym-734546)

<a id="sym-737671"></a>

## FRigVMPinInfo::ShouldHideSubPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 204 · function

```
bool FRigVMPinInfo::ShouldHideSubPins() const
```

AST · строки 204–207

```
206 Возвращает bIsInputVariable && Direction == ERigVMPinDirection::Input
```

<a id="sym-737672"></a>

## FRigVMPinInfoArray::FRigVMPinInfoArray

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 212 · function

```
FRigVMPinInfoArray::FRigVMPinInfoArray()
```

AST · строки 212–212

```
212 Пустое тело функции.
```

<a id="sym-737673"></a>

## FRigVMPinInfoArray::FRigVMPinInfoArray

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 213 · prototype

```
UE_API FRigVMPinInfoArray::FRigVMPinInfoArray(const URigVMNode * InNode,URigVMController * InController)
```

[Разбор связанной реализации](symbols-0735.md#sym-734548)

<a id="sym-737674"></a>

## FRigVMPinInfoArray::FRigVMPinInfoArray

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 214 · prototype

```
UE_API FRigVMPinInfoArray::FRigVMPinInfoArray(const URigVMNode * InNode,URigVMController * InController,const FRigVMPinInfoArray * InPreviousPinInfos)
```

[Разбор связанной реализации](symbols-0735.md#sym-734550)

<a id="sym-737675"></a>

## FRigVMPinInfoArray::FRigVMPinInfoArray

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 215 · prototype

```
UE_API FRigVMPinInfoArray::FRigVMPinInfoArray(const FRigVMGraphFunctionHeader & FunctionHeader,URigVMController * InController,const FRigVMPinInfoArray * InPreviousPinInfos=nullptr)
```

[Разбор связанной реализации](symbols-0735.md#sym-734551)

<a id="sym-737676"></a>

## FRigVMPinInfoArray::Num

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 217 · function

```
int32 FRigVMPinInfoArray::Num() const
```

Возвращает результат Pins.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–217

```
217 Возвращает Pins.Num()
```

<a id="sym-737677"></a>

## FRigVMPinInfoArray::operator []

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 218 · function

```
const FRigVMPinInfo & FRigVMPinInfoArray::operator [](int32 InIndex) const
```

Возвращает результат индексирования Pins значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Pins.

Границы Ctags · строки 218–218

```
218 Возвращает Pins[InIndex]
```

<a id="sym-737678"></a>

## FRigVMPinInfoArray::operator []

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 219 · function

```
FRigVMPinInfo & FRigVMPinInfoArray::operator [](int32 InIndex)
```

Возвращает результат индексирования Pins значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Pins.

Границы Ctags · строки 219–219

```
219 Возвращает Pins[InIndex]
```

<a id="sym-737679"></a>

## FRigVMPinInfoArray::begin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 220 · function

```
TArray<FRigVMPinInfo>::RangedForIteratorType FRigVMPinInfoArray::begin() const
```

Возвращает результат Pins.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–220

```
220 Возвращает Pins.begin()
```

<a id="sym-737680"></a>

## FRigVMPinInfoArray::end

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 221 · function

```
TArray<FRigVMPinInfo>::RangedForIteratorType FRigVMPinInfoArray::end() const
```

Возвращает результат Pins.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–221

```
221 Возвращает Pins.end()
```

<a id="sym-737681"></a>

## FRigVMPinInfoArray::AddPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 223 · prototype

```
UE_API int32 FRigVMPinInfoArray::AddPin(const URigVMPin * InPin,int32 InParentIndex,ERigVMPinDirection InDirection,ERigVMPinDefaultValueType InDefaultValueType)
```

[Разбор связанной реализации](symbols-0735.md#sym-734549)

<a id="sym-737682"></a>

## FRigVMPinInfoArray::AddPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 224 · prototype

```
UE_API int32 FRigVMPinInfoArray::AddPin(FProperty * InProperty,URigVMController * InController,ERigVMPinDirection InDirection,int32 InParentIndex,ERigVMPinDefaultValueType InDefaultValueType,const uint8 * InDefaultValueMemory,bool bAddSubPins)
```

[Разбор связанной реализации](symbols-0735.md#sym-734552)

<a id="sym-737683"></a>

## FRigVMPinInfoArray::AddPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 225 · prototype

```
UE_API int32 FRigVMPinInfoArray::AddPin(URigVMController * InController,int32 InParentIndex,const FName & InName,ERigVMPinDirection InDirection,TRigVMTypeIndex InTypeIndex,const FString & InDefaultValue,ERigVMPinDefaultValueType InDefaultValueType,const uint8 * InDefaultValueMemory,const FRigVMPinInfoArray * InPreviousPinInfos,bool bAddSubPins)
```

[Разбор связанной реализации](symbols-0735.md#sym-734554)

<a id="sym-737684"></a>

## FRigVMPinInfoArray::AddPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 226 · prototype

```
UE_API void FRigVMPinInfoArray::AddPins(UScriptStruct * InScriptStruct,URigVMController * InController,ERigVMPinDirection InDirection,int32 InParentIndex,TFunction<ERigVMPinDefaultValueType (const FName &)> InDefaultValueTypeGetter,const uint8 * InDefaultValueMemory,bool bAddSubPins)
```

[Разбор связанной реализации](symbols-0735.md#sym-734556)

<a id="sym-737685"></a>

## FRigVMPinInfoArray::GetPinPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 228 · prototype

```
UE_API const FString & FRigVMPinInfoArray::GetPinPath(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734557)

<a id="sym-737686"></a>

## FRigVMPinInfoArray::GetIndexFromPinPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 229 · prototype

```
UE_API int32 FRigVMPinInfoArray::GetIndexFromPinPath(const FString & InPinPath) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734558)

<a id="sym-737687"></a>

## FRigVMPinInfoArray::GetPinFromPinPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 230 · prototype

```
UE_API const FRigVMPinInfo * FRigVMPinInfoArray::GetPinFromPinPath(const FString & InPinPath) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734559)

<a id="sym-737688"></a>

## FRigVMPinInfoArray::GetRootIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 231 · prototype

```
UE_API int32 FRigVMPinInfoArray::GetRootIndex(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734560)

<a id="sym-737689"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 239 · prototype

```
uint32 GetTypeHash(const FRigVMPinInfoArray & InPins)
```

[Разбор связанной реализации](symbols-0735.md#sym-734561)

<a id="sym-737690"></a>

## URigVMController::URigVMController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 261 · prototype

```
UE_API URigVMController::URigVMController()
```

[Разбор связанной реализации](symbols-0735.md#sym-734525)

Комментарий исходника

```
Default constructor
```

<a id="sym-737691"></a>

## URigVMController::~URigVMController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 264 · prototype

```
UE_API URigVMController::~URigVMController()
```

[Разбор связанной реализации](symbols-0735.md#sym-734527)

Комментарий исходника

```
Default destructor
```

<a id="sym-737692"></a>

## URigVMController::DeclareConstructClasses

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 267 · prototype

```
UE_API void URigVMController::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-0735.md#sym-734528)

<a id="sym-737693"></a>

## URigVMController::GetGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 272 · prototype

```
UE_API URigVMGraph * URigVMController::GetGraph() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734529)

Комментарий исходника

```
Returns the currently edited Graph of this controller.
```

<a id="sym-737694"></a>

## URigVMController::SetGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 277 · prototype

```
UE_API void URigVMController::SetGraph(URigVMGraph * InGraph)
```

[Разбор связанной реализации](symbols-0735.md#sym-734530)

Комментарий исходника

```
Sets the currently edited Graph of this controller.
This causes a GraphChanged modified event.
```

<a id="sym-737695"></a>

## URigVMController::GetSchema

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 281 · prototype

```
UE_API URigVMSchema * URigVMController::GetSchema() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734531)

Комментарий исходника

```
Returns the schema used by this controller
```

<a id="sym-737696"></a>

## URigVMController::SetSchema

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 285 · function

```
void URigVMController::SetSchema(URigVMSchema * InSchema)
```

AST · строки 285–285

```
285 Вызывает check(InSchema)
285 Вызывает SetSchemaClass(InSchema->GetClass())
```

<a id="sym-737697"></a>

## URigVMController::SetSchemaClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 289 · function

```
void URigVMController::SetSchemaClass(TSubclassOf<URigVMSchema> InSchemaClass)
```

Выполняет присваивание SchemaClass из InSchemaClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 289–289

```
289 Записывает в SchemaClass значение InSchemaClass
```

<a id="sym-737698"></a>

## URigVMController::PushGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 294 · prototype

```
UE_API bool URigVMController::PushGraph(URigVMGraph * InGraph,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734532)

Комментарий исходника

```
Pushes a new graph to the stack
This causes a GraphChanged modified event.
```

<a id="sym-737699"></a>

## URigVMController::PopGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 299 · prototype

```
UE_API URigVMGraph * URigVMController::PopGraph(bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734533)

Комментарий исходника

```
Pops the last graph off the stack
This causes a GraphChanged modified event.
```

<a id="sym-737700"></a>

## URigVMController::GetTopLevelGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 303 · prototype

```
UE_API URigVMGraph * URigVMController::GetTopLevelGraph() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734534)

Комментарий исходника

```
Returns the top level graph
```

<a id="sym-737701"></a>

## URigVMController::GetControllerForGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 307 · prototype

```
UE_API URigVMController * URigVMController::GetControllerForGraph(const URigVMGraph * InGraph) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734535)

Комментарий исходника

```
Returns another controller for a given graph
```

<a id="sym-737702"></a>

## URigVMController::GetClientHost

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 310 · prototype

```
UE_API IRigVMClientHost * URigVMController::GetClientHost() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734536)

Комментарий исходника

```
Returns the client host this controller belongs to
```

<a id="sym-737703"></a>

## URigVMController::GetAllEventNames

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 313 · prototype

```
UE_API TArray<FName> URigVMController::GetAllEventNames() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734538)

Комментарий исходника

```
Returns all events present on the client host
```

<a id="sym-737704"></a>

## URigVMController::OnModified

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 320 · prototype

```
UE_API FRigVMGraphModifiedEvent & URigVMController::OnModified()
```

[Разбор связанной реализации](symbols-0735.md#sym-734539)

Комментарий исходника

```
The Modified event used to subscribe to changes
happening within the Graph. This is broadcasted to
for any change happening - not only the changes
performed by this Controller - so it can be used
for UI Views to react accordingly.
```

<a id="sym-737705"></a>

## URigVMController::Notify

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 323 · prototype

```
UE_API void URigVMController::Notify(ERigVMGraphNotifType InNotifType,UObject * InSubject) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734540)

Комментарий исходника

```
Submits an event to the graph for broadcasting.
```

<a id="sym-737706"></a>

## URigVMController::ResendAllNotifications

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 326 · prototype

```
UE_API void URigVMController::ResendAllNotifications()
```

[Разбор связанной реализации](symbols-0735.md#sym-734541)

Комментарий исходника

```
Resends all notifications
```

<a id="sym-737707"></a>

## URigVMController::EnableReporting

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 330 · function

```
void URigVMController::EnableReporting(bool bEnabled=true)
```

Выполняет присваивание bReportWarningsAndErrors из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 330–330

```
330 Записывает в bReportWarningsAndErrors значение bEnabled
```

<a id="sym-737708"></a>

## URigVMController::IsReportingEnabled

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 334 · function

```
bool URigVMController::IsReportingEnabled() const
```

AST · строки 334–334

```
334 Возвращает bReportWarningsAndErrors
```

<a id="sym-737709"></a>

## URigVMController::IsTransacting

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 338 · function

```
bool URigVMController::IsTransacting() const
```

AST · строки 338–338

```
338 Возвращает bIsTransacting
```

<a id="sym-737710"></a>

## URigVMController::GeneratePythonCommands

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 341 · prototype

```
UE_API TArray<FString> URigVMController::GeneratePythonCommands()
```

[Разбор связанной реализации](symbols-0735.md#sym-734563)

<a id="sym-737711"></a>

## URigVMController::GetAddNodePythonCommands

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 343 · prototype

```
UE_API TArray<FString> URigVMController::GetAddNodePythonCommands(URigVMNode * Node) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734564)

<a id="sym-737712"></a>

## URigVMController::GetAddTraitPythonCommands

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 344 · prototype

```
UE_API TArray<FString> URigVMController::GetAddTraitPythonCommands(URigVMNode * Node,const FName & TraitName) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734566)

<a id="sym-737713"></a>

## URigVMController::GetGraphFunctionStore

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 346 · prototype

```
UE_API FRigVMGraphFunctionStore * URigVMController::GetGraphFunctionStore() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734567)

<a id="sym-737714"></a>

## URigVMController::FindFunctionData

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 347 · prototype

```
UE_API FRigVMGraphFunctionData * URigVMController::FindFunctionData(const FName & InFunctionName) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734568)

<a id="sym-737715"></a>

## URigVMController::AddUnitNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 358 · prototype

```
UE_API URigVMUnitNode * URigVMController::AddUnitNode(UScriptStruct * InScriptStruct,const FName & InMethodName=TEXT ("Execute"),const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734569)

Комментарий исходника

```
Adds a Function / Struct Node to the edited Graph.
UnitNode represent a RIGVM_METHOD declaration on a USTRUCT.
This causes a NodeAdded modified event.
```

<a id="sym-737716"></a>

## URigVMController::AddUnitNodeFromStructPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 364 · prototype

```
UE_API URigVMUnitNode * URigVMController::AddUnitNodeFromStructPath(const FString & InScriptStructPath,const FName & InMethodName=TEXT ("Execute"),const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734572)

Комментарий исходника

```
Adds a Function / Struct Node to the edited Graph given its struct object path name.
UnitNode represent a RIGVM_METHOD declaration on a USTRUCT.
This causes a NodeAdded modified event.
```

<a id="sym-737717"></a>

## URigVMController::AddUnitNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 371 · function

```
URigVMUnitNode * URigVMController::AddUnitNode(const T & InDefaults,const FName & InMethodName=TEXT ("Execute"),const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

AST · строки 371–374

```
373 Возвращает AddUnitNodeWithDefaults(T::StaticStruct(), InDefaults, InMethodName, InPosition, InNodeName, bSetupUndoRedo, bPrintPythonCommand)
```

<a id="sym-737718"></a>

## URigVMController::AddUnitNodeWithDefaults

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 380 · prototype

```
UE_API URigVMUnitNode * URigVMController::AddUnitNodeWithDefaults(UScriptStruct * InScriptStruct,const FString & InDefaults,const FName & InMethodName=TEXT ("Execute"),const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734573)

Комментарий исходника

```
Adds a Function / Struct Node to the edited Graph.
UnitNode represent a RIGVM_METHOD declaration on a USTRUCT.
This causes a NodeAdded modified event.
```

<a id="sym-737719"></a>

## URigVMController::AddUnitNodeWithDefaults

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 385 · prototype

```
UE_API URigVMUnitNode * URigVMController::AddUnitNodeWithDefaults(UScriptStruct * InScriptStruct,const FRigStructScope & InDefaults,const FName & InMethodName=TEXT ("Execute"),const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734574)

Комментарий исходника

```
Adds a Function / Struct Node to the edited Graph.
UnitNode represent a RIGVM_METHOD declaration on a USTRUCT.
This causes a NodeAdded modified event.
```

<a id="sym-737720"></a>

## URigVMController::AddUnitNodeWithDefaults

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 386 · prototype

```
UE_API URigVMUnitNode * URigVMController::AddUnitNodeWithDefaults(UScriptStruct * InScriptStruct,TSubclassOf<URigVMUnitNode> InUnitNodeClass,const FRigStructScope & InDefaults,const FName & InMethodName=TEXT ("Execute"),const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734575)

<a id="sym-737721"></a>

## URigVMController::SetUnitNodeDefaults

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 392 · prototype

```
UE_API bool URigVMController::SetUnitNodeDefaults(URigVMUnitNode * InNode,const FString & InDefaults,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734576)

Комментарий исходника

```
Adds a Function / Struct Node to the edited Graph.
UnitNode represent a RIGVM_METHOD declaration on a USTRUCT.
This causes a NodeAdded modified event.
```

<a id="sym-737722"></a>

## URigVMController::SetUnitNodeDefaults

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 393 · prototype

```
UE_API bool URigVMController::SetUnitNodeDefaults(URigVMUnitNode * InNode,const FRigStructScope & InDefaults,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734577)

<a id="sym-737723"></a>

## URigVMController::AddVariableNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 400 · prototype

```
UE_API URigVMVariableNode * URigVMController::AddVariableNode(const FName & InVariableName,const FString & InCPPType,UObject * InCPPTypeObject,bool bIsGetter,const FString & InDefaultValue,const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734578)

Комментарий исходника

```
Adds a Variable Node to the edited Graph.
Variables represent local work state for the function and
can be read from and written to.
This causes a NodeAdded modified event.
```

<a id="sym-737724"></a>

## URigVMController::AddVariableNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 401 · prototype

```
UE_API URigVMVariableNode * URigVMController::AddVariableNode(const FName & InVariableName,TSubclassOf<URigVMVariableNode> InVariableNodeClass,const FString & InCPPType,UObject * InCPPTypeObject,bool bIsGetter,const FString & InDefaultValue,const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734579)

<a id="sym-737725"></a>

## URigVMController::AddVariableNodeFromObjectPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 408 · prototype

```
UE_API URigVMVariableNode * URigVMController::AddVariableNodeFromObjectPath(const FName & InVariableName,const FString & InCPPType,const FString & InCPPTypeObjectPath,bool bIsGetter,const FString & InDefaultValue,const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734581)

Комментарий исходника

```
Adds a Variable Node to the edited Graph given a struct object path name.
Variables represent local work state for the function and
can be read from (bIsGetter == true) or written to (bIsGetter == false).
This causes a NodeAdded modified event.
```

<a id="sym-737726"></a>

## URigVMController::RefreshVariableNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 412 · prototype

```
UE_API void URigVMController::RefreshVariableNode(const FName & InNodeName,const FName & InVariableName,const FString & InCPPType,UObject * InCPPTypeObject,bool bSetupUndoRedo,bool bSetupOrphanPins=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734582)

Комментарий исходника

```
Refreshes the variable node with the new data
```

<a id="sym-737727"></a>

## URigVMController::RefreshVariableNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 415 · prototype

```
UE_API void URigVMController::RefreshVariableNode(const FName & InNodeName,const FGuid & InVariableGuid,const FName & InVariableName,const FString & InCPPType,UObject * InCPPTypeObject,bool bSetupUndoRedo,bool bSetupOrphanPins=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734583)

Комментарий исходника

```
Refreshes the variable node with the new data
```

<a id="sym-737728"></a>

## URigVMController::OnExternalVariableRemoved

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 418 · prototype

```
UE_API void URigVMController::OnExternalVariableRemoved(const FGuid & InVarGuid,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734584)

Комментарий исходника

```
Removes all nodes related to a given variable
```

<a id="sym-737729"></a>

## URigVMController::OnExternalVariableRenamed

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 421 · prototype

```
UE_API bool URigVMController::OnExternalVariableRenamed(const FGuid & InVarGuid,const FName & InNewVarName,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734585)

Комментарий исходника

```
Renames the variable name in all relevant nodes
```

<a id="sym-737730"></a>

## URigVMController::OnExternalVariableTypeChanged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 425 · prototype

```
UE_API void URigVMController::OnExternalVariableTypeChanged(const FName & InVarName,const FString & InCPPType,UObject * InCPPTypeObject,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734586)

Комментарий исходника

```
Changes the data type of all nodes matching a given variable name
```

<a id="sym-737731"></a>

## URigVMController::OnExternalVariableTypeChanged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 426 · prototype

```
UE_API void URigVMController::OnExternalVariableTypeChanged(const FGuid & InVarGuid,const FString & InCPPType,UObject * InCPPTypeObject,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734587)

<a id="sym-737732"></a>

## URigVMController::OnExternalVariableTypeChangedFromObjectPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 428 · prototype

```
UE_API void URigVMController::OnExternalVariableTypeChangedFromObjectPath(const FName & InVarName,const FString & InCPPType,const FString & InCPPTypeObjectPath,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734588)

<a id="sym-737733"></a>

## URigVMController::OnExternalVariableTypeChangedFromObjectPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 429 · prototype

```
UE_API void URigVMController::OnExternalVariableTypeChangedFromObjectPath(const FGuid & InVarGuid,const FString & InCPPType,const FString & InCPPTypeObjectPath,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734589)

<a id="sym-737734"></a>

## URigVMController::ReplaceParameterNodeWithVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 434 · prototype

```
UE_API URigVMVariableNode * URigVMController::ReplaceParameterNodeWithVariable(const FName & InNodeName,const FName & InVariableName,const FString & InCPPType,UObject * InCPPTypeObject,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734590)

Комментарий исходника

```
Refreshes the variable node with the new data
```

<a id="sym-737735"></a>

## URigVMController::UnresolveTemplateNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 438 · prototype

```
UE_API bool URigVMController::UnresolveTemplateNodes(const TArray<FName> & InNodeNames,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734591)

Комментарий исходника

```
Turns a resolved templated node(s) back into its template.
```

<a id="sym-737736"></a>

## URigVMController::UnresolveTemplateNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 439 · prototype

```
UE_API bool URigVMController::UnresolveTemplateNodes(const TArray<URigVMNode * > & InNodes,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734592)

<a id="sym-737737"></a>

## URigVMController::UpgradeNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 443 · prototype

```
UE_API TArray<URigVMNode * > URigVMController::UpgradeNodes(const TArray<FName> & InNodeNames,bool bRecursive=true,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734594)

Комментарий исходника

```
Upgrades a set of nodes with each corresponding next known version
```

<a id="sym-737738"></a>

## URigVMController::AddParameterNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 450 · prototype

```
UE_API URigVMParameterNode * URigVMController::AddParameterNode(const FName & InParameterName,const FString & InCPPType,UObject * InCPPTypeObject,bool bIsInput,const FString & InDefaultValue,const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734598)

Комментарий исходника

```
Adds a Parameter Node to the edited Graph.
Parameters represent input or output arguments to the Graph / Function.
Input Parameters are constant values / literals.
This causes a NodeAdded modified event.
```

<a id="sym-737739"></a>

## URigVMController::AddParameterNodeFromObjectPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 457 · prototype

```
UE_API URigVMParameterNode * URigVMController::AddParameterNodeFromObjectPath(const FName & InParameterName,const FString & InCPPType,const FString & InCPPTypeObjectPath,bool bIsInput,const FString & InDefaultValue,const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734599)

Комментарий исходника

```
Adds a Parameter Node to the edited Graph given a struct object path name.
Parameters represent input or output arguments to the Graph / Function.
Input Parameters are constant values / literals.
This causes a NodeAdded modified event.
```

<a id="sym-737740"></a>

## URigVMController::AddCommentNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 463 · prototype

```
UE_API URigVMCommentNode * URigVMController::AddCommentNode(const FString & InCommentText,const FVector2D & InPosition=FVector2D::ZeroVector,const FVector2D & InSize=FVector2D (400.f,300.f),const FLinearColor & InColor=FLinearColor::Black,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734600)

Комментарий исходника

```
Adds a Comment Node to the edited Graph.
Comments can be used to annotate the Graph.
This causes a NodeAdded modified event.
```

<a id="sym-737741"></a>

## URigVMController::AddRerouteNodeOnLink

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 470 · prototype

```
UE_API URigVMRerouteNode * URigVMController::AddRerouteNodeOnLink(URigVMLink * InLink,const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734601)

Комментарий исходника

```
Adds a Reroute Node on an existing Link to the edited Graph.
Reroute Nodes can be used to visually improve the data flow,
they don't require any additional memory though and are purely
cosmetic. This causes a NodeAdded modified event.
```

<a id="sym-737742"></a>

## URigVMController::AddRerouteNodeOnLinkPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 477 · prototype

```
UE_API URigVMRerouteNode * URigVMController::AddRerouteNodeOnLinkPath(const FString & InLinkPinPathRepresentation,const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734602)

Комментарий исходника

```
Adds a Reroute Node on an existing Link to the edited Graph given the Link's string representation.
Reroute Nodes can be used to visually improve the data flow,
they don't require any additional memory though and are purely
cosmetic. This causes a NodeAdded modified event.
```

<a id="sym-737743"></a>

## URigVMController::AddRerouteNodeOnPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 484 · prototype

```
UE_API URigVMRerouteNode * URigVMController::AddRerouteNodeOnPin(const FString & InPinPath,bool bAsInput,const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734603)

Комментарий исходника

```
Adds a Reroute Node on an existing Pin to the editor Graph.
Reroute Nodes can be used to visually improve the data flow,
they don't require any additional memory though and are purely
cosmetic. This causes a NodeAdded modified event.
```

<a id="sym-737744"></a>

## URigVMController::AddFreeRerouteNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 488 · prototype

```
UE_API URigVMRerouteNode * URigVMController::AddFreeRerouteNode(const FString & InCPPType,const FName & InCPPTypeObjectPath,bool bIsConstant,const FName & InCustomWidgetName,const FString & InDefaultValue,const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734839)

Комментарий исходника

```
Adds a free Reroute Node
```

<a id="sym-737745"></a>

## URigVMController::AddConstantNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 491 · prototype

```
UE_API URigVMTemplateNode * URigVMController::AddConstantNode(const FString & InCPPType,const FName & InCPPTypeObjectPath,const FString & InDefaultValue,const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734840)

Комментарий исходника

```
helper function to set up a constant node
```

<a id="sym-737746"></a>

## URigVMController::AddMakeStructNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 494 · prototype

```
UE_API URigVMTemplateNode * URigVMController::AddMakeStructNode(const FString & InCPPType,const FName & InCPPTypeObjectPath,const FString & InDefaultValue,const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734841)

Комментарий исходника

```
helper function to set up a make struct node
```

<a id="sym-737747"></a>

## URigVMController::AddBreakStructNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 497 · prototype

```
UE_API URigVMTemplateNode * URigVMController::AddBreakStructNode(const FString & InCPPType,const FName & InCPPTypeObjectPath,const FString & InDefaultValue,const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734842)

Комментарий исходника

```
helper function to set up a break struct node
```

<a id="sym-737748"></a>

## URigVMController::AddConstantNodeOnPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 500 · prototype

```
UE_API URigVMTemplateNode * URigVMController::AddConstantNodeOnPin(const FString & InPinPath,const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734843)

Комментарий исходника

```
helper function to set up a constant node on a pin
```

<a id="sym-737749"></a>

## URigVMController::AddMakeStructNodeOnPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 503 · prototype

```
UE_API URigVMTemplateNode * URigVMController::AddMakeStructNodeOnPin(const FString & InPinPath,const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734844)

Комментарий исходника

```
helper function to set up a make struct node on a pin
```

<a id="sym-737750"></a>

## URigVMController::AddBreakStructNodeOnPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 506 · prototype

```
UE_API URigVMTemplateNode * URigVMController::AddBreakStructNodeOnPin(const FString & InPinPath,const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734845)

Комментарий исходника

```
helper function to set up a break struct node on a pin
```

<a id="sym-737751"></a>

## URigVMController::AddBranchNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 512 · prototype

```
UE_API URigVMNode * URigVMController::AddBranchNode(const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734846)

Комментарий исходника

```
Adds a branch node to the graph.
Branch nodes can be used to split the execution of into multiple branches,
allowing to drive behavior by logic.
```

<a id="sym-737752"></a>

## URigVMController::AddIfNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 517 · prototype

```
UE_API URigVMNode * URigVMController::AddIfNode(const FString & InCPPType,const FName & InCPPTypeObjectPath,const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734847)

Комментарий исходника

```
Adds an if node to the graph.
If nodes can be used to pick between two values based on a condition.
```

<a id="sym-737753"></a>

## URigVMController::AddIfNodeFromStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 519 · prototype

```
UE_API URigVMNode * URigVMController::AddIfNodeFromStruct(UScriptStruct * InScriptStruct,const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734848)

<a id="sym-737754"></a>

## URigVMController::AddSelectNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 524 · prototype

```
UE_API URigVMNode * URigVMController::AddSelectNode(const FString & InCPPType,const FName & InCPPTypeObjectPath,const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734849)

Комментарий исходника

```
Adds a select node to the graph.
Select nodes can be used to pick between multiple values based on an index.
```

<a id="sym-737755"></a>

## URigVMController::AddSelectNodeFromStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 526 · prototype

```
UE_API URigVMNode * URigVMController::AddSelectNodeFromStruct(UScriptStruct * InScriptStruct,const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734850)

<a id="sym-737756"></a>

## URigVMController::AddTemplateNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 530 · prototype

```
UE_API URigVMTemplateNode * URigVMController::AddTemplateNode(const FName & InNotation,const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734851)

Комментарий исходника

```
Adds a template node to the graph.
```

<a id="sym-737757"></a>

## URigVMController::GetRegisteredUnitStructs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 534 · prototype

```
UE_API TArray<UScriptStruct * > URigVMController::GetRegisteredUnitStructs()
```

[Разбор связанной реализации](symbols-0735.md#sym-734852)

Комментарий исходника

```
Returns all registered unit structs
```

<a id="sym-737758"></a>

## URigVMController::GetRegisteredTemplates

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 538 · prototype

```
UE_API TArray<FString> URigVMController::GetRegisteredTemplates()
```

[Разбор связанной реализации](symbols-0735.md#sym-734853)

Комментарий исходника

```
Returns all registered template notations
```

<a id="sym-737759"></a>

## URigVMController::GetUnitStructsForTemplate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 542 · prototype

```
UE_API TArray<UScriptStruct * > URigVMController::GetUnitStructsForTemplate(const FName & InNotation)
```

[Разбор связанной реализации](symbols-0735.md#sym-734854)

Комментарий исходника

```
Returns all supported unit structs for a given template notation
```

<a id="sym-737760"></a>

## URigVMController::GetTemplateForUnitStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 546 · prototype

```
UE_API FString URigVMController::GetTemplateForUnitStruct(UScriptStruct * InFunction,const FString & InMethodName=TEXT ("Execute"))
```

[Разбор связанной реализации](symbols-0735.md#sym-734855)

Комментарий исходника

```
Returns the template for a given function (or an empty string)
```

<a id="sym-737761"></a>

## URigVMController::ResolveWildCardPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 550 · prototype

```
UE_API bool URigVMController::ResolveWildCardPin(const FString & InPinPath,const FString & InCPPType,const FName & InCPPTypeObjectPath,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734931)

Комментарий исходника

```
Resolves a wildcard pin on any node
```

<a id="sym-737762"></a>

## URigVMController::ResolveWildCardPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 551 · prototype

```
UE_API bool URigVMController::ResolveWildCardPin(URigVMPin * InPin,const FRigVMTemplateArgumentType & InType,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734932)

<a id="sym-737763"></a>

## URigVMController::ResolveWildCardPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 552 · prototype

```
UE_API bool URigVMController::ResolveWildCardPin(const FString & InPinPath,TRigVMTypeIndex InTypeIndex,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734933)

<a id="sym-737764"></a>

## URigVMController::ResolveWildCardPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 553 · prototype

```
UE_API bool URigVMController::ResolveWildCardPin(URigVMPin * InPin,TRigVMTypeIndex InTypeIndex,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734934)

<a id="sym-737765"></a>

## URigVMController::AddInjectedNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 559 · prototype

```
UE_API URigVMInjectionInfo * URigVMController::AddInjectedNode(const FString & InPinPath,bool bAsInput,UScriptStruct * InScriptStruct,const FName & InMethodName,const FName & InInputPinName,const FName & InOutputPinName,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734605)

Комментарий исходника

```
Adds a Function / Struct Node to the edited Graph as an injected node
UnitNode represent a RIGVM_METHOD declaration on a USTRUCT.
This causes a NodeAdded modified event.
```

<a id="sym-737766"></a>

## URigVMController::AddInjectedNodeFromStructPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 565 · prototype

```
UE_API URigVMInjectionInfo * URigVMController::AddInjectedNodeFromStructPath(const FString & InPinPath,bool bAsInput,const FString & InScriptStructPath,const FName & InMethodName,const FName & InInputPinName,const FName & InOutputPinName,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734606)

Комментарий исходника

```
Adds a Function / Struct Node to the edited Graph as an injected node
UnitNode represent a RIGVM_METHOD declaration on a USTRUCT.
This causes a NodeAdded modified event.
```

<a id="sym-737767"></a>

## URigVMController::RemoveInjectedNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 570 · prototype

```
UE_API bool URigVMController::RemoveInjectedNode(const FString & InPinPath,bool bAsInput,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734607)

Комментарий исходника

```
Removes an injected node
This causes a NodeRemoved modified event.
```

<a id="sym-737768"></a>

## URigVMController::EjectNodeFromPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 574 · prototype

```
UE_API URigVMNode * URigVMController::EjectNodeFromPin(const FString & InPinPath,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734610)

Комментарий исходника

```
Ejects the last injected node on a pin
```

<a id="sym-737769"></a>

## URigVMController::AddEnumNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 579 · prototype

```
UE_API URigVMEnumNode * URigVMController::AddEnumNode(const FName & InCPPTypeObjectPath,const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734856)

Комментарий исходника

```
Adds an enum node to the graph
Enum nodes can be used to represent constant enum values within the graph
```

<a id="sym-737770"></a>

## URigVMController::AddArrayNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 584 · prototype

```
UE_API URigVMNode * URigVMController::AddArrayNode(ERigVMOpCode InOpCode,const FString & InCPPType,UObject * InCPPTypeObject,const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false,bool bIsPatching=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734857)

Комментарий исходника

```
Adds a Array Node to the edited Graph.
This causes a NodeAdded modified event.
```

<a id="sym-737771"></a>

## URigVMController::AddArrayNodeFromObjectPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 589 · prototype

```
UE_API URigVMNode * URigVMController::AddArrayNodeFromObjectPath(ERigVMOpCode InOpCode,const FString & InCPPType,const FString & InCPPTypeObjectPath,const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false,bool bIsPatching=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734858)

Комментарий исходника

```
Adds a Array Node to the edited Graph given a struct object path name.
This causes a NodeAdded modified event.
```

<a id="sym-737772"></a>

## URigVMController::AddInvokeEntryNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 594 · prototype

```
UE_API URigVMInvokeEntryNode * URigVMController::AddInvokeEntryNode(const FName & InEntryName,const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734859)

Комментарий исходника

```
Adds an entry invocation node
This causes a NodeAdded modified event.
```

<a id="sym-737773"></a>

## URigVMController::AddTrait

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 598 · prototype

```
UE_API FName URigVMController::AddTrait(const FName & InNodeName,const FName & InTraitTypeObjectPath,const FName & InTraitName=NAME_None,const FString & InDefaultValue=TEXT (""),int32 InPinIndex=-1,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734860)

Комментарий исходника

```
Adds a trait to a node
```

<a id="sym-737774"></a>

## URigVMController::AddTrait

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 599 · prototype

```
UE_API FName URigVMController::AddTrait(URigVMNode * InNode,UScriptStruct * InTraitScriptStruct,const FName & InTraitName,const FString & InDefaultValue,int32 InPinIndex=-1,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734861)

<a id="sym-737775"></a>

## URigVMController::RemoveTrait

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 603 · prototype

```
UE_API bool URigVMController::RemoveTrait(const FName & InNodeName,const FName & InTraitName,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734863)

Комментарий исходника

```
Removes a trait from a node
```

<a id="sym-737776"></a>

## URigVMController::RemoveTrait

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 604 · prototype

```
UE_API bool URigVMController::RemoveTrait(URigVMNode * InNode,const FName & InTraitName,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734864)

<a id="sym-737777"></a>

## URigVMController::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 610 · prototype

```
UE_API bool URigVMController::Undo()
```

[Разбор связанной реализации](symbols-0735.md#sym-734613)

Комментарий исходника

```
Un-does the last action on the stack.
Note: This should really only be used for unit tests,
use the GEditor's main Undo method instead.
```

<a id="sym-737778"></a>

## URigVMController::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 616 · prototype

```
UE_API bool URigVMController::Redo()
```

[Разбор связанной реализации](symbols-0735.md#sym-734614)

Комментарий исходника

```
Re-does the last action on the stack.
Note: This should really only be used for unit tests,
use the GEditor's main Undo method instead.
```

<a id="sym-737779"></a>

## URigVMController::OpenUndoBracket

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 623 · prototype

```
UE_API bool URigVMController::OpenUndoBracket(const FString & InTitle)
```

[Разбор связанной реализации](symbols-0735.md#sym-734615)

Комментарий исходника

```
Opens an undo bracket / scoped transaction for
a series of actions to be performed as one step on the
Undo stack. This is primarily useful for Python.
This causes a UndoBracketOpened modified event.
```

<a id="sym-737780"></a>

## URigVMController::CloseUndoBracket

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 629 · prototype

```
UE_API bool URigVMController::CloseUndoBracket()
```

[Разбор связанной реализации](symbols-0735.md#sym-734616)

Комментарий исходника

```
Closes an undo bracket / scoped transaction.
This is primarily useful for Python.
This causes a UndoBracketClosed modified event.
```

<a id="sym-737781"></a>

## URigVMController::CancelUndoBracket

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 635 · prototype

```
UE_API bool URigVMController::CancelUndoBracket()
```

[Разбор связанной реализации](symbols-0735.md#sym-734617)

Комментарий исходника

```
Cancels an undo bracket / scoped transaction.
This is primarily useful for Python.
This causes a UndoBracketCanceled modified event.
```

<a id="sym-737782"></a>

## URigVMController::ExportNodesToText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 639 · prototype

```
UE_API FString URigVMController::ExportNodesToText(const TArray<FName> & InNodeNames,bool bIncludeExteriorLinks=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734618)

Комментарий исходника

```
Exports the given nodes as text
```

<a id="sym-737783"></a>

## URigVMController::ExportNodeToText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 643 · prototype

```
UE_API FString URigVMController::ExportNodeToText(const URigVMNode * InNode,bool bIncludeExteriorLinks=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734619)

Комментарий исходника

```
Exports the given node as text
```

<a id="sym-737784"></a>

## URigVMController::ExportSelectedNodesToText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 647 · prototype

```
UE_API FString URigVMController::ExportSelectedNodesToText(bool bIncludeExteriorLinks=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734620)

Комментарий исходника

```
Exports the selected nodes as text
```

<a id="sym-737785"></a>

## URigVMController::CanImportNodesFromText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 651 · prototype

```
UE_API bool URigVMController::CanImportNodesFromText(const FString & InText)
```

[Разбор связанной реализации](symbols-0735.md#sym-734627)

Комментарий исходника

```
Exports the given nodes as text
```

<a id="sym-737786"></a>

## URigVMController::ImportNodesFromText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 655 · prototype

```
UE_API TArray<FName> URigVMController::ImportNodesFromText(const FString & InText,bool bSetupUndoRedo=true,bool bPrintPythonCommands=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734628)

Комментарий исходника

```
Exports the given nodes as text
```

<a id="sym-737787"></a>

## URigVMController::ExportFunctionToArchive

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 658 · prototype

```
UE_API bool URigVMController::ExportFunctionToArchive(const FName & InFunctionName,FRigVMObjectArchive & OutArchive)
```

[Разбор связанной реализации](symbols-0735.md#sym-734630)

Комментарий исходника

```
Exports the given function to a binary archive
```

<a id="sym-737788"></a>

## URigVMController::ImportFunctionFromArchive

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 661 · prototype

```
UE_API URigVMLibraryNode * URigVMController::ImportFunctionFromArchive(const FRigVMObjectArchive & InArchive,const FName & InFunctionName=FName (NAME_None))
```

[Разбор связанной реализации](symbols-0735.md#sym-734631)

Комментарий исходника

```
Imports a function from a binary archive
```

<a id="sym-737789"></a>

## URigVMController::LocalizeFunctionFromPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 665 · prototype

```
UE_API URigVMLibraryNode * URigVMController::LocalizeFunctionFromPath(const FString & InHostPath,const FName & InFunctionName,bool bLocalizeDependentPrivateFunctions=true,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734633)

Комментарий исходника

```
Copies a function declaration into this graph's local function library
```

<a id="sym-737790"></a>

## URigVMController::LocalizeFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 668 · prototype

```
UE_API URigVMLibraryNode * URigVMController::LocalizeFunction(const FRigVMGraphFunctionIdentifier & InFunctionDefinition,bool bLocalizeDependentPrivateFunctions=true,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734634)

<a id="sym-737791"></a>

## URigVMController::LocalizeFunctions

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 676 · prototype

```
UE_API TMap<FRigVMGraphFunctionIdentifier,URigVMLibraryNode * > URigVMController::LocalizeFunctions(TArray<FRigVMGraphFunctionIdentifier> InFunctionDefinitions,bool bLocalizeDependentPrivateFunctions=true,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734635)

Комментарий исходника

```
Copies a series of function declaratioms into this graph's local function library
```

<a id="sym-737792"></a>

## URigVMController::CollapseNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 685 · prototype

```
UE_API URigVMCollapseNode * URigVMController::CollapseNodes(const TArray<FName> & InNodeNames,const FString & InCollapseNodeName=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false,bool bIsAggregate=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734637)

Комментарий исходника

```
Turns a series of nodes into a Collapse node
```

<a id="sym-737793"></a>

## URigVMController::ExpandLibraryNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 689 · prototype

```
UE_API TArray<URigVMNode * > URigVMController::ExpandLibraryNode(const FName & InNodeName,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734638)

Комментарий исходника

```
Turns a library node into its contained nodes
```

<a id="sym-737794"></a>

## URigVMController::PromoteCollapseNodeToFunctionReferenceNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 693 · prototype

```
UE_API FName URigVMController::PromoteCollapseNodeToFunctionReferenceNode(const FName & InNodeName,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false,const FString & InExistingFunctionDefinitionPath=TEXT (""))
```

[Разбор связанной реализации](symbols-0735.md#sym-734657)

Комментарий исходника

```
Turns a collapse node into a function node
```

<a id="sym-737795"></a>

## URigVMController::PromoteFunctionReferenceNodeToCollapseNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 697 · prototype

```
UE_API FName URigVMController::PromoteFunctionReferenceNodeToCollapseNode(const FName & InNodeName,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false,bool bRemoveFunctionDefinition=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734658)

Комментарий исходника

```
Turns a collapse node into a function node
```

<a id="sym-737796"></a>

## URigVMController::RemoveNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 704 · prototype

```
UE_API bool URigVMController::RemoveNode(URigVMNode * InNode,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734669)

Комментарий исходника

```
Removes a node from the graph
This causes a NodeRemoved modified event.
```

<a id="sym-737797"></a>

## URigVMController::RemoveNodeByName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 709 · prototype

```
UE_API bool URigVMController::RemoveNodeByName(const FName & InNodeName,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734670)

Комментарий исходника

```
Removes a node from the graph given the node's name.
This causes a NodeRemoved modified event.
```

<a id="sym-737798"></a>

## URigVMController::RemoveNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 714 · prototype

```
UE_API bool URigVMController::RemoveNodes(TArray<URigVMNode * > InNodes,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734665)

Комментарий исходника

```
Removes a list of nodes from the graph
This causes a NodeRemoved modified event.
```

<a id="sym-737799"></a>

## URigVMController::RemoveNodesByName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 719 · prototype

```
UE_API bool URigVMController::RemoveNodesByName(const TArray<FName> & InNodeNames,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734667)

Комментарий исходника

```
Removes a list of nodes from the graph given the names
This causes a NodeRemoved modified event.
```

<a id="sym-737800"></a>

## URigVMController::RenameNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 724 · prototype

```
UE_API bool URigVMController::RenameNode(URigVMNode * InNode,const FName & InNewName,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734671)

Комментарий исходника

```
Renames a node in the graph
This causes a NodeRenamed modified event.
```

<a id="sym-737801"></a>

## URigVMController::SelectNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 729 · prototype

```
UE_API bool URigVMController::SelectNode(URigVMNode * InNode,bool bSelect=true,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734673)

Комментарий исходника

```
Selects a single node in the graph.
This causes a NodeSelected / NodeDeselected modified event.
```

<a id="sym-737802"></a>

## URigVMController::SelectNodeByName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 734 · prototype

```
UE_API bool URigVMController::SelectNodeByName(const FName & InNodeName,bool bSelect=true,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734674)

Комментарий исходника

```
Selects a single node in the graph by name.
This causes a NodeSelected / NodeDeselected modified event.
```

<a id="sym-737803"></a>

## URigVMController::ClearNodeSelection

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 739 · prototype

```
UE_API bool URigVMController::ClearNodeSelection(bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734675)

Комментарий исходника

```
Deselects all currently selected nodes in the graph.
This might cause several NodeDeselected modified event.
```

<a id="sym-737804"></a>

## URigVMController::SetNodeSelection

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 744 · prototype

```
UE_API bool URigVMController::SetNodeSelection(const TArray<FName> & InNodeNames,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734676)

Комментарий исходника

```
Selects the nodes given the selection
This might cause several NodeDeselected modified event.
```

<a id="sym-737805"></a>

## URigVMController::SelectLinkedNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 748 · prototype

```
UE_API bool URigVMController::SelectLinkedNodes(const TArray<FName> & InNodeNames,bool bSelectSourceNodes,bool bClearSelection,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734677)

Комментарий исходника

```
Selects the linked nodes given the input node names
```

<a id="sym-737806"></a>

## URigVMController::SelectNodeIslands

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 752 · prototype

```
UE_API bool URigVMController::SelectNodeIslands(const TArray<FName> & InNodeNames,bool bClearSelection,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734678)

Комментарий исходника

```
Selects the node islands given the input node names
```

<a id="sym-737807"></a>

## URigVMController::SetNodePosition

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 757 · prototype

```
UE_API bool URigVMController::SetNodePosition(URigVMNode * InNode,const FVector2D & InPosition,bool bSetupUndoRedo=true,bool bMergeUndoAction=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734679)

Комментарий исходника

```
Sets the position of a node in the graph.
This causes a NodePositionChanged modified event.
```

<a id="sym-737808"></a>

## URigVMController::SetNodePositionByName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 762 · prototype

```
UE_API bool URigVMController::SetNodePositionByName(const FName & InNodeName,const FVector2D & InPosition,bool bSetupUndoRedo=true,bool bMergeUndoAction=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734680)

Комментарий исходника

```
Sets the position of a node in the graph by name.
This causes a NodePositionChanged modified event.
```

<a id="sym-737809"></a>

## URigVMController::SetNodeSize

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 767 · prototype

```
UE_API bool URigVMController::SetNodeSize(URigVMNode * InNode,const FVector2D & InSize,bool bSetupUndoRedo=true,bool bMergeUndoAction=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734681)

Комментарий исходника

```
Sets the size of a node in the graph.
This causes a NodeSizeChanged modified event.
```

<a id="sym-737810"></a>

## URigVMController::SetNodeSizeByName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 772 · prototype

```
UE_API bool URigVMController::SetNodeSizeByName(const FName & InNodeName,const FVector2D & InSize,bool bSetupUndoRedo=true,bool bMergeUndoAction=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734682)

Комментарий исходника

```
Sets the size of a node in the graph by name.
This causes a NodeSizeChanged modified event.
```

<a id="sym-737811"></a>

## URigVMController::SetNodeTitle

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 777 · prototype

```
UE_API bool URigVMController::SetNodeTitle(URigVMNode * InNode,const FString InNodeTitle,bool bSetupUndoRedo=true,bool bMergeUndoAction=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734683)

Комментарий исходника

```
Sets the raw node title of a node in the graph.
Some nodes generate customs node titles that override this setting.
```

<a id="sym-737812"></a>

## URigVMController::SetNodeTitleByName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 782 · prototype

```
UE_API bool URigVMController::SetNodeTitleByName(const FName & InNodeName,const FString InNodeTitle,bool bSetupUndoRedo=true,bool bMergeUndoAction=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734684)

Комментарий исходника

```
Sets the raw node title of a node in the graph.
Some nodes generate customs node titles that override this setting.
```

<a id="sym-737813"></a>

## URigVMController::SetNodeColor

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 787 · prototype

```
UE_API bool URigVMController::SetNodeColor(URigVMNode * InNode,const FLinearColor & InColor,bool bSetupUndoRedo=true,bool bMergeUndoAction=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734685)

Комментарий исходника

```
Sets the color of a node in the graph.
This causes a NodeColorChanged modified event.
```

<a id="sym-737814"></a>

## URigVMController::SetNodeColorByName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 792 · prototype

```
UE_API bool URigVMController::SetNodeColorByName(const FName & InNodeName,const FLinearColor & InColor,bool bSetupUndoRedo=true,bool bMergeUndoAction=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734687)

Комментарий исходника

```
Sets the color of a node in the graph by name.
This causes a NodeColorChanged modified event.
```

<a id="sym-737815"></a>

## URigVMController::SetNodeCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 797 · prototype

```
UE_API bool URigVMController::SetNodeCategory(URigVMCollapseNode * InNode,const FString & InCategory,bool bSetupUndoRedo=true,bool bMergeUndoAction=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734688)

Комментарий исходника

```
Sets the category of a node in the graph.
This causes a NodeCategoryChanged modified event.
```

<a id="sym-737816"></a>

## URigVMController::SetNodeCategoryByName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 802 · prototype

```
UE_API bool URigVMController::SetNodeCategoryByName(const FName & InNodeName,const FString & InCategory,bool bSetupUndoRedo=true,bool bMergeUndoAction=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734689)

Комментарий исходника

```
Sets the category of a node in the graph.
This causes a NodeCategoryChanged modified event.
```

<a id="sym-737817"></a>

## URigVMController::SetNodeKeywords

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 807 · prototype

```
UE_API bool URigVMController::SetNodeKeywords(URigVMCollapseNode * InNode,const FString & InKeywords,bool bSetupUndoRedo=true,bool bMergeUndoAction=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734690)

Комментарий исходника

```
Sets the keywords of a node in the graph.
This causes a NodeKeywordsChanged modified event.
```

<a id="sym-737818"></a>

## URigVMController::SetNodeKeywordsByName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 812 · prototype

```
UE_API bool URigVMController::SetNodeKeywordsByName(const FName & InNodeName,const FString & InKeywords,bool bSetupUndoRedo=true,bool bMergeUndoAction=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734691)

Комментарий исходника

```
Sets the keywords of a node in the graph.
This causes a NodeKeywordsChanged modified event.
```

<a id="sym-737819"></a>

## URigVMController::SetNodeDescription

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 817 · prototype

```
UE_API bool URigVMController::SetNodeDescription(URigVMCollapseNode * InNode,const FString & InDescription,bool bSetupUndoRedo=true,bool bMergeUndoAction=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734692)

Комментарий исходника

```
Sets the function description of a node in the graph.
This causes a NodeDescriptionChanged modified event.
```

<a id="sym-737820"></a>

## URigVMController::SetNodeDescriptionByName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 822 · prototype

```
UE_API bool URigVMController::SetNodeDescriptionByName(const FName & InNodeName,const FString & InDescription,bool bSetupUndoRedo=true,bool bMergeUndoAction=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734693)

Комментарий исходника

```
Sets the keywords of a node in the graph.
This causes a NodeDescriptionChanged modified event.
```

<a id="sym-737821"></a>

## URigVMController::SetCommentText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 827 · prototype

```
UE_API bool URigVMController::SetCommentText(URigVMNode * InNode,const FString & InCommentText,const int32 & InCommentFontSize,const bool & bInCommentBubbleVisible,const bool & bInCommentColorBubble,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734694)

Комментарий исходника

```
Sets the comment text and properties of a comment node in the graph.
This causes a CommentTextChanged modified event.
```

<a id="sym-737822"></a>

## URigVMController::SetCommentTextByName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 832 · prototype

```
UE_API bool URigVMController::SetCommentTextByName(const FName & InNodeName,const FString & InCommentText,const int32 & InCommentFontSize,const bool & bInCommentBubbleVisible,const bool & bInCommentColorBubble,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734695)

Комментарий исходника

```
Sets the comment text and properties of a comment node in the graph by name.
This causes a CommentTextChanged modified event.
```

<a id="sym-737823"></a>

## URigVMController::RenameVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 837 · prototype

```
UE_API bool URigVMController::RenameVariable(const FName & InOldName,const FName & InNewName,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734696)

Комментарий исходника

```
Renames a variable in the graph.
This causes a VariableRenamed modified event.
```

<a id="sym-737824"></a>

## URigVMController::RenameVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 838 · prototype

```
UE_API bool URigVMController::RenameVariable(const FGuid & InGuid,const FName & InNewName,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734697)

<a id="sym-737825"></a>

## URigVMController::RenameParameter

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 843 · prototype

```
UE_API bool URigVMController::RenameParameter(const FName & InOldName,const FName & InNewName,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734698)

Комментарий исходника

```
Renames a parameter in the graph.
This causes a ParameterRenamed modified event.
```

<a id="sym-737826"></a>

## URigVMController::UpgradeNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 846 · prototype

```
UE_API TArray<URigVMNode * > URigVMController::UpgradeNodes(const TArray<URigVMNode * > & InNodes,bool bRecursive=true,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734595)

Комментарий исходника

```
Upgrades a set of nodes with each corresponding next known version
```

<a id="sym-737827"></a>

## URigVMController::UpgradeNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 849 · prototype

```
UE_API URigVMNode * URigVMController::UpgradeNode(URigVMNode * InNode,bool bSetupUndoRedo=true,FRigVMController_PinPathRemapDelegate * OutRemapPinDelegate=nullptr)
```

[Разбор связанной реализации](symbols-0735.md#sym-734596)

Комментарий исходника

```
Upgrades a single node with its next known version
```

<a id="sym-737828"></a>

## URigVMController::SetPinExpansion

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 854 · prototype

```
UE_API bool URigVMController::SetPinExpansion(const FString & InPinPath,bool bIsExpanded,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734699)

Комментарий исходника

```
Sets the pin to be expanded or not
This causes a PinExpansionChanged modified event.
```

<a id="sym-737829"></a>

## URigVMController::SetPinIsWatched

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 859 · prototype

```
UE_API bool URigVMController::SetPinIsWatched(const FString & InPinPath,bool bIsWatched,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734701)

Комментарий исходника

```
Sets the pin to be watched (or not)
This causes a PinWatchedChanged modified event.
```

<a id="sym-737830"></a>

## URigVMController::SetPinDisplayName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 863 · prototype

```
UE_API bool URigVMController::SetPinDisplayName(const FString & InPinPath,const FString & InDisplayName,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734703)

Комментарий исходника

```
Sets the pin display name. The display name is UI relevant only.
```

<a id="sym-737831"></a>

## URigVMController::AddEmptyPinCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 868 · prototype

```
UE_API bool URigVMController::AddEmptyPinCategory(const FName & InNodeName,const FString & InCategory,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734705)

Комментарий исходника

```
Adds a new pin category. The category is UI relevant only and used
to order pins in the user interface of the node as well as on the details panel.
```

<a id="sym-737832"></a>

## URigVMController::SetPinCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 873 · prototype

```
UE_API bool URigVMController::SetPinCategory(const FString & InPinPath,const FString & InCategory,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734708)

Комментарий исходника

```
Sets the pin category. The category is UI relevant only and used
to order pins in the user interface of the node as well as on the details panel.
```

<a id="sym-737833"></a>

## URigVMController::ClearPinCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 878 · prototype

```
UE_API bool URigVMController::ClearPinCategory(const FString & InPinPath,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734709)

Комментарий исходника

```
Clears the pin category. The category is UI relevant only and used
to order pins in the user interface of the node as well as on the details panel.
```

<a id="sym-737834"></a>

## URigVMController::RemovePinCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 883 · prototype

```
UE_API bool URigVMController::RemovePinCategory(const FName & InNodeName,const FString & InPinCategory,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734712)

Комментарий исходника

```
Removes a pin category. The category is UI relevant only and used
to order pins in the user interface of the node as well as on the details panel.
```

<a id="sym-737835"></a>

## URigVMController::RenamePinCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 888 · prototype

```
UE_API bool URigVMController::RenamePinCategory(const FName & InNodeName,const FString & InOldPinCategory,const FString & InNewPinCategory,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734715)

Комментарий исходника

```
Renames a pin category. The category is UI relevant only and used
to order pins in the user interface of the node as well as on the details panel.
```

<a id="sym-737836"></a>

## URigVMController::SetPinCategoryIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 893 · prototype

```
UE_API bool URigVMController::SetPinCategoryIndex(const FName & InNodeName,const FString & InPinCategory,int32 InNewIndex,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734717)

Комментарий исходника

```
Changes a pin category's index. The category is UI relevant only and used
to order pins in the user interface of the node as well as on the details panel.
```

<a id="sym-737837"></a>

## URigVMController::SetPinCategoryExpansion

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 898 · prototype

```
UE_API bool URigVMController::SetPinCategoryExpansion(const FName & InNodeName,const FString & InPinCategory,bool bIsExpanded,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734719)

Комментарий исходника

```
Changes a pin category's expansion state. The category is UI relevant only and used
to order pins in the user interface of the node as well as on the details panel.
```

<a id="sym-737838"></a>

## URigVMController::SetPinIndexInCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 903 · prototype

```
UE_API bool URigVMController::SetPinIndexInCategory(const FString & InPinPath,int32 InIndexInCategory,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734721)

Комментарий исходника

```
Changes a pin category's expansion state. The category is UI relevant only and used
to order pins in the user interface of the node as well as on the details panel.
```

<a id="sym-737839"></a>

## URigVMController::SetNodeLayout

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 907 · prototype

```
UE_API bool URigVMController::SetNodeLayout(const FName & InNodeName,FRigVMNodeLayout InLayout,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734723)

Комментарий исходника

```
Applies a complete node layout to a node
```

<a id="sym-737840"></a>

## URigVMController::ClearNodeLayout

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 911 · prototype

```
UE_API bool URigVMController::ClearNodeLayout(const FName & InNodeName,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734725)

Комментарий исходника

```
Removes any layout information from a node
```

<a id="sym-737841"></a>

## URigVMController::GetPinDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 915 · prototype

```
UE_API FString URigVMController::GetPinDefaultValue(const FString & InPinPath)
```

[Разбор связанной реализации](symbols-0735.md#sym-734729)

Комментарий исходника

```
Returns the default value of a pin given its pinpath.
```

<a id="sym-737842"></a>

## URigVMController::SetPinDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 920 · prototype

```
UE_API bool URigVMController::SetPinDefaultValue(const FString & InPinPath,const FString & InDefaultValue,bool bResizeArrays=true,bool bSetupUndoRedo=true,bool bMergeUndoAction=false,bool bPrintPythonCommand=false,bool bSetValueOnLinkedPins=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734730)

Комментарий исходника

```
Sets the default value of a pin given its pinpath.
This causes a PinDefaultValueChanged modified event.
```

<a id="sym-737843"></a>

## URigVMController::SetPinDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 921 · prototype

```
UE_API bool URigVMController::SetPinDefaultValue(URigVMPin * InPin,const FString & InDefaultValue,bool bResizeArrays,bool bSetupUndoRedo,bool bMergeUndoAction,bool bSetValueOnLinkedPins=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734731)

<a id="sym-737844"></a>

## URigVMController::ResetPinDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 926 · prototype

```
UE_API bool URigVMController::ResetPinDefaultValue(const FString & InPinPath,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734732)

Комментарий исходника

```
Resets the default value of a pin given its pinpath.
This causes a PinDefaultValueChanged modified event.
```

<a id="sym-737845"></a>

## URigVMController::ResetDefaultValueForPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 930 · prototype

```
UE_API bool URigVMController::ResetDefaultValueForPins(const TArray<FString> & InPinPaths,bool bSetupUndo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734733)

Комментарий исходника

```
Resets the default value of a list of pin given the pinpaths.
```

<a id="sym-737846"></a>

## URigVMController::ResetDefaultValueForAllPinsOnNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 934 · prototype

```
UE_API bool URigVMController::ResetDefaultValueForAllPinsOnNode(const FName & InNodeName,bool bSetupUndo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734734)

Комментарий исходника

```
Resets the default value of all pins of a given node
```

<a id="sym-737847"></a>

## URigVMController::ResetDefaultValueForAllPinsOnNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 938 · prototype

```
UE_API bool URigVMController::ResetDefaultValueForAllPinsOnNodes(const TArray<FName> & InNodeNames,bool bSetupUndo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734735)

Комментарий исходника

```
Resets the default value of all pins of a list of nodes
```

<a id="sym-737848"></a>

## URigVMController::AddOverrideToPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 942 · prototype

```
UE_API bool URigVMController::AddOverrideToPin(const FString & InPinPath,bool bSetupUndo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734736)

Комментарий исходника

```
Adds an override to the given pin path
```

<a id="sym-737849"></a>

## URigVMController::AddOverrideToPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 946 · prototype

```
UE_API bool URigVMController::AddOverrideToPins(const TArray<FString> & InPinPaths,bool bSetupUndo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734737)

Комментарий исходника

```
Adds an override to a given list of pin paths
```

<a id="sym-737850"></a>

## URigVMController::AddOverrideToAllPinsOnNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 950 · prototype

```
UE_API bool URigVMController::AddOverrideToAllPinsOnNode(const FName & InNodeName,bool bSetupUndo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734738)

Комментарий исходника

```
Adds an override to all pins on a node
```

<a id="sym-737851"></a>

## URigVMController::AddOverrideToAllPinsOnNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 954 · prototype

```
UE_API bool URigVMController::AddOverrideToAllPinsOnNodes(const TArray<FName> & InNodeNames,bool bSetupUndo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734739)

Комментарий исходника

```
Adds an override to all pins on a list of nodes
```

<a id="sym-737852"></a>

## URigVMController::ClearOverrideOnPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 958 · prototype

```
UE_API bool URigVMController::ClearOverrideOnPin(const FString & InPinPath,bool bSetupUndo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734740)

Комментарий исходника

```
Clears an override on a given pin path
```

<a id="sym-737853"></a>

## URigVMController::ClearOverrideOnPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 962 · prototype

```
UE_API bool URigVMController::ClearOverrideOnPins(const TArray<FString> & InPinPaths,bool bSetupUndo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734741)

Комментарий исходника

```
Clears the overrides on a given list of pin paths
```

<a id="sym-737854"></a>

## URigVMController::ClearOverrideOnAllPinsOnNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 966 · prototype

```
UE_API bool URigVMController::ClearOverrideOnAllPinsOnNode(const FName & InNodeName,bool bSetupUndo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734742)

Комментарий исходника

```
Clears the overrides for all pins on a node
```

<a id="sym-737855"></a>

## URigVMController::ClearOverrideOnAllPinsOnNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 970 · prototype

```
UE_API bool URigVMController::ClearOverrideOnAllPinsOnNodes(const TArray<FName> & InNodeNames,bool bSetupUndo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734743)

Комментарий исходника

```
Clears the overrides for all pins of a list of nodes
```

<a id="sym-737856"></a>

## URigVMController::AddAggregatePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 973 · prototype

```
UE_API FString URigVMController::AddAggregatePin(const FString & InNodeName,const FString & InPinName,const FString & InDefaultValue=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734747)

<a id="sym-737857"></a>

## URigVMController::RemoveAggregatePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 976 · prototype

```
UE_API bool URigVMController::RemoveAggregatePin(const FString & InPinPath,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734749)

<a id="sym-737858"></a>

## URigVMController::AddAggregatePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 979 · prototype

```
UE_API FString URigVMController::AddAggregatePin(URigVMNode * InNode,const FString & InPinName,const FString & InDefaultValue=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734748)

<a id="sym-737859"></a>

## URigVMController::RemoveAggregatePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 980 · prototype

```
UE_API bool URigVMController::RemoveAggregatePin(URigVMPin * InPin,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734750)

<a id="sym-737860"></a>

## URigVMController::AddArrayPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 986 · prototype

```
UE_API FString URigVMController::AddArrayPin(const FString & InArrayPinPath,const FString & InDefaultValue=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734752)

Комментарий исходника

```
Adds an array element pin to the end of an array pin.
This causes a PinArraySizeChanged modified event.
```

<a id="sym-737861"></a>

## URigVMController::DuplicateArrayPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 991 · prototype

```
UE_API FString URigVMController::DuplicateArrayPin(const FString & InArrayElementPinPath,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734753)

Комментарий исходника

```
Duplicates an array element pin.
This causes a PinArraySizeChanged modified event.
```

<a id="sym-737862"></a>

## URigVMController::InsertArrayPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 996 · prototype

```
UE_API FString URigVMController::InsertArrayPin(const FString & InArrayPinPath,int32 InIndex=-1,const FString & InDefaultValue=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734754)

Комментарий исходника

```
Inserts an array element pin into an array pin.
This causes a PinArraySizeChanged modified event.
```

<a id="sym-737863"></a>

## URigVMController::RemoveArrayPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1001 · prototype

```
UE_API bool URigVMController::RemoveArrayPin(const FString & InArrayElementPinPath,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734756)

Комментарий исходника

```
Removes an array element pin from an array pin.
This causes a PinArraySizeChanged modified event.
```

<a id="sym-737864"></a>

## URigVMController::ClearArrayPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1006 · prototype

```
UE_API bool URigVMController::ClearArrayPin(const FString & InArrayPinPath,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734758)

Комментарий исходника

```
Removes all (but one) array element pin from an array pin.
This causes a PinArraySizeChanged modified event.
```

<a id="sym-737865"></a>

## URigVMController::SetArrayPinSize

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1011 · prototype

```
UE_API bool URigVMController::SetArrayPinSize(const FString & InArrayPinPath,int32 InSize,const FString & InDefaultValue=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734759)

Комментарий исходника

```
Sets the size of the array pin
This causes a PinArraySizeChanged modified event.
```

<a id="sym-737866"></a>

## URigVMController::BindPinToVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1016 · prototype

```
UE_API bool URigVMController::BindPinToVariable(const FString & InPinPath,const FString & InNewBoundVariablePath,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734760)

Комментарий исходника

```
Binds a pin to a variable (or removes the binding given NAME_None)
This causes a PinBoundVariableChanged modified event.
```

<a id="sym-737867"></a>

## URigVMController::UnbindPinFromVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1021 · prototype

```
UE_API bool URigVMController::UnbindPinFromVariable(const FString & InPinPath,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734762)

Комментарий исходника

```
Removes the binging of a pin to a variable
This causes a PinBoundVariableChanged modified event.
```

<a id="sym-737868"></a>

## URigVMController::MakeBindingsFromVariableNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1025 · prototype

```
UE_API bool URigVMController::MakeBindingsFromVariableNode(const FName & InNodeName,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734764)

Комментарий исходника

```
Turns a variable node into one or more bindings
```

<a id="sym-737869"></a>

## URigVMController::MakeVariableNodeFromBinding

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1029 · prototype

```
UE_API bool URigVMController::MakeVariableNodeFromBinding(const FString & InPinPath,const FVector2D & InNodePosition=FVector2D::ZeroVector,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734766)

Комментарий исходника

```
Turns a binding to a variable node
```

<a id="sym-737870"></a>

## URigVMController::PromotePinToVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1033 · prototype

```
UE_API bool URigVMController::PromotePinToVariable(const FString & InPinPath,bool bCreateVariableNode,const FVector2D & InNodePosition=FVector2D::ZeroVector,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734767)

Комментарий исходника

```
Promotes a pin to a variable
```

<a id="sym-737871"></a>

## URigVMController::PromotePinToLocalVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1037 · prototype

```
UE_API bool URigVMController::PromotePinToLocalVariable(const FString & InPinPath,bool bCreateVariableNode,const FVector2D & InNodePosition=FVector2D::ZeroVector,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734768)

Комментарий исходника

```
Promotes a pin to a local variable
```

<a id="sym-737872"></a>

## URigVMController::AddLink

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1042 · prototype

```
UE_API bool URigVMController::AddLink(const FString & InOutputPinPath,const FString & InInputPinPath,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false,ERigVMPinDirection InUserDirection=ERigVMPinDirection::Output,bool bCreateCastNode=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734770)

Комментарий исходника

```
Adds a link to the graph.
This causes a LinkAdded modified event.
```

<a id="sym-737873"></a>

## URigVMController::BreakLink

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1047 · prototype

```
UE_API bool URigVMController::BreakLink(const FString & InOutputPinPath,const FString & InInputPinPath,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734775)

Комментарий исходника

```
Removes a link from the graph.
This causes a LinkRemoved modified event.
```

<a id="sym-737874"></a>

## URigVMController::BreakAllLinks

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1052 · prototype

```
UE_API bool URigVMController::BreakAllLinks(const FString & InPinPath,bool bAsInput=true,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734777)

Комментарий исходника

```
Removes all links on a given pin from the graph.
This might cause multiple LinkRemoved modified event.
```

<a id="sym-737875"></a>

## URigVMController::AddExposedPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1056 · prototype

```
UE_API FName URigVMController::AddExposedPin(const FName & InPinName,ERigVMPinDirection InDirection,const FString & InCPPType,const FName & InCPPTypeObjectPath,const FString & InDefaultValue,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false,bool bIsInputVariable=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734780)

Комментарий исходника

```
Adds an exposed pin to the graph controlled by this
```

<a id="sym-737876"></a>

## URigVMController::RemoveExposedPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1060 · prototype

```
UE_API bool URigVMController::RemoveExposedPin(const FName & InPinName,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734783)

Комментарий исходника

```
Removes an exposed pin from the graph controlled by this
```

<a id="sym-737877"></a>

## URigVMController::RenameExposedPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1064 · prototype

```
UE_API bool URigVMController::RenameExposedPin(const FName & InOldPinName,const FName & InNewPinName,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734785)

Комментарий исходника

```
Renames an exposed pin in the graph controlled by this
```

<a id="sym-737878"></a>

## URigVMController::ChangeExposedPinType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1068 · prototype

```
UE_API bool URigVMController::ChangeExposedPinType(const FName & InPinName,const FString & InCPPType,const FName & InCPPTypeObjectPath,bool & bSetupUndoRedo,bool bSetupOrphanPins=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734790)

Комментарий исходника

```
Changes the type of an exposed pin in the graph controlled by this
```

<a id="sym-737879"></a>

## URigVMController::SetExposedPinIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1072 · prototype

```
UE_API bool URigVMController::SetExposedPinIndex(const FName & InPinName,int32 InNewIndex,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734792)

Комментарий исходника

```
Sets the index for an exposed pin. This can be used to move the pin up and down on the node.
```

<a id="sym-737880"></a>

## URigVMController::MarkExposedPinAsInputVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1076 · prototype

```
UE_API bool URigVMController::MarkExposedPinAsInputVariable(const FName & InPinName,bool bDefinedAsExternalVariable,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734793)

Комментарий исходника

```
Marks an exposed pin as defined as an input variable
```

<a id="sym-737881"></a>

## URigVMController::FindGraphFunctionHeaderByName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1079 · prototype

```
UE_API FRigVMGraphFunctionHeader URigVMController::FindGraphFunctionHeaderByName(FString InHostPath,FName InFunctionName) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734794)

<a id="sym-737882"></a>

## URigVMController::FindGraphFunctionHeader

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1082 · prototype

```
UE_API FRigVMGraphFunctionHeader URigVMController::FindGraphFunctionHeader(FRigVMGraphFunctionIdentifier InFunctionIdentifier) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734795)

<a id="sym-737883"></a>

## URigVMController::FindGraphFunctionIdentifier

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1085 · prototype

```
UE_API FRigVMGraphFunctionIdentifier URigVMController::FindGraphFunctionIdentifier(FString InHostPath,FName InFunctionName) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734796)

<a id="sym-737884"></a>

## URigVMController::AddFunctionReferenceNodeFromDescription

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1089 · prototype

```
UE_API URigVMFunctionReferenceNode * URigVMController::AddFunctionReferenceNodeFromDescription(const FRigVMGraphFunctionHeader & InFunctionDefinition,const FVector2D & InNodePosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734801)

Комментарий исходника

```
Adds a function reference / invocation to the graph
```

<a id="sym-737885"></a>

## URigVMController::AddExternalFunctionReferenceNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1092 · prototype

```
UE_API URigVMFunctionReferenceNode * URigVMController::AddExternalFunctionReferenceNode(const FString & InHostPath,const FName & InFunctionName,const FVector2D & InNodePosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734802)

<a id="sym-737886"></a>

## URigVMController::AddFunctionReferenceNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1095 · prototype

```
UE_API URigVMFunctionReferenceNode * URigVMController::AddFunctionReferenceNode(URigVMLibraryNode * InFunctionDefinition,const FVector2D & InNodePosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734797)

<a id="sym-737887"></a>

## URigVMController::SwapFunctionReferenceByName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1098 · prototype

```
UE_API bool URigVMController::SwapFunctionReferenceByName(const FName & InFunctionReferenceNodeName,const FRigVMGraphFunctionIdentifier & InNewFunctionIdentifier,bool bSetupOrphanPins,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734798)

<a id="sym-737888"></a>

## URigVMController::SwapFunctionReference

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1101 · prototype

```
UE_API bool URigVMController::SwapFunctionReference(URigVMFunctionReferenceNode * InFunctionReferenceNode,const FRigVMGraphFunctionIdentifier & InNewFunctionIdentifier,bool bSetupOrphanPins,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734799)

<a id="sym-737889"></a>

## URigVMController::SwapAllFunctionReferences

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1104 · prototype

```
UE_API bool URigVMController::SwapAllFunctionReferences(const FRigVMGraphFunctionIdentifier & InOldFunctionIdentifier,const FRigVMGraphFunctionIdentifier & InNewFunctionIdentifier,bool bSetupOrphanPins,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734800)

<a id="sym-737890"></a>

## URigVMController::SetRemappedVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1109 · prototype

```
UE_API bool URigVMController::SetRemappedVariable(URigVMFunctionReferenceNode * InFunctionRefNode,const FName & InInnerVariableName,const FName & InOuterVariableName,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734803)

Комментарий исходника

```
Sets the remapped variable on a function reference node
```

<a id="sym-737891"></a>

## URigVMController::AddFunctionToLibrary

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1113 · prototype

```
UE_API URigVMLibraryNode * URigVMController::AddFunctionToLibrary(const FName & InFunctionName,bool bMutable,const FVector2D & InNodePosition=FVector2D::ZeroVector,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734804)

Комментарий исходника

```
Adds a function definition to a function library graph
```

<a id="sym-737892"></a>

## URigVMController::RemoveFunctionFromLibrary

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1117 · prototype

```
UE_API bool URigVMController::RemoveFunctionFromLibrary(const FName & InFunctionName,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734805)

Комментарий исходника

```
Removes a function from a function library graph
```

<a id="sym-737893"></a>

## URigVMController::RenameFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1121 · prototype

```
UE_API bool URigVMController::RenameFunction(const FName & InOldFunctionName,const FName & InNewFunctionName,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734806)

Комментарий исходника

```
Renames a function in the function library
```

<a id="sym-737894"></a>

## URigVMController::MarkFunctionAsPublic

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1125 · prototype

```
UE_API bool URigVMController::MarkFunctionAsPublic(const FName & InFunctionName,bool bInIsPublic,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734807)

Комментарий исходника

```
Mark a function as public/private in the function library
```

<a id="sym-737895"></a>

## URigVMController::IsFunctionPublic

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1129 · prototype

```
UE_API bool URigVMController::IsFunctionPublic(const FName & InFunctionName)
```

[Разбор связанной реализации](symbols-0735.md#sym-734808)

Комментарий исходника

```
Returns true if a function is marked as public in the function library
```

<a id="sym-737896"></a>

## URigVMController::SetFunctionIsPure

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1135 · prototype

```
UE_API bool URigVMController::SetFunctionIsPure(const FName & InFunctionName,bool bIsPure,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734809)

Комментарий исходника

```
Sets whether a function is pure (no execute pins) or mutable (has execute pins).
Call this on the function library controller.
Returns true if the function's purity was successfully changed.
```

<a id="sym-737897"></a>

## URigVMController::CreateFunctionVariant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1139 · prototype

```
UE_API URigVMLibraryNode * URigVMController::CreateFunctionVariant(const FName & InFunctionName,const FName & InVariantName=NAME_None,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734810)

Комментарий исходника

```
Creates a variant of a function given the name of an existing function variant
```

<a id="sym-737898"></a>

## URigVMController::AddDefaultTagToFunctionVariant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1143 · prototype

```
UE_API bool URigVMController::AddDefaultTagToFunctionVariant(const FName & InFunctionName,const FName & InTagName,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734811)

Комментарий исходника

```
Adds a default tag to a function variant
```

<a id="sym-737899"></a>

## URigVMController::AddTagToFunctionVariant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1147 · prototype

```
UE_API bool URigVMController::AddTagToFunctionVariant(const FName & InFunctionName,const FRigVMTag & InTag,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734812)

Комментарий исходника

```
Adds a tag to a function variant
```

<a id="sym-737900"></a>

## URigVMController::RemoveTagFromFunctionVariant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1151 · prototype

```
UE_API bool URigVMController::RemoveTagFromFunctionVariant(const FName & InFunctionName,const FName & InTagName,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734814)

Комментарий исходника

```
Adds a tag to a function variant
```

<a id="sym-737901"></a>

## URigVMController::FindVariantsOfFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1155 · prototype

```
UE_API TArray<FRigVMVariantRef> URigVMController::FindVariantsOfFunction(const FName & InFunctionName)
```

[Разбор связанной реализации](symbols-0735.md#sym-734817)

Комментарий исходника

```
Returns all variant refs related to the given function
```

<a id="sym-737902"></a>

## URigVMController::SplitFunctionVariant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1159 · prototype

```
UE_API bool URigVMController::SplitFunctionVariant(const FName & InFunctionName,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734818)

Комментарий исходника

```
Resets the function's guid to a new one and splits it from the former variant set
```

<a id="sym-737903"></a>

## URigVMController::JoinFunctionVariant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1163 · prototype

```
UE_API bool URigVMController::JoinFunctionVariant(const FName & InFunctionName,const FGuid & InGuid,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734819)

Комментарий исходника

```
Merges the function's guid with a provided one to join the variant set
```

<a id="sym-737904"></a>

## URigVMController::AddLocalVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1167 · prototype

```
UE_API FRigVMGraphVariableDescription URigVMController::AddLocalVariable(const FName & InVariableName,const FString & InCPPType,UObject * InCPPTypeObject,const FString & InDefaultValue,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734820)

Комментарий исходника

```
Add a local variable to the graph
```

<a id="sym-737905"></a>

## URigVMController::AddLocalVariableFromObjectPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1171 · prototype

```
UE_API FRigVMGraphVariableDescription URigVMController::AddLocalVariableFromObjectPath(const FName & InVariableName,const FString & InCPPType,const FString & InCPPTypeObjectPath,const FString & InDefaultValue,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734822)

Комментарий исходника

```
Add a local variable to the graph given a struct object path name.
```

<a id="sym-737906"></a>

## URigVMController::RemoveLocalVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1175 · prototype

```
UE_API bool URigVMController::RemoveLocalVariable(const FName & InVariableName,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734823)

Комментарий исходника

```
Remove a local variable from the graph
```

<a id="sym-737907"></a>

## URigVMController::RenameLocalVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1179 · prototype

```
UE_API bool URigVMController::RenameLocalVariable(const FName & InVariableName,const FName & InNewVariableName,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734824)

Комментарий исходника

```
Rename a local variable from the graph
```

<a id="sym-737908"></a>

## URigVMController::SetLocalVariableType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1183 · prototype

```
UE_API bool URigVMController::SetLocalVariableType(const FName & InVariableName,const FString & InCPPType,UObject * InCPPTypeObject,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734825)

Комментарий исходника

```
Sets the type of the local variable
```

<a id="sym-737909"></a>

## URigVMController::SetLocalVariableTypeFromObjectPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1185 · prototype

```
UE_API bool URigVMController::SetLocalVariableTypeFromObjectPath(const FName & InVariableName,const FString & InCPPType,const FString & InCPPTypeObjectPath,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734826)

<a id="sym-737910"></a>

## URigVMController::SetLocalVariableDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1188 · prototype

```
UE_API bool URigVMController::SetLocalVariableDefaultValue(const FName & InVariableName,const FString & InDefaultValue,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734827)

<a id="sym-737911"></a>

## URigVMController::SetLocalVariableIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1192 · prototype

```
UE_API bool URigVMController::SetLocalVariableIndex(const FName & InVariableName,int32 InNewIndex,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734828)

Комментарий исходника

```
Reorder a local variable to a new index (UFUNCTION wrapper - converts name to GUID)
```

<a id="sym-737912"></a>

## URigVMController::SetLocalVariableIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1195 · prototype

```
UE_API bool URigVMController::SetLocalVariableIndex(const FGuid & InVariableGuid,int32 InNewIndex,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734830)

Комментарий исходника

```
Reorder a local variable to a new index (primary GUID-based implementation)
```

<a id="sym-737913"></a>

## URigVMController::MakeOptionsForWorkflow

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1199 · prototype

```
UE_API URigVMUserWorkflowOptions * URigVMController::MakeOptionsForWorkflow(UObject * InSubject,const FRigVMUserWorkflow & InWorkflow)
```

[Разбор связанной реализации](symbols-0735.md#sym-734831)

Комментарий исходника

```
creates the options struct for a given workflow
```

<a id="sym-737914"></a>

## URigVMController::PerformUserWorkflow

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1203 · prototype

```
UE_API bool URigVMController::PerformUserWorkflow(const FRigVMUserWorkflow & InWorkflow,const URigVMUserWorkflowOptions * InOptions,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734833)

Комментарий исходника

```
performs all actions representing the workflow
```

<a id="sym-737915"></a>

## URigVMController::GetAffectedReferences

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1206 · prototype

```
UE_API TArray<TSoftObjectPtr<URigVMFunctionReferenceNode>> URigVMController::GetAffectedReferences(ERigVMControllerBulkEditType InEditType,bool bForceLoad=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734834)

Комментарий исходника

```
Determine affected function references for a potential bulk edit on a library node
```

<a id="sym-737916"></a>

## URigVMController::GetAffectedAssets

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1209 · prototype

```
UE_API TArray<FAssetData> URigVMController::GetAffectedAssets(ERigVMControllerBulkEditType InEditType,bool bForceLoad=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734835)

Комментарий исходника

```
Determine affected assets for a potential bulk edit on a library node
```

<a id="sym-737917"></a>

## URigVMController::AddPinRedirector

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1241 · prototype

```
UE_API void URigVMController::AddPinRedirector(bool bInput,bool bOutput,const FString & OldPinPath,const FString & NewPinPath)
```

[Разбор связанной реализации](symbols-0735.md#sym-734883)

<a id="sym-737918"></a>

## URigVMController::ClearPinRedirectors

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1242 · prototype

```
UE_API void URigVMController::ClearPinRedirectors()
```

[Разбор связанной реализации](symbols-0735.md#sym-734884)

<a id="sym-737919"></a>

## URigVMController::RemoveStaleNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1245 · prototype

```
UE_API void URigVMController::RemoveStaleNodes()
```

[Разбор связанной реализации](symbols-0735.md#sym-734882)

Комментарий исходника

```
Removes nodes which went stale.
```

<a id="sym-737920"></a>

## URigVMController::ShouldRedirectPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1248 · prototype

```
UE_API bool URigVMController::ShouldRedirectPin(UScriptStruct * InOwningStruct,const FString & InOldRelativePinPath,FString & InOutNewRelativePinPath) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734885)

<a id="sym-737921"></a>

## URigVMController::ShouldRedirectPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1249 · prototype

```
UE_API bool URigVMController::ShouldRedirectPin(const FString & InOldPinPath,FString & InOutNewPinPath) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734886)

<a id="sym-737922"></a>

## URigVMController::GenerateRepopulatePinsNodeData

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1275 · prototype

```
UE_API void URigVMController::GenerateRepopulatePinsNodeData(TArray<FRepopulatePinsNodeData> & NodesPinData,URigVMNode * InNode,bool bInFollowCoreRedirectors=true,bool bInSetupOrphanedPins=false,bool bInRecreateLinks=false,bool bInRecurseIntoCollapseNodes=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734887)

Комментарий исходника

```
bInRecurseIntoCollapseNodes: when true (default), if InNode is a collapse node the function recurses
into its contained graph and resolves a controller for that sub-graph via GetControllerForGraph. Once
the recursion starts, all nested collapse nodes are walked (the flag is not propagated as a per-level
switch — it gates the top-level entry only). Callers that only need the node's own pin info should
pass false to avoid the recursion (and the side-effect of creating a cached sub-graph controller in
FRigVMClient::Controllers).
```

<a id="sym-737923"></a>

## URigVMController::OrphanPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1276 · prototype

```
UE_API void URigVMController::OrphanPins(const TArray<FRepopulatePinsNodeData> & NodesPinData)
```

[Разбор связанной реализации](symbols-0735.md#sym-734888)

<a id="sym-737924"></a>

## URigVMController::RepopulatePins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1277 · prototype

```
UE_API void URigVMController::RepopulatePins(const TArray<FRepopulatePinsNodeData> & NodesPinData)
```

[Разбор связанной реализации](symbols-0735.md#sym-734889)

<a id="sym-737925"></a>

## URigVMController::CorrectExecutePinsOnNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1278 · prototype

```
UE_API bool URigVMController::CorrectExecutePinsOnNode(URigVMNode * InOutNode)
```

[Разбор связанной реализации](symbols-0735.md#sym-734956)

<a id="sym-737926"></a>

## URigVMController::RepopulatePinsOnNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1280 · prototype

```
UE_API void URigVMController::RepopulatePinsOnNode(URigVMNode * InNode,bool bFollowCoreRedirectors=true,bool bSetupOrphanedPins=false,bool bRecreateLinks=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734890)

<a id="sym-737927"></a>

## URigVMController::GenerateNewPinInfos

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1281 · prototype

```
UE_API bool URigVMController::GenerateNewPinInfos(const FRigVMRegistry & Registry,URigVMNode * InNode,const FRigVMPinInfoArray & PreviousPinInfos,FRigVMPinInfoArray & NewPinInfos,const bool bSetupOrphanPinsForThisNode)
```

[Разбор связанной реализации](symbols-0735.md#sym-734891)

<a id="sym-737928"></a>

## URigVMController::GenerateRepopulatePinLists

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1282 · prototype

```
UE_API void URigVMController::GenerateRepopulatePinLists(const FRigVMRegistry & Registry,FRepopulatePinsNodeData & NodeData)
```

[Разбор связанной реализации](symbols-0735.md#sym-734894)

<a id="sym-737929"></a>

## URigVMController::RepopulatePinsOnNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1283 · prototype

```
UE_API void URigVMController::RepopulatePinsOnNode(const FRigVMRegistry & Registry,const FRepopulatePinsNodeData & NodeData)
```

[Разбор связанной реализации](symbols-0735.md#sym-734895)

<a id="sym-737930"></a>

## URigVMController::RemovePinsDuringRepopulate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1284 · prototype

```
UE_API void URigVMController::RemovePinsDuringRepopulate(URigVMNode * InNode,TArray<URigVMPin * > & InPins,bool bSetupOrphanedPins)
```

[Разбор связанной реализации](symbols-0735.md#sym-734899)

<a id="sym-737931"></a>

## URigVMController::RemoveUnusedOrphanedPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1288 · prototype

```
UE_API bool URigVMController::RemoveUnusedOrphanedPins(URigVMNode * InNode,bool bRelayLinks=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734900)

Комментарий исходника

```
removes any orphan pins that no longer holds a link
@param bRelayLinks If true we'll try to relay the links back to their original pins
```

<a id="sym-737932"></a>

## URigVMController::PrepareToLink

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1291 · prototype

```
UE_API bool URigVMController::PrepareToLink(URigVMPin * FirstToResolve,URigVMPin * SecondToResolve,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734939)

Комментарий исходника

```
Update filtered permutations, and propagate both ways of the link before adding this link
```

<a id="sym-737933"></a>

## URigVMController::FullyResolveTemplateNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1295 · prototype

```
UE_API bool URigVMController::FullyResolveTemplateNode(URigVMTemplateNode * InNode,int32 InPermutationIndex,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734928)

<a id="sym-737934"></a>

## URigVMController::GetUnitNodeCreatedContext

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1297 · function

```
FRigVMUnitNodeCreatedContext & URigVMController::GetUnitNodeCreatedContext()
```

Границы Ctags · строки 1297–1297

```
1297 Возвращает UnitNodeCreatedContext
```

<a id="sym-737935"></a>

## URigVMController::SetupDefaultUnitNodeDelegates

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1301 · prototype

```
UE_API void URigVMController::SetupDefaultUnitNodeDelegates(TDelegate<FName (FRigVMExternalVariable,FString)> InCreateExternalVariableDelegate)
```

[Разбор связанной реализации](symbols-0735.md#sym-734901)

Комментарий исходника

```
Wires the unit node delegates to the default controller delegates.
this is used only within the RigVM Editor currently.
```

<a id="sym-737936"></a>

## URigVMController::ResetUnitNodeDelegates

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1302 · prototype

```
UE_API void URigVMController::ResetUnitNodeDelegates()
```

[Разбор связанной реализации](symbols-0735.md#sym-734904)

<a id="sym-737937"></a>

## URigVMController::GetCurrentByteCode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1307 · prototype

```
UE_API const FRigVMByteCode * URigVMController::GetCurrentByteCode() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734968)

<a id="sym-737938"></a>

## URigVMController::ReportInfo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1309 · prototype

```
UE_API void URigVMController::ReportInfo(const FString & InMessage) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734913)

<a id="sym-737939"></a>

## URigVMController::ReportWarning

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1310 · prototype

```
UE_API void URigVMController::ReportWarning(const FString & InMessage) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734914)

<a id="sym-737940"></a>

## URigVMController::ReportError

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1311 · prototype

```
UE_API void URigVMController::ReportError(const FString & InMessage) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734915)

<a id="sym-737941"></a>

## URigVMController::ReportAndNotifyInfo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1312 · prototype

```
UE_API void URigVMController::ReportAndNotifyInfo(const FString & InMessage) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734916)

<a id="sym-737942"></a>

## URigVMController::ReportAndNotifyWarning

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1313 · prototype

```
UE_API void URigVMController::ReportAndNotifyWarning(const FString & InMessage) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734917)

<a id="sym-737943"></a>

## URigVMController::ReportAndNotifyError

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1314 · prototype

```
UE_API void URigVMController::ReportAndNotifyError(const FString & InMessage) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734918)

<a id="sym-737944"></a>

## URigVMController::ReportPinTypeChange

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1315 · prototype

```
UE_API void URigVMController::ReportPinTypeChange(URigVMPin * InPin,const FString & InNewCPPType)
```

[Разбор связанной реализации](symbols-0735.md#sym-734919)

<a id="sym-737945"></a>

## URigVMController::SendUserFacingNotification

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1316 · prototype

```
UE_API void URigVMController::SendUserFacingNotification(const FString & InMessage,float InDuration=0.f,const UObject * InSubject=nullptr,const FName & InBrushName=TEXT ("MessageLog.Warning")) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734920)

<a id="sym-737946"></a>

## URigVMController::RequestJumpToHyperLink

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1317 · prototype

```
UE_API void URigVMController::RequestJumpToHyperLink(const URigVMNode * InSubject)
```

[Разбор связанной реализации](symbols-0735.md#sym-734922)

<a id="sym-737947"></a>

## URigVMController::ReportInfof

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1320 · function

```
void URigVMController::ReportInfof(UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Fmt,Types...Args) const
```

AST · строки 1320–1323

```
1322 Вызывает ReportInfo(FString::Printf(Fmt, Args...))
```

<a id="sym-737948"></a>

## URigVMController::ReportWarningf

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1326 · function

```
void URigVMController::ReportWarningf(UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Fmt,Types...Args) const
```

AST · строки 1326–1329

```
1328 Вызывает ReportWarning(FString::Printf(Fmt, Args...))
```

<a id="sym-737949"></a>

## URigVMController::ReportErrorf

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1332 · function

```
void URigVMController::ReportErrorf(UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Fmt,Types...Args) const
```

AST · строки 1332–1335

```
1334 Вызывает ReportError(FString::Printf(Fmt, Args...))
```

<a id="sym-737950"></a>

## URigVMController::ReportAndNotifyInfof

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1338 · function

```
void URigVMController::ReportAndNotifyInfof(UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Fmt,Types...Args) const
```

AST · строки 1338–1341

```
1340 Вызывает ReportAndNotifyInfo(FString::Printf(Fmt, Args...))
```

<a id="sym-737951"></a>

## URigVMController::ReportAndNotifyWarningf

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1344 · function

```
void URigVMController::ReportAndNotifyWarningf(UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Fmt,Types...Args) const
```

AST · строки 1344–1347

```
1346 Вызывает ReportAndNotifyWarning(FString::Printf(Fmt, Args...))
```

<a id="sym-737952"></a>

## URigVMController::ReportAndNotifyErrorf

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1350 · function

```
void URigVMController::ReportAndNotifyErrorf(UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Fmt,Types...Args) const
```

AST · строки 1350–1353

```
1352 Вызывает ReportAndNotifyError(FString::Printf(Fmt, Args...))
```

<a id="sym-737953"></a>

## URigVMController::SetIsRunningUnitTest

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1359 · prototype

```
UE_API void URigVMController::SetIsRunningUnitTest(bool bIsRunning)
```

[Разбор связанной реализации](symbols-0735.md#sym-734542)

Комментарий исходника

```
Helper function to disable a series of checks that can be ignored during a unit test
```

<a id="sym-737954"></a>

## URigVMController::AddExposedPin_Internal

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1363 · prototype

```
UE_API FName URigVMController::AddExposedPin_Internal(const FName & InPinName,ERigVMPinDirection InDirection,const FString & InCPPType,const FName & InCPPTypeObjectPath,const FString & InDefaultValue,bool bSetupUndoRedo,bool bPrintPythonCommand,bool bIsInputVariable,bool bAllowExecutePinManagement)
```

[Разбор связанной реализации](symbols-0735.md#sym-734781)

<a id="sym-737955"></a>

## URigVMController::RemoveExposedPin_Internal

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1364 · prototype

```
UE_API bool URigVMController::RemoveExposedPin_Internal(const FName & InPinName,bool bSetupUndoRedo,bool bPrintPythonCommand,bool bAllowExecutePinManagement)
```

[Разбор связанной реализации](symbols-0735.md#sym-734784)

<a id="sym-737956"></a>

## URigVMController::ChangeExposedPinType_Internal

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1365 · prototype

```
UE_API bool URigVMController::ChangeExposedPinType_Internal(const FName & InPinName,const FString & InCPPType,const FName & InCPPTypeObjectPath,bool & bSetupUndoRedo,bool bSetupOrphanPins,bool bPrintPythonCommand,bool bAllowExecutePinManagement)
```

[Разбор связанной реализации](symbols-0735.md#sym-734791)

<a id="sym-737957"></a>

## URigVMController::HandleModifiedEvent

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1371 · prototype

```
UE_API void URigVMController::HandleModifiedEvent(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

[Разбор связанной реализации](symbols-0735.md#sym-734562)

<a id="sym-737958"></a>

## URigVMController::IsValidNodeForGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1373 · prototype

```
UE_API bool URigVMController::IsValidNodeForGraph(const URigVMNode * InNode)
```

[Разбор связанной реализации](symbols-0735.md#sym-734871)

<a id="sym-737959"></a>

## URigVMController::IsValidPinForGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1374 · prototype

```
UE_API bool URigVMController::IsValidPinForGraph(const URigVMPin * InPin)
```

[Разбор связанной реализации](symbols-0735.md#sym-734872)

<a id="sym-737960"></a>

## URigVMController::IsValidLinkForGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1375 · prototype

```
UE_API bool URigVMController::IsValidLinkForGraph(const URigVMLink * InLink)
```

[Разбор связанной реализации](symbols-0735.md#sym-734873)

<a id="sym-737961"></a>

## URigVMController::AddPinsForStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1376 · prototype

```
UE_API void URigVMController::AddPinsForStruct(UStruct * InStruct,URigVMNode * InNode,URigVMPin * InParentPin,ERigVMPinDirection InPinDirection,const FString & InDefaultValue,bool bAutoExpandArrays,const FRigVMPinInfoArray * PreviousPins=nullptr)
```

[Разбор связанной реализации](symbols-0735.md#sym-734874)

<a id="sym-737962"></a>

## URigVMController::AddPinsForArray

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1377 · prototype

```
UE_API void URigVMController::AddPinsForArray(FArrayProperty * InArrayProperty,URigVMNode * InNode,URigVMPin * InParentPin,ERigVMPinDirection InPinDirection,const TArray<FString> & InDefaultValues,bool bAutoExpandArrays)
```

[Разбор связанной реализации](symbols-0735.md#sym-734875)

<a id="sym-737963"></a>

## URigVMController::AddPinsForTemplate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1378 · prototype

```
UE_API void URigVMController::AddPinsForTemplate(const FRigVMTemplate * InTemplate,const FRigVMTemplateTypeMap & InPinTypeMap,URigVMNode * InNode)
```

[Разбор связанной реализации](symbols-0735.md#sym-734876)

<a id="sym-737964"></a>

## URigVMController::ConfigurePinFromProperty

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1379 · prototype

```
UE_API void URigVMController::ConfigurePinFromProperty(FProperty * InProperty,URigVMPin * InOutPin,ERigVMPinDirection InPinDirection=ERigVMPinDirection::Invalid) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734878)

<a id="sym-737965"></a>

## URigVMController::ConfigurePinFromPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1380 · prototype

```
UE_API void URigVMController::ConfigurePinFromPin(URigVMPin * InOutPin,const URigVMPin * InPin,bool bCopyDisplayName=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734879)

<a id="sym-737966"></a>

## URigVMController::ConfigurePinFromArgument

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1381 · prototype

```
UE_API void URigVMController::ConfigurePinFromArgument(URigVMPin * InOutPin,const FRigVMGraphFunctionArgument & InArgument,bool bCopyDisplayName=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734880)

<a id="sym-737967"></a>

## URigVMController::ResetPinDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1382 · prototype

```
UE_API bool URigVMController::ResetPinDefaultValue(URigVMPin * InPin,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734744)

<a id="sym-737968"></a>

## URigVMController::GetPinInitialDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1383 · prototype

```
UE_API FString URigVMController::GetPinInitialDefaultValue(const URigVMPin * InPin)
```

[Разбор связанной реализации](symbols-0735.md#sym-734745)

<a id="sym-737969"></a>

## URigVMController::GetPinInitialDefaultValueFromStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1384 · prototype

```
UE_API FString URigVMController::GetPinInitialDefaultValueFromStruct(UScriptStruct * ScriptStruct,const URigVMPin * InPin,uint32 InOffset)
```

[Разбор связанной реализации](symbols-0735.md#sym-734746)

<a id="sym-737970"></a>

## URigVMController::InsertArrayPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1385 · prototype

```
UE_API URigVMPin * URigVMController::InsertArrayPin(URigVMPin * ArrayPin,int32 InIndex,const FString & InDefaultValue,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734755)

<a id="sym-737971"></a>

## URigVMController::RemovePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1386 · prototype

```
UE_API bool URigVMController::RemovePin(URigVMPin * InPinToRemove,bool bSetupUndoRedo,bool bForceBreakLinks=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734757)

<a id="sym-737972"></a>

## URigVMController::FindPropertyForPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1387 · prototype

```
UE_API FProperty * URigVMController::FindPropertyForPin(const FString & InPinPath)
```

[Разбор связанной реализации](symbols-0735.md#sym-734881)

<a id="sym-737973"></a>

## URigVMController::BindPinToVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1388 · prototype

```
UE_API bool URigVMController::BindPinToVariable(URigVMPin * InPin,const FString & InNewBoundVariablePath,bool bSetupUndoRedo,const FString & InVariableNodeName=FString ())
```

[Разбор связанной реализации](symbols-0735.md#sym-734761)

<a id="sym-737974"></a>

## URigVMController::UnbindPinFromVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1389 · prototype

```
UE_API bool URigVMController::UnbindPinFromVariable(URigVMPin * InPin,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734763)

<a id="sym-737975"></a>

## URigVMController::MakeBindingsFromVariableNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1390 · prototype

```
UE_API bool URigVMController::MakeBindingsFromVariableNode(URigVMVariableNode * InNode,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734765)

<a id="sym-737976"></a>

## URigVMController::PromotePinToVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1391 · prototype

```
UE_API bool URigVMController::PromotePinToVariable(URigVMPin * InPin,bool bCreateLocalVariable,bool bCreateVariableNode,const FVector2D & InNodePosition,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734769)

<a id="sym-737977"></a>

## URigVMController::InjectNodeIntoPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1392 · prototype

```
UE_API URigVMInjectionInfo * URigVMController::InjectNodeIntoPin(const FString & InPinPath,bool bAsInput,const FName & InInputPinName,const FName & InOutputPinName,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734608)

<a id="sym-737978"></a>

## URigVMController::InjectNodeIntoPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1393 · prototype

```
UE_API URigVMInjectionInfo * URigVMController::InjectNodeIntoPin(URigVMPin * InPin,bool bAsInput,const FName & InInputPinName,const FName & InOutputPinName,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734609)

<a id="sym-737979"></a>

## URigVMController::EjectNodeFromPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1394 · prototype

```
UE_API URigVMNode * URigVMController::EjectNodeFromPin(URigVMPin * InPin,bool bSetupUndoRedo=true,bool bPrintPythonCommands=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734611)

<a id="sym-737980"></a>

## URigVMController::IsValidGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1398 · prototype

```
UE_API bool URigVMController::IsValidGraph() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734868)

<a id="sym-737981"></a>

## URigVMController::IsValidSchema

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1399 · prototype

```
UE_API bool URigVMController::IsValidSchema() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734869)

<a id="sym-737982"></a>

## URigVMController::IsGraphEditable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1400 · prototype

```
UE_API bool URigVMController::IsGraphEditable() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734870)

<a id="sym-737983"></a>

## URigVMController::RewireLinks

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1403 · prototype

```
UE_API void URigVMController::RewireLinks(URigVMPin * OldPin,URigVMPin * NewPin,bool bAsInput,bool bSetupUndoRedo,TArray<URigVMLink * > InLinks=TArray<URigVMLink * > ())
```

[Разбор связанной реализации](symbols-0735.md#sym-734950)

<a id="sym-737984"></a>

## URigVMController::GetNodeClassForTemplate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1406 · prototype

```
UE_API const UClass * URigVMController::GetNodeClassForTemplate(FRigVMTemplate * InTemplate) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734571)

<a id="sym-737985"></a>

## URigVMController::EjectAllInjectedNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1407 · prototype

```
UE_API bool URigVMController::EjectAllInjectedNodes(URigVMNode * InNode,bool bSetupUndoRedo=true,bool bPrintPythonCommands=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734612)

<a id="sym-737986"></a>

## URigVMController::AddUnitNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1411 · prototype

```
UE_API URigVMUnitNode * URigVMController::AddUnitNode(UScriptStruct * InScriptStruct,TSubclassOf<URigVMUnitNode> InUnitNodeClass,const FName & InMethodName,const FVector2D & InPosition,const FString & InNodeName,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

[Разбор связанной реализации](symbols-0735.md#sym-734570)

<a id="sym-737987"></a>

## URigVMController::RelinkSourceAndTargetPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1415 · prototype

```
UE_API void URigVMController::RelinkSourceAndTargetPins(URigVMNode * RigNode,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734774)

Комментарий исходника

```
try to reconnect source and target pins after a node deletion
```

<a id="sym-737988"></a>

## URigVMController::AddLink

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1417 · prototype

```
UE_API bool URigVMController::AddLink(URigVMPin * OutputPin,URigVMPin * InputPin,bool bSetupUndoRedo=true,ERigVMPinDirection InUserDirection=ERigVMPinDirection::Invalid,bool bCreateCastNode=false,bool bIsRestoringLinks=false,FString * OutFailureReason=nullptr)
```

[Разбор связанной реализации](symbols-0735.md#sym-734771)

<a id="sym-737989"></a>

## URigVMController::BreakLink

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1418 · prototype

```
UE_API bool URigVMController::BreakLink(URigVMPin * OutputPin,URigVMPin * InputPin,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734776)

<a id="sym-737990"></a>

## URigVMController::BreakAllLinks

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1419 · prototype

```
UE_API bool URigVMController::BreakAllLinks(URigVMPin * Pin,bool bAsInput,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734778)

<a id="sym-737991"></a>

## URigVMController::EnableTypeCasting

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1420 · function

```
void URigVMController::EnableTypeCasting(bool bEnabled=true)
```

Выполняет присваивание bEnableTypeCasting из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1420–1420

```
1420 Записывает в bEnableTypeCasting значение bEnabled
```

<a id="sym-737992"></a>

## URigVMController::BreakAllLinksRecursive

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1423 · prototype

```
UE_API bool URigVMController::BreakAllLinksRecursive(URigVMPin * Pin,bool bAsInput,bool bTowardsParent,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734779)

<a id="sym-737993"></a>

## URigVMController::SetPinExpansion

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1424 · prototype

```
UE_API bool URigVMController::SetPinExpansion(URigVMPin * InPin,bool bIsExpanded,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734700)

<a id="sym-737994"></a>

## URigVMController::ExpandPinRecursively

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1425 · prototype

```
UE_API void URigVMController::ExpandPinRecursively(URigVMPin * InPin,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734836)

<a id="sym-737995"></a>

## URigVMController::SetPinIsWatched

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1426 · prototype

```
UE_API bool URigVMController::SetPinIsWatched(URigVMPin * InPin,bool bIsWatched,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734702)

<a id="sym-737996"></a>

## URigVMController::SetPinDisplayName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1427 · prototype

```
UE_API bool URigVMController::SetPinDisplayName(URigVMPin * InPin,const FString & InDisplayName,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734704)

<a id="sym-737997"></a>

## URigVMController::AddEmptyPinCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1428 · prototype

```
UE_API bool URigVMController::AddEmptyPinCategory(const URigVMNode * InNode,const FString & InPinCategory,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734706)

<a id="sym-737998"></a>

## URigVMController::SetPinCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1429 · prototype

```
UE_API bool URigVMController::SetPinCategory(URigVMPin * InPin,const FString & InCategory,int32 InIndexInCategory,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734710)

<a id="sym-737999"></a>

## URigVMController::RemovePinCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1430 · prototype

```
UE_API bool URigVMController::RemovePinCategory(const URigVMNode * InNode,const FString & InPinCategory,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734713)

<a id="sym-738000"></a>

## URigVMController::RenamePinCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1431 · prototype

```
UE_API bool URigVMController::RenamePinCategory(const URigVMNode * InNode,const FString & InOldPinCategory,const FString & InNewPinCategory,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734716)

