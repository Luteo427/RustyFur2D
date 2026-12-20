# Записи 688001–689000

[По модулям](README.md) · [Предыдущий том](symbols-0688.md) · [Следующий том](symbols-0690.md)

<a id="sym-688001"></a>

## FMetaSoundFrontendDocumentBuilder::SetGraphOutputAdvancedDisplay

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 778 · prototype

```
UE_API bool FMetaSoundFrontendDocumentBuilder::SetGraphOutputAdvancedDisplay(const FName OutputName,const bool InAdvancedDisplay)
```

[Разбор связанной реализации](symbols-0684.md#sym-683731)

Комментарий исходника

```
Sets the given output`s IsAdvancedDisplay state. AdvancedDisplay pins are hidden in the node by default.
returns true if state was changed.
```

<a id="sym-688002"></a>

## FMetaSoundFrontendDocumentBuilder::SetGraphOutputAccessType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 784 · prototype

```
UE_API bool FMetaSoundFrontendDocumentBuilder::SetGraphOutputAccessType(FName OutputName,EMetasoundFrontendVertexAccessType AccessType)
```

[Разбор связанной реализации](symbols-0684.md#sym-683732)

Комментарий исходника

```
Sets the given graph output's access type. If connected to other nodes and access type is not compatible,
associated edges/connections are removed.  Returns true if either DataType was successfully set to new
value or if AccessType is already the given AccessType.
```

<a id="sym-688003"></a>

## FMetaSoundFrontendDocumentBuilder::SetGraphOutputDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 789 · prototype

```
UE_API bool FMetaSoundFrontendDocumentBuilder::SetGraphOutputDataType(FName OutputName,FName DataType)
```

[Разбор связанной реализации](symbols-0684.md#sym-683735)

Комментарий исходника

```
Sets the given graph output's data type. If connected to other nodes, associated edges/connections
are removed.  Returns true if either DataType was successfully set to new value or if DataType is
already the given DataType.
```

<a id="sym-688004"></a>

## FMetaSoundFrontendDocumentBuilder::SetGraphOutputDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 793 · prototype

```
UE_API bool FMetaSoundFrontendDocumentBuilder::SetGraphOutputDescription(FName OutputName,FText Description)
```

[Разбор связанной реализации](symbols-0684.md#sym-683737)

Комментарий исходника

```
Sets the graph output's description. Returns true if found and set, false if not.
```

<a id="sym-688005"></a>

## FMetaSoundFrontendDocumentBuilder::SetGraphOutputDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 796 · prototype

```
UE_API bool FMetaSoundFrontendDocumentBuilder::SetGraphOutputDisplayName(FName OutputName,FText DisplayName)
```

[Разбор связанной реализации](symbols-0684.md#sym-683738)

Комментарий исходника

```
Sets the graph input's display name. Returns true if found and set, false if not.
```

<a id="sym-688006"></a>

## FMetaSoundFrontendDocumentBuilder::SetGraphOutputName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 800 · prototype

```
UE_API bool FMetaSoundFrontendDocumentBuilder::SetGraphOutputName(FName InputName,FName InName)
```

[Разбор связанной реализации](symbols-0684.md#sym-683739)

Комментарий исходника

```
Sets a given graph output's name to a new name. Succeeds if the graph output exists and the new name is set (or is the same as the old name).
```

<a id="sym-688007"></a>

## FMetaSoundFrontendDocumentBuilder::SetGraphVariableDefault

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 803 · prototype

```
UE_API bool FMetaSoundFrontendDocumentBuilder::SetGraphVariableDefault(FName VariableName,FMetasoundFrontendLiteral InDefaultLiteral,const FGuid * InPageID=nullptr)
```

[Разбор связанной реализации](symbols-0684.md#sym-683741)

Комментарий исходника

```
Sets the given graph variable's default.
```

<a id="sym-688008"></a>

## FMetaSoundFrontendDocumentBuilder::SetGraphVariableDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 807 · prototype

```
UE_API bool FMetaSoundFrontendDocumentBuilder::SetGraphVariableDescription(FName VariableName,FText Description,const FGuid * InPageID=nullptr)
```

[Разбор связанной реализации](symbols-0684.md#sym-683742)

Комментарий исходника

```
Sets the given graph variable's description.
```

<a id="sym-688009"></a>

## FMetaSoundFrontendDocumentBuilder::SetGraphVariableDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 810 · prototype

```
UE_API bool FMetaSoundFrontendDocumentBuilder::SetGraphVariableDisplayName(FName VariableName,FText DisplayName,const FGuid * InPageID=nullptr)
```

[Разбор связанной реализации](symbols-0684.md#sym-683743)

Комментарий исходника

```
Sets the given graph variable's display name.
```

<a id="sym-688010"></a>

## FMetaSoundFrontendDocumentBuilder::SetGraphVariableName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 814 · prototype

```
UE_API bool FMetaSoundFrontendDocumentBuilder::SetGraphVariableName(FName VariableName,FName NewName,const FGuid * InPageID=nullptr)
```

[Разбор связанной реализации](symbols-0684.md#sym-683744)

Комментарий исходника

```
Sets the given graph variable's description.
```

<a id="sym-688011"></a>

## FMetaSoundFrontendDocumentBuilder::SetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 817 · prototype

```
UE_API void FMetaSoundFrontendDocumentBuilder::SetDisplayName(const FText & InDisplayName)
```

[Разбор связанной реализации](symbols-0684.md#sym-683745)

<a id="sym-688012"></a>

## FMetaSoundFrontendDocumentBuilder::SetDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 818 · prototype

```
UE_API void FMetaSoundFrontendDocumentBuilder::SetDescription(const FText & InDescription)
```

[Разбор связанной реализации](symbols-0684.md#sym-683746)

<a id="sym-688013"></a>

## FMetaSoundFrontendDocumentBuilder::SetKeywords

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 819 · prototype

```
UE_API void FMetaSoundFrontendDocumentBuilder::SetKeywords(const TArray<FText> & InKeywords)
```

[Разбор связанной реализации](symbols-0684.md#sym-683747)

<a id="sym-688014"></a>

## FMetaSoundFrontendDocumentBuilder::SetCategoryHierarchy

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 820 · prototype

```
UE_API void FMetaSoundFrontendDocumentBuilder::SetCategoryHierarchy(const TArray<FText> & InCategoryHierarchy)
```

[Разбор связанной реализации](symbols-0684.md#sym-683748)

<a id="sym-688015"></a>

## FMetaSoundFrontendDocumentBuilder::SetIsDeprecated

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 823 · prototype

```
UE_API void FMetaSoundFrontendDocumentBuilder::SetIsDeprecated(const bool bInIsDeprecated)
```

[Разбор связанной реализации](symbols-0684.md#sym-683749)

<a id="sym-688016"></a>

## FMetaSoundFrontendDocumentBuilder::SetInputStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 824 · prototype

```
UE_API void FMetaSoundFrontendDocumentBuilder::SetInputStyle(FMetasoundFrontendInterfaceStyle && Style)
```

[Разбор связанной реализации](symbols-0684.md#sym-683750)

<a id="sym-688017"></a>

## FMetaSoundFrontendDocumentBuilder::SetOutputStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 825 · prototype

```
UE_API void FMetaSoundFrontendDocumentBuilder::SetOutputStyle(FMetasoundFrontendInterfaceStyle && Style)
```

[Разбор связанной реализации](symbols-0684.md#sym-683751)

<a id="sym-688018"></a>

## FMetaSoundFrontendDocumentBuilder::SetMemberMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 827 · prototype

```
UE_API void FMetaSoundFrontendDocumentBuilder::SetMemberMetadata(UMetaSoundFrontendMemberMetadata & NewMetadata)
```

[Разбор связанной реализации](symbols-0684.md#sym-683752)

<a id="sym-688019"></a>

## FMetaSoundFrontendDocumentBuilder::SetNodeComment

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 831 · prototype

```
UE_API bool FMetaSoundFrontendDocumentBuilder::SetNodeComment(const FGuid & InNodeID,FString && InNewComment,const FGuid * InPageID=nullptr)
```

[Разбор связанной реализации](symbols-0684.md#sym-683753)

Комментарий исходника

```
Sets the editor-only comment to the provided value.
Returns true if the node was found and the comment was updated, false if not.
```

<a id="sym-688020"></a>

## FMetaSoundFrontendDocumentBuilder::SetNodeCommentVisible

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 835 · prototype

```
UE_API bool FMetaSoundFrontendDocumentBuilder::SetNodeCommentVisible(const FGuid & InNodeID,bool bIsVisible,const FGuid * InPageID=nullptr)
```

[Разбор связанной реализации](symbols-0684.md#sym-683754)

Комментарий исходника

```
Sets the editor-only comment visibility.
Returns true if the node was found and the visibility was set, false if not.
```

<a id="sym-688021"></a>

## FMetaSoundFrontendDocumentBuilder::SetNodeLocation

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 839 · prototype

```
UE_API bool FMetaSoundFrontendDocumentBuilder::SetNodeLocation(const FGuid & InNodeID,const FVector2D & InLocation,const FGuid * InLocationGuid=nullptr,const FGuid * InPageID=nullptr)
```

[Разбор связанной реализации](symbols-0684.md#sym-683759)

Комментарий исходника

```
Sets the editor-only node location of a node with the given ID to the provided location.
Returns true if the node was found and the location was updated, false if not.
```

<a id="sym-688022"></a>

## FMetaSoundFrontendDocumentBuilder::SetNodeUnconnectedPinsHidden

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 842 · prototype

```
UE_API bool FMetaSoundFrontendDocumentBuilder::SetNodeUnconnectedPinsHidden(const FGuid & InNodeID,const bool bUnconnectedPinsHidden,const FGuid * InPageID=nullptr)
```

[Разбор связанной реализации](symbols-0684.md#sym-683762)

Комментарий исходника

```
Sets the editor-only Unconnected Pins Hidden for a node with the given ID.
```

<a id="sym-688023"></a>

## FMetaSoundFrontendDocumentBuilder::SetNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 847 · prototype

```
UE_API bool FMetaSoundFrontendDocumentBuilder::SetNodeConfiguration(const FGuid & InNodeID,TInstancedStruct<FMetaSoundFrontendNodeConfiguration> InNodeConfiguration,const FGuid * InPageID=nullptr)
```

[Разбор связанной реализации](symbols-0684.md#sym-683755)

Комментарий исходника

```
Sets the node configuration for the given node and updates the interface
returns true if the node configuration is set
```

<a id="sym-688024"></a>

## FMetaSoundFrontendDocumentBuilder::SetNodeInputDefault

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 849 · prototype

```
UE_API bool FMetaSoundFrontendDocumentBuilder::SetNodeInputDefault(const FGuid & InNodeID,const FGuid & InVertexID,const FMetasoundFrontendLiteral & InLiteral,const FGuid * InPageID=nullptr)
```

[Разбор связанной реализации](symbols-0684.md#sym-683756)

<a id="sym-688025"></a>

## FMetaSoundFrontendDocumentBuilder::SetVersionNumber

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 852 · prototype

```
UE_API void FMetaSoundFrontendDocumentBuilder::SetVersionNumber(const FMetasoundFrontendVersionNumber & InDocumentVersionNumber)
```

[Разбор связанной реализации](symbols-0684.md#sym-683765)

Комментарий исходника

```
Sets the document's version number.  Should only be called by document versioning.
```

<a id="sym-688026"></a>

## FMetaSoundFrontendDocumentBuilder::SwapGraphInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 854 · prototype

```
UE_API bool FMetaSoundFrontendDocumentBuilder::SwapGraphInput(const FMetasoundFrontendClassVertex & InExistingInputVertex,const FMetasoundFrontendClassVertex & NewInputVertex)
```

[Разбор связанной реализации](symbols-0684.md#sym-683768)

<a id="sym-688027"></a>

## FMetaSoundFrontendDocumentBuilder::SwapGraphOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 855 · prototype

```
UE_API bool FMetaSoundFrontendDocumentBuilder::SwapGraphOutput(const FMetasoundFrontendClassVertex & InExistingOutputVertex,const FMetasoundFrontendClassVertex & NewOutputVertex)
```

[Разбор связанной реализации](symbols-0684.md#sym-683772)

<a id="sym-688028"></a>

## FMetaSoundFrontendDocumentBuilder::SynchronizeDependencyMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 861 · prototype

```
UE_API bool FMetaSoundFrontendDocumentBuilder::SynchronizeDependencyMetadata(TArray<const FMetasoundFrontendClass * > * InOutModifiedClasses=nullptr)
```

[Разбор связанной реализации](symbols-0684.md#sym-683781)

Комментарий исходника

```
Synchronizes all dependency Metadata in document with that found in the registry. If not found
in the registry, no action taken. Returns false if any dependencies could not be checked for updates.
If provided array, pointers to classes that were modified will be added to it.
```

<a id="sym-688029"></a>

## FMetaSoundFrontendDocumentBuilder::UpdateDependencyRegistryData

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 863 · prototype

```
UE_API bool FMetaSoundFrontendDocumentBuilder::UpdateDependencyRegistryData(const TMap<Metasound::Frontend::FNodeRegistryKey,Metasound::Frontend::FNodeRegistryKey> & OldToNewClassKeys)
```

[Разбор связанной реализации](symbols-0684.md#sym-683782)

<a id="sym-688030"></a>

## FMetaSoundFrontendDocumentBuilder::UpdateNodeInterfaceFromConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 868 · prototype

```
UE_API bool FMetaSoundFrontendDocumentBuilder::UpdateNodeInterfaceFromConfiguration(const FGuid & InNodeID,const FGuid * InPageID=nullptr)
```

[Разбор связанной реализации](symbols-0684.md#sym-683776)

Комментарий исходника

```
If a node contains a node configuration, update the node class interface and interface.
Returns true if node is found.
```

<a id="sym-688031"></a>

## FMetaSoundFrontendDocumentBuilder::TransformTemplateNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 873 · prototype

```
UE_API bool FMetaSoundFrontendDocumentBuilder::TransformTemplateNodes()
```

[Разбор связанной реализации](symbols-0684.md#sym-683643)

Комментарий исходника

```
Transforms template nodes within the given builder's document, which can include swapping associated edges and/or
replacing nodes with other, registry-defined concrete node class instances. Returns true if any template nodes were processed.
```

<a id="sym-688032"></a>

## FMetaSoundFrontendDocumentBuilder::IPropertyVersionTransform::~IPropertyVersionTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 879 · prototype

```
FMetaSoundFrontendDocumentBuilder::IPropertyVersionTransform::~IPropertyVersionTransform()
```

Явное объявление · строки 879–879

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688033"></a>

## FMetaSoundFrontendDocumentBuilder::IPropertyVersionTransform::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 882 · prototype

```
bool FMetaSoundFrontendDocumentBuilder::IPropertyVersionTransform::Transform(FMetaSoundFrontendDocumentBuilder & Builder) const
```

Явное объявление · строки 882–882

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688034"></a>

## FMetaSoundFrontendDocumentBuilder::IPropertyVersionTransform::GetDocumentUnsafe

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 885 · prototype

```
FMetasoundFrontendDocument & FMetaSoundFrontendDocumentBuilder::IPropertyVersionTransform::GetDocumentUnsafe(const FMetaSoundFrontendDocumentBuilder & Builder)
```

[Разбор связанной реализации](symbols-0684.md#sym-683783)

Комментарий исходника

```
Allows for unsafe access to a document for property migration.
```

<a id="sym-688035"></a>

## FMetaSoundFrontendDocumentBuilder::GetBuilderClassPath

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 889 · prototype

```
UE_API const FTopLevelAssetPath FMetaSoundFrontendDocumentBuilder::GetBuilderClassPath() const
```

[Разбор связанной реализации](symbols-0684.md#sym-683588)

<a id="sym-688036"></a>

## FMetaSoundFrontendDocumentBuilder::CreateFrontendNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 896 · prototype

```
TInstancedStruct<FMetaSoundFrontendNodeConfiguration> FMetaSoundFrontendDocumentBuilder::CreateFrontendNodeConfiguration(const FMetasoundFrontendClassMetadata & InClassMetadata) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683474)

<a id="sym-688037"></a>

## FMetaSoundFrontendDocumentBuilder::CreateFrontendNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 897 · prototype

```
TInstancedStruct<FMetaSoundFrontendNodeConfiguration> FMetaSoundFrontendDocumentBuilder::CreateFrontendNodeConfiguration(EMetasoundFrontendClassType InClassType,const Metasound::Frontend::FNodeRegistryKey & InClassKey) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683475)

<a id="sym-688038"></a>

## FMetaSoundFrontendDocumentBuilder::AddInterfaceInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 899 · prototype

```
bool FMetaSoundFrontendDocumentBuilder::AddInterfaceInternal(FName InterfaceName,bool bAddUserModifiableInterfaceOnly=true,const FMetaSoundFrontendDocumentBuilder * ReferenceBuilder=nullptr)
```

[Разбор связанной реализации](symbols-0684.md#sym-683462)

<a id="sym-688039"></a>

## FMetaSoundFrontendDocumentBuilder::AddNodeInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 901 · prototype

```
FMetasoundFrontendNode * FMetaSoundFrontendDocumentBuilder::AddNodeInternal(const FMetasoundFrontendClassMetadata & InClassMetadata,Metasound::Frontend::FFinalizeNodeFunctionRef FinalizeNode,const FGuid & InPageID,FGuid InNodeID=FGuid::NewGuid (),int32 * NewNodeIndex=nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1918](symbols-0684.md#sym-683466) · [строка 1952](symbols-0684.md#sym-683468)

<a id="sym-688040"></a>

## FMetaSoundFrontendDocumentBuilder::AddNodeInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 902 · prototype

```
FMetasoundFrontendNode * FMetaSoundFrontendDocumentBuilder::AddNodeInternal(const Metasound::Frontend::FNodeRegistryKey & InClassKey,FFinalizeNodeFunctionRef FinalizeNode,const FGuid & InPageID,FGuid InNodeID=FGuid::NewGuid (),int32 * NewNodeIndex=nullptr)
```

[Разбор связанной реализации](symbols-0684.md#sym-683477)

<a id="sym-688041"></a>

## FMetaSoundFrontendDocumentBuilder::AddNodeByClassInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 904 · prototype

```
const FMetasoundFrontendNode * FMetaSoundFrontendDocumentBuilder::AddNodeByClassInternal(FMetasoundFrontendClass && InClass,FGuid InNodeID,const FGuid * InPageID)
```

[Разбор связанной реализации](symbols-0684.md#sym-683468)

<a id="sym-688042"></a>

## FMetaSoundFrontendDocumentBuilder::BeginBuilding

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 906 · prototype

```
void FMetaSoundFrontendDocumentBuilder::BeginBuilding(TSharedPtr<Metasound::Frontend::FDocumentModifyDelegates> Delegates={},bool bPrimeCache=false)
```

[Разбор связанной реализации](symbols-0684.md#sym-683645)

<a id="sym-688043"></a>

## FMetaSoundFrontendDocumentBuilder::ConformGraphInputNodeToClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 912 · prototype

```
bool FMetaSoundFrontendDocumentBuilder::ConformGraphInputNodeToClass(const FMetasoundFrontendClassInput & GraphInput)
```

[Разбор связанной реализации](symbols-0684.md#sym-683488)

Комментарий исходника

```
Conforms GraphOutput node's ClassID, Access & Data Type with the GraphOutput.
Creates and removes dependencies as necessary within the document dependency array. Does *NOT*
modify edge data (i.e. if the DataType is changed on the given node and it has corresponding
edges, edges may then be invalid due to access type/DataType incompatibility).
```

<a id="sym-688044"></a>

## FMetaSoundFrontendDocumentBuilder::ConformGraphOutputNodeToClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 918 · prototype

```
bool FMetaSoundFrontendDocumentBuilder::ConformGraphOutputNodeToClass(const FMetasoundFrontendClassOutput & GraphOutput)
```

[Разбор связанной реализации](symbols-0684.md#sym-683490)

Комментарий исходника

```
Conforms GraphOutput node's ClassID, Access & Data Type with the GraphOutput.
Creates and removes dependencies as necessary within the document dependency array. Does *NOT*
modify edge data (i.e. if the DataType is changed on the given node and it has corresponding
edges, edges may then be invalid due to access type/DataType incompatibility).
```

<a id="sym-688045"></a>

## FMetaSoundFrontendDocumentBuilder::FindBuildGraphChecked

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 920 · prototype

```
FMetasoundFrontendGraph & FMetaSoundFrontendDocumentBuilder::FindBuildGraphChecked() const
```

[Разбор связанной реализации](symbols-0684.md#sym-683515)

<a id="sym-688046"></a>

## FMetaSoundFrontendDocumentBuilder::FindGraphVariableInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 922 · prototype

```
FMetasoundFrontendVariable * FMetaSoundFrontendDocumentBuilder::FindGraphVariableInternal(FName InVariableName,const FGuid * InPageID=nullptr)
```

[Разбор связанной реализации](symbols-0684.md#sym-683543)

<a id="sym-688047"></a>

## FMetaSoundFrontendDocumentBuilder::FindNodeClassInterfaces

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 924 · prototype

```
bool FMetaSoundFrontendDocumentBuilder::FindNodeClassInterfaces(const FGuid & InNodeID,TSet<FMetasoundFrontendVersion> & OutInterfaces,const FGuid & InPageID) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683561)

<a id="sym-688048"></a>

## FMetaSoundFrontendDocumentBuilder::FindNodeInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 928 · prototype

```
FMetasoundFrontendNode * FMetaSoundFrontendDocumentBuilder::FindNodeInternal(const FGuid & InNodeID,const FGuid * InPageID=nullptr)
```

[Разбор связанной реализации](symbols-0684.md#sym-683573)

Комментарий исходника

```
Returns pointer to editable node.  Modifying data on the node directly can be inherently dangerous if associated node cache
data is not updated to reflect any changes to the given node (ex. changing NodeID, interface, etc.)
```

<a id="sym-688049"></a>

## FMetaSoundFrontendDocumentBuilder::FindHeadNodeInVariableStack

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 930 · prototype

```
const FMetasoundFrontendNode * FMetaSoundFrontendDocumentBuilder::FindHeadNodeInVariableStack(FName VariableName,const FGuid * InPageID=nullptr) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683531)

<a id="sym-688050"></a>

## FMetaSoundFrontendDocumentBuilder::FindTailNodeInVariableStack

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 931 · prototype

```
const FMetasoundFrontendNode * FMetaSoundFrontendDocumentBuilder::FindTailNodeInVariableStack(FName VariableName,const FGuid * InPageID=nullptr) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683532)

<a id="sym-688051"></a>

## FMetaSoundFrontendDocumentBuilder::IterateNodesConnectedWithVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 933 · prototype

```
void FMetaSoundFrontendDocumentBuilder::IterateNodesConnectedWithVertex(const FMetasoundFrontendVertexHandle & Vertex,TFunctionRef<void (const FMetasoundFrontendEdge &,FMetasoundFrontendNode &)> NodeIndexIterFunc,const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0684.md#sym-683636)

<a id="sym-688052"></a>

## FMetaSoundFrontendDocumentBuilder::GetDocumentChecked

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 935 · prototype

```
UE_API FMetasoundFrontendDocument & FMetaSoundFrontendDocumentBuilder::GetDocumentChecked() const
```

[Разбор связанной реализации](symbols-0684.md#sym-683592)

<a id="sym-688053"></a>

## FMetaSoundFrontendDocumentBuilder::GetDocumentInterfaceChecked

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 936 · prototype

```
UE_API IMetaSoundDocumentInterface & FMetaSoundFrontendDocumentBuilder::GetDocumentInterfaceChecked() const
```

[Разбор связанной реализации](symbols-0684.md#sym-683594)

<a id="sym-688054"></a>

## FMetaSoundFrontendDocumentBuilder::ReplaceDependencyInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 942 · prototype

```
UE_INTERNAL const FMetasoundFrontendClass * FMetaSoundFrontendDocumentBuilder::ReplaceDependencyInternal(const FMetasoundFrontendClass & OldDependency,FMetasoundFrontendClass NewDependency)
```

Комментарий исходника

```
In place dependency replacement of a dependency with a new dependency at the same index with the same ID
For internal use only as a bit of a backdoor for updating multiple nodes of dependency that requires an in place update
so subsequent updates use the new dependency but without having to Remove and Add the old dependency and all its nodes at once
Returns new dependency
```

<a id="sym-688055"></a>

## FMetaSoundFrontendDocumentBuilder::RemoveSwapDependencyInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 943 · prototype

```
void FMetaSoundFrontendDocumentBuilder::RemoveSwapDependencyInternal(int32 Index)
```

[Разбор связанной реализации](symbols-0684.md#sym-683652)

<a id="sym-688056"></a>

## FMetaSoundFrontendDocumentBuilder::RemoveGraphInputDefaultInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 945 · prototype

```
bool FMetaSoundFrontendDocumentBuilder::RemoveGraphInputDefaultInternal(FName InputName,const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0684.md#sym-683661)

<a id="sym-688057"></a>

## FMetaSoundFrontendDocumentBuilder::SpliceVariableNodeFromStack

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 947 · prototype

```
bool FMetaSoundFrontendDocumentBuilder::SpliceVariableNodeFromStack(const FGuid & InNodeID,const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0684.md#sym-683766)

<a id="sym-688058"></a>

## FMetaSoundFrontendDocumentBuilder::UnlinkVariableNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 948 · prototype

```
bool FMetaSoundFrontendDocumentBuilder::UnlinkVariableNode(const FGuid & InNodeID,const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0684.md#sym-683779)

<a id="sym-688059"></a>

## FMetaSoundFrontendDocumentBuilder::ShouldReplaceExistingNodeConfig

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 959 · prototype

```
bool FMetaSoundFrontendDocumentBuilder::ShouldReplaceExistingNodeConfig(TConstStructView<FMetaSoundFrontendNodeConfiguration> InRegisteredNodeConfig,TConstStructView<FMetaSoundFrontendNodeConfiguration> InExistingConfig) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683557)

<a id="sym-688060"></a>

## FMetaSoundFrontendDocumentBuilder::GetApplicableRegistryInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 960 · prototype

```
const FMetasoundFrontendClassInterface & FMetaSoundFrontendDocumentBuilder::GetApplicableRegistryInterface(const FMetasoundFrontendClass & InRegisteredClass,const FNodeConfigurationUpdateData & InNodeConfigurationUpdates) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683558)

<a id="sym-688061"></a>

## FMetaSoundFrontendDocumentBuilder::FindNodeConfigurationUpdates

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilder.h, строка 961 · prototype

```
void FMetaSoundFrontendDocumentBuilder::FindNodeConfigurationUpdates(const FGuid & InNodeID,const FGuid & InPageID,const FMetasoundFrontendClass & InRegisteredClass,FNodeConfigurationUpdateData & OutNodeConfigUpdates,bool bInForceRegenerateClassInterfaceOverride) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683559)

<a id="sym-688062"></a>

## Metasound::Frontend::IDocumentBuilderRegistry::~IDocumentBuilderRegistry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilderRegistry.h, строка 29 · prototype

```
Metasound::Frontend::IDocumentBuilderRegistry::~IDocumentBuilderRegistry()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688063"></a>

## Metasound::Frontend::IDocumentBuilderRegistry::CookPages

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilderRegistry.h, строка 38 · prototype

```
bool Metasound::Frontend::IDocumentBuilderRegistry::CookPages(FName CookPlatformName,FMetaSoundFrontendDocumentBuilder & Builder) const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688064"></a>

## Metasound::Frontend::IDocumentBuilderRegistry::FindBuilder

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilderRegistry.h, строка 41 · prototype

```
FMetaSoundFrontendDocumentBuilder * Metasound::Frontend::IDocumentBuilderRegistry::FindBuilder(TScriptInterface<IMetaSoundDocumentInterface> MetaSound) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688065"></a>

## Metasound::Frontend::IDocumentBuilderRegistry::FindBuilder

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilderRegistry.h, строка 42 · prototype

```
FMetaSoundFrontendDocumentBuilder * Metasound::Frontend::IDocumentBuilderRegistry::FindBuilder(const FMetasoundFrontendClassName & ClassName,const FTopLevelAssetPath & AssetPath) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688066"></a>

## Metasound::Frontend::IDocumentBuilderRegistry::FindBuilders

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilderRegistry.h, строка 43 · prototype

```
TArray<FMetaSoundFrontendDocumentBuilder * > Metasound::Frontend::IDocumentBuilderRegistry::FindBuilders(const FMetasoundFrontendClassName & ClassName) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688067"></a>

## Metasound::Frontend::IDocumentBuilderRegistry::FindOutermostBuilder

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilderRegistry.h, строка 44 · prototype

```
FMetaSoundFrontendDocumentBuilder * Metasound::Frontend::IDocumentBuilderRegistry::FindOutermostBuilder(const UObject & InSubObject) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688068"></a>

## Metasound::Frontend::IDocumentBuilderRegistry::FindOrBeginBuilding

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilderRegistry.h, строка 52 · prototype

```
FMetaSoundFrontendDocumentBuilder & Metasound::Frontend::IDocumentBuilderRegistry::FindOrBeginBuilding(TScriptInterface<IMetaSoundDocumentInterface> MetaSound)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688069"></a>

## Metasound::Frontend::IDocumentBuilderRegistry::FinishBuilding

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilderRegistry.h, строка 57 · prototype

```
bool Metasound::Frontend::IDocumentBuilderRegistry::FinishBuilding(const FMetasoundFrontendClassName & InClassName,bool bForceUnregisterNodeClass=false) const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688070"></a>

## Metasound::Frontend::IDocumentBuilderRegistry::FinishBuilding

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilderRegistry.h, строка 58 · prototype

```
bool Metasound::Frontend::IDocumentBuilderRegistry::FinishBuilding(const FMetasoundFrontendClassName & InClassName,const FTopLevelAssetPath & InAssetPath,bool bForceUnregisterNodeClass=false) const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688071"></a>

## Metasound::Frontend::IDocumentBuilderRegistry::ReloadBuilder

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilderRegistry.h, строка 62 · prototype

```
bool Metasound::Frontend::IDocumentBuilderRegistry::ReloadBuilder(const FMetasoundFrontendClassName & InClassName) const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688072"></a>

## Metasound::Frontend::IDocumentBuilderRegistry::ResolveTargetPageID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilderRegistry.h, строка 65 · prototype

```
FGuid Metasound::Frontend::IDocumentBuilderRegistry::ResolveTargetPageID(const FMetasoundFrontendGraphClass & InGraphClass) const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688073"></a>

## Metasound::Frontend::IDocumentBuilderRegistry::ResolveTargetPageID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilderRegistry.h, строка 68 · prototype

```
FGuid Metasound::Frontend::IDocumentBuilderRegistry::ResolveTargetPageID(const FMetasoundFrontendClassInput & InClassInput) const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688074"></a>

## Metasound::Frontend::IDocumentBuilderRegistry::ResolveTargetPageID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilderRegistry.h, строка 71 · prototype

```
FGuid Metasound::Frontend::IDocumentBuilderRegistry::ResolveTargetPageID(const TArray<FMetasoundFrontendClassInputDefault> & Defaults) const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688075"></a>

## Metasound::Frontend::IDocumentBuilderRegistry::GetPageOrder

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilderRegistry.h, строка 74 · prototype

```
TArrayView<const FGuid> Metasound::Frontend::IDocumentBuilderRegistry::GetPageOrder() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688076"></a>

## Metasound::Frontend::IDocumentBuilderRegistry::GetCookedTargetPages

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilderRegistry.h, строка 78 · prototype

```
TArray<FGuid> Metasound::Frontend::IDocumentBuilderRegistry::GetCookedTargetPages(FName InPlatformName) const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688077"></a>

## Metasound::Frontend::IDocumentBuilderRegistry::GetCookedPageOrder

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilderRegistry.h, строка 81 · prototype

```
TArray<FGuid> Metasound::Frontend::IDocumentBuilderRegistry::GetCookedPageOrder(FName InPlatformName) const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688078"></a>

## Metasound::Frontend::IDocumentBuilderRegistry::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilderRegistry.h, строка 84 · prototype

```
UE_API class IDocumentBuilderRegistry * Metasound::Frontend::IDocumentBuilderRegistry::Get()
```

[Разбор связанной реализации](symbols-0684.md#sym-683784)

<a id="sym-688079"></a>

## Metasound::Frontend::IDocumentBuilderRegistry::GetChecked

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilderRegistry.h, строка 85 · prototype

```
UE_API class IDocumentBuilderRegistry & Metasound::Frontend::IDocumentBuilderRegistry::GetChecked()
```

[Разбор связанной реализации](symbols-0684.md#sym-683785)

<a id="sym-688080"></a>

## Metasound::Frontend::IDocumentBuilderRegistry::Deinitialize

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilderRegistry.h, строка 86 · prototype

```
UE_API void Metasound::Frontend::IDocumentBuilderRegistry::Deinitialize()
```

[Разбор связанной реализации](symbols-0684.md#sym-683786)

<a id="sym-688081"></a>

## Metasound::Frontend::IDocumentBuilderRegistry::Initialize

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentBuilderRegistry.h, строка 87 · prototype

```
UE_API void Metasound::Frontend::IDocumentBuilderRegistry::Initialize(TUniquePtr<IDocumentBuilderRegistry> && InBuilderRegistry)
```

[Разбор связанной реализации](symbols-0684.md#sym-683787)

<a id="sym-688082"></a>

## Metasound::Frontend::IDocumentGraphNodeCache::~IDocumentGraphNodeCache

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 29 · prototype

```
Metasound::Frontend::IDocumentGraphNodeCache::~IDocumentGraphNodeCache()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688083"></a>

## Metasound::Frontend::IDocumentGraphNodeCache::ContainsNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 31 · prototype

```
bool Metasound::Frontend::IDocumentGraphNodeCache::ContainsNode(const FGuid & InNodeID) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688084"></a>

## Metasound::Frontend::IDocumentGraphNodeCache::ContainsNodesOfClassID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 32 · prototype

```
bool Metasound::Frontend::IDocumentGraphNodeCache::ContainsNodesOfClassID(const FGuid & InClassID) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688085"></a>

## Metasound::Frontend::IDocumentGraphNodeCache::FindNodeIndex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 34 · prototype

```
const int32 * Metasound::Frontend::IDocumentGraphNodeCache::FindNodeIndex(const FGuid & InNodeID) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688086"></a>

## Metasound::Frontend::IDocumentGraphNodeCache::FindNodesOfClassID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 35 · prototype

```
TArray<const FMetasoundFrontendNode * > Metasound::Frontend::IDocumentGraphNodeCache::FindNodesOfClassID(const FGuid & InClassID) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688087"></a>

## Metasound::Frontend::IDocumentGraphNodeCache::FindNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 37 · prototype

```
const FMetasoundFrontendNode * Metasound::Frontend::IDocumentGraphNodeCache::FindNode(const FGuid & InNodeID) const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688088"></a>

## Metasound::Frontend::IDocumentGraphNodeCache::FindNodeInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 39 · prototype

```
TArray<const FMetasoundFrontendVertex * > Metasound::Frontend::IDocumentGraphNodeCache::FindNodeInputs(const FGuid & InNodeID,FName TypeName=FName ()) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688089"></a>

## Metasound::Frontend::IDocumentGraphNodeCache::FindNodeOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 40 · prototype

```
TArray<const FMetasoundFrontendVertex * > Metasound::Frontend::IDocumentGraphNodeCache::FindNodeOutputs(const FGuid & InNodeID,FName TypeName=FName ()) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688090"></a>

## Metasound::Frontend::IDocumentGraphNodeCache::FindInputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 43 · prototype

```
const FMetasoundFrontendVertex * Metasound::Frontend::IDocumentGraphNodeCache::FindInputVertex(const FGuid & InNodeID,const FGuid & InVertexID) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688091"></a>

## Metasound::Frontend::IDocumentGraphNodeCache::FindInputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 46 · prototype

```
const FMetasoundFrontendVertex * Metasound::Frontend::IDocumentGraphNodeCache::FindInputVertex(const FGuid & InNodeID,FName InVertexName) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688092"></a>

## Metasound::Frontend::IDocumentGraphNodeCache::FindOutputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 49 · prototype

```
const FMetasoundFrontendVertex * Metasound::Frontend::IDocumentGraphNodeCache::FindOutputVertex(const FGuid & InNodeID,const FGuid & InVertexID) const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688093"></a>

## Metasound::Frontend::IDocumentGraphNodeCache::FindOutputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 52 · prototype

```
const FMetasoundFrontendVertex * Metasound::Frontend::IDocumentGraphNodeCache::FindOutputVertex(const FGuid & InNodeID,FName InVertexName) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688094"></a>

## Metasound::Frontend::IDocumentGraphNodeCache::FindReroutedInputVertices

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 55 · prototype

```
TArray<const FMetasoundFrontendVertex * > Metasound::Frontend::IDocumentGraphNodeCache::FindReroutedInputVertices(const FGuid & InNodeID,const FGuid & InVertexID,TArray<const FMetasoundFrontendNode * > * ConnectedNodes=nullptr,bool * bOutIsRerouted=nullptr) const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688095"></a>

## Metasound::Frontend::IDocumentGraphNodeCache::FindReroutedInputVertices

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 58 · prototype

```
TArray<const FMetasoundFrontendVertex * > Metasound::Frontend::IDocumentGraphNodeCache::FindReroutedInputVertices(const FGuid & InNodeID,FName InVertexName,TArray<const FMetasoundFrontendNode * > * ConnectedNodes=nullptr,bool * bOutIsRerouted=nullptr) const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688096"></a>

## Metasound::Frontend::IDocumentGraphNodeCache::FindReroutedOutputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 61 · prototype

```
const FMetasoundFrontendVertex * Metasound::Frontend::IDocumentGraphNodeCache::FindReroutedOutputVertex(const FGuid & InNodeID,const FGuid & InVertexID,const FMetasoundFrontendNode ** ConnectedNodes=nullptr,bool * bOutIsRerouted=nullptr) const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688097"></a>

## Metasound::Frontend::IDocumentGraphNodeCache::FindReroutedOutputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 64 · prototype

```
const FMetasoundFrontendVertex * Metasound::Frontend::IDocumentGraphNodeCache::FindReroutedOutputVertex(const FGuid & InNodeID,FName InVertexName,const FMetasoundFrontendNode ** ConnectedNodes=nullptr,bool * bOutIsRerouted=nullptr) const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688098"></a>

## Metasound::Frontend::IDocumentGraphEdgeCache::~IDocumentGraphEdgeCache

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 71 · prototype

```
Metasound::Frontend::IDocumentGraphEdgeCache::~IDocumentGraphEdgeCache()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688099"></a>

## Metasound::Frontend::IDocumentGraphEdgeCache::ContainsEdge

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 73 · prototype

```
bool Metasound::Frontend::IDocumentGraphEdgeCache::ContainsEdge(const FMetasoundFrontendEdge & InEdge) const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688100"></a>

## Metasound::Frontend::IDocumentGraphEdgeCache::IsNodeInputConnected

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 75 · prototype

```
bool Metasound::Frontend::IDocumentGraphEdgeCache::IsNodeInputConnected(const FGuid & InNodeID,const FGuid & InVertexID) const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688101"></a>

## Metasound::Frontend::IDocumentGraphEdgeCache::IsNodeOutputConnected

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 76 · prototype

```
bool Metasound::Frontend::IDocumentGraphEdgeCache::IsNodeOutputConnected(const FGuid & InNodeID,const FGuid & InVertexID) const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688102"></a>

## Metasound::Frontend::IDocumentGraphEdgeCache::FindEdges

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 78 · prototype

```
TArray<const FMetasoundFrontendEdge * > Metasound::Frontend::IDocumentGraphEdgeCache::FindEdges(const FGuid & InNodeID,const FGuid & InVertexID) const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688103"></a>

## Metasound::Frontend::IDocumentGraphEdgeCache::FindEdgeIndexToNodeInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 79 · prototype

```
const int32 * Metasound::Frontend::IDocumentGraphEdgeCache::FindEdgeIndexToNodeInput(const FGuid & InNodeID,const FGuid & InVertexID) const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688104"></a>

## Metasound::Frontend::IDocumentGraphEdgeCache::FindEdgeIndicesFromNodeOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 81 · prototype

```
const TArrayView<const int32> Metasound::Frontend::IDocumentGraphEdgeCache::FindEdgeIndicesFromNodeOutput(const FGuid & InNodeID,const FGuid & InVertexID) const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688105"></a>

## Metasound::Frontend::IDocumentGraphInterfaceCache::~IDocumentGraphInterfaceCache

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 88 · prototype

```
Metasound::Frontend::IDocumentGraphInterfaceCache::~IDocumentGraphInterfaceCache()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688106"></a>

## Metasound::Frontend::IDocumentGraphInterfaceCache::FindInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 90 · prototype

```
const FMetasoundFrontendClassInput * Metasound::Frontend::IDocumentGraphInterfaceCache::FindInput(FName InputName) const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688107"></a>

## Metasound::Frontend::IDocumentGraphInterfaceCache::FindInputIndex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 91 · prototype

```
const int32 * Metasound::Frontend::IDocumentGraphInterfaceCache::FindInputIndex(FName InputName) const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688108"></a>

## Metasound::Frontend::IDocumentGraphInterfaceCache::FindOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 92 · prototype

```
const FMetasoundFrontendClassOutput * Metasound::Frontend::IDocumentGraphInterfaceCache::FindOutput(FName OutputName) const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688109"></a>

## Metasound::Frontend::IDocumentGraphInterfaceCache::FindOutputIndex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 93 · prototype

```
const int32 * Metasound::Frontend::IDocumentGraphInterfaceCache::FindOutputIndex(FName OutputName) const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688110"></a>

## Metasound::Frontend::IDocumentCache::~IDocumentCache

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 100 · prototype

```
Metasound::Frontend::IDocumentCache::~IDocumentCache()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688111"></a>

## Metasound::Frontend::IDocumentCache::ContainsDependency

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 102 · prototype

```
bool Metasound::Frontend::IDocumentCache::ContainsDependency(const FNodeRegistryKey & InClassKey) const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688112"></a>

## Metasound::Frontend::IDocumentCache::ContainsDependencyOfType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 103 · prototype

```
bool Metasound::Frontend::IDocumentCache::ContainsDependencyOfType(EMetasoundFrontendClassType ClassType) const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688113"></a>

## Metasound::Frontend::IDocumentCache::FindDependency

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 104 · prototype

```
const FMetasoundFrontendClass * Metasound::Frontend::IDocumentCache::FindDependency(const Metasound::Frontend::FNodeRegistryKey & InClassKey) const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688114"></a>

## Metasound::Frontend::IDocumentCache::FindDependency

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 105 · prototype

```
const FMetasoundFrontendClass * Metasound::Frontend::IDocumentCache::FindDependency(const FGuid & InClassID) const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688115"></a>

## Metasound::Frontend::IDocumentCache::FindDependencyIndex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 106 · prototype

```
const int32 * Metasound::Frontend::IDocumentCache::FindDependencyIndex(const Metasound::Frontend::FNodeRegistryKey & InClassKey) const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688116"></a>

## Metasound::Frontend::IDocumentCache::FindDependencyIndex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 107 · prototype

```
const int32 * Metasound::Frontend::IDocumentCache::FindDependencyIndex(const FGuid & InClassID) const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688117"></a>

## Metasound::Frontend::IDocumentCache::GetDocument

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 109 · prototype

```
const FMetasoundFrontendDocument & Metasound::Frontend::IDocumentCache::GetDocument() const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688118"></a>

## Metasound::Frontend::IDocumentCache::GetNodeCache

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 112 · function

```
const IDocumentGraphNodeCache & Metasound::Frontend::IDocumentCache::GetNodeCache() const
```

Возвращает результат GetNodeCache с аргументами ::Metasound::Frontend::DefaultPageID. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 112–112

```
112 Возвращает GetNodeCache(::Metasound::Frontend::DefaultPageID)
```

<a id="sym-688119"></a>

## Metasound::Frontend::IDocumentCache::GetNodeCache

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 115 · prototype

```
const IDocumentGraphNodeCache & Metasound::Frontend::IDocumentCache::GetNodeCache(const FGuid & InPageID) const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688120"></a>

## Metasound::Frontend::IDocumentCache::GetEdgeCache

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 118 · function

```
const IDocumentGraphEdgeCache & Metasound::Frontend::IDocumentCache::GetEdgeCache() const
```

Возвращает результат GetEdgeCache с аргументами ::Metasound::Frontend::DefaultPageID. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 118–118

```
118 Возвращает GetEdgeCache(::Metasound::Frontend::DefaultPageID)
```

<a id="sym-688121"></a>

## Metasound::Frontend::IDocumentCache::GetEdgeCache

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 121 · prototype

```
const IDocumentGraphEdgeCache & Metasound::Frontend::IDocumentCache::GetEdgeCache(const FGuid & InPageID) const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688122"></a>

## Metasound::Frontend::IDocumentCache::GetInterfaceCache

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 124 · prototype

```
const IDocumentGraphInterfaceCache & Metasound::Frontend::IDocumentCache::GetInterfaceCache() const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688123"></a>

## Metasound::Frontend::IDocumentCache::SetBuildPageID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentCacheInterface.h, строка 128 · prototype

```
void Metasound::Frontend::IDocumentCache::SetBuildPageID(const FGuid & InPageID)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688124"></a>

## Metasound::Frontend::FDocumentIDGenerator::FScopeDeterminism::FScopeDeterminism

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentIdGenerator.h, строка 54 · prototype

```
UE_API Metasound::Frontend::FDocumentIDGenerator::FScopeDeterminism::FScopeDeterminism(bool bInIsDeterministic)
```

[Разбор связанной реализации](symbols-0685.md#sym-684075)

<a id="sym-688125"></a>

## Metasound::Frontend::FDocumentIDGenerator::FScopeDeterminism::GetDeterminism

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentIdGenerator.h, строка 55 · prototype

```
UE_API bool Metasound::Frontend::FDocumentIDGenerator::FScopeDeterminism::GetDeterminism() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684076)

<a id="sym-688126"></a>

## Metasound::Frontend::FDocumentIDGenerator::FScopeDeterminism::~FScopeDeterminism

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentIdGenerator.h, строка 56 · prototype

```
UE_API Metasound::Frontend::FDocumentIDGenerator::FScopeDeterminism::~FScopeDeterminism()
```

[Разбор связанной реализации](symbols-0685.md#sym-684077)

<a id="sym-688127"></a>

## Metasound::Frontend::FDocumentIDGenerator::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentIdGenerator.h, строка 62 · prototype

```
UE_API FDocumentIDGenerator & Metasound::Frontend::FDocumentIDGenerator::Get()
```

[Разбор связанной реализации](symbols-0685.md#sym-684080)

<a id="sym-688128"></a>

## Metasound::Frontend::FDocumentIDGenerator::CreateNodeID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentIdGenerator.h, строка 64 · prototype

```
UE_API FGuid Metasound::Frontend::FDocumentIDGenerator::CreateNodeID(const FMetasoundFrontendDocument & InDocument) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684081)

<a id="sym-688129"></a>

## Metasound::Frontend::FDocumentIDGenerator::CreateVertexID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentIdGenerator.h, строка 65 · prototype

```
UE_API FGuid Metasound::Frontend::FDocumentIDGenerator::CreateVertexID(const FMetasoundFrontendDocument & InDocument) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684082)

<a id="sym-688130"></a>

## Metasound::Frontend::FDocumentIDGenerator::CreateClassID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentIdGenerator.h, строка 66 · prototype

```
UE_API FGuid Metasound::Frontend::FDocumentIDGenerator::CreateClassID(const FMetasoundFrontendDocument & InDocument) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684083)

<a id="sym-688131"></a>

## Metasound::Frontend::FDocumentIDGenerator::CreateIDFromDocument

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentIdGenerator.h, строка 68 · prototype

```
UE_API FGuid Metasound::Frontend::FDocumentIDGenerator::CreateIDFromDocument(const FMetasoundFrontendDocument & InDocument) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684084)

<a id="sym-688132"></a>

## Metasound::Frontend::FDocumentIDGenerator::FDocumentIDGenerator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentIdGenerator.h, строка 71 · prototype

```
Metasound::Frontend::FDocumentIDGenerator::FDocumentIDGenerator()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688133"></a>

## Metasound::Frontend::FDocumentIDGenerator::SetDeterminism

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentIdGenerator.h, строка 74 · prototype

```
UE_API void Metasound::Frontend::FDocumentIDGenerator::SetDeterminism(bool bInIsDeterministic)
```

[Разбор связанной реализации](symbols-0685.md#sym-684078)

<a id="sym-688134"></a>

## Metasound::Frontend::FDocumentIDGenerator::GetDeterminism

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentIdGenerator.h, строка 75 · prototype

```
UE_API bool Metasound::Frontend::FDocumentIDGenerator::GetDeterminism() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684079)

<a id="sym-688135"></a>

## Metasound::Frontend::FClassIDGenerator::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentIdGenerator.h, строка 87 · prototype

```
FClassIDGenerator & Metasound::Frontend::FClassIDGenerator::Get()
```

[Разбор связанной реализации](symbols-0685.md#sym-684085)

<a id="sym-688136"></a>

## Metasound::Frontend::FClassIDGenerator::CreateInputID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentIdGenerator.h, строка 89 · prototype

```
FGuid Metasound::Frontend::FClassIDGenerator::CreateInputID(const FMetasoundFrontendClassInput & Input) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684086)

<a id="sym-688137"></a>

## Metasound::Frontend::FClassIDGenerator::CreateInputID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentIdGenerator.h, строка 90 · prototype

```
FGuid Metasound::Frontend::FClassIDGenerator::CreateInputID(const Audio::FParameterInterface::FInput & Input) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684087)

<a id="sym-688138"></a>

## Metasound::Frontend::FClassIDGenerator::CreateOutputID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentIdGenerator.h, строка 91 · prototype

```
FGuid Metasound::Frontend::FClassIDGenerator::CreateOutputID(const FMetasoundFrontendClassOutput & Output) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684088)

<a id="sym-688139"></a>

## Metasound::Frontend::FClassIDGenerator::CreateOutputID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentIdGenerator.h, строка 92 · prototype

```
FGuid Metasound::Frontend::FClassIDGenerator::CreateOutputID(const Audio::FParameterInterface::FOutput & Output) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684089)

<a id="sym-688140"></a>

## Metasound::Frontend::FClassIDGenerator::CreateNamespacedIDFromString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentIdGenerator.h, строка 94 · prototype

```
FGuid Metasound::Frontend::FClassIDGenerator::CreateNamespacedIDFromString(const FGuid & NamespaceGuid,const FString & StringToHash) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684090)

<a id="sym-688141"></a>

## Metasound::Frontend::CreateLocallyUniqueId

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentIdGenerator.h, строка 97 · prototype

```
FGuid Metasound::Frontend::CreateLocallyUniqueId()
```

[Разбор связанной реализации](symbols-0685.md#sym-684091)

<a id="sym-688142"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentModifyDelegates.h, строка 14 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnMetaSoundFrontendDocumentMutateMetadata)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMetaSoundFrontendDocumentMutateMetadata). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-688143"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentModifyDelegates.h, строка 15 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnMetaSoundFrontendDocumentMutateArray,int32)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMetaSoundFrontendDocumentMutateArray,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-688144"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentModifyDelegates.h, строка 16 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnMetaSoundFrontendDocumentMutateInterfaceArray,const FMetasoundFrontendInterface &)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMetaSoundFrontendDocumentMutateInterfaceArray,const FMetasoundFrontendInterface &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-688145"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentModifyDelegates.h, строка 17 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnMetaSoundFrontendDocumentRemoveSwappingArray,int32,int32)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMetaSoundFrontendDocumentRemoveSwappingArray,int32,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-688146"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentModifyDelegates.h, строка 18 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnMetaSoundFrontendDocumentRenameClass,const int32,const FMetasoundFrontendClassName &)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMetaSoundFrontendDocumentRenameClass,const int32,const FMetasoundFrontendClassName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-688147"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentModifyDelegates.h, строка 19 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnMetaSoundFrontendDocumentMutateNodeInputLiteralArray,int32,int32,int32)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMetaSoundFrontendDocumentMutateNodeInputLiteralArray,int32,int32,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-688148"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentModifyDelegates.h, строка 20 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnMetaSoundFrontendDocumentRenameVertex,FName,FName)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMetaSoundFrontendDocumentRenameVertex,FName,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-688149"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentModifyDelegates.h, строка 23 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnMetaSoundFrontendDocumentMutateMember,FGuid)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMetaSoundFrontendDocumentMutateMember,FGuid). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-688150"></a>

## Metasound::Frontend::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentModifyDelegates.h, строка 71 · prototype

```
Metasound::Frontend::DECLARE_MULTICAST_DELEGATE_OneParam(FOnMetaSoundFrontendDocumentMutateInput,const FDocumentArrayPagedInputArgs &)
```

Явное объявление · строки 71–71

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMetaSoundFrontendDocumentMutateInput,const FDocumentArrayPagedInputArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-688151"></a>

## Metasound::Frontend::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentModifyDelegates.h, строка 78 · prototype

```
Metasound::Frontend::DECLARE_MULTICAST_DELEGATE_OneParam(FOnDocumentTemplateChanged,const FDocumentTemplateChangedArgs &)
```

Явное объявление · строки 78–78

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDocumentTemplateChanged,const FDocumentTemplateChangedArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-688152"></a>

## Metasound::Frontend::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentModifyDelegates.h, строка 93 · prototype

```
Metasound::Frontend::DECLARE_MULTICAST_DELEGATE_OneParam(FOnDocumentPresetStateChanged,const FDocumentPresetStateChangedArgs &)
```

Явное объявление · строки 93–93

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDocumentPresetStateChanged,const FDocumentPresetStateChangedArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-688153"></a>

## Metasound::Frontend::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentModifyDelegates.h, строка 95 · prototype

```
Metasound::Frontend::DECLARE_MULTICAST_DELEGATE_OneParam(FOnDocumentPageAdded,const FDocumentMutatePageArgs &)
```

Явное объявление · строки 95–95

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDocumentPageAdded,const FDocumentMutatePageArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-688154"></a>

## Metasound::Frontend::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentModifyDelegates.h, строка 96 · prototype

```
Metasound::Frontend::DECLARE_MULTICAST_DELEGATE_OneParam(FOnDocumentRemovingPage,const FDocumentMutatePageArgs &)
```

Явное объявление · строки 96–96

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDocumentRemovingPage,const FDocumentMutatePageArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-688155"></a>

## Metasound::Frontend::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentModifyDelegates.h, строка 97 · prototype

```
Metasound::Frontend::DECLARE_MULTICAST_DELEGATE_OneParam(FOnDocumentPageSet,const FDocumentMutatePageArgs &)
```

Явное объявление · строки 97–97

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDocumentPageSet,const FDocumentMutatePageArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-688156"></a>

## Metasound::Frontend::FDocumentModifyDelegates::FDocumentModifyDelegates

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentModifyDelegates.h, строка 166 · prototype

```
UE_API Metasound::Frontend::FDocumentModifyDelegates::FDocumentModifyDelegates()
```

[Разбор связанной реализации](symbols-0685.md#sym-684092)

<a id="sym-688157"></a>

## Metasound::Frontend::FDocumentModifyDelegates::FDocumentModifyDelegates

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentModifyDelegates.h, строка 167 · prototype

```
UE_API Metasound::Frontend::FDocumentModifyDelegates::FDocumentModifyDelegates(const FMetasoundFrontendDocument & Document)
```

[Разбор связанной реализации](symbols-0685.md#sym-684093)

<a id="sym-688158"></a>

## Metasound::Frontend::FDocumentModifyDelegates::~FDocumentModifyDelegates

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentModifyDelegates.h, строка 170 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS Metasound::Frontend::FDocumentModifyDelegates::~FDocumentModifyDelegates()
```

Явное объявление · строки 170–170

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688159"></a>

## Metasound::Frontend::FDocumentModifyDelegates::AddPageDelegates

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentModifyDelegates.h, строка 190 · prototype

```
UE_API void Metasound::Frontend::FDocumentModifyDelegates::AddPageDelegates(const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0685.md#sym-684095)

<a id="sym-688160"></a>

## Metasound::Frontend::FDocumentModifyDelegates::RemovePageDelegates

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentModifyDelegates.h, строка 191 · prototype

```
UE_API void Metasound::Frontend::FDocumentModifyDelegates::RemovePageDelegates(const FGuid & InPageID,bool bBroadcastNotify=true)
```

[Разбор связанной реализации](symbols-0685.md#sym-684104)

<a id="sym-688161"></a>

## Metasound::Frontend::FDocumentModifyDelegates::FindNodeDelegatesChecked

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentModifyDelegates.h, строка 194 · prototype

```
UE_API FNodeModifyDelegates & Metasound::Frontend::FDocumentModifyDelegates::FindNodeDelegatesChecked(const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0685.md#sym-684096)

<a id="sym-688162"></a>

## Metasound::Frontend::FDocumentModifyDelegates::FindEdgeDelegatesChecked

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentModifyDelegates.h, строка 197 · prototype

```
UE_API FEdgeModifyDelegates & Metasound::Frontend::FDocumentModifyDelegates::FindEdgeDelegatesChecked(const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0685.md#sym-684097)

<a id="sym-688163"></a>

## Metasound::Frontend::FDocumentModifyDelegates::IterateGraphEdgeDelegates

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentModifyDelegates.h, строка 200 · prototype

```
UE_API void Metasound::Frontend::FDocumentModifyDelegates::IterateGraphEdgeDelegates(TFunctionRef<void (FEdgeModifyDelegates &)> Func)
```

[Разбор связанной реализации](symbols-0685.md#sym-684099)

<a id="sym-688164"></a>

## Metasound::Frontend::FDocumentModifyDelegates::IterateGraphNodeDelegates

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentModifyDelegates.h, строка 203 · prototype

```
UE_API void Metasound::Frontend::FDocumentModifyDelegates::IterateGraphNodeDelegates(TFunctionRef<void (FNodeModifyDelegates &)> Func)
```

[Разбор связанной реализации](symbols-0685.md#sym-684101)

<a id="sym-688165"></a>

## Metasound::Frontend::FDocumentModifyDelegates::FindGraphDelegatesChecked

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentModifyDelegates.h, строка 205 · prototype

```
UE_API FGraphModifyDelegates & Metasound::Frontend::FDocumentModifyDelegates::FindGraphDelegatesChecked(const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0685.md#sym-684098)

<a id="sym-688166"></a>

## Metasound::Frontend::FDocumentModifyDelegates::IterateGraphDelegates

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentModifyDelegates.h, строка 207 · prototype

```
UE_API void Metasound::Frontend::FDocumentModifyDelegates::IterateGraphDelegates(TFunctionRef<void (FGraphModifyDelegates &)> Func)
```

[Разбор связанной реализации](symbols-0685.md#sym-684103)

<a id="sym-688167"></a>

## Metasound::Frontend::IDocumentBuilderTransactionListener::~IDocumentBuilderTransactionListener

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentModifyDelegates.h, строка 213 · prototype

```
Metasound::Frontend::IDocumentBuilderTransactionListener::~IDocumentBuilderTransactionListener()
```

Явное объявление · строки 213–213

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688168"></a>

## Metasound::Frontend::IDocumentBuilderTransactionListener::OnBuilderReloaded

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentModifyDelegates.h, строка 216 · prototype

```
void Metasound::Frontend::IDocumentBuilderTransactionListener::OnBuilderReloaded(FDocumentModifyDelegates & OutDelegates)
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688169"></a>

## Metasound::Frontend::FVersioningManager::FVersioningManager

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentVersioning.h, строка 35 · prototype

```
Metasound::Frontend::FVersioningManager::FVersioningManager()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688170"></a>

## Metasound::Frontend::FVersioningManager::~FVersioningManager

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentVersioning.h, строка 36 · prototype

```
Metasound::Frontend::FVersioningManager::~FVersioningManager()
```

[Разбор связанной реализации](symbols-0685.md#sym-684200)

<a id="sym-688171"></a>

## Metasound::Frontend::FVersioningManager::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentVersioning.h, строка 38 · prototype

```
UE_API FVersioningManager & Metasound::Frontend::FVersioningManager::Get()
```

[Разбор связанной реализации](symbols-0685.md#sym-684202)

<a id="sym-688172"></a>

## Metasound::Frontend::FVersioningManager::Initialize

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentVersioning.h, строка 39 · prototype

```
UE_API void Metasound::Frontend::FVersioningManager::Initialize()
```

[Разбор связанной реализации](symbols-0685.md#sym-684203)

<a id="sym-688173"></a>

## Metasound::Frontend::FVersioningManager::Shutdown

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentVersioning.h, строка 40 · prototype

```
UE_API void Metasound::Frontend::FVersioningManager::Shutdown()
```

[Разбор связанной реализации](symbols-0685.md#sym-684204)

<a id="sym-688174"></a>

## Metasound::Frontend::FVersioningManager::GetMaxDocumentVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentVersioning.h, строка 43 · prototype

```
UE_API FMetasoundFrontendVersionNumber Metasound::Frontend::FVersioningManager::GetMaxDocumentVersion()
```

[Разбор связанной реализации](symbols-0685.md#sym-684206)

Комментарий исходника

```
Current, max document version
```

<a id="sym-688175"></a>

## Metasound::Frontend::FVersioningManager::GetPageMigrationVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentVersioning.h, строка 49 · prototype

```
UE_INTERNAL FMetasoundFrontendVersionNumber Metasound::Frontend::FVersioningManager::GetPageMigrationVersion()
```

Комментарий исходника

```
Version where page data was migrated from a singleton graph to
multiple paged graphs.  Some legacy behavior requires access to
this version to initialize a builder prior to versioning document
data.
```

<a id="sym-688176"></a>

## Metasound::Frontend::FVersioningManager::ChangeIDComparisonEnabledInAutoUpdate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentVersioning.h, строка 54 · prototype

```
UE_INTERNAL bool Metasound::Frontend::FVersioningManager::ChangeIDComparisonEnabledInAutoUpdate()
```

Комментарий исходника

```
Feature to check if an ID is changed when Document Metadata is updated.
Is actively being deprecated in favor of the Builder API where transaction
ids are centrally tracked.
```

<a id="sym-688177"></a>

## Metasound::Frontend::FVersioningManager::VersionAssetAsync

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentVersioning.h, строка 57 · prototype

```
UE_API void Metasound::Frontend::FVersioningManager::VersionAssetAsync(UObject & InMetaSound,bool bIsDeterministic)
```

[Разбор связанной реализации](symbols-0685.md#sym-684208)

Комментарий исходника

```
Versions the given MetaSound asynchronously. Ensures provided MetaSound is a serialized asset.
```

<a id="sym-688178"></a>

## Metasound::Frontend::FVersioningManager::VersionInterfaces

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentVersioning.h, строка 62 · prototype

```
UE_API bool Metasound::Frontend::FVersioningManager::VersionInterfaces(FMetaSoundFrontendDocumentBuilder & DocBuilder) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684211)

Комментарий исходника

```
Versions document interfaces on the given builder's object. Primarily exposed
for testing purposes from other modules. Waits for all other active async versioning
requests for safety (is and should not be called from versioning async task).
```

<a id="sym-688179"></a>

## Metasound::Frontend::FVersioningManager::WaitUntilVersioningComplete

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentVersioning.h, строка 65 · prototype

```
UE_API void Metasound::Frontend::FVersioningManager::WaitUntilVersioningComplete(const UObject & InMetaSound) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684215)

Комментарий исходника

```
Waits until the given MetaSound is finished asynchronously versioning.
```

<a id="sym-688180"></a>

## Metasound::Frontend::FVersioningManager::VersionDocument

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentVersioning.h, строка 69 · prototype

```
bool Metasound::Frontend::FVersioningManager::VersionDocument(FMetaSoundFrontendDocumentBuilder & DocBuilder) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684213)

Комментарий исходника

```
Versions Frontend Document. Called asynchronously while versioning asset.
```

<a id="sym-688181"></a>

## Metasound::Frontend::FVersioningManager::VersionInterfacesInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentVersioning.h, строка 73 · prototype

```
bool Metasound::Frontend::FVersioningManager::VersionInterfacesInternal(FMetaSoundFrontendDocumentBuilder & DocBuilder) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684212)

Комментарий исходника

```
Interface versioning implementation (does not guard against thread access
or impose any timing restrictions as the public API call does).
```

<a id="sym-688182"></a>

## Metasound::Frontend::FVersioningManager::WaitUntilVersioningReferencesComplete

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendDocumentVersioning.h, строка 76 · prototype

```
void Metasound::Frontend::FVersioningManager::WaitUntilVersioningReferencesComplete(const UObject & InMetaSound) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684214)

Комментарий исходника

```
Waits until the given MetaSound's references finish asynchronously versioning.
```

<a id="sym-688183"></a>

## Metasound::FFrontendGraph::FFrontendGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendGraph.h, строка 32 · prototype

```
UE_API Metasound::FFrontendGraph::FFrontendGraph(const FString & InInstanceName,const FGuid & InInstanceID)
```

[Разбор связанной реализации](symbols-0685.md#sym-684216)

<a id="sym-688184"></a>

## Metasound::FFrontendGraph::FFrontendGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendGraph.h, строка 39 · prototype

```
UE_API Metasound::FFrontendGraph::FFrontendGraph(const FTopLevelAssetPath & InAssetPath,const FGuid & InInstanceID)
```

[Разбор связанной реализации](symbols-0685.md#sym-684217)

Комментарий исходника

```
FFrontendGraph constructor.

@parma InAssetPath - Path to this graph's asset.
@parma InInstanceID - ID of this graph.
```

<a id="sym-688185"></a>

## Metasound::FFrontendGraph::~FFrontendGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendGraph.h, строка 41 · prototype

```
Metasound::FFrontendGraph::~FFrontendGraph()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688186"></a>

## Metasound::FFrontendGraph::AddInputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendGraph.h, строка 51 · prototype

```
UE_API void Metasound::FFrontendGraph::AddInputNode(FGuid InNodeID,int32 InIndex,const FVertexName & InVertexName,TSharedPtr<const INode> InNode)
```

[Разбор связанной реализации](symbols-0685.md#sym-684218)

Комментарий исходника

```
Add an input node to this graph.

@param InNodeID - The NodeID related to the parent FMetasoundFrontendClass.
@param InIndex - The positional index for the input.
@param InVertexName - The key for the graph input vertex.
@param InNode - A shared pointer to an input node.
```

<a id="sym-688187"></a>

## Metasound::FFrontendGraph::AddOutputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendGraph.h, строка 64 · prototype

```
UE_API void Metasound::FFrontendGraph::AddOutputNode(FGuid InNodeID,int32 InIndex,const FVertexName & InVertexName,TSharedPtr<const INode> InNode)
```

[Разбор связанной реализации](symbols-0685.md#sym-684219)

Комментарий исходника

```
Add an output node to this graph.

@param InNodeID - The NodeID related to the parent FMetasoundFrontendClass.
@param InIndex - The positional index for the output.
@param InVertexName - The key for the graph output vertex.
@param InNode - A shared pointer to an output node.
```

<a id="sym-688188"></a>

## Metasound::FFrontendGraph::FindInputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendGraph.h, строка 76 · prototype

```
UE_API const INode * Metasound::FFrontendGraph::FindInputNode(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684220)

Комментарий исходника

```
Retrieve node by input index.

@param InIndex - The index of the requested input.

@return Pointer to the Node if it is stored on this graph. nullptr otherwise.
```

<a id="sym-688189"></a>

## Metasound::FFrontendGraph::FindOutputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendGraph.h, строка 85 · prototype

```
UE_API const INode * Metasound::FFrontendGraph::FindOutputNode(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684221)

Комментарий исходника

```
Retrieve node by output index.

@param InIndex - The index of the requested output.

@return Pointer to the Node if it is stored on this graph. nullptr otherwise.
```

<a id="sym-688190"></a>

## Metasound::Frontend::FGraphBuilder::CreateNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendGraphBuilder.h, строка 84 · prototype

```
UE_API TUniquePtr<INode> Metasound::Frontend::FGraphBuilder::CreateNode(const FCreateNodeParams & InParams)
```

[Разбор связанной реализации](symbols-0685.md#sym-684258)

Комментарий исходника

```
Create a INode from a document representation of the node. 

Note: This does not connect the node or place it in any graph.
```

<a id="sym-688191"></a>

## Metasound::Frontend::FGraphBuilder::CreateGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendGraphBuilder.h, строка 87 · prototype

```
UE_API TUniquePtr<FFrontendGraph> Metasound::Frontend::FGraphBuilder::CreateGraph(const FMetasoundFrontendDocument & InDocument,const FTopLevelAssetPath & InAssetPath,TArrayView<const FGuid> InPageOrder={ })
```

[Разбор связанной реализации](symbols-0685.md#sym-684261)

Комментарий исходника

```
Create a FFrontendGraph from a FMetasoundFrontendDocument.
```

<a id="sym-688192"></a>

## Metasound::Frontend::FGraphBuilder::CreateGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendGraphBuilder.h, строка 90 · prototype

```
UE_API TUniquePtr<FFrontendGraph> Metasound::Frontend::FGraphBuilder::CreateGraph(const FMetasoundFrontendDocument & InDocument,const Frontend::FProxyDataCache & InProxies,const FTopLevelAssetPath & InAssetPath,const FGuid InGraphId=Frontend::CreateLocallyUniqueId (),TArrayView<const FGuid> InPageOrder={ })
```

[Разбор связанной реализации](symbols-0685.md#sym-684263)

Комментарий исходника

```
Create a FFrontendGraph from a FMetasoundFrontendDocument retrieving proxies from a FProxyDataCache.
```

<a id="sym-688193"></a>

## Metasound::Frontend::FGraphBuilder::CreateGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendGraphBuilder.h, строка 98 · prototype

```
UE_API TUniquePtr<FFrontendGraph> Metasound::Frontend::FGraphBuilder::CreateGraph(const FMetasoundFrontendGraphClass & InGraph,const TArray<FMetasoundFrontendGraphClass> & InSubgraphs,const TArray<FMetasoundFrontendClass> & InDependencies,const FTopLevelAssetPath & InAssetPath,TArrayView<const FGuid> InPageOrder={ })
```

[Разбор связанной реализации](symbols-0685.md#sym-684262)

Комментарий исходника

```
Create a FFrontendGraph from a FMetasoundFrontendDocument and subobjects.
```

<a id="sym-688194"></a>

## Metasound::Frontend::FGraphBuilder::CreateGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendGraphBuilder.h, строка 106 · prototype

```
UE_API TUniquePtr<FFrontendGraph> Metasound::Frontend::FGraphBuilder::CreateGraph(const FMetasoundFrontendGraphClass & InGraph,const TArray<FMetasoundFrontendGraphClass> & InSubgraphs,const TArray<FMetasoundFrontendClass> & InDependencies,const Frontend::FProxyDataCache & InProxyDataCache,const FTopLevelAssetPath & InAssetPath,const FGuid InGraphId=Frontend::CreateLocallyUniqueId (),TArrayView<const FGuid> InPageOrder={ })
```

[Разбор связанной реализации](symbols-0685.md#sym-684259)

Комментарий исходника

```
Create a FFrontendGraph from a FMetasoundFrontendDocument and subobjects, retrieving proxies from a FProxyDataCache.
```

<a id="sym-688195"></a>

## Metasound::Frontend::FGraphBuilder::CreateGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendGraphBuilder.h, строка 117 · prototype

```
UE_API TUniquePtr<FFrontendGraph> Metasound::Frontend::FGraphBuilder::CreateGraph(const FMetasoundFrontendDocument & InDocument,const FString & InDebugAssetName,TArrayView<const FGuid> InPageOrder={ })
```

[Разбор связанной реализации](symbols-0685.md#sym-684264)

Комментарий исходника

```
DEPRECATED API BELOW
```

<a id="sym-688196"></a>

## Metasound::Frontend::FGraphBuilder::CreateGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendGraphBuilder.h, строка 120 · prototype

```
UE_API TUniquePtr<FFrontendGraph> Metasound::Frontend::FGraphBuilder::CreateGraph(const FMetasoundFrontendDocument & InDocument,const Frontend::FProxyDataCache & InProxies,const FString & InDebugAssetName,const FGuid InGraphId=Frontend::CreateLocallyUniqueId (),TArrayView<const FGuid> InPageOrder={ })
```

[Разбор связанной реализации](symbols-0685.md#sym-684265)

<a id="sym-688197"></a>

## Metasound::Frontend::FGraphBuilder::CreateGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendGraphBuilder.h, строка 128 · prototype

```
UE_API TUniquePtr<FFrontendGraph> Metasound::Frontend::FGraphBuilder::CreateGraph(const FMetasoundFrontendGraphClass & InGraph,const TArray<FMetasoundFrontendGraphClass> & InSubgraphs,const TArray<FMetasoundFrontendClass> & InDependencies,const FString & InDebugAssetName,TArrayView<const FGuid> InPageOrder={ })
```

[Разбор связанной реализации](symbols-0685.md#sym-684266)

<a id="sym-688198"></a>

## Metasound::Frontend::FGraphBuilder::CreateGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendGraphBuilder.h, строка 136 · prototype

```
UE_API TUniquePtr<FFrontendGraph> Metasound::Frontend::FGraphBuilder::CreateGraph(const FMetasoundFrontendGraphClass & InGraph,const TArray<FMetasoundFrontendGraphClass> & InSubgraphs,const TArray<FMetasoundFrontendClass> & InDependencies,const Frontend::FProxyDataCache & InProxyDataCache,const FString & InDebugAssetName,const FGuid InGraphId=Frontend::CreateLocallyUniqueId (),TArrayView<const FGuid> InPageOrder={ })
```

[Разбор связанной реализации](symbols-0685.md#sym-684267)

<a id="sym-688199"></a>

## Metasound::Frontend::FGraphLinter::DoesConnectionCauseLoop

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendGraphLinter.h, строка 28 · prototype

```
UE_API bool Metasound::Frontend::FGraphLinter::DoesConnectionCauseLoop(const IInputController & InInputController,const IOutputController & InOutputController)
```

[Разбор связанной реализации](symbols-0685.md#sym-684549)

Комментарий исходника

```
Returns true if connecting thing input and output controllers will cause
a loop in the graph. Returns false otherwise.
```

<a id="sym-688200"></a>

## Metasound::Frontend::FGraphLinter::IsReachableDownstream

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendGraphLinter.h, строка 32 · prototype

```
UE_API bool Metasound::Frontend::FGraphLinter::IsReachableDownstream(const INodeController & InFromNode,const INodeController & InToNode)
```

[Разбор связанной реализации](symbols-0685.md#sym-684551)

Комментарий исходника

```
Returns true if the FromNode can reach the ToNode by traversing the graph 
in the forward direction.
```

<a id="sym-688201"></a>

## Metasound::Frontend::FGraphLinter::IsReachableUpstream

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendGraphLinter.h, строка 37 · prototype

```
UE_API bool Metasound::Frontend::FGraphLinter::IsReachableUpstream(const INodeController & InFromNode,const INodeController & InToNode)
```

[Разбор связанной реализации](symbols-0685.md#sym-684553)

Комментарий исходника

```
Returns true if the FromNode can reach the ToNode by traversing the graph backwards
(aka by traversing the transpose graph).
```

<a id="sym-688202"></a>

## Metasound::Frontend::FGraphLinter::DepthFirstTraversal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendGraphLinter.h, строка 40 · prototype

```
UE_API void Metasound::Frontend::FGraphLinter::DepthFirstTraversal(const INodeController & Node,FDepthFirstVisitFunction Visit)
```

[Разбор связанной реализации](symbols-0685.md#sym-684554)

Комментарий исходника

```
Visits nodes using depth first traversals.
```

<a id="sym-688203"></a>

## FMetasoundFrontendLiteral::FMetasoundFrontendLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 78 · prototype

```
FMetasoundFrontendLiteral::FMetasoundFrontendLiteral()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688204"></a>

## FMetasoundFrontendLiteral::FMetasoundFrontendLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 80 · prototype

```
UE_API FMetasoundFrontendLiteral::FMetasoundFrontendLiteral(const Metasound::FLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0685.md#sym-684986)

<a id="sym-688205"></a>

## FMetasoundFrontendLiteral::FMetasoundFrontendLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 82 · prototype

```
UE_API FMetasoundFrontendLiteral::FMetasoundFrontendLiteral(const FAudioParameter & InParameter)
```

[Разбор связанной реализации](symbols-0685.md#sym-684987)

<a id="sym-688206"></a>

## FMetasoundFrontendLiteral::IsArray

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 109 · prototype

```
UE_API bool FMetasoundFrontendLiteral::IsArray() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684988)

Комментарий исходника

```
Returns true if the stored Type is an array type.
```

<a id="sym-688207"></a>

## FMetasoundFrontendLiteral::IsEqual

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 112 · prototype

```
UE_API bool FMetasoundFrontendLiteral::IsEqual(const FMetasoundFrontendLiteral & InOther) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684989)

Комментарий исходника

```
Returns whether the other literal is value equivalent
```

<a id="sym-688208"></a>

## FMetasoundFrontendLiteral::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 115 · prototype

```
UE_API bool FMetasoundFrontendLiteral::IsValid() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684990)

Комментарий исходника

```
Returns true if the literal is in a valid state (Type != EMetasoundFrontendLiteralType::Invalid)
```

<a id="sym-688209"></a>

## FMetasoundFrontendLiteral::TryGet

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 117 · prototype

```
UE_API bool FMetasoundFrontendLiteral::TryGet(UObject * & OutValue) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685005)

<a id="sym-688210"></a>

## FMetasoundFrontendLiteral::TryGet

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 118 · prototype

```
UE_API bool FMetasoundFrontendLiteral::TryGet(TArray<UObject * > & OutValue) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685006)

<a id="sym-688211"></a>

## FMetasoundFrontendLiteral::TryGet

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 120 · prototype

```
UE_API bool FMetasoundFrontendLiteral::TryGet(bool & OutValue) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685007)

<a id="sym-688212"></a>

## FMetasoundFrontendLiteral::TryGet

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 121 · prototype

```
UE_API bool FMetasoundFrontendLiteral::TryGet(TArray<bool> & OutValue) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685008)

<a id="sym-688213"></a>

## FMetasoundFrontendLiteral::TryGet

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 122 · prototype

```
UE_API bool FMetasoundFrontendLiteral::TryGet(int32 & OutValue) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685009)

<a id="sym-688214"></a>

## FMetasoundFrontendLiteral::TryGet

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 123 · prototype

```
UE_API bool FMetasoundFrontendLiteral::TryGet(TArray<int32> & OutValue) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685010)

<a id="sym-688215"></a>

## FMetasoundFrontendLiteral::TryGet

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 124 · prototype

```
UE_API bool FMetasoundFrontendLiteral::TryGet(float & OutValue) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685011)

<a id="sym-688216"></a>

## FMetasoundFrontendLiteral::TryGet

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 125 · prototype

```
UE_API bool FMetasoundFrontendLiteral::TryGet(TArray<float> & OutValue) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685012)

<a id="sym-688217"></a>

## FMetasoundFrontendLiteral::TryGet

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 126 · prototype

```
UE_API bool FMetasoundFrontendLiteral::TryGet(FString & OutValue) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685013)

<a id="sym-688218"></a>

## FMetasoundFrontendLiteral::TryGet

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 127 · prototype

```
UE_API bool FMetasoundFrontendLiteral::TryGet(TArray<FString> & OutValue) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685014)

<a id="sym-688219"></a>

## FMetasoundFrontendLiteral::SetType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 130 · prototype

```
UE_API void FMetasoundFrontendLiteral::SetType(EMetasoundFrontendLiteralType InType)
```

[Разбор связанной реализации](symbols-0686.md#sym-685004)

Комментарий исходника

```
Sets the literal to the given type and value to default;
```

<a id="sym-688220"></a>

## FMetasoundFrontendLiteral::Set

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 132 · prototype

```
UE_API void FMetasoundFrontendLiteral::Set(FDefault InValue)
```

[Разбор связанной реализации](symbols-0685.md#sym-684991)

<a id="sym-688221"></a>

## FMetasoundFrontendLiteral::Set

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 133 · prototype

```
UE_API void FMetasoundFrontendLiteral::Set(FDefaultArray InValue)
```

[Разбор связанной реализации](symbols-0685.md#sym-684992)

<a id="sym-688222"></a>

## FMetasoundFrontendLiteral::Set

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 134 · prototype

```
UE_API void FMetasoundFrontendLiteral::Set(bool InValue)
```

[Разбор связанной реализации](symbols-0685.md#sym-684993)

<a id="sym-688223"></a>

## FMetasoundFrontendLiteral::Set

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 135 · prototype

```
UE_API void FMetasoundFrontendLiteral::Set(TArray<bool> InValue)
```

[Разбор связанной реализации](symbols-0685.md#sym-684994)

<a id="sym-688224"></a>

## FMetasoundFrontendLiteral::Set

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 136 · prototype

```
UE_API void FMetasoundFrontendLiteral::Set(int32 InValue)
```

[Разбор связанной реализации](symbols-0685.md#sym-684995)

<a id="sym-688225"></a>

## FMetasoundFrontendLiteral::Set

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 137 · prototype

```
UE_API void FMetasoundFrontendLiteral::Set(TArray<int32> InValue)
```

[Разбор связанной реализации](symbols-0685.md#sym-684996)

<a id="sym-688226"></a>

## FMetasoundFrontendLiteral::Set

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 138 · prototype

```
UE_API void FMetasoundFrontendLiteral::Set(float InValue)
```

[Разбор связанной реализации](symbols-0685.md#sym-684997)

<a id="sym-688227"></a>

## FMetasoundFrontendLiteral::Set

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 139 · prototype

```
UE_API void FMetasoundFrontendLiteral::Set(TArray<float> InValue)
```

[Разбор связанной реализации](symbols-0685.md#sym-684998)

<a id="sym-688228"></a>

## FMetasoundFrontendLiteral::Set

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 140 · prototype

```
UE_API void FMetasoundFrontendLiteral::Set(FString InValue)
```

[Разбор связанной реализации](symbols-0685.md#sym-684999)

<a id="sym-688229"></a>

## FMetasoundFrontendLiteral::Set

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 141 · prototype

```
UE_API void FMetasoundFrontendLiteral::Set(TArray<FString> InValue)
```

[Разбор связанной реализации](symbols-0685.md#sym-685000)

<a id="sym-688230"></a>

## FMetasoundFrontendLiteral::Set

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 142 · prototype

```
UE_API void FMetasoundFrontendLiteral::Set(UObject * InValue)
```

[Разбор связанной реализации](symbols-0686.md#sym-685001)

<a id="sym-688231"></a>

## FMetasoundFrontendLiteral::Set

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 143 · prototype

```
UE_API void FMetasoundFrontendLiteral::Set(TArray<UObject * > InValue)
```

[Разбор связанной реализации](symbols-0686.md#sym-685002)

<a id="sym-688232"></a>

## FMetasoundFrontendLiteral::SetFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 145 · prototype

```
UE_API void FMetasoundFrontendLiteral::SetFromLiteral(const Metasound::FLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0686.md#sym-685003)

<a id="sym-688233"></a>

## FMetasoundFrontendLiteral::GetType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 147 · prototype

```
UE_API EMetasoundFrontendLiteralType FMetasoundFrontendLiteral::GetType() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685019)

<a id="sym-688234"></a>

## FMetasoundFrontendLiteral::GetArrayNum

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 150 · prototype

```
UE_API int32 FMetasoundFrontendLiteral::GetArrayNum() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685018)

Комментарий исходника

```
Get the number of array elements if this literal is an array type, otherwise return 0
```

<a id="sym-688235"></a>

## FMetasoundFrontendLiteral::ToLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 159 · prototype

```
UE_API Metasound::FLiteral FMetasoundFrontendLiteral::ToLiteral(const FName & InMetaSoundDataType,const Metasound::Frontend::IDataTypeRegistry * InDataTypeRegistry=nullptr,const Metasound::Frontend::FProxyDataCache * InProxyDataCache=nullptr) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685015)

Комментарий исходника

```
Return a Metasound::FLiteral representation of this object.

@param InMetaSoundDataType - The name of the MetaSound data type
@param InDataTypeRegistry - A pointer to an existing data type registry. If null, the data type registry will be retrieved within this function.
@param InProxyDataCache - A pointer to an existing proxy data cache. If not null, UObject proxies will be retrieved from the cache. If null, UObject proxies will be created in this function.

@returns An FLiteral. If the data type couldn't be found, or if the literal type was incompatible with the data type, then an invalid FLiteral is returned.
```

<a id="sym-688236"></a>

## FMetasoundFrontendLiteral::ToLiteralNoProxy

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 162 · prototype

```
UE_API Metasound::FLiteral FMetasoundFrontendLiteral::ToLiteralNoProxy() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685016)

Комментарий исходника

```
Return a Metasound::FLiteral representation of this object, excluding UObject proxies.
```

<a id="sym-688237"></a>

## FMetasoundFrontendLiteral::ToString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 165 · prototype

```
UE_API FString FMetasoundFrontendLiteral::ToString() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685017)

Комментарий исходника

```
Convert the value to a string for printing.
```

<a id="sym-688238"></a>

## FMetasoundFrontendLiteral::Clear

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 168 · prototype

```
UE_API void FMetasoundFrontendLiteral::Clear()
```

[Разбор связанной реализации](symbols-0686.md#sym-685020)

Комментарий исходника

```
Remove any stored data and set to an invalid state.
```

<a id="sym-688239"></a>

## FMetasoundFrontendLiteral::GetInvalid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 170 · prototype

```
UE_API FMetasoundFrontendLiteral FMetasoundFrontendLiteral::GetInvalid()
```

[Разбор связанной реализации](symbols-0686.md#sym-685021)

<a id="sym-688240"></a>

## operator ==

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 172 · function

```
bool operator ==(const FMetasoundFrontendLiteral & A,const FMetasoundFrontendLiteral & B)
```

Возвращает результат A.IsEqual с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает A.IsEqual(B)
```

<a id="sym-688241"></a>

## FMetasoundFrontendLiteral::Empty

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 179 · prototype

```
UE_API void FMetasoundFrontendLiteral::Empty()
```

[Разбор связанной реализации](symbols-0686.md#sym-685022)

Комментарий исходника

```
Remove all values.
```

<a id="sym-688242"></a>

## Metasound::Frontend::GetMetasoundFrontendLiteralType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 185 · prototype

```
UE_API EMetasoundFrontendLiteralType Metasound::Frontend::GetMetasoundFrontendLiteralType(ELiteralType InLiteralType)
```

[Разбор связанной реализации](symbols-0686.md#sym-685023)

Комментарий исходника

```
Convenience function to convert Metasound::ELiteralType to EMetasoundFrontendLiteralType.
```

<a id="sym-688243"></a>

## Metasound::Frontend::GetMetasoundLiteralType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 188 · prototype

```
UE_API ELiteralType Metasound::Frontend::GetMetasoundLiteralType(EMetasoundFrontendLiteralType InLiteralType)
```

[Разбор связанной реализации](symbols-0686.md#sym-685024)

Комментарий исходника

```
Convenience function to convert EMetasoundFrontendLiteralType to Metasound::ELiteralType.
```

<a id="sym-688244"></a>

## Metasound::Frontend::MakeFrontendLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 191 · function

```
FMetasoundFrontendLiteral Metasound::Frontend::MakeFrontendLiteral(ArgTypes &&...InArgs)
```

AST · строки 191–208

```
193 Объявляет — FMetasoundFrontendLiteral Value;
194 Если (sizeof...(InArgs) == 0)
196   Вызывает Value.Set(FMetasoundFrontendLiteral::FDefault{ })
198 Иначе
198   Если (sizeof...(InArgs) == 1)
200     Вызывает Value.Set(Forward<ArgTypes>(InArgs)...)
202   Иначе
204     Операция — static_assert(sizeof...(InArgs) <= 1, "MakeFrontendLiteral: Invalid num arguments");
207 Возвращает Value
```

<a id="sym-688245"></a>

## Metasound::Frontend::MakeFrontendLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 211 · function

```
FMetasoundFrontendLiteral Metasound::Frontend::MakeFrontendLiteral(TConstArrayView<TObjectPtr<ObjectType>> ObjectPtrs)
```

AST · строки 211–220

```
213 Объявляет — TArray<UObject*> Objects;
214 Объявляет — auto ObjPtrToPtr = [](const TObjectPtr<ObjectType> Obj) { return Obj.Get(); };
215 Вызывает Algo::Transform(ObjectPtrs, Objects, ObjPtrToPtr)
217 Объявляет — FMetasoundFrontendLiteral Value;
218 Вызывает Value.Set(MoveTemp(Objects))
219 Возвращает Value
```

<a id="sym-688246"></a>

## Metasound::Frontend::MakeFrontendLiteral::__anon7e089be80102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendLiteral.h, строка 214 · function

```
Metasound::Frontend::MakeFrontendLiteral::__anon7e089be80102(const TObjectPtr<ObjectType> Obj)
```

Лямбда AST · строки 214–214

```
214 Захват лямбды — []
214 Возвращает Obj.Get()
```

<a id="sym-688247"></a>

## Metasound::Frontend::RegistrationPrivate::FRegistrationAction::FRegistrationAction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendModuleRegistrationMacros.h, строка 92 · prototype

```
UE_API Metasound::Frontend::RegistrationPrivate::FRegistrationAction::FRegistrationAction(FRegistrationAction * & InOutHead,FRegistrationFunction InRegister,FRegistrationFunction InUnregister)
```

[Разбор связанной реализации](symbols-0686.md#sym-685025)

<a id="sym-688248"></a>

## Metasound::Frontend::RegistrationPrivate::FRegistrationAction::FRegistrationAction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendModuleRegistrationMacros.h, строка 97 · function

```
Metasound::Frontend::RegistrationPrivate::FRegistrationAction::FRegistrationAction(FRegistrationAction * & InOutHead,FRegistrationFunction InRegister,FRegistrationFunction InUnregister,const TCHAR (& NameLiteral)[N])
```

AST · строки 97–101

```
98 Инициализирует — : FRegistrationAction(InOutHead, InRegister, InUnregister)
100 Записывает в Name значение NameLiteral
```

<a id="sym-688249"></a>

## Metasound::Frontend::RegistrationPrivate::FRegistrationListBase::RegisterAll

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendModuleRegistrationMacros.h, строка 119 · prototype

```
UE_API void Metasound::Frontend::RegistrationPrivate::FRegistrationListBase::RegisterAll(const FModuleInfo & InOwningModuleInfo,FRegistrationAction * Head)
```

Комментарий исходника

```
Calls "Register" all FRegistrationActions in the linked list beginning with the provided Head.
```

<a id="sym-688250"></a>

## Metasound::Frontend::RegistrationPrivate::FRegistrationListBase::UnregisterAll

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendModuleRegistrationMacros.h, строка 121 · prototype

```
UE_API void Metasound::Frontend::RegistrationPrivate::FRegistrationListBase::UnregisterAll(const FModuleInfo & InOwningModuleInfo,FRegistrationAction * Head)
```

[Разбор связанной реализации](symbols-0686.md#sym-685027)

Комментарий исходника

```
Calls "Unregister" all FRegistrationActions in the linked list beginning with the provided Head.
```

<a id="sym-688251"></a>

## Metasound::Frontend::RegistrationPrivate::FGlobalRegistrationList::GetHeadAction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendModuleRegistrationMacros.h, строка 163 · prototype

```
UE_API FRegistrationAction * & Metasound::Frontend::RegistrationPrivate::FGlobalRegistrationList::GetHeadAction()
```

[Разбор связанной реализации](symbols-0686.md#sym-685028)

<a id="sym-688252"></a>

## Metasound::Frontend::RegistrationPrivate::FGlobalRegistrationList::GetHeadAction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendModuleRegistrationMacros.h, строка 165 · prototype

```
UE_API FRegistrationAction * & Metasound::Frontend::RegistrationPrivate::FGlobalRegistrationList::GetHeadAction()
```

[Разбор связанной реализации](symbols-0686.md#sym-685028)

<a id="sym-688253"></a>

## Metasound::Frontend::RegistrationPrivate::FGlobalRegistrationList::GetRegisterTailAction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendModuleRegistrationMacros.h, строка 169 · prototype

```
FRegistrationAction * & Metasound::Frontend::RegistrationPrivate::FGlobalRegistrationList::GetRegisterTailAction()
```

[Разбор связанной реализации](symbols-0686.md#sym-685031)

Комментарий исходника

```
Used internally to do incremental registration on a global list.
```

<a id="sym-688254"></a>

## Metasound::Frontend::RegistrationPrivate::FGlobalRegistrationList::RegisterAll

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendModuleRegistrationMacros.h, строка 171 · prototype

```
UE_API void Metasound::Frontend::RegistrationPrivate::FGlobalRegistrationList::RegisterAll(const FModuleInfo & InOwningModuleInfo,FRegistrationAction * Head)
```

[Разбор связанной реализации](symbols-0686.md#sym-685029)

<a id="sym-688255"></a>

## Metasound::Frontend::RegistrationPrivate::FGlobalRegistrationList::UnregisterAll

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendModuleRegistrationMacros.h, строка 172 · prototype

```
UE_API void Metasound::Frontend::RegistrationPrivate::FGlobalRegistrationList::UnregisterAll(const FModuleInfo & InOwningModuleInfo,FRegistrationAction * Head)
```

[Разбор связанной реализации](symbols-0686.md#sym-685030)

<a id="sym-688256"></a>

## Metasound::Frontend::INodeClassRegistryEntry::~INodeClassRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 43 · prototype

```
Metasound::Frontend::INodeClassRegistryEntry::~INodeClassRegistryEntry()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688257"></a>

## Metasound::Frontend::INodeClassRegistryEntry::GetClassInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 46 · function

```
const FNodeClassInfo & Metasound::Frontend::INodeClassRegistryEntry::GetClassInfo() const
```

Возвращает результат FNodeClassInfo::GetInvalid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 46–46

```
46 Возвращает FNodeClassInfo::GetInvalid()
```

<a id="sym-688258"></a>

## Metasound::Frontend::INodeClassRegistryEntry::CreateNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 49 · prototype

```
TUniquePtr<INode> Metasound::Frontend::INodeClassRegistryEntry::CreateNode(FNodeData) const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688259"></a>

## Metasound::Frontend::INodeClassRegistryEntry::GetFrontendClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 52 · prototype

```
const FMetasoundFrontendClass & Metasound::Frontend::INodeClassRegistryEntry::GetFrontendClass() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688260"></a>

## Metasound::Frontend::INodeClassRegistryEntry::Clone

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 56 · function

```
TUniquePtr<INodeClassRegistryEntry> Metasound::Frontend::INodeClassRegistryEntry::Clone() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 56–56

```
56 Возвращает nullptr
```

<a id="sym-688261"></a>

## Metasound::Frontend::INodeClassRegistryEntry::GetImplementedInterfaces

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 62 · prototype

```
const TSet<FMetasoundFrontendVersion> * Metasound::Frontend::INodeClassRegistryEntry::GetImplementedInterfaces() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688262"></a>

## Metasound::Frontend::INodeClassRegistryEntry::GetDefaultVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 64 · prototype

```
FVertexInterface Metasound::Frontend::INodeClassRegistryEntry::GetDefaultVertexInterface() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688263"></a>

## Metasound::Frontend::INodeClassRegistryEntry::GetClassInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 68 · prototype

```
const FClassInterface & Metasound::Frontend::INodeClassRegistryEntry::GetClassInterface() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688264"></a>

## Metasound::Frontend::INodeClassRegistryEntry::IsNative

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 72 · function

```
bool Metasound::Frontend::INodeClassRegistryEntry::IsNative() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 72–72

```
72 Возвращает false
```

<a id="sym-688265"></a>

## Metasound::Frontend::INodeClassRegistryEntry::CreateFrontendNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 76 · prototype

```
TInstancedStruct<FMetaSoundFrontendNodeConfiguration> Metasound::Frontend::INodeClassRegistryEntry::CreateFrontendNodeConfiguration() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685044)

<a id="sym-688266"></a>

## Metasound::Frontend::INodeClassRegistryEntry::CreateFrontendNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 78 · prototype

```
UE_API TInstancedStruct<FMetaSoundFrontendNodeConfiguration> Metasound::Frontend::INodeClassRegistryEntry::CreateFrontendNodeConfiguration() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685044)

<a id="sym-688267"></a>

## Metasound::Frontend::INodeClassRegistryEntry::IsCompatibleNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 81 · prototype

```
bool Metasound::Frontend::INodeClassRegistryEntry::IsCompatibleNodeConfiguration(TConstStructView<FMetaSoundFrontendNodeConfiguration> InNodeConfiguration) const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688268"></a>

## Metasound::Frontend::INodeClassRegistryEntry::GetPluginName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 85 · prototype

```
UE_API FName Metasound::Frontend::INodeClassRegistryEntry::GetPluginName() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685045)

Комментарий исходника

```
Name of the plugin registering this node.
```

<a id="sym-688269"></a>

## Metasound::Frontend::INodeClassRegistryEntry::GetModuleName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 88 · prototype

```
UE_API FName Metasound::Frontend::INodeClassRegistryEntry::GetModuleName() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685046)

Комментарий исходника

```
Name of the module registering this node.
```

<a id="sym-688270"></a>

## Metasound::Frontend::FConverterNodeClassRegistryKey::operator ==

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 102 · function

```
bool Metasound::Frontend::FConverterNodeClassRegistryKey::operator ==(const FConverterNodeClassRegistryKey & Other) const
```

AST · строки 102–105

```
104 Возвращает FromDataType == Other.FromDataType && ToDataType == Other.ToDataType
```

<a id="sym-688271"></a>

## Metasound::Frontend::GetTypeHash

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 107 · function

```
uint32 Metasound::Frontend::GetTypeHash(const FConverterNodeClassRegistryKey & InKey)
```

AST · строки 107–110

```
109 Возвращает HashCombine(GetTypeHash(InKey.FromDataType), GetTypeHash(InKey.ToDataType))
```

<a id="sym-688272"></a>

## Metasound::Frontend::FConverterNodeClassInfo::operator ==

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 125 · function

```
bool Metasound::Frontend::FConverterNodeClassInfo::operator ==(const FConverterNodeClassInfo & Other) const
```

Результат определяет оператор == для левого операнда NodeKey и правого операнда Other.NodeKey.

AST · строки 125–128

```
127 Возвращает NodeKey == Other.NodeKey
```

<a id="sym-688273"></a>

## Metasound::Frontend::FNodeClassRegistryTransaction::LexToString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 156 · function

```
FString Metasound::Frontend::FNodeClassRegistryTransaction::LexToString(ETransactionType InTransactionType)
```

AST · строки 156–193

```
158 Объявляет — using namespace Metasound;
160 Выбор ветви — switch (InTransactionType)
162   Ветка ETransactionType::NodeRegistration
164     Возвращает TEXT("Node Registration")
167   Ветка ETransactionType::NodeUnregistration
169     Возвращает TEXT("Node Unregistration")
172   Ветка ETransactionType::NodeMigrationRegistration
174     Возвращает TEXT("Node Migration Registration")
177   Ветка ETransactionType::NodeMigrationUnregistration
179     Возвращает TEXT("Node Migration Unregistration")
182   Ветка ETransactionType::Invalid
184     Возвращает TEXT("Invalid")
187   Ветка default
189     Вызывает checkNoEntry()
190     Возвращает TEXT("")
```

<a id="sym-688274"></a>

## Metasound::Frontend::FNodeClassRegistryTransaction::FNodeClassRegistryTransaction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 196 · prototype

```
UE_API Metasound::Frontend::FNodeClassRegistryTransaction::FNodeClassRegistryTransaction(ETransactionType InType,const FNodeClassInfo & InNodeClassInfo,FTimeType InTimestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-688275"></a>

## Metasound::Frontend::FNodeClassRegistryTransaction::FNodeClassRegistryTransaction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 198 · prototype

```
UE_API Metasound::Frontend::FNodeClassRegistryTransaction::FNodeClassRegistryTransaction(ETransactionType InType,FNodeClassRegistryKey InRegistryKey,FTimeType InTimestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-688276"></a>

## Metasound::Frontend::FNodeClassRegistryTransaction::GetTransactionType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 200 · prototype

```
UE_API ETransactionType Metasound::Frontend::FNodeClassRegistryTransaction::GetTransactionType() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685049)

<a id="sym-688277"></a>

## Metasound::Frontend::FNodeClassRegistryTransaction::GetNodeClassInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 203 · prototype

```
UE_API const FNodeClassInfo & Metasound::Frontend::FNodeClassRegistryTransaction::GetNodeClassInfo() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685050)

<a id="sym-688278"></a>

## Metasound::Frontend::FNodeClassRegistryTransaction::GetNodeRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 205 · prototype

```
UE_API FNodeClassRegistryKey Metasound::Frontend::FNodeClassRegistryTransaction::GetNodeRegistryKey() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685051)

<a id="sym-688279"></a>

## Metasound::Frontend::FNodeClassRegistryTransaction::GetTimestamp

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 206 · prototype

```
UE_API FTimeType Metasound::Frontend::FNodeClassRegistryTransaction::GetTimestamp() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685052)

<a id="sym-688280"></a>

## Metasound::Frontend::NodeClassRegistryKey::IsEqual

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 219 · prototype

```
bool Metasound::Frontend::NodeClassRegistryKey::IsEqual(const FMetasoundFrontendClassMetadata & InLHS,const FMetasoundFrontendClassMetadata & InRHS)
```

[Разбор связанной реализации](symbols-0686.md#sym-685057)

Комментарий исходника

```
Returns true if the class metadata represent the same entry in the node registry.
```

<a id="sym-688281"></a>

## Metasound::Frontend::NodeClassRegistryKey::IsEqual

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 222 · prototype

```
bool Metasound::Frontend::NodeClassRegistryKey::IsEqual(const FNodeClassInfo & InLHS,const FMetasoundFrontendClassMetadata & InRHS)
```

[Разбор связанной реализации](symbols-0686.md#sym-685058)

Комментарий исходника

```
Returns true if the class info and class metadata represent the same entry in the node registry.
```

<a id="sym-688282"></a>

## Metasound::Frontend::INodeClassRegistry::IObjectReferencer::~IObjectReferencer

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 240 · prototype

```
Metasound::Frontend::INodeClassRegistry::IObjectReferencer::~IObjectReferencer()
```

Явное объявление · строки 240–240

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688283"></a>

## Metasound::Frontend::INodeClassRegistry::IObjectReferencer::AddObject

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 243 · prototype

```
void Metasound::Frontend::INodeClassRegistry::IObjectReferencer::AddObject(UObject * InObject)
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688284"></a>

## Metasound::Frontend::INodeClassRegistry::IObjectReferencer::RemoveObject

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 246 · prototype

```
void Metasound::Frontend::INodeClassRegistry::IObjectReferencer::RemoveObject(UObject * InObject)
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688285"></a>

## Metasound::Frontend::INodeClassRegistry::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 250 · prototype

```
UE_API INodeClassRegistry * Metasound::Frontend::INodeClassRegistry::Get()
```

[Разбор связанной реализации](symbols-0686.md#sym-685136)

<a id="sym-688286"></a>

## Metasound::Frontend::INodeClassRegistry::GetChecked

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 251 · prototype

```
UE_API INodeClassRegistry & Metasound::Frontend::INodeClassRegistry::GetChecked()
```

[Разбор связанной реализации](symbols-0686.md#sym-685137)

<a id="sym-688287"></a>

## Metasound::Frontend::INodeClassRegistry::ShutdownMetasoundFrontend

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 254 · prototype

```
UE_API void Metasound::Frontend::INodeClassRegistry::ShutdownMetasoundFrontend()
```

[Разбор связанной реализации](symbols-0686.md#sym-685138)

<a id="sym-688288"></a>

## Metasound::Frontend::INodeClassRegistry::GetFrontendClassFromRegistered

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 257 · prototype

```
UE_API bool Metasound::Frontend::INodeClassRegistry::GetFrontendClassFromRegistered(const FNodeClassRegistryKey & InKey,FMetasoundFrontendClass & OutClass)
```

[Разбор связанной реализации](symbols-0686.md#sym-685139)

<a id="sym-688289"></a>

## Metasound::Frontend::INodeClassRegistry::GetInputNodeRegistryKeyForDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 259 · prototype

```
UE_API bool Metasound::Frontend::INodeClassRegistry::GetInputNodeRegistryKeyForDataType(const FName & InDataTypeName,const EMetasoundFrontendVertexAccessType InAccessType,FNodeClassRegistryKey & OutKey)
```

[Разбор связанной реализации](symbols-0686.md#sym-685140)

<a id="sym-688290"></a>

## Metasound::Frontend::INodeClassRegistry::GetVariableNodeRegistryKeyForDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 260 · prototype

```
UE_API bool Metasound::Frontend::INodeClassRegistry::GetVariableNodeRegistryKeyForDataType(const FName & InDataTypeName,FNodeClassRegistryKey & OutKey)
```

[Разбор связанной реализации](symbols-0686.md#sym-685141)

<a id="sym-688291"></a>

## Metasound::Frontend::INodeClassRegistry::GetOutputNodeRegistryKeyForDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 261 · prototype

```
UE_API bool Metasound::Frontend::INodeClassRegistry::GetOutputNodeRegistryKeyForDataType(const FName & InDataTypeName,const EMetasoundFrontendVertexAccessType InAccessType,FNodeClassRegistryKey & OutKey)
```

[Разбор связанной реализации](symbols-0686.md#sym-685142)

<a id="sym-688292"></a>

## Metasound::Frontend::INodeClassRegistry::INodeClassRegistry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 264 · prototype

```
Metasound::Frontend::INodeClassRegistry::INodeClassRegistry()
```

Явное объявление · строки 264–264

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688293"></a>

## Metasound::Frontend::INodeClassRegistry::~INodeClassRegistry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 266 · prototype

```
Metasound::Frontend::INodeClassRegistry::~INodeClassRegistry()
```

Явное объявление · строки 266–266

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688294"></a>

## Metasound::Frontend::INodeClassRegistry::INodeClassRegistry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 268 · prototype

```
Metasound::Frontend::INodeClassRegistry::INodeClassRegistry(const INodeClassRegistry &)
```

Явное объявление · строки 268–268

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-688295"></a>

## Metasound::Frontend::INodeClassRegistry::operator =

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 269 · prototype

```
INodeClassRegistry & Metasound::Frontend::INodeClassRegistry::operator =(const INodeClassRegistry &)
```

Явное объявление · строки 269–269

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-688296"></a>

## Metasound::Frontend::INodeClassRegistry::EnqueueInitCommand

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 274 · prototype

```
bool Metasound::Frontend::INodeClassRegistry::EnqueueInitCommand(TUniqueFunction<void ()> && InFunc)
```

Явное объявление · строки 274–274

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688297"></a>

## Metasound::Frontend::INodeClassRegistry::SetObjectReferencer

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 276 · prototype

```
void Metasound::Frontend::INodeClassRegistry::SetObjectReferencer(TUniquePtr<IObjectReferencer> InReferencer)
```

Явное объявление · строки 276–276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688298"></a>

## Metasound::Frontend::INodeClassRegistry::RegisterPendingNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 280 · prototype

```
void Metasound::Frontend::INodeClassRegistry::RegisterPendingNodes()
```

Явное объявление · строки 280–280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688299"></a>

## Metasound::Frontend::INodeClassRegistry::WaitForAsyncGraphRegistration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 283 · prototype

```
void Metasound::Frontend::INodeClassRegistry::WaitForAsyncGraphRegistration(const FGraphRegistryKey & InRegistryKey) const
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688300"></a>

## Metasound::Frontend::INodeClassRegistry::GetGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 288 · prototype

```
TSharedPtr<const Metasound::FGraph> Metasound::Frontend::INodeClassRegistry::GetGraph(const FGraphRegistryKey & InRegistryKey) const
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688301"></a>

## Metasound::Frontend::INodeClassRegistry::RegisterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 298 · prototype

```
FNodeClassRegistryKey Metasound::Frontend::INodeClassRegistry::RegisterNode(TUniquePtr<INodeClassRegistryEntry> && InEntry)
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688302"></a>

## Metasound::Frontend::INodeClassRegistry::UnregisterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 306 · prototype

```
bool Metasound::Frontend::INodeClassRegistry::UnregisterNode(const FNodeClassRegistryKey & InKey)
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688303"></a>

## Metasound::Frontend::INodeClassRegistry::RegisterNodeMigration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 310 · prototype

```
bool Metasound::Frontend::INodeClassRegistry::RegisterNodeMigration(const FNodeMigrationInfo & InMigrationInfo)
```

Явное объявление · строки 310–310

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688304"></a>

## Metasound::Frontend::INodeClassRegistry::UnregisterNodeMigration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 313 · prototype

```
bool Metasound::Frontend::INodeClassRegistry::UnregisterNodeMigration(const FNodeMigrationInfo & InMigrationInfo)
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688305"></a>

## Metasound::Frontend::INodeClassRegistry::GetOwningPluginName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 316 · prototype

```
FName Metasound::Frontend::INodeClassRegistry::GetOwningPluginName(const FNodeClassRegistryKey & InKey) const
```

Явное объявление · строки 316–316

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688306"></a>

## Metasound::Frontend::INodeClassRegistry::GetOwningModuleName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 319 · prototype

```
FName Metasound::Frontend::INodeClassRegistry::GetOwningModuleName(const FNodeClassRegistryKey & InKey) const
```

Явное объявление · строки 319–319

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688307"></a>

## Metasound::Frontend::INodeClassRegistry::IsNodeRegistered

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 323 · prototype

```
bool Metasound::Frontend::INodeClassRegistry::IsNodeRegistered(const FNodeClassRegistryKey & InKey) const
```

Явное объявление · строки 323–323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688308"></a>

## Metasound::Frontend::INodeClassRegistry::IsGraphRegistered

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 326 · prototype

```
bool Metasound::Frontend::INodeClassRegistry::IsGraphRegistered(const FGraphRegistryKey & InKey) const
```

Явное объявление · строки 326–326

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688309"></a>

## Metasound::Frontend::INodeClassRegistry::IsNodeNative

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 330 · function

```
bool Metasound::Frontend::INodeClassRegistry::IsNodeNative(const FNodeClassRegistryKey & InKey) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 330–330

```
330 Возвращает false
```

<a id="sym-688310"></a>

## Metasound::Frontend::INodeClassRegistry::IterateRegistry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 334 · prototype

```
void Metasound::Frontend::INodeClassRegistry::IterateRegistry(FIterateMetasoundFrontendClassFunction InIterFunc,EMetasoundFrontendClassType InClassType=EMetasoundFrontendClassType::Invalid) const
```

Явное объявление · строки 334–334

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688311"></a>

## Metasound::Frontend::INodeClassRegistry::FindDefaultVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 340 · prototype

```
bool Metasound::Frontend::INodeClassRegistry::FindDefaultVertexInterface(const FNodeClassRegistryKey & InKey,FVertexInterface & OutVertexInterface) const
```

Явное объявление · строки 340–340

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688312"></a>

## Metasound::Frontend::INodeClassRegistry::FindClassInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 344 · prototype

```
bool Metasound::Frontend::INodeClassRegistry::FindClassInterface(const FNodeClassRegistryKey & InKey,FClassInterface & OutClassInterface) const
```

Явное объявление · строки 344–344

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688313"></a>

## Metasound::Frontend::INodeClassRegistry::FindFrontendClassFromRegistered

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 346 · prototype

```
bool Metasound::Frontend::INodeClassRegistry::FindFrontendClassFromRegistered(const FNodeClassRegistryKey & InKey,FMetasoundFrontendClass & OutClass) const
```

Явное объявление · строки 346–346

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688314"></a>

## Metasound::Frontend::INodeClassRegistry::IsCompatibleNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 349 · prototype

```
bool Metasound::Frontend::INodeClassRegistry::IsCompatibleNodeConfiguration(const FNodeClassRegistryKey & InKey,TConstStructView<FMetaSoundFrontendNodeConfiguration> InNodeConfiguration) const
```

Явное объявление · строки 349–349

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688315"></a>

## Metasound::Frontend::INodeClassRegistry::CreateFrontendNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 352 · prototype

```
TInstancedStruct<FMetaSoundFrontendNodeConfiguration> Metasound::Frontend::INodeClassRegistry::CreateFrontendNodeConfiguration(const FNodeClassRegistryKey & InKey) const
```

Явное объявление · строки 352–352

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688316"></a>

## Metasound::Frontend::INodeClassRegistry::FindImplementedInterfacesFromRegistered

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 354 · prototype

```
bool Metasound::Frontend::INodeClassRegistry::FindImplementedInterfacesFromRegistered(const FNodeClassRegistryKey & InKey,TSet<FMetasoundFrontendVersion> & OutInterfaceVersions) const
```

Явное объявление · строки 354–354

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688317"></a>

## Metasound::Frontend::INodeClassRegistry::FindInputNodeRegistryKeyForDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 356 · prototype

```
bool Metasound::Frontend::INodeClassRegistry::FindInputNodeRegistryKeyForDataType(const FName & InDataTypeName,const EMetasoundFrontendVertexAccessType InAccessType,FNodeClassRegistryKey & OutKey)
```

Явное объявление · строки 356–356

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688318"></a>

## Metasound::Frontend::INodeClassRegistry::FindVariableNodeRegistryKeyForDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 357 · prototype

```
bool Metasound::Frontend::INodeClassRegistry::FindVariableNodeRegistryKeyForDataType(const FName & InDataTypeName,FNodeClassRegistryKey & OutKey)
```

Явное объявление · строки 357–357

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688319"></a>

## Metasound::Frontend::INodeClassRegistry::FindOutputNodeRegistryKeyForDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 358 · prototype

```
bool Metasound::Frontend::INodeClassRegistry::FindOutputNodeRegistryKeyForDataType(const FName & InDataTypeName,const EMetasoundFrontendVertexAccessType InAccessType,FNodeClassRegistryKey & OutKey)
```

Явное объявление · строки 358–358

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688320"></a>

## Metasound::Frontend::INodeClassRegistry::CreateNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 364 · prototype

```
TUniquePtr<Metasound::INode> Metasound::Frontend::INodeClassRegistry::CreateNode(const FNodeClassRegistryKey & InKey,Metasound::FNodeData) const
```

Явное объявление · строки 364–364

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688321"></a>

## Metasound::Frontend::INodeClassRegistry::RegisterConversionNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 372 · prototype

```
bool Metasound::Frontend::INodeClassRegistry::RegisterConversionNode(const FConverterNodeClassRegistryKey & InConversionKey,const FConverterNodeClassInfo & InNodeInfo)
```

Явное объявление · строки 372–372

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688322"></a>

## Metasound::Frontend::INodeClassRegistry::UnregisterConversionNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 375 · prototype

```
bool Metasound::Frontend::INodeClassRegistry::UnregisterConversionNode(const FConverterNodeClassRegistryKey & InConversionKey,const FNodeClassRegistryKey & InNodeKey)
```

Явное объявление · строки 375–375

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688323"></a>

## Metasound::Frontend::INodeClassRegistry::GetPossibleConverterNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 379 · prototype

```
TArray<FConverterNodeClassInfo> Metasound::Frontend::INodeClassRegistry::GetPossibleConverterNodes(const FName & FromDataType,const FName & ToDataType)
```

Явное объявление · строки 379–379

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688324"></a>

## Metasound::Frontend::INodeClassRegistry::RegisterCustomNodeUpdateTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 387 · prototype

```
PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS UE_EXPERIMENTAL (5.7,"Node update transforms are experimental")void Metasound::Frontend::INodeClassRegistry::RegisterCustomNodeUpdateTransform(const FMetasoundFrontendClassName & ClassName,int32 MajorVersion,const TSharedRef<const FBaseNodeUpdateTransform> & InTransform)
```

Явное объявление · строки 387–387

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688325"></a>

## Metasound::Frontend::INodeClassRegistry::UnregisterCustomNodeUpdateTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 391 · prototype

```
UE_EXPERIMENTAL (5.7,"Node update transforms are experimental")bool Metasound::Frontend::INodeClassRegistry::UnregisterCustomNodeUpdateTransform(const FMetasoundFrontendClassName & ClassName,int32 MajorVersion)
```

Явное объявление · строки 391–391

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688326"></a>

## Metasound::Frontend::INodeClassRegistry::FindCustomNodeUpdateTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeClassRegistry.h, строка 394 · prototype

```
UE_EXPERIMENTAL (5.7,"Node update transforms are experimental")const TSharedPtr<const FBaseNodeUpdateTransform> Metasound::Frontend::INodeClassRegistry::FindCustomNodeUpdateTransform(const FMetasoundFrontendClassName & ClassName,int32 MajorVersion) const
```

Явное объявление · строки 394–394

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688327"></a>

## Metasound::Frontend::FNodeMigrationInfo::ToString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeMigration.h, строка 34 · prototype

```
UE_API FString Metasound::Frontend::FNodeMigrationInfo::ToString() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685465)

<a id="sym-688328"></a>

## Metasound::Frontend::INodeTemplateTransform::~INodeTemplateTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 110 · prototype

```
Metasound::Frontend::INodeTemplateTransform::~INodeTemplateTransform()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688329"></a>

## Metasound::Frontend::INodeTemplateTransform::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 113 · prototype

```
bool Metasound::Frontend::INodeTemplateTransform::Transform(const FGuid & InPageID,const FGuid & InNodeID,FMetaSoundFrontendDocumentBuilder & OutBuilder) const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688330"></a>

## Metasound::Frontend::INodeTemplate::GenerateNodeInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 124 · prototype

```
FMetasoundFrontendNodeInterface Metasound::Frontend::INodeTemplate::GenerateNodeInterface(FNodeTemplateGenerateInterfaceParams InParams) const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688331"></a>

## Metasound::Frontend::INodeTemplate::~INodeTemplate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 126 · prototype

```
Metasound::Frontend::INodeTemplate::~INodeTemplate()
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688332"></a>

## Metasound::Frontend::INodeTemplate::FindNodeClassInputDefaults

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 128 · prototype

```
const TArray<FMetasoundFrontendClassInputDefault> * Metasound::Frontend::INodeTemplate::FindNodeClassInputDefaults(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,FName VertexName) const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688333"></a>

## Metasound::Frontend::INodeTemplate::GetClassName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 135 · prototype

```
const FMetasoundFrontendClassName & Metasound::Frontend::INodeTemplate::GetClassName() const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688334"></a>

## Metasound::Frontend::INodeTemplate::CreateFrontendTemplateNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 138 · prototype

```
TInstancedStruct<FMetaSoundFrontendTemplateNodeConfiguration> Metasound::Frontend::INodeTemplate::CreateFrontendTemplateNodeConfiguration() const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688335"></a>

## Metasound::Frontend::INodeTemplate::GetNodeDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 141 · prototype

```
FText Metasound::Frontend::INodeTemplate::GetNodeDisplayName(const IMetaSoundDocumentInterface & Interface,const FGuid & InPageID,const FGuid & InNodeID) const
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688336"></a>

## Metasound::Frontend::INodeTemplate::GetInputVertexDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 143 · prototype

```
FText Metasound::Frontend::INodeTemplate::GetInputVertexDisplayName(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,FName InputName) const
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688337"></a>

## Metasound::Frontend::INodeTemplate::GetOutputVertexDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 145 · prototype

```
FText Metasound::Frontend::INodeTemplate::GetOutputVertexDisplayName(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,FName OutputName) const
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688338"></a>

## Metasound::Frontend::INodeTemplate::ResolveMemberDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 147 · prototype

```
UE_API FText Metasound::Frontend::INodeTemplate::ResolveMemberDisplayName(FName VertexName,FText DisplayName,bool bIncludeNamespace)
```

[Разбор связанной реализации](symbols-0686.md#sym-685466)

<a id="sym-688339"></a>

## Metasound::Frontend::INodeTemplate::GenerateNodeTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 151 · prototype

```
TUniquePtr<INodeTemplateTransform> Metasound::Frontend::INodeTemplate::GenerateNodeTransform() const
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688340"></a>

## Metasound::Frontend::INodeTemplate::GetFrontendClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 154 · prototype

```
const FMetasoundFrontendClass & Metasound::Frontend::INodeTemplate::GetFrontendClass() const
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688341"></a>

## Metasound::Frontend::INodeTemplate::GetNodeInputAccessType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 157 · prototype

```
EMetasoundFrontendVertexAccessType Metasound::Frontend::INodeTemplate::GetNodeInputAccessType(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,const FGuid & InVertexID) const
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688342"></a>

## Metasound::Frontend::INodeTemplate::GetNodeOutputAccessType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 160 · prototype

```
EMetasoundFrontendVertexAccessType Metasound::Frontend::INodeTemplate::GetNodeOutputAccessType(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,const FGuid & InVertexID) const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688343"></a>

## Metasound::Frontend::INodeTemplate::GetVersionNumber

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 163 · prototype

```
const FMetasoundFrontendVersionNumber & Metasound::Frontend::INodeTemplate::GetVersionNumber() const
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688344"></a>

## Metasound::Frontend::INodeTemplate::HasRequiredConnections

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 168 · prototype

```
bool Metasound::Frontend::INodeTemplate::HasRequiredConnections(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,FString * OutMessage=nullptr) const
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688345"></a>

## Metasound::Frontend::INodeTemplate::IsInputAccessTypeDynamic

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 172 · prototype

```
bool Metasound::Frontend::INodeTemplate::IsInputAccessTypeDynamic() const
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688346"></a>

## Metasound::Frontend::INodeTemplate::IsInputConnectionUserModifiable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 175 · prototype

```
bool Metasound::Frontend::INodeTemplate::IsInputConnectionUserModifiable() const
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688347"></a>

## Metasound::Frontend::INodeTemplate::IsOutputAccessTypeDynamic

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 178 · prototype

```
bool Metasound::Frontend::INodeTemplate::IsOutputAccessTypeDynamic() const
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688348"></a>

## Metasound::Frontend::INodeTemplate::IsOutputConnectionUserModifiable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 181 · prototype

```
bool Metasound::Frontend::INodeTemplate::IsOutputConnectionUserModifiable() const
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688349"></a>

## Metasound::Frontend::INodeTemplate::IsValidNodeInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 185 · prototype

```
bool Metasound::Frontend::INodeTemplate::IsValidNodeInterface(const FMetasoundFrontendNodeInterface & InNodeInterface) const
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688350"></a>

## Metasound::Frontend::INodeTemplate::OnEdgeAdded

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 190 · prototype

```
bool Metasound::Frontend::INodeTemplate::OnEdgeAdded(const FTemplateNodeEdgeTransactionContext & TransactionContext,DynamicGraph::FDynamicOperatorTransactor & OutTransactor) const
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688351"></a>

## Metasound::Frontend::INodeTemplate::OnNodeAdded

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 194 · prototype

```
bool Metasound::Frontend::INodeTemplate::OnNodeAdded(const FTemplateNodeTransactionContext & TransactionContext,DynamicGraph::FDynamicOperatorTransactor & OutTransactor) const
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688352"></a>

## Metasound::Frontend::INodeTemplate::OnNodeConfigurationUpdated

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 198 · prototype

```
bool Metasound::Frontend::INodeTemplate::OnNodeConfigurationUpdated(const FTemplateNodeTransactionContext & TransactionContext,DynamicGraph::FDynamicOperatorTransactor & OutTransactor) const
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688353"></a>

## Metasound::Frontend::INodeTemplate::OnRemoveSwappingEdge

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 202 · prototype

```
bool Metasound::Frontend::INodeTemplate::OnRemoveSwappingEdge(const FTemplateNodeEdgeRemoveTransactionContext & TransactionContext,DynamicGraph::FDynamicOperatorTransactor & OutTransactor) const
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688354"></a>

## Metasound::Frontend::INodeTemplate::OnRemoveSwappingNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 206 · prototype

```
bool Metasound::Frontend::INodeTemplate::OnRemoveSwappingNode(const FTemplateNodeTransactionContext & TransactionContext,DynamicGraph::FDynamicOperatorTransactor & OutTransactor) const
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688355"></a>

## Metasound::Frontend::INodeTemplateRegistry::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 214 · prototype

```
UE_API INodeTemplateRegistry & Metasound::Frontend::INodeTemplateRegistry::Get()
```

[Разбор связанной реализации](symbols-0686.md#sym-685478)

Комментарий исходника

```
Returns singleton template registry.
```

<a id="sym-688356"></a>

## Metasound::Frontend::INodeTemplateRegistry::~INodeTemplateRegistry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 216 · prototype

```
Metasound::Frontend::INodeTemplateRegistry::~INodeTemplateRegistry()
```

Явное объявление · строки 216–216

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688357"></a>

## Metasound::Frontend::INodeTemplateRegistry::FindTemplate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 219 · prototype

```
const INodeTemplate * Metasound::Frontend::INodeTemplateRegistry::FindTemplate(const FNodeRegistryKey & InKey) const
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688358"></a>

## Metasound::Frontend::INodeTemplateRegistry::FindTemplate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 222 · prototype

```
const INodeTemplate * Metasound::Frontend::INodeTemplateRegistry::FindTemplate(const FMetasoundFrontendClassName & InClassName) const
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688359"></a>

## Metasound::Frontend::FNodeTemplateBase::FindNodeClassInputDefaults

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 228 · prototype

```
UE_API const TArray<FMetasoundFrontendClassInputDefault> * Metasound::Frontend::FNodeTemplateBase::FindNodeClassInputDefaults(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,FName VertexName) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685479)

<a id="sym-688360"></a>

## Metasound::Frontend::FNodeTemplateBase::CreateFrontendTemplateNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 229 · prototype

```
UE_API TInstancedStruct<FMetaSoundFrontendTemplateNodeConfiguration> Metasound::Frontend::FNodeTemplateBase::CreateFrontendTemplateNodeConfiguration() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685481)

<a id="sym-688361"></a>

## Metasound::Frontend::FNodeTemplateBase::GetNodeDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 232 · prototype

```
UE_API FText Metasound::Frontend::FNodeTemplateBase::GetNodeDisplayName(const IMetaSoundDocumentInterface & Interface,const FGuid & InPageID,const FGuid & InNodeID) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685482)

<a id="sym-688362"></a>

## Metasound::Frontend::FNodeTemplateBase::GetInputVertexDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 233 · prototype

```
UE_API FText Metasound::Frontend::FNodeTemplateBase::GetInputVertexDisplayName(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,FName InputName) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685483)

<a id="sym-688363"></a>

## Metasound::Frontend::FNodeTemplateBase::GetOutputVertexDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 234 · prototype

```
UE_API FText Metasound::Frontend::FNodeTemplateBase::GetOutputVertexDisplayName(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,FName OutputName) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685484)

<a id="sym-688364"></a>

## Metasound::Frontend::FNodeTemplateBase::HasRequiredConnections

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 235 · prototype

```
UE_API bool Metasound::Frontend::FNodeTemplateBase::HasRequiredConnections(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,FString * OutMessage=nullptr) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685485)

<a id="sym-688365"></a>

## Metasound::Frontend::FNodeTemplateBase::OnEdgeAdded

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 237 · prototype

```
UE_API bool Metasound::Frontend::FNodeTemplateBase::OnEdgeAdded(const FTemplateNodeEdgeTransactionContext & TransactionContext,DynamicGraph::FDynamicOperatorTransactor & OutTransactor) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685486)

<a id="sym-688366"></a>

## Metasound::Frontend::FNodeTemplateBase::OnNodeAdded

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 238 · prototype

```
UE_API bool Metasound::Frontend::FNodeTemplateBase::OnNodeAdded(const FTemplateNodeTransactionContext & TransactionContext,DynamicGraph::FDynamicOperatorTransactor & OutTransactor) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685487)

<a id="sym-688367"></a>

## Metasound::Frontend::FNodeTemplateBase::OnNodeConfigurationUpdated

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 239 · prototype

```
UE_API bool Metasound::Frontend::FNodeTemplateBase::OnNodeConfigurationUpdated(const FTemplateNodeTransactionContext & TransactionContext,DynamicGraph::FDynamicOperatorTransactor & OutTransactor) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685488)

<a id="sym-688368"></a>

## Metasound::Frontend::FNodeTemplateBase::OnRemoveSwappingEdge

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 240 · prototype

```
UE_API bool Metasound::Frontend::FNodeTemplateBase::OnRemoveSwappingEdge(const FTemplateNodeEdgeRemoveTransactionContext & TransactionContext,DynamicGraph::FDynamicOperatorTransactor & OutTransactor) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685489)

<a id="sym-688369"></a>

## Metasound::Frontend::FNodeTemplateBase::OnRemoveSwappingNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 241 · prototype

```
UE_API bool Metasound::Frontend::FNodeTemplateBase::OnRemoveSwappingNode(const FTemplateNodeTransactionContext & TransactionContext,DynamicGraph::FDynamicOperatorTransactor & OutTransactor) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685490)

<a id="sym-688370"></a>

## Metasound::Frontend::RegisterNodeTemplate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 248 · prototype

```
void Metasound::Frontend::RegisterNodeTemplate(TUniquePtr<INodeTemplate> && InTemplate)
```

[Разбор связанной реализации](symbols-0686.md#sym-685491)

Комментарий исходника

```
Register/UnregisterNodeTemplate are limited to internal implementation to avoid document corruption. Node Config is
likely the better option for most class interface "switching" applications (templates are reserved for cook-only
applications/optimizations with more advanced node instance interface manipulation).
```

<a id="sym-688371"></a>

## Metasound::Frontend::UnregisterNodeTemplate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeTemplateRegistry.h, строка 249 · prototype

```
void Metasound::Frontend::UnregisterNodeTemplate(const FMetasoundFrontendClassName & InClassName,const FMetasoundFrontendVersionNumber & InTemplateVersion)
```

[Разбор связанной реализации](symbols-0686.md#sym-685495)

<a id="sym-688372"></a>

## Metasound::Frontend::INodeUpdateTransform::~INodeUpdateTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeUpdateTransform.h, строка 67 · prototype

```
Metasound::Frontend::INodeUpdateTransform::~INodeUpdateTransform()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688373"></a>

## Metasound::Frontend::INodeUpdateTransform::GetNewNodeClassKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeUpdateTransform.h, строка 71 · prototype

```
FNodeClassRegistryKey Metasound::Frontend::INodeUpdateTransform::GetNewNodeClassKey() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688374"></a>

## Metasound::Frontend::INodeUpdateTransform::ShouldAutoApply

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeUpdateTransform.h, строка 74 · prototype

```
bool Metasound::Frontend::INodeUpdateTransform::ShouldAutoApply() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688375"></a>

## Metasound::Frontend::INodeUpdateTransform::Update

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeUpdateTransform.h, строка 78 · prototype

```
UE_INTERNAL void Metasound::Frontend::INodeUpdateTransform::Update(FMetaSoundFrontendDocumentBuilder & InOutBuilder,const FGuid InNodeID,const FGuid * InPageID=nullptr) const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688376"></a>

## Metasound::Frontend::FBaseNodeUpdateTransform::FBaseNodeUpdateTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeUpdateTransform.h, строка 88 · prototype

```
UE_API Metasound::Frontend::FBaseNodeUpdateTransform::FBaseNodeUpdateTransform(const FNodeClassRegistryKey & InNewNodeClassKey)
```

[Разбор связанной реализации](symbols-0686.md#sym-685496)

<a id="sym-688377"></a>

## Metasound::Frontend::FBaseNodeUpdateTransform::GetNewNodeClassKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeUpdateTransform.h, строка 90 · prototype

```
UE_API FNodeClassRegistryKey Metasound::Frontend::FBaseNodeUpdateTransform::GetNewNodeClassKey() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685498)

<a id="sym-688378"></a>

## Metasound::Frontend::FBaseNodeUpdateTransform::ShouldAutoApply

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeUpdateTransform.h, строка 92 · prototype

```
UE_API bool Metasound::Frontend::FBaseNodeUpdateTransform::ShouldAutoApply() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685500)

<a id="sym-688379"></a>

## Metasound::Frontend::FBaseNodeUpdateTransform::Update

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeUpdateTransform.h, строка 94 · prototype

```
UE_INTERNAL UE_API void Metasound::Frontend::FBaseNodeUpdateTransform::Update(FMetaSoundFrontendDocumentBuilder & InOutBuilder,const FGuid InNodeID,const FGuid * InPageID) const
```

Реализация для этой записи пока не установлена.

<a id="sym-688380"></a>

## Metasound::Frontend::FBaseNodeUpdateTransform::CreateNodeUpdateTransformData

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeUpdateTransform.h, строка 98 · prototype

```
UE_API FNodeUpdateTransformData Metasound::Frontend::FBaseNodeUpdateTransform::CreateNodeUpdateTransformData(const FMetaSoundFrontendDocumentBuilder & InOutBuilder,const FGuid & InNodeID,const FGuid * InPageID) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685497)

Комментарий исходника

```
Data (ex. connections, defaults, node configuration) to be reapplied to the new node after it has been updated
This represents the data we want applied to the new node (ex. new node configuration), which is not necessarily just what we currently have (though in simplest case those are the same)
```

<a id="sym-688381"></a>

## Metasound::Frontend::FMaintainDefaultsNodeUpdateTransform::FMaintainDefaultsNodeUpdateTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeUpdateTransform.h, строка 114 · prototype

```
UE_API Metasound::Frontend::FMaintainDefaultsNodeUpdateTransform::FMaintainDefaultsNodeUpdateTransform(const FNodeClassRegistryKey & InTargetNodeClassKey)
```

[Разбор связанной реализации](symbols-0686.md#sym-685501)

<a id="sym-688382"></a>

## Metasound::Frontend::FMaintainDefaultsNodeUpdateTransform::CreateNodeUpdateTransformData

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeUpdateTransform.h, строка 116 · prototype

```
UE_API FNodeUpdateTransformData Metasound::Frontend::FMaintainDefaultsNodeUpdateTransform::CreateNodeUpdateTransformData(const FMetaSoundFrontendDocumentBuilder & InOutBuilder,const FGuid & InNodeID,const FGuid * InPageID) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685502)

<a id="sym-688383"></a>

## Metasound::Frontend::FMaintainDefaultsNodeUpdateTransform::ShouldAutoApply

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendNodeUpdateTransform.h, строка 117 · prototype

```
UE_API bool Metasound::Frontend::FMaintainDefaultsNodeUpdateTransform::ShouldAutoApply() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685503)

<a id="sym-688384"></a>

## Metasound::Frontend::StripUnusedPages

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendPages.h, строка 21 · prototype

```
UE_API bool Metasound::Frontend::StripUnusedPages(FMetaSoundFrontendDocumentBuilder & InBuilder,TArrayView<const FGuid> InTargetPages,TArrayView<const FGuid> InPageOrder)
```

[Разбор связанной реализации](symbols-0686.md#sym-685607)

Комментарий исходника

```
Remove page data which will not be use given the supplied target pages and page order.

@return true if the builder removed any pages.
```

<a id="sym-688385"></a>

## Metasound::Frontend::FindPreferredPage

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendPages.h, строка 32 · function

```
const ElementType * Metasound::Frontend::FindPreferredPage(const TArray<ElementType> & InElements,TArrayView<const FGuid> InPageOrder)
```

AST · строки 32–68

```
34 Объявляет — const ElementType* Target = nullptr;
36 Если (InElements.Num() == 1)
38   Записывает в Target значение &InElements[0]
40 Иначе
40   Если (InElements.Num() > 0)
44     Объявляет — int32 BestPos = InPageOrder.Num();
45     Перебор — for (const ElementType& Element : InElements)
47       Объявляет — int32 Pos = InPageOrder.Find(Element.PageID);
48       Если ((Pos != INDEX_NONE) && (Pos < BestPos))
50         Записывает в BestPos значение Pos
51         Записывает в Target значение &Element
52         Если (Pos == 0)
55           Выходит из ближайшего цикла или switch — break;
61     Если (nullptr == Target)
63       Записывает в Target значение &InElements[0]
67 Возвращает Target
```

<a id="sym-688386"></a>

## FMetaSoundClassSearchInfo::FMetaSoundClassSearchInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 88 · prototype

```
FMetaSoundClassSearchInfo::FMetaSoundClassSearchInfo()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688387"></a>

## FMetaSoundClassSearchInfo::FMetaSoundClassSearchInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 89 · prototype

```
UE_API FMetaSoundClassSearchInfo::FMetaSoundClassSearchInfo(const FMetasoundFrontendClassMetadata & InClassMetadata)
```

[Разбор связанной реализации](symbols-0686.md#sym-685623)

<a id="sym-688388"></a>

## FMetaSoundClassInterfaceInfo::FMetaSoundClassInterfaceInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 126 · prototype

```
FMetaSoundClassInterfaceInfo::FMetaSoundClassInterfaceInfo()
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688389"></a>

## FMetaSoundClassInterfaceInfo::FMetaSoundClassInterfaceInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 127 · prototype

```
UE_API FMetaSoundClassInterfaceInfo::FMetaSoundClassInterfaceInfo(const IMetaSoundDocumentInterface & InDocInterface)
```

[Разбор связанной реализации](symbols-0686.md#sym-685624)

<a id="sym-688390"></a>

## FMetaSoundClassInterfaceInfo::FMetaSoundClassInterfaceInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 128 · prototype

```
UE_API FMetaSoundClassInterfaceInfo::FMetaSoundClassInterfaceInfo(const FMetasoundFrontendClass & InClass)
```

[Разбор связанной реализации](symbols-0686.md#sym-685626)

<a id="sym-688391"></a>

## FMetaSoundClassInterfaceInfo::FMetaSoundClassInterfaceInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 129 · prototype

```
UE_API FMetaSoundClassInterfaceInfo::FMetaSoundClassInterfaceInfo(const FAssetData & InAssetData,bool & bOutIsValid)
```

[Разбор связанной реализации](symbols-0686.md#sym-685628)

<a id="sym-688392"></a>

## FMetaSoundClassInterfaceInfo::ExportToContext

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 131 · prototype

```
UE_API void FMetaSoundClassInterfaceInfo::ExportToContext(FAssetRegistryTagsContext & OutContext) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685629)

<a id="sym-688393"></a>

## Metasound::Frontend::FMetaSoundClassInfo::FMetaSoundClassInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 166 · prototype

```
UE_API Metasound::Frontend::FMetaSoundClassInfo::FMetaSoundClassInfo(EMetasoundFrontendClassType InClassType=EMetasoundFrontendClassType::Invalid)
```

[Разбор связанной реализации](symbols-0686.md#sym-685630)

<a id="sym-688394"></a>

## Metasound::Frontend::FMetaSoundClassInfo::FMetaSoundClassInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 167 · prototype

```
UE_API Metasound::Frontend::FMetaSoundClassInfo::FMetaSoundClassInfo(const FMetasoundFrontendClass & InClass)
```

[Разбор связанной реализации](symbols-0686.md#sym-685632)

<a id="sym-688395"></a>

## Metasound::Frontend::FMetaSoundClassInfo::FMetaSoundClassInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 168 · prototype

```
UE_API Metasound::Frontend::FMetaSoundClassInfo::FMetaSoundClassInfo(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0686.md#sym-685631)

<a id="sym-688396"></a>

## Metasound::Frontend::FMetaSoundClassInfo::~FMetaSoundClassInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 170 · prototype

```
Metasound::Frontend::FMetaSoundClassInfo::~FMetaSoundClassInfo()
```

Явное объявление · строки 170–170

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688397"></a>

## Metasound::Frontend::FMetaSoundClassInfo::ExportToContext

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 173 · prototype

```
UE_API void Metasound::Frontend::FMetaSoundClassInfo::ExportToContext(FAssetRegistryTagsContext & OutContext) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685633)

Комментарий исходника

```
Exports class query info as tag data to the given RegistryContext
```

<a id="sym-688398"></a>

## Metasound::Frontend::FMetaSoundClassInfo::TryGetClassVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 178 · prototype

```
UE_API bool Metasound::Frontend::FMetaSoundClassInfo::TryGetClassVersion(const FAssetData & InAssetData,FMetasoundFrontendVersionNumber & OutKey)
```

[Разбор связанной реализации](symbols-0686.md#sym-685635)

Комментарий исходника

```
If asset is loaded, retrieves version number from loaded data. Otherwise, parses just the
tag data necessary to get the given asset's version number. Does not attempt to load asset,
and will fail if data is not found and asset isn't loaded.
```

<a id="sym-688399"></a>

## Metasound::Frontend::FMetaSoundClassInfo::InitFromDocument

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 181 · prototype

```
UE_API void Metasound::Frontend::FMetaSoundClassInfo::InitFromDocument(const IMetaSoundDocumentInterface & InDocInterface)
```

[Разбор связанной реализации](symbols-0686.md#sym-685634)

<a id="sym-688400"></a>

## Metasound::Frontend::FMetaSoundClassInfo::InheritsInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 195 · prototype

```
UE_API bool Metasound::Frontend::FMetaSoundClassInfo::InheritsInterface(FName InterfaceName,const FMetasoundFrontendVersionNumber & VersionNumber={ 0, 0 }) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685636)

<a id="sym-688401"></a>

## Metasound::Frontend::FMetaSoundClassInfo::ToRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 198 · function

```
FNodeClassRegistryKey Metasound::Frontend::FMetaSoundClassInfo::ToRegistryKey() const
```

Возвращает результат FNodeClassRegistryKey с аргументами ClassType, ClassName, Version. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает FNodeClassRegistryKey(ClassType, ClassName, Version)
```

<a id="sym-688402"></a>

## Metasound::FFrontendQueryKey::FFrontendQueryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 221 · prototype

```
UE_API Metasound::FFrontendQueryKey::FFrontendQueryKey()
```

[Разбор связанной реализации](symbols-0686.md#sym-685689)

<a id="sym-688403"></a>

## Metasound::FFrontendQueryKey::FFrontendQueryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 222 · prototype

```
UE_API Metasound::FFrontendQueryKey::FFrontendQueryKey(int32 InKey)
```

[Разбор связанной реализации](symbols-0686.md#sym-685690)

<a id="sym-688404"></a>

## Metasound::FFrontendQueryKey::FFrontendQueryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 223 · prototype

```
UE_API Metasound::FFrontendQueryKey::FFrontendQueryKey(const FString & InKey)
```

[Разбор связанной реализации](symbols-0686.md#sym-685691)

<a id="sym-688405"></a>

## Metasound::FFrontendQueryKey::FFrontendQueryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 224 · prototype

```
UE_API Metasound::FFrontendQueryKey::FFrontendQueryKey(const FName & InKey)
```

[Разбор связанной реализации](symbols-0686.md#sym-685692)

<a id="sym-688406"></a>

## Metasound::FFrontendQueryKey::FFrontendQueryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 226 · prototype

```
Metasound::FFrontendQueryKey::FFrontendQueryKey(const FFrontendQueryKey &)
```

Явное объявление · строки 226–226

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688407"></a>

## Metasound::FFrontendQueryKey::operator =

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 227 · prototype

```
FFrontendQueryKey & Metasound::FFrontendQueryKey::operator =(const FFrontendQueryKey &)
```

Явное объявление · строки 227–227

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-688408"></a>

## Metasound::FFrontendQueryKey::FFrontendQueryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 228 · prototype

```
Metasound::FFrontendQueryKey::FFrontendQueryKey(FFrontendQueryKey &&)
```

Явное объявление · строки 228–228

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688409"></a>

## Metasound::FFrontendQueryKey::operator =

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 229 · prototype

```
FFrontendQueryKey & Metasound::FFrontendQueryKey::operator =(FFrontendQueryKey &&)
```

Явное объявление · строки 229–229

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-688410"></a>

## Metasound::FFrontendQueryKey::IsNull

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 236 · prototype

```
UE_API bool Metasound::FFrontendQueryKey::IsNull() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685693)

<a id="sym-688411"></a>

## Metasound::IFrontendQueryStep::~IFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 282 · prototype

```
Metasound::IFrontendQueryStep::~IFrontendQueryStep()
```

Явное объявление · строки 282–282

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688412"></a>

## Metasound::IFrontendQueryStreamStep::~IFrontendQueryStreamStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 289 · prototype

```
Metasound::IFrontendQueryStreamStep::~IFrontendQueryStreamStep()
```

Явное объявление · строки 289–289

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688413"></a>

## Metasound::IFrontendQueryStreamStep::Stream

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 290 · prototype

```
void Metasound::IFrontendQueryStreamStep::Stream(TArray<FFrontendQueryValue> & OutEntries)
```

Явное объявление · строки 290–290

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688414"></a>

## Metasound::IFrontendQueryTransformStep::~IFrontendQueryTransformStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 297 · prototype

```
Metasound::IFrontendQueryTransformStep::~IFrontendQueryTransformStep()
```

Явное объявление · строки 297–297

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688415"></a>

## Metasound::IFrontendQueryTransformStep::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 298 · prototype

```
void Metasound::IFrontendQueryTransformStep::Transform(FFrontendQueryEntry::FValue & InValue) const
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688416"></a>

## Metasound::IFrontendQueryMapStep::~IFrontendQueryMapStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 305 · prototype

```
Metasound::IFrontendQueryMapStep::~IFrontendQueryMapStep()
```

Явное объявление · строки 305–305

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688417"></a>

## Metasound::IFrontendQueryMapStep::Map

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 306 · prototype

```
FFrontendQueryKey Metasound::IFrontendQueryMapStep::Map(const FFrontendQueryEntry & InEntry) const
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688418"></a>

## Metasound::IFrontendQueryMultiMapStep::~IFrontendQueryMultiMapStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 313 · prototype

```
Metasound::IFrontendQueryMultiMapStep::~IFrontendQueryMultiMapStep()
```

Явное объявление · строки 313–313

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688419"></a>

## Metasound::IFrontendQueryMultiMapStep::Map

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 314 · prototype

```
TArray<FFrontendQueryKey> Metasound::IFrontendQueryMultiMapStep::Map(const FFrontendQueryEntry & InEntry) const
```

Явное объявление · строки 314–314

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688420"></a>

## Metasound::IFrontendQueryReduceStep::~IFrontendQueryReduceStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 321 · prototype

```
Metasound::IFrontendQueryReduceStep::~IFrontendQueryReduceStep()
```

Явное объявление · строки 321–321

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688421"></a>

## Metasound::IFrontendQueryReduceStep::Reduce

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 322 · prototype

```
void Metasound::IFrontendQueryReduceStep::Reduce(const FFrontendQueryKey & InKey,FFrontendQueryPartition & InOutEntries) const
```

Явное объявление · строки 322–322

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688422"></a>

## Metasound::IFrontendQueryFilterStep::~IFrontendQueryFilterStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 329 · prototype

```
Metasound::IFrontendQueryFilterStep::~IFrontendQueryFilterStep()
```

Явное объявление · строки 329–329

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688423"></a>

## Metasound::IFrontendQueryFilterStep::Filter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 330 · prototype

```
bool Metasound::IFrontendQueryFilterStep::Filter(const FFrontendQueryEntry & InEntry) const
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688424"></a>

## Metasound::IFrontendQueryScoreStep::~IFrontendQueryScoreStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 337 · prototype

```
Metasound::IFrontendQueryScoreStep::~IFrontendQueryScoreStep()
```

Явное объявление · строки 337–337

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688425"></a>

## Metasound::IFrontendQueryScoreStep::Score

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 338 · prototype

```
float Metasound::IFrontendQueryScoreStep::Score(const FFrontendQueryEntry & InEntry) const
```

Явное объявление · строки 338–338

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688426"></a>

## Metasound::IFrontendQuerySortStep::~IFrontendQuerySortStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 345 · prototype

```
Metasound::IFrontendQuerySortStep::~IFrontendQuerySortStep()
```

Явное объявление · строки 345–345

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688427"></a>

## Metasound::IFrontendQuerySortStep::Sort

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 346 · prototype

```
bool Metasound::IFrontendQuerySortStep::Sort(const FFrontendQueryEntry & InEntryLHS,const FFrontendQueryEntry & InEntryRHS) const
```

Явное объявление · строки 346–346

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688428"></a>

## Metasound::IFrontendQueryLimitStep::~IFrontendQueryLimitStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 352 · prototype

```
Metasound::IFrontendQueryLimitStep::~IFrontendQueryLimitStep()
```

Явное объявление · строки 352–352

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688429"></a>

## Metasound::IFrontendQueryLimitStep::Limit

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 353 · prototype

```
int32 Metasound::IFrontendQueryLimitStep::Limit() const
```

Явное объявление · строки 353–353

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688430"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 361 · prototype

```
Metasound::FFrontendQueryStep::FFrontendQueryStep()
```

Явное объявление · строки 361–361

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-688431"></a>

## Metasound::FFrontendQueryStep::IStepExecuter::~IStepExecuter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 381 · prototype

```
Metasound::FFrontendQueryStep::IStepExecuter::~IStepExecuter()
```

Явное объявление · строки 381–381

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688432"></a>

## Metasound::FFrontendQueryStep::IStepExecuter::Merge

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 384 · prototype

```
void Metasound::FFrontendQueryStep::IStepExecuter::Merge(FIncremental & InOutIncremental,FFrontendQuerySelection & InOutSelection) const
```

Явное объявление · строки 384–384

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688433"></a>

## Metasound::FFrontendQueryStep::IStepExecuter::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 387 · prototype

```
void Metasound::FFrontendQueryStep::IStepExecuter::Execute(TSet<FFrontendQueryKey> & InOutUpdatedKeys,FFrontendQuerySelection & InOutResult) const
```

Явное объявление · строки 387–387

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688434"></a>

## Metasound::FFrontendQueryStep::IStepExecuter::IsDependentOnPartitionComposition

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 395 · prototype

```
bool Metasound::FFrontendQueryStep::IStepExecuter::IsDependentOnPartitionComposition() const
```

Явное объявление · строки 395–395

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688435"></a>

## Metasound::FFrontendQueryStep::IStepExecuter::CanProcessRemovals

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 398 · prototype

```
bool Metasound::FFrontendQueryStep::IStepExecuter::CanProcessRemovals() const
```

Явное объявление · строки 398–398

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688436"></a>

## Metasound::FFrontendQueryStep::IStepExecuter::CanProduceEntries

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 402 · prototype

```
bool Metasound::FFrontendQueryStep::IStepExecuter::CanProduceEntries() const
```

Явное объявление · строки 402–402

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688437"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 416 · prototype

```
UE_API Metasound::FFrontendQueryStep::FFrontendQueryStep(FStreamFunction && InFunc)
```

[Разбор связанной реализации](symbols-0686.md#sym-685700)

Комментарий исходника

```
Create query step using TFunction or lambda.
```

<a id="sym-688438"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 417 · prototype

```
UE_API Metasound::FFrontendQueryStep::FFrontendQueryStep(FTransformFunction && InFunc)
```

[Разбор связанной реализации](symbols-0686.md#sym-685701)

<a id="sym-688439"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 418 · prototype

```
UE_API Metasound::FFrontendQueryStep::FFrontendQueryStep(FMapFunction && InFunc)
```

[Разбор связанной реализации](symbols-0686.md#sym-685702)

<a id="sym-688440"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 419 · prototype

```
UE_API Metasound::FFrontendQueryStep::FFrontendQueryStep(FMultiMapFunction && InFunc)
```

[Разбор связанной реализации](symbols-0686.md#sym-685703)

<a id="sym-688441"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 420 · prototype

```
UE_API Metasound::FFrontendQueryStep::FFrontendQueryStep(FReduceFunction && InFunc)
```

[Разбор связанной реализации](symbols-0686.md#sym-685704)

<a id="sym-688442"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 421 · prototype

```
UE_API Metasound::FFrontendQueryStep::FFrontendQueryStep(FFilterFunction && InFilt)
```

[Разбор связанной реализации](symbols-0686.md#sym-685705)

<a id="sym-688443"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 422 · prototype

```
UE_API Metasound::FFrontendQueryStep::FFrontendQueryStep(FScoreFunction && InScore)
```

[Разбор связанной реализации](symbols-0686.md#sym-685706)

<a id="sym-688444"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 423 · prototype

```
UE_API Metasound::FFrontendQueryStep::FFrontendQueryStep(FSortFunction && InSort)
```

[Разбор связанной реализации](symbols-0686.md#sym-685707)

<a id="sym-688445"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 424 · prototype

```
UE_API Metasound::FFrontendQueryStep::FFrontendQueryStep(FLimitFunction && InLimit)
```

[Разбор связанной реализации](symbols-0686.md#sym-685708)

<a id="sym-688446"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 427 · prototype

```
UE_API Metasound::FFrontendQueryStep::FFrontendQueryStep(TUniquePtr<IFrontendQueryStreamStep> && InStep)
```

[Разбор связанной реализации](symbols-0686.md#sym-685709)

Комментарий исходника

```
Create a query step using a IFrontedQueryStep
```

<a id="sym-688447"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 428 · prototype

```
UE_API Metasound::FFrontendQueryStep::FFrontendQueryStep(TUniquePtr<IFrontendQueryTransformStep> && InStep)
```

[Разбор связанной реализации](symbols-0686.md#sym-685710)

<a id="sym-688448"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 429 · prototype

```
UE_API Metasound::FFrontendQueryStep::FFrontendQueryStep(TUniquePtr<IFrontendQueryMapStep> && InStep)
```

[Разбор связанной реализации](symbols-0686.md#sym-685711)

<a id="sym-688449"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 430 · prototype

```
UE_API Metasound::FFrontendQueryStep::FFrontendQueryStep(TUniquePtr<IFrontendQueryMultiMapStep> && InStep)
```

[Разбор связанной реализации](symbols-0686.md#sym-685712)

<a id="sym-688450"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 431 · prototype

```
UE_API Metasound::FFrontendQueryStep::FFrontendQueryStep(TUniquePtr<IFrontendQueryReduceStep> && InStep)
```

[Разбор связанной реализации](symbols-0686.md#sym-685713)

<a id="sym-688451"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 432 · prototype

```
UE_API Metasound::FFrontendQueryStep::FFrontendQueryStep(TUniquePtr<IFrontendQueryFilterStep> && InStep)
```

[Разбор связанной реализации](symbols-0686.md#sym-685714)

<a id="sym-688452"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 433 · prototype

```
UE_API Metasound::FFrontendQueryStep::FFrontendQueryStep(TUniquePtr<IFrontendQueryScoreStep> && InStep)
```

[Разбор связанной реализации](symbols-0686.md#sym-685715)

<a id="sym-688453"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 434 · prototype

```
UE_API Metasound::FFrontendQueryStep::FFrontendQueryStep(TUniquePtr<IFrontendQuerySortStep> && InStep)
```

[Разбор связанной реализации](symbols-0686.md#sym-685716)

<a id="sym-688454"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 435 · prototype

```
UE_API Metasound::FFrontendQueryStep::FFrontendQueryStep(TUniquePtr<IFrontendQueryLimitStep> && InStep)
```

[Разбор связанной реализации](symbols-0686.md#sym-685717)

<a id="sym-688455"></a>

## Metasound::FFrontendQueryStep::Merge

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 439 · prototype

```
UE_API void Metasound::FFrontendQueryStep::Merge(FIncremental & InIncremental,FFrontendQuerySelection & InOutSelection) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685719)

Комментарий исходника

```
Merge an incremental result with the prior result from this step.
```

<a id="sym-688456"></a>

## Metasound::FFrontendQueryStep::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 442 · prototype

```
UE_API void Metasound::FFrontendQueryStep::Execute(TSet<FFrontendQueryKey> & InOutUpdatedKeys,FFrontendQuerySelection & InOutResult) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685718)

Комментарий исходника

```
Execute step. Assume not other prior results exist.
```

<a id="sym-688457"></a>

## Metasound::FFrontendQueryStep::IsDependentOnPartitionComposition

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 450 · prototype

```
UE_API bool Metasound::FFrontendQueryStep::IsDependentOnPartitionComposition() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685720)

Комментарий исходника

```
Returns true if a steps result is conditioned on the composition of a partition.

Most steps are only dependent upon individual entries, but some
(Reduce, Limit, Sort) are specifically dependent upon the composition
of the Partition. They require special handling during incremental
updates.
```

<a id="sym-688458"></a>

## Metasound::FFrontendQueryStep::CanProcessRemovals

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 453 · prototype

```
UE_API bool Metasound::FFrontendQueryStep::CanProcessRemovals() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685721)

Комментарий исходника

```
Return true if the step can be used to process downstream removals.
```

<a id="sym-688459"></a>

## Metasound::FFrontendQueryStep::CanProduceEntries

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 457 · prototype

```
UE_API bool Metasound::FFrontendQueryStep::CanProduceEntries() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685722)

Комментарий исходника

```
Return true if the step can produce new entries. This information
is used to early-out on queries with no new entries.
```

<a id="sym-688460"></a>

## Metasound::FFrontendQuery::FFrontendQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 477 · prototype

```
UE_API Metasound::FFrontendQuery::FFrontendQuery()
```

[Разбор связанной реализации](symbols-0686.md#sym-685723)

<a id="sym-688461"></a>

## Metasound::FFrontendQuery::FFrontendQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 478 · prototype

```
Metasound::FFrontendQuery::FFrontendQuery(FFrontendQuery &&)
```

Явное объявление · строки 478–478

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688462"></a>

## Metasound::FFrontendQuery::operator =

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 479 · prototype

```
FFrontendQuery & Metasound::FFrontendQuery::operator =(FFrontendQuery &&)
```

Явное объявление · строки 479–479

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-688463"></a>

## Metasound::FFrontendQuery::FFrontendQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 481 · prototype

```
Metasound::FFrontendQuery::FFrontendQuery(const FFrontendQuery &)
```

Явное объявление · строки 481–481

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-688464"></a>

## Metasound::FFrontendQuery::operator =

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 482 · prototype

```
FFrontendQuery & Metasound::FFrontendQuery::operator =(const FFrontendQuery &)
```

Явное объявление · строки 482–482

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-688465"></a>

## Metasound::FFrontendQuery::AddStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 487 · function

```
FFrontendQuery & Metasound::FFrontendQuery::AddStep(ArgTypes &&...Args)
```

Границы Ctags · строки 487–490

```
489 Возвращает AddStep(MakeUnique<FFrontendQueryStep>(MakeUnique<StepType>(Forward<ArgTypes>(Args)...)))
```

<a id="sym-688466"></a>

## Metasound::FFrontendQuery::AddFunctionStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 493 · function

```
FFrontendQuery & Metasound::FFrontendQuery::AddFunctionStep(FuncType && InFunc)
```

Границы Ctags · строки 493–496

```
495 Возвращает AddStep(MakeUnique<FFrontendQueryStep>(MoveTemp(InFunc)))
```

<a id="sym-688467"></a>

## Metasound::FFrontendQuery::AddStreamLambdaStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 498 · prototype

```
UE_API FFrontendQuery & Metasound::FFrontendQuery::AddStreamLambdaStep(FStreamFunction && InFunc)
```

[Разбор связанной реализации](symbols-0686.md#sym-685724)

<a id="sym-688468"></a>

## Metasound::FFrontendQuery::AddTransformLambdaStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 499 · prototype

```
UE_API FFrontendQuery & Metasound::FFrontendQuery::AddTransformLambdaStep(FTransformFunction && InFunc)
```

[Разбор связанной реализации](symbols-0686.md#sym-685725)

<a id="sym-688469"></a>

## Metasound::FFrontendQuery::AddMapLambdaStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 500 · prototype

```
UE_API FFrontendQuery & Metasound::FFrontendQuery::AddMapLambdaStep(FMapFunction && InFunc)
```

[Разбор связанной реализации](symbols-0686.md#sym-685726)

<a id="sym-688470"></a>

## Metasound::FFrontendQuery::AddReduceLambdaStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 501 · prototype

```
UE_API FFrontendQuery & Metasound::FFrontendQuery::AddReduceLambdaStep(FReduceFunction && InFunc)
```

[Разбор связанной реализации](symbols-0686.md#sym-685727)

<a id="sym-688471"></a>

## Metasound::FFrontendQuery::AddFilterLambdaStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 502 · prototype

```
UE_API FFrontendQuery & Metasound::FFrontendQuery::AddFilterLambdaStep(FFilterFunction && InFunc)
```

[Разбор связанной реализации](symbols-0686.md#sym-685728)

<a id="sym-688472"></a>

## Metasound::FFrontendQuery::AddScoreLambdaStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 503 · prototype

```
UE_API FFrontendQuery & Metasound::FFrontendQuery::AddScoreLambdaStep(FScoreFunction && InFunc)
```

[Разбор связанной реализации](symbols-0686.md#sym-685729)

<a id="sym-688473"></a>

## Metasound::FFrontendQuery::AddSortLambdaStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 504 · prototype

```
UE_API FFrontendQuery & Metasound::FFrontendQuery::AddSortLambdaStep(FSortFunction && InFunc)
```

[Разбор связанной реализации](symbols-0686.md#sym-685730)

<a id="sym-688474"></a>

## Metasound::FFrontendQuery::AddLimitLambdaStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 505 · prototype

```
UE_API FFrontendQuery & Metasound::FFrontendQuery::AddLimitLambdaStep(FLimitFunction && InFunc)
```

[Разбор связанной реализации](symbols-0686.md#sym-685731)

<a id="sym-688475"></a>

## Metasound::FFrontendQuery::AddStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 508 · prototype

```
UE_API FFrontendQuery & Metasound::FFrontendQuery::AddStep(TUniquePtr<FFrontendQueryStep> && InStep)
```

[Разбор связанной реализации](symbols-0686.md#sym-685732)

Комментарий исходника

```
Add a step to the query.
```

<a id="sym-688476"></a>

## Metasound::FFrontendQuery::Update

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 511 · prototype

```
UE_API const FFrontendQuerySelection & Metasound::FFrontendQuery::Update(TSet<FFrontendQueryKey> & OutUpdatedKeys)
```

[Разбор связанной реализации](symbols-0686.md#sym-685735)

Комментарий исходника

```
Calls all steps in the query and returns the selection.
```

<a id="sym-688477"></a>

## Metasound::FFrontendQuery::Update

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 512 · prototype

```
UE_API const FFrontendQuerySelection & Metasound::FFrontendQuery::Update()
```

[Разбор связанной реализации](symbols-0686.md#sym-685734)

<a id="sym-688478"></a>

## Metasound::FFrontendQuery::GetSelection

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 515 · prototype

```
UE_API const FFrontendQuerySelection & Metasound::FFrontendQuery::GetSelection() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685736)

Комментарий исходника

```
Returns the current result.
```

<a id="sym-688479"></a>

## Metasound::FFrontendQuery::UpdateInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 520 · prototype

```
UE_API void Metasound::FFrontendQuery::UpdateInternal(TSet<FFrontendQueryKey> & OutUpdatedKeys)
```

[Разбор связанной реализации](symbols-0686.md#sym-685738)

<a id="sym-688480"></a>

## Metasound::FFrontendQuery::MergeInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 521 · prototype

```
UE_API void Metasound::FFrontendQuery::MergeInternal(FFrontendQueryStep & Step,FIncremental & InOutIncremental,FFrontendQuerySelection & InOutMergedSelection)
```

Реализация для этой записи пока не установлена.

<a id="sym-688481"></a>

## Metasound::FFrontendQuery::AppendPartitions

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuery.h, строка 533 · prototype

```
UE_API void Metasound::FFrontendQuery::AppendPartitions(const TSet<FFrontendQueryKey> & InKeysToAppend,const FFrontendQuerySelection & InSelection,TSet<FFrontendQueryKey> & OutKeysModified,FFrontendQuerySelection & OutSelection) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685739)

<a id="sym-688482"></a>

## Metasound::FMapToNull::Map

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuerySteps.h, строка 23 · function

```
FFrontendQueryKey Metasound::FMapToNull::Map(const FFrontendQueryEntry & InEntry) const
```

Возвращает результат FFrontendQueryKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает FFrontendQueryKey()
```

<a id="sym-688483"></a>

## Metasound::FNodeClassRegistrationEvents::FNodeClassRegistrationEvents

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuerySteps.h, строка 34 · prototype

```
UE_API Metasound::FNodeClassRegistrationEvents::FNodeClassRegistrationEvents()
```

[Разбор связанной реализации](symbols-0686.md#sym-685746)

<a id="sym-688484"></a>

## Metasound::FNodeClassRegistrationEvents::Stream

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuerySteps.h, строка 35 · prototype

```
UE_API void Metasound::FNodeClassRegistrationEvents::Stream(TArray<FFrontendQueryValue> & OutValues)
```

[Разбор связанной реализации](symbols-0686.md#sym-685747)

<a id="sym-688485"></a>

## Metasound::FAssetRegistrationEvents::FAssetRegistrationEvents

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuerySteps.h, строка 46 · prototype

```
UE_API Metasound::FAssetRegistrationEvents::FAssetRegistrationEvents()
```

[Разбор связанной реализации](symbols-0686.md#sym-685748)

<a id="sym-688486"></a>

## Metasound::FAssetRegistrationEvents::Stream

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuerySteps.h, строка 47 · prototype

```
UE_API void Metasound::FAssetRegistrationEvents::Stream(TArray<FFrontendQueryValue> & OutValues)
```

[Разбор связанной реализации](symbols-0686.md#sym-685749)

<a id="sym-688487"></a>

## Metasound::FMapAssetRegistrationEventsToNodeRegistryKeys::Map

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuerySteps.h, строка 57 · prototype

```
UE_API FFrontendQueryKey Metasound::FMapAssetRegistrationEventsToNodeRegistryKeys::Map(const FFrontendQueryEntry & InEntry) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685750)

<a id="sym-688488"></a>

## Metasound::FMapClassRegistrationEventsToNodeRegistryKeys::Map

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuerySteps.h, строка 64 · prototype

```
UE_API FFrontendQueryKey Metasound::FMapClassRegistrationEventsToNodeRegistryKeys::Map(const FFrontendQueryEntry & InEntry) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685751)

<a id="sym-688489"></a>

## Metasound::FReduceAssetRegistrationEventsToCurrentStatus::Reduce

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuerySteps.h, строка 73 · prototype

```
UE_API void Metasound::FReduceAssetRegistrationEventsToCurrentStatus::Reduce(const FFrontendQueryKey & InKey,FFrontendQueryPartition & InOutEntries) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685752)

<a id="sym-688490"></a>

## Metasound::FReduceAssetRegistrationEventsToCurrentStatus::GetTransactionTimestamp

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuerySteps.h, строка 76 · prototype

```
FTimeType Metasound::FReduceAssetRegistrationEventsToCurrentStatus::GetTransactionTimestamp(const FFrontendQueryEntry & InEntry)
```

[Разбор связанной реализации](symbols-0686.md#sym-685754)

<a id="sym-688491"></a>

## Metasound::FReduceAssetRegistrationEventsToCurrentStatus::IsValidTransactionOfType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuerySteps.h, строка 77 · prototype

```
bool Metasound::FReduceAssetRegistrationEventsToCurrentStatus::IsValidTransactionOfType(Frontend::FAssetManagerTransaction::ETransactionType InType,const FFrontendQueryEntry * InEntry)
```

[Разбор связанной реализации](symbols-0686.md#sym-685755)

<a id="sym-688492"></a>

## Metasound::FReduceRegistrationEventsToCurrentStatus::Reduce

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuerySteps.h, строка 86 · prototype

```
UE_API void Metasound::FReduceRegistrationEventsToCurrentStatus::Reduce(const FFrontendQueryKey & InKey,FFrontendQueryPartition & InOutEntries) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685756)

<a id="sym-688493"></a>

## Metasound::FReduceRegistrationEventsToCurrentStatus::GetTransactionTimestamp

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuerySteps.h, строка 89 · prototype

```
FTimeType Metasound::FReduceRegistrationEventsToCurrentStatus::GetTransactionTimestamp(const FFrontendQueryEntry & InEntry)
```

[Разбор связанной реализации](symbols-0686.md#sym-685758)

<a id="sym-688494"></a>

## Metasound::FReduceRegistrationEventsToCurrentStatus::IsValidTransactionOfType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuerySteps.h, строка 90 · prototype

```
bool Metasound::FReduceRegistrationEventsToCurrentStatus::IsValidTransactionOfType(Frontend::FNodeClassRegistryTransaction::ETransactionType InType,const FFrontendQueryEntry * InEntry)
```

[Разбор связанной реализации](symbols-0686.md#sym-685759)

<a id="sym-688495"></a>

## Metasound::FTransformAssetRegistrationEventsToClassInfo::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuerySteps.h, строка 97 · prototype

```
UE_API void Metasound::FTransformAssetRegistrationEventsToClassInfo::Transform(FFrontendQueryEntry::FValue & InValue) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685760)

<a id="sym-688496"></a>

## Metasound::FTransformNodeClassRegistrationEventsToClassInfo::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuerySteps.h, строка 104 · prototype

```
UE_API void Metasound::FTransformNodeClassRegistrationEventsToClassInfo::Transform(FFrontendQueryEntry::FValue & InValue) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685761)

<a id="sym-688497"></a>

## Metasound::FFilterClassesByInputVertexDataType::FFilterClassesByInputVertexDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuerySteps.h, строка 111 · function

```
Metasound::FFilterClassesByInputVertexDataType::FFilterClassesByInputVertexDataType()
```

AST · строки 111–114

```
112 Инициализирует — : FFilterClassesByInputVertexDataType(GetMetasoundDataTypeName<DataType>())
113 Пустое тело функции.
```

<a id="sym-688498"></a>

## Metasound::FFilterClassesByInputVertexDataType::FFilterClassesByInputVertexDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuerySteps.h, строка 116 · prototype

```
UE_API Metasound::FFilterClassesByInputVertexDataType::FFilterClassesByInputVertexDataType(const FName & InTypeName)
```

[Разбор связанной реализации](symbols-0686.md#sym-685762)

<a id="sym-688499"></a>

## Metasound::FFilterClassesByInputVertexDataType::Filter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuerySteps.h, строка 118 · prototype

```
UE_API bool Metasound::FFilterClassesByInputVertexDataType::Filter(const FFrontendQueryEntry & InEntry) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685763)

<a id="sym-688500"></a>

## Metasound::FFilterClassesByOutputVertexDataType::FFilterClassesByOutputVertexDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuerySteps.h, строка 128 · function

```
Metasound::FFilterClassesByOutputVertexDataType::FFilterClassesByOutputVertexDataType()
```

AST · строки 128–131

```
129 Инициализирует — : FFilterClassesByOutputVertexDataType(GetMetasoundDataTypeName<DataType>())
130 Пустое тело функции.
```

<a id="sym-688501"></a>

## Metasound::FFilterClassesByOutputVertexDataType::FFilterClassesByOutputVertexDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuerySteps.h, строка 133 · prototype

```
UE_API Metasound::FFilterClassesByOutputVertexDataType::FFilterClassesByOutputVertexDataType(const FName & InTypeName)
```

[Разбор связанной реализации](symbols-0686.md#sym-685765)

<a id="sym-688502"></a>

## Metasound::FFilterClassesByOutputVertexDataType::Filter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuerySteps.h, строка 135 · prototype

```
UE_API bool Metasound::FFilterClassesByOutputVertexDataType::Filter(const FFrontendQueryEntry & InEntry) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685766)

<a id="sym-688503"></a>

## Metasound::FMapClassesToClassName::Map

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuerySteps.h, строка 144 · prototype

```
UE_API FFrontendQueryKey Metasound::FMapClassesToClassName::Map(const FFrontendQueryEntry & InEntry) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685768)

<a id="sym-688504"></a>

## Metasound::FFilterClassesByClassID::FFilterClassesByClassID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuerySteps.h, строка 151 · prototype

```
UE_API Metasound::FFilterClassesByClassID::FFilterClassesByClassID(const FGuid InClassID)
```

[Разбор связанной реализации](symbols-0686.md#sym-685769)

<a id="sym-688505"></a>

## Metasound::FFilterClassesByClassID::Filter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuerySteps.h, строка 153 · prototype

```
UE_API bool Metasound::FFilterClassesByClassID::Filter(const FFrontendQueryEntry & InEntry) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685770)

<a id="sym-688506"></a>

## Metasound::FMapToFullClassName::Map

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuerySteps.h, строка 162 · prototype

```
UE_API FFrontendQueryKey Metasound::FMapToFullClassName::Map(const FFrontendQueryEntry & InEntry) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685771)

<a id="sym-688507"></a>

## Metasound::FReduceClassesToHighestVersion::Reduce

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuerySteps.h, строка 168 · prototype

```
UE_API void Metasound::FReduceClassesToHighestVersion::Reduce(const FFrontendQueryKey & InKey,FFrontendQueryPartition & InOutEntries) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685772)

<a id="sym-688508"></a>

## Metasound::FSortClassesByVersion::Sort

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendQuerySteps.h, строка 174 · prototype

```
UE_API bool Metasound::FSortClassesByVersion::Sort(const FFrontendQueryEntry & InEntryLHS,const FFrontendQueryEntry & InEntryRHS) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685773)

<a id="sym-688509"></a>

## Metasound::Frontend::FNodeClassInfo::FNodeClassInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendRegistryKey.h, строка 48 · prototype

```
UE_API Metasound::Frontend::FNodeClassInfo::FNodeClassInfo()
```

[Разбор связанной реализации](symbols-0686.md#sym-685775)

<a id="sym-688510"></a>

## Metasound::Frontend::FNodeClassInfo::FNodeClassInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendRegistryKey.h, строка 53 · prototype

```
UE_API Metasound::Frontend::FNodeClassInfo::FNodeClassInfo(const FMetasoundFrontendClassMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0686.md#sym-685776)

Комментарий исходника

```
Constructor used to generate NodeClassInfo from a class' Metadata.
(Does not cache AssetPath and thus may not support loading asset
should the class originate from one).
```

<a id="sym-688511"></a>

## Metasound::Frontend::FNodeClassInfo::FNodeClassInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendRegistryKey.h, строка 56 · prototype

```
UE_API Metasound::Frontend::FNodeClassInfo::FNodeClassInfo(const FMetasoundFrontendGraphClass & InClass)
```

[Разбор связанной реализации](symbols-0686.md#sym-685777)

Комментарий исходника

```
Constructor used to generate NodeClassInfo from a graph class
```

<a id="sym-688512"></a>

## Metasound::Frontend::FNodeClassInfo::FNodeClassInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendRegistryKey.h, строка 59 · prototype

```
UE_API Metasound::Frontend::FNodeClassInfo::FNodeClassInfo(const FMetasoundFrontendGraphClass & InClass,const FTopLevelAssetPath & InAssetPath)
```

[Разбор связанной реализации](symbols-0686.md#sym-685778)

<a id="sym-688513"></a>

## Metasound::Frontend::FNodeClassInfo::FNodeClassInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendRegistryKey.h, строка 61 · prototype

```
UE_API Metasound::Frontend::FNodeClassInfo::FNodeClassInfo(const FNodeClassInfo & Other)
```

[Разбор связанной реализации](symbols-0686.md#sym-685779)

<a id="sym-688514"></a>

## Metasound::Frontend::FNodeClassInfo::FNodeClassInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendRegistryKey.h, строка 62 · prototype

```
UE_API Metasound::Frontend::FNodeClassInfo::FNodeClassInfo(FNodeClassInfo && Other)
```

[Разбор связанной реализации](symbols-0686.md#sym-685780)

<a id="sym-688515"></a>

## Metasound::Frontend::FNodeClassInfo::operator =

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendRegistryKey.h, строка 64 · prototype

```
UE_API FNodeClassInfo & Metasound::Frontend::FNodeClassInfo::operator =(const FNodeClassInfo & Other)
```

[Разбор связанной реализации](symbols-0686.md#sym-685781)

<a id="sym-688516"></a>

## Metasound::Frontend::FNodeClassInfo::operator =

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendRegistryKey.h, строка 65 · prototype

```
UE_API FNodeClassInfo & Metasound::Frontend::FNodeClassInfo::operator =(FNodeClassInfo && Other)
```

[Разбор связанной реализации](symbols-0686.md#sym-685782)

<a id="sym-688517"></a>

## Metasound::Frontend::FNodeClassInfo::GetInvalid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendRegistryKey.h, строка 68 · function

```
const FNodeClassInfo & Metasound::Frontend::FNodeClassInfo::GetInvalid()
```

Границы Ctags · строки 68–72

```
70 Объявляет — static const FNodeClassInfo Invalid;
71 Возвращает Invalid
```

<a id="sym-688518"></a>

## Metasound::Frontend::FNodeClassRegistryKey::FNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendRegistryKey.h, строка 81 · prototype

```
Metasound::Frontend::FNodeClassRegistryKey::FNodeClassRegistryKey()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688519"></a>

## Metasound::Frontend::FNodeClassRegistryKey::FNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendRegistryKey.h, строка 82 · prototype

```
UE_API Metasound::Frontend::FNodeClassRegistryKey::FNodeClassRegistryKey(EMetasoundFrontendClassType InType,const FMetasoundFrontendClassName & InClassName,int32 InMajorVersion,int32 InMinorVersion)
```

[Разбор связанной реализации](symbols-0686.md#sym-685783)

<a id="sym-688520"></a>

## Metasound::Frontend::FNodeClassRegistryKey::FNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendRegistryKey.h, строка 83 · prototype

```
UE_API Metasound::Frontend::FNodeClassRegistryKey::FNodeClassRegistryKey(EMetasoundFrontendClassType InType,const FMetasoundFrontendClassName & InClassName,const FMetasoundFrontendVersionNumber & InVersion)
```

[Разбор связанной реализации](symbols-0686.md#sym-685784)

<a id="sym-688521"></a>

## Metasound::Frontend::FNodeClassRegistryKey::FNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendRegistryKey.h, строка 84 · prototype

```
UE_API Metasound::Frontend::FNodeClassRegistryKey::FNodeClassRegistryKey(const FNodeClassMetadata & InNodeMetadata)
```

[Разбор связанной реализации](symbols-0686.md#sym-685785)

<a id="sym-688522"></a>

## Metasound::Frontend::FNodeClassRegistryKey::FNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendRegistryKey.h, строка 85 · prototype

```
UE_API Metasound::Frontend::FNodeClassRegistryKey::FNodeClassRegistryKey(const FMetasoundFrontendClassMetadata & InNodeMetadata)
```

[Разбор связанной реализации](symbols-0686.md#sym-685786)

<a id="sym-688523"></a>

## Metasound::Frontend::FNodeClassRegistryKey::FNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendRegistryKey.h, строка 86 · prototype

```
UE_API Metasound::Frontend::FNodeClassRegistryKey::FNodeClassRegistryKey(const FMetasoundFrontendGraphClass & InGraphClass)
```

[Разбор связанной реализации](symbols-0686.md#sym-685787)

<a id="sym-688524"></a>

## Metasound::Frontend::FNodeClassRegistryKey::FNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendRegistryKey.h, строка 89 · prototype

```
UE_API Metasound::Frontend::FNodeClassRegistryKey::FNodeClassRegistryKey(const FNodeClassInfo & InClassInfo)
```

[Разбор связанной реализации](symbols-0686.md#sym-685788)

<a id="sym-688525"></a>

## Metasound::Frontend::FNodeClassRegistryKey::FNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendRegistryKey.h, строка 91 · prototype

```
UE_API Metasound::Frontend::FNodeClassRegistryKey::FNodeClassRegistryKey(const FMetaSoundAssetKey & AssetKey)
```

[Разбор связанной реализации](symbols-0686.md#sym-685789)

<a id="sym-688526"></a>

## Metasound::Frontend::operator ==

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendRegistryKey.h, строка 93 · function

```
bool Metasound::Frontend::operator ==(const FNodeClassRegistryKey & InLHS,const FNodeClassRegistryKey & InRHS)
```

AST · строки 93–96

```
95 Возвращает (InLHS.Type == InRHS.Type) && (InLHS.ClassName == InRHS.ClassName) && (InLHS.Version == InRHS.Version)
```

<a id="sym-688527"></a>

## Metasound::Frontend::operator <

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendRegistryKey.h, строка 98 · function

```
bool Metasound::Frontend::operator <(const FNodeClassRegistryKey & InLHS,const FNodeClassRegistryKey & InRHS)
```

AST · строки 98–111

```
100 Если (static_cast<uint8>(InLHS.Type) == static_cast<uint8>(InRHS.Type))
102   Если (InLHS.ClassName == InRHS.ClassName)
104     Возвращает InLHS.Version < InRHS.Version
107   Возвращает InLHS.ClassName < InRHS.ClassName
110 Возвращает static_cast<uint8>(InLHS.Type) < static_cast<uint8>(InRHS.Type)
```

<a id="sym-688528"></a>

## Metasound::Frontend::GetTypeHash

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendRegistryKey.h, строка 113 · function

```
uint32 Metasound::Frontend::GetTypeHash(const FNodeClassRegistryKey & InKey)
```

AST · строки 113–117

```
115 Объявляет — const int32 Hash = HashCombineFast(static_cast<uint32>(InKey.Type), GetTypeHash(InKey.ClassName));
116 Возвращает HashCombineFast(Hash, GetTypeHash(InKey.Version))
```

<a id="sym-688529"></a>

## Metasound::Frontend::FNodeClassRegistryKey::GetInvalid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendRegistryKey.h, строка 120 · prototype

```
UE_API const FNodeClassRegistryKey & Metasound::Frontend::FNodeClassRegistryKey::GetInvalid()
```

[Разбор связанной реализации](symbols-0686.md#sym-685790)

Комментарий исходника

```
Returns invalid (default constructed) key
```

<a id="sym-688530"></a>

## Metasound::Frontend::FNodeClassRegistryKey::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendRegistryKey.h, строка 123 · prototype

```
UE_API bool Metasound::Frontend::FNodeClassRegistryKey::IsValid() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685791)

Комментарий исходника

```
Returns whether or not instance is valid or not
```

<a id="sym-688531"></a>

## Metasound::Frontend::FNodeClassRegistryKey::Reset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendRegistryKey.h, строка 126 · prototype

```
UE_API void Metasound::Frontend::FNodeClassRegistryKey::Reset()
```

[Разбор связанной реализации](symbols-0686.md#sym-685792)

Комментарий исходника

```
Resets the key back to an invalid default state
```

<a id="sym-688532"></a>

## Metasound::Frontend::FNodeClassRegistryKey::ToString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendRegistryKey.h, строка 129 · prototype

```
UE_API FString Metasound::Frontend::FNodeClassRegistryKey::ToString() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685793)

Комментарий исходника

```
Returns string representation of key
```

<a id="sym-688533"></a>

## Metasound::Frontend::FNodeClassRegistryKey::ToString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendRegistryKey.h, строка 132 · prototype

```
UE_API FString Metasound::Frontend::FNodeClassRegistryKey::ToString(const FString & InScopeHeader) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685794)

Комментарий исходника

```
Convenience function to convert to a string representation of the given key with a scope header (primarily for tracing).
```

<a id="sym-688534"></a>

## Metasound::Frontend::FNodeClassRegistryKey::Parse

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendRegistryKey.h, строка 136 · prototype

```
UE_API bool Metasound::Frontend::FNodeClassRegistryKey::Parse(const FString & InKeyString,FNodeClassRegistryKey & OutKey)
```

[Разбор связанной реализации](symbols-0686.md#sym-685795)

Комментарий исходника

```
Parses string representation of key into registry key.  For debug and deserialization use only.
Returns true if parsed successfully.
```

<a id="sym-688535"></a>

## Metasound::Frontend::FGraphClassRegistryKey::ToString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendRegistryKey.h, строка 146 · prototype

```
UE_API FString Metasound::Frontend::FGraphClassRegistryKey::ToString() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685796)

<a id="sym-688536"></a>

## Metasound::Frontend::FGraphClassRegistryKey::ToString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendRegistryKey.h, строка 149 · prototype

```
UE_API FString Metasound::Frontend::FGraphClassRegistryKey::ToString(const FString & InScopeHeader) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685797)

Комментарий исходника

```
Convenience function to convert to a string representation of the given key with a scope header (primarily for tracing).
```

<a id="sym-688537"></a>

## Metasound::Frontend::FGraphClassRegistryKey::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendRegistryKey.h, строка 151 · prototype

```
UE_API bool Metasound::Frontend::FGraphClassRegistryKey::IsValid() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685798)

<a id="sym-688538"></a>

## Metasound::Frontend::operator ==

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendRegistryKey.h, строка 153 · function

```
bool Metasound::Frontend::operator ==(const FGraphClassRegistryKey & InLHS,const FGraphClassRegistryKey & InRHS)
```

AST · строки 153–156

```
155 Возвращает (InLHS.NodeKey == InRHS.NodeKey) && (InLHS.AssetPath == InRHS.AssetPath) && (InLHS.ObjectID == InRHS.ObjectID)
```

<a id="sym-688539"></a>

## Metasound::Frontend::GetTypeHash

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendRegistryKey.h, строка 158 · function

```
uint32 Metasound::Frontend::GetTypeHash(const FGraphClassRegistryKey & InKey)
```

AST · строки 158–162

```
160 Объявляет — const int32 Hash = HashCombineFast(::GetTypeHash(InKey.ObjectID), HashCombineFast(GetTypeHash(InKey.NodeKey), GetTypeHash(InKey.AssetPath)));
161 Возвращает Hash
```

<a id="sym-688540"></a>

## Metasound::Frontend::ISearchEngine::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendSearchEngine.h, строка 37 · prototype

```
UE_API ISearchEngine & Metasound::Frontend::ISearchEngine::Get()
```

[Разбор связанной реализации](symbols-0686.md#sym-685817)

Комментарий исходника

```
Return an instance of a search engine.
```

<a id="sym-688541"></a>

## Metasound::Frontend::ISearchEngine::~ISearchEngine

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendSearchEngine.h, строка 39 · prototype

```
Metasound::Frontend::ISearchEngine::~ISearchEngine()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688542"></a>

## Metasound::Frontend::ISearchEngine::Prime

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendSearchEngine.h, строка 42 · prototype

```
void Metasound::Frontend::ISearchEngine::Prime()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688543"></a>

## Metasound::Frontend::ISearchEngine::FindRegisteredClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendSearchEngine.h, строка 45 · prototype

```
bool Metasound::Frontend::ISearchEngine::FindRegisteredClass(const FMetasoundFrontendClassName & InName,int32 InMajorVersion,FMetaSoundClassInfo & OutClass)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688544"></a>

## Metasound::Frontend::ISearchEngine::FindClassWithHighestMinorVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendSearchEngine.h, строка 48 · prototype

```
bool Metasound::Frontend::ISearchEngine::FindClassWithHighestMinorVersion(const FMetasoundFrontendClassName & InName,int32 InMajorVersion,FMetasoundFrontendClass & OutClass)
```

[Разбор связанной реализации](symbols-0686.md#sym-685814)

<a id="sym-688545"></a>

## Metasound::Frontend::ISearchEngine::FindAllRegisteredInterfacesWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendSearchEngine.h, строка 51 · prototype

```
TArray<FMetasoundFrontendVersion> Metasound::Frontend::ISearchEngine::FindAllRegisteredInterfacesWithName(FName InInterfaceName)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688546"></a>

## Metasound::Frontend::ISearchEngine::FindHighestInterfaceVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendSearchEngine.h, строка 54 · prototype

```
bool Metasound::Frontend::ISearchEngine::FindHighestInterfaceVersion(FName InInterfaceName,FMetasoundFrontendVersion & OutVersion)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688547"></a>

## Metasound::Frontend::ISearchEngine::FindInterfaceWithHighestVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendSearchEngine.h, строка 57 · prototype

```
bool Metasound::Frontend::ISearchEngine::FindInterfaceWithHighestVersion(FName InInterfaceName,FMetasoundFrontendInterface & OutInterface)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688548"></a>

## Metasound::Frontend::ISearchEngine::FindUClassDefaultInterfaceVersions

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendSearchEngine.h, строка 60 · prototype

```
TArray<FMetasoundFrontendVersion> Metasound::Frontend::ISearchEngine::FindUClassDefaultInterfaceVersions(const FTopLevelAssetPath & InUClassPath)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688549"></a>

## Metasound::Frontend::ISearchEngine::FindAllClasses

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendSearchEngine.h, строка 67 · prototype

```
TArray<FMetaSoundClassInfo> Metasound::Frontend::ISearchEngine::FindAllClasses(EResultVersion Options,bool bIncludeUnloadedAssets=false)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688550"></a>

## Metasound::Frontend::ISearchEngine::FindAllClasses

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendSearchEngine.h, строка 70 · prototype

```
TArray<FMetasoundFrontendClass> Metasound::Frontend::ISearchEngine::FindAllClasses(bool bInIncludeAllVersions)
```

[Разбор связанной реализации](symbols-0686.md#sym-685815)

<a id="sym-688551"></a>

## Metasound::Frontend::ISearchEngine::FindClassesWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendSearchEngine.h, строка 75 · prototype

```
TArray<FMetaSoundClassInfo> Metasound::Frontend::ISearchEngine::FindClassesWithName(const FMetasoundFrontendClassName & InName,ESortByVersion SortByVersion=ESortByVersion::Yes)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688552"></a>

## Metasound::Frontend::ISearchEngine::FindClassesWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendSearchEngine.h, строка 80 · prototype

```
TArray<FMetasoundFrontendClass> Metasound::Frontend::ISearchEngine::FindClassesWithName(const FMetasoundFrontendClassName & InName,bool bInSortByVersion)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688553"></a>

## Metasound::Frontend::ISearchEngine::FindClassWithHighestVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendSearchEngine.h, строка 84 · prototype

```
bool Metasound::Frontend::ISearchEngine::FindClassWithHighestVersion(const FMetasoundFrontendClassName & InName,FMetaSoundClassInfo & OutInfo)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688554"></a>

## Metasound::Frontend::ISearchEngine::FindClassWithHighestVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendSearchEngine.h, строка 87 · prototype

```
bool Metasound::Frontend::ISearchEngine::FindClassWithHighestVersion(const FMetasoundFrontendClassName & InName,FMetasoundFrontendClass & OutClass)
```

[Разбор связанной реализации](symbols-0686.md#sym-685816)

Комментарий исходника

```
(To be deprecated) Find the highest version of a class with the given ClassName. Returns false if not found, true if found.
```

<a id="sym-688555"></a>

## Metasound::Frontend::ISearchEngine::FindAllInterfaceVersions

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendSearchEngine.h, строка 90 · prototype

```
TArray<FMetasoundFrontendVersion> Metasound::Frontend::ISearchEngine::FindAllInterfaceVersions(bool bInIncludeAllVersions=false)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688556"></a>

## Metasound::Frontend::ISearchEngine::FindAllInterfaces

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendSearchEngine.h, строка 93 · function

```
TArray<FMetasoundFrontendInterface> Metasound::Frontend::ISearchEngine::FindAllInterfaces(bool bInIncludeAllVersions=false)
```

AST · строки 93–93

```
93 Возвращает { }
```

<a id="sym-688557"></a>

## Metasound::Frontend::ISearchEngine::ISearchEngine

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendSearchEngine.h, строка 97 · prototype

```
Metasound::Frontend::ISearchEngine::ISearchEngine()
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688558"></a>

## Metasound::Frontend::DocumentTransform::GetVersioningLoggingEnabled

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 34 · prototype

```
UE_API bool Metasound::Frontend::DocumentTransform::GetVersioningLoggingEnabled()
```

[Разбор связанной реализации](symbols-0687.md#sym-686002)

<a id="sym-688559"></a>

## Metasound::Frontend::DocumentTransform::SetVersioningLoggingEnabled

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 35 · prototype

```
UE_API void Metasound::Frontend::DocumentTransform::SetVersioningLoggingEnabled(bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0687.md#sym-686003)

<a id="sym-688560"></a>

## Metasound::Frontend::DocumentTransform::RegisterNodeDisplayNameProjection

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 36 · prototype

```
UE_API void Metasound::Frontend::DocumentTransform::RegisterNodeDisplayNameProjection(FGetNodeDisplayNameProjection && InNameProjection)
```

[Разбор связанной реализации](symbols-0687.md#sym-686004)

<a id="sym-688561"></a>

## Metasound::Frontend::DocumentTransform::GetNodeDisplayNameProjection

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 37 · prototype

```
UE_API FGetNodeDisplayNameProjectionRef Metasound::Frontend::DocumentTransform::GetNodeDisplayNameProjection()
```

[Разбор связанной реализации](symbols-0687.md#sym-686005)

<a id="sym-688562"></a>

## Metasound::Frontend::IBuilderTransform::~IBuilderTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 44 · prototype

```
Metasound::Frontend::IBuilderTransform::~IBuilderTransform()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688563"></a>

## Metasound::Frontend::IBuilderTransform::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 46 · prototype

```
bool Metasound::Frontend::IBuilderTransform::Transform(FMetaSoundFrontendDocumentBuilder & InOutBuilder) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688564"></a>

## Metasound::Frontend::IBuilderVersionTransform::~IBuilderVersionTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 52 · prototype

```
Metasound::Frontend::IBuilderVersionTransform::~IBuilderVersionTransform()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688565"></a>

## Metasound::Frontend::IBuilderVersionTransform::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 55 · prototype

```
const FMetasoundFrontendVersion & Metasound::Frontend::IBuilderVersionTransform::GetVersion() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688566"></a>

## Metasound::Frontend::IDocumentTransform::~IDocumentTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 62 · prototype

```
Metasound::Frontend::IDocumentTransform::~IDocumentTransform()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688567"></a>

## Metasound::Frontend::IDocumentTransform::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 65 · prototype

```
bool Metasound::Frontend::IDocumentTransform::Transform(FDocumentHandle InDocument) const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688568"></a>

## Metasound::Frontend::IDocumentTransform::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 73 · prototype

```
UE_API bool Metasound::Frontend::IDocumentTransform::Transform(FMetasoundFrontendDocument & InOutDocument) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686006)

Комментарий исходника

```
Return true if InDocument was modified, false otherwise.
This function is soft deprecated.  It is not pure virtual
to grandfather in old transform implementation. Old transforms
should be deprecated and rewritten to use the Controller-less
API in the interest of better performance and simplicity.
```

<a id="sym-688569"></a>

## Metasound::Frontend::IGraphTransform::~IGraphTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 79 · prototype

```
Metasound::Frontend::IGraphTransform::~IGraphTransform()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688570"></a>

## Metasound::Frontend::IGraphTransform::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 81 · prototype

```
bool Metasound::Frontend::IGraphTransform::Transform(FMetasoundFrontendGraph & InOutGraph) const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688571"></a>

## Metasound::Frontend::INodeTransform::~INodeTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 88 · prototype

```
Metasound::Frontend::INodeTransform::~INodeTransform()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688572"></a>

## Metasound::Frontend::INodeTransform::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 90 · prototype

```
UE_API bool Metasound::Frontend::INodeTransform::Transform(const FGuid & InNodeID,FMetaSoundFrontendDocumentBuilder & OutBuilder) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686007)

<a id="sym-688573"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::FModifyRootGraphInterfaces

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 97 · prototype

```
UE_API Metasound::Frontend::FModifyRootGraphInterfaces::FModifyRootGraphInterfaces(const TArray<FMetasoundFrontendInterface> & InInterfacesToRemove,const TArray<FMetasoundFrontendInterface> & InInterfacesToAdd)
```

[Разбор связанной реализации](symbols-0687.md#sym-686008)

<a id="sym-688574"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::FModifyRootGraphInterfaces

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 98 · prototype

```
UE_API Metasound::Frontend::FModifyRootGraphInterfaces::FModifyRootGraphInterfaces(const TArray<FMetasoundFrontendVersion> & InInterfaceVersionsToRemove,const TArray<FMetasoundFrontendVersion> & InInterfaceVersionsToAdd)
```

[Разбор связанной реализации](symbols-0687.md#sym-686009)

<a id="sym-688575"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::SetDefaultNodeLocations

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 103 · prototype

```
UE_API void Metasound::Frontend::FModifyRootGraphInterfaces::SetDefaultNodeLocations(bool bInSetDefaultNodeLocations)
```

[Разбор связанной реализации](symbols-0687.md#sym-686012)

Комментарий исходника

```
Whether or not to propagate node locations to new members. Setting to false
results in members not having a default physical location in the editor graph.
```

<a id="sym-688576"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::SetNamePairingFunction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 109 · prototype

```
UE_API void Metasound::Frontend::FModifyRootGraphInterfaces::SetNamePairingFunction(const TFunction<bool (FName,FName)> & InNamePairingFunction)
```

[Разбор связанной реализации](symbols-0687.md#sym-686013)

Комментарий исходника

```
Override function used to match removed members with added members, allowing
transform to preserve connections made between removed interface members & new interface members
that may be related but not be named the same.
```

<a id="sym-688577"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 111 · prototype

```
UE_API bool Metasound::Frontend::FModifyRootGraphInterfaces::Transform(FDocumentHandle InDocument) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686020)

<a id="sym-688578"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 112 · prototype

```
UE_API bool Metasound::Frontend::FModifyRootGraphInterfaces::Transform(FMetasoundFrontendDocument & InOutDocument) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686021)

<a id="sym-688579"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::AddMissingVertices

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 115 · prototype

```
bool Metasound::Frontend::FModifyRootGraphInterfaces::AddMissingVertices(FGraphHandle GraphHandle) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686014)

<a id="sym-688580"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::Init

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 116 · prototype

```
void Metasound::Frontend::FModifyRootGraphInterfaces::Init(const TFunction<bool (FName,FName)> * InNamePairingFunction=nullptr)
```

[Разбор связанной реализации](symbols-0687.md#sym-686015)

<a id="sym-688581"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::SwapPairedVertices

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 117 · prototype

```
bool Metasound::Frontend::FModifyRootGraphInterfaces::SwapPairedVertices(FGraphHandle GraphHandle) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686019)

<a id="sym-688582"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::RemoveUnsupportedVertices

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 118 · prototype

```
bool Metasound::Frontend::FModifyRootGraphInterfaces::RemoveUnsupportedVertices(FGraphHandle GraphHandle) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686018)

<a id="sym-688583"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::UpdateInterfacesInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 119 · prototype

```
bool Metasound::Frontend::FModifyRootGraphInterfaces::UpdateInterfacesInternal(FDocumentHandle DocumentHandle) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686022)

<a id="sym-688584"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::UpdateAddedVertexNodePositions

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 122 · prototype

```
void Metasound::Frontend::FModifyRootGraphInterfaces::UpdateAddedVertexNodePositions(FGraphHandle GraphHandle) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686023)

<a id="sym-688585"></a>

## Metasound::Frontend::FUpdateRootGraphInterface::FUpdateRootGraphInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 156 · function

```
Metasound::Frontend::FUpdateRootGraphInterface::FUpdateRootGraphInterface(const FMetasoundFrontendVersion & InInterfaceVersion,const FString & InOwningAssetName=FString (TEXT ("Unknown")))
```

AST · строки 156–158

```
157 Пустое тело функции.
```

<a id="sym-688586"></a>

## Metasound::Frontend::FUpdateRootGraphInterface::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 161 · function

```
bool Metasound::Frontend::FUpdateRootGraphInterface::Transform(FDocumentHandle InDocument) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 161–161

```
161 Возвращает false
```

<a id="sym-688587"></a>

## Metasound::Frontend::FRebuildPresetRootGraph::FRebuildPresetRootGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 174 · function

```
Metasound::Frontend::FRebuildPresetRootGraph::FRebuildPresetRootGraph(FConstDocumentHandle InReferencedDocument)
```

AST · строки 174–177

```
175 Инициализирует — : ParentBuilder(nullptr)
176 Пустое тело функции.
```

<a id="sym-688588"></a>

## Metasound::Frontend::FRebuildPresetRootGraph::FRebuildPresetRootGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 179 · function

```
Metasound::Frontend::FRebuildPresetRootGraph::FRebuildPresetRootGraph(const FMetaSoundFrontendDocumentBuilder & InParentDocumentBuilder)
```

AST · строки 179–182

```
180 Инициализирует — : ParentBuilder(&InParentDocumentBuilder)
181 Пустое тело функции.
```

<a id="sym-688589"></a>

## Metasound::Frontend::FRebuildPresetRootGraph::FRebuildPresetRootGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 185 · prototype

```
UE_API Metasound::Frontend::FRebuildPresetRootGraph::FRebuildPresetRootGraph(const FMetasoundFrontendDocument & InReferencedDocument)
```

[Разбор связанной реализации](symbols-0687.md#sym-686041)

<a id="sym-688590"></a>

## Metasound::Frontend::FRebuildPresetRootGraph::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 188 · prototype

```
UE_API bool Metasound::Frontend::FRebuildPresetRootGraph::Transform(FDocumentHandle InDocument) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686040)

<a id="sym-688591"></a>

## Metasound::Frontend::FRebuildPresetRootGraph::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 191 · prototype

```
UE_API bool Metasound::Frontend::FRebuildPresetRootGraph::Transform(FMetasoundFrontendDocument & InOutDocument) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686042)

<a id="sym-688592"></a>

## Metasound::Frontend::FRebuildPresetRootGraph::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 193 · prototype

```
UE_API bool Metasound::Frontend::FRebuildPresetRootGraph::Transform(FMetaSoundFrontendDocumentBuilder & InOutBuilderToTransform) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686043)

<a id="sym-688593"></a>

## Metasound::Frontend::FRebuildPresetRootGraph::GenerateRequiredClassInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 199 · prototype

```
TArray<FMetasoundFrontendClassInput> Metasound::Frontend::FRebuildPresetRootGraph::GenerateRequiredClassInputs(FMetaSoundFrontendDocumentBuilder & InDocumentToTransformBuilder) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686053)

Комментарий исходника

```
Get the class inputs needed for this preset. Input literals set on
the preset graph will be used if they are set as overriding
the default from the parent graph.
```

<a id="sym-688594"></a>

## Metasound::Frontend::FRebuildPresetRootGraph::GenerateRequiredClassOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 202 · prototype

```
TArray<FMetasoundFrontendClassOutput> Metasound::Frontend::FRebuildPresetRootGraph::GenerateRequiredClassOutputs(FMetaSoundFrontendDocumentBuilder & InDocumentToTransformBuilder) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686057)

Комментарий исходника

```
Get the class Outputs needed for this preset.
```

<a id="sym-688595"></a>

## Metasound::Frontend::FRebuildPresetRootGraph::AddAndConnectInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 205 · prototype

```
void Metasound::Frontend::FRebuildPresetRootGraph::AddAndConnectInputs(const FMetaSoundFrontendPresetTemplate & PresetTemplate,const TArray<FMetasoundFrontendClassInput> & InClassInputs,FMetaSoundFrontendDocumentBuilder & InOutBuilderToTransform,const FGuid & InReferencedNodeID) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686049)

Комментарий исходника

```
Add inputs to parent graph and connect to wrapped graph node.
```

<a id="sym-688596"></a>

## Metasound::Frontend::FRebuildPresetRootGraph::AddAndConnectOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 208 · prototype

```
void Metasound::Frontend::FRebuildPresetRootGraph::AddAndConnectOutputs(const TArray<FMetasoundFrontendClassOutput> & InClassOutputs,FMetaSoundFrontendDocumentBuilder & InOutBuilderToTransform,const FGuid & InReferencedNodeID) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686051)

Комментарий исходника

```
Add outputs to parent graph and connect to wrapped graph node.
```

<a id="sym-688597"></a>

## Metasound::Frontend::FRebuildPresetRootGraph::AddMemberMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 212 · prototype

```
void Metasound::Frontend::FRebuildPresetRootGraph::AddMemberMetadata(const FMemberIDToMetadataMap & InCachedMemberMetadata,FMetaSoundFrontendDocumentBuilder & InOutBuilderToTransform) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686045)

<a id="sym-688598"></a>

## Metasound::Frontend::FRebuildPresetRootGraph::CacheMemberMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 213 · prototype

```
FMemberIDToMetadataMap Metasound::Frontend::FRebuildPresetRootGraph::CacheMemberMetadata(const FMetaSoundFrontendPresetTemplate & PresetTemplate,FMetaSoundFrontendDocumentBuilder & InOutBuilderToTransform) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686046)

<a id="sym-688599"></a>

## Metasound::Frontend::FAutoUpdateRootGraph::FAutoUpdateRootGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 231 · function

```
Metasound::Frontend::FAutoUpdateRootGraph::FAutoUpdateRootGraph(FString && InDebugAssetPath,bool bInLogWarningOnDroppedConnection)
```

AST · строки 231–235

```
232 Инициализирует — : DebugAssetPath(MoveTemp(InDebugAssetPath)) , bLogWarningOnDroppedConnection(bInLogWarningOnDroppedConnection)
234 Пустое тело функции.
```

<a id="sym-688600"></a>

## Metasound::Frontend::FAutoUpdateRootGraph::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 238 · prototype

```
UE_API bool Metasound::Frontend::FAutoUpdateRootGraph::Transform(FDocumentHandle InDocument)
```

[Разбор связанной реализации](symbols-0687.md#sym-686039)

<a id="sym-688601"></a>

## Metasound::Frontend::FAutoUpdateRootGraph::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 240 · prototype

```
UE_API bool Metasound::Frontend::FAutoUpdateRootGraph::Transform(FMetaSoundFrontendDocumentBuilder & InOutBuilderToTransform)
```

[Разбор связанной реализации](symbols-0687.md#sym-686030)

<a id="sym-688602"></a>

## Metasound::Frontend::FAutoUpdateRootGraph::CanAutoUpdate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 241 · prototype

```
UE_API bool Metasound::Frontend::FAutoUpdateRootGraph::CanAutoUpdate(const FMetaSoundFrontendDocumentBuilder & InOutBuilderToTransform,const FGuid & InNodeID,const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0687.md#sym-686031)

<a id="sym-688603"></a>

## Metasound::Frontend::FAutoUpdateRootGraph::UpdateExternalDependencies

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 244 · prototype

```
bool Metasound::Frontend::FAutoUpdateRootGraph::UpdateExternalDependencies(FMetaSoundFrontendDocumentBuilder & InOutBuilderToTransform)
```

[Разбор связанной реализации](symbols-0687.md#sym-686036)

Комментарий исходника

```
Helper function to go through external nodes and update dependencies
```

<a id="sym-688604"></a>

## Metasound::Frontend::FAutoUpdateRootGraph::HasInterfaceUpdate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 246 · prototype

```
bool Metasound::Frontend::FAutoUpdateRootGraph::HasInterfaceUpdate(const FMetaSoundFrontendDocumentBuilder & InOutBuilderToTransform,const FGuid & InNodeID,const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0687.md#sym-686033)

<a id="sym-688605"></a>

## Metasound::Frontend::FAutoUpdateRootGraph::HasAutoAppliedCustomUpdateTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 247 · prototype

```
bool Metasound::Frontend::FAutoUpdateRootGraph::HasAutoAppliedCustomUpdateTransform(const FMetasoundFrontendClassName & InClassName,int32 InMajorVersion)
```

[Разбор связанной реализации](symbols-0687.md#sym-686032)

<a id="sym-688606"></a>

## Metasound::Frontend::FAutoUpdateRootGraph::ProcessMinorVersionUpdate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 250 · prototype

```
bool Metasound::Frontend::FAutoUpdateRootGraph::ProcessMinorVersionUpdate(FMetaSoundFrontendDocumentBuilder & InOutBuilderToTransform,const FNodeClassRegistryKey & InCurrentNodeKey,const FNodeClassRegistryKey & InHighestRegistryVersionKey,const FGuid & InNodeID,const FGuid & InPageID,FString * InOutAutoUpdateReasonString=nullptr)
```

[Разбор связанной реализации](symbols-0687.md#sym-686034)

Комментарий исходника

```
Process various updates. Returns true if an update was applied.
```

<a id="sym-688607"></a>

## Metasound::Frontend::FAutoUpdateRootGraph::ProcessMajorVersionUpdate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 251 · prototype

```
bool Metasound::Frontend::FAutoUpdateRootGraph::ProcessMajorVersionUpdate(FMetaSoundFrontendDocumentBuilder & InOutBuilderToTransform,const FNodeClassRegistryKey & InCurrentNodeRegistryKey,const FGuid & InNodeID,const FGuid & InPageID,FNodeClassRegistryKey & OutNewNodeRegistryKey)
```

[Разбор связанной реализации](symbols-0687.md#sym-686035)

<a id="sym-688608"></a>

## Metasound::Frontend::FRenameRootGraphClass::Generate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 265 · function

```
bool Metasound::Frontend::FRenameRootGraphClass::Generate(FDocumentHandle InDocument,const FGuid & InGuid,const FName Namespace={ },const FName Variant={ })
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 265–268

```
267 Возвращает false
```

<a id="sym-688609"></a>

## Metasound::Frontend::FRenameRootGraphClass::Generate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 271 · function

```
bool Metasound::Frontend::FRenameRootGraphClass::Generate(FMetasoundFrontendDocument & InDocument,const FGuid & InGuid,const FName Namespace={ },const FName Variant={ })
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 271–274

```
273 Возвращает false
```

<a id="sym-688610"></a>

## Metasound::Frontend::FRenameRootGraphClass::FRenameRootGraphClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 277 · function

```
Metasound::Frontend::FRenameRootGraphClass::FRenameRootGraphClass(const FMetasoundFrontendClassName InClassName)
```

AST · строки 277–280

```
278 Инициализирует — : NewClassName(InClassName)
279 Пустое тело функции.
```

<a id="sym-688611"></a>

## Metasound::Frontend::FRenameRootGraphClass::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 283 · prototype

```
UE_API bool Metasound::Frontend::FRenameRootGraphClass::Transform(FDocumentHandle InDocument) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686058)

<a id="sym-688612"></a>

## Metasound::Frontend::FRenameRootGraphClass::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundFrontendTransform.h, строка 286 · prototype

```
UE_API bool Metasound::Frontend::FRenameRootGraphClass::Transform(FMetasoundFrontendDocument & InOutDocument) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686059)

<a id="sym-688613"></a>

## Metasound::MetasoundInputNodePrivate::FNonExecutableInputOperatorBase::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 26 · prototype

```
UE_API void Metasound::MetasoundInputNodePrivate::FNonExecutableInputOperatorBase::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0687.md#sym-686133)

<a id="sym-688614"></a>

## Metasound::MetasoundInputNodePrivate::FNonExecutableInputOperatorBase::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 27 · prototype

```
UE_API void Metasound::MetasoundInputNodePrivate::FNonExecutableInputOperatorBase::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0687.md#sym-686134)

<a id="sym-688615"></a>

## Metasound::MetasoundInputNodePrivate::FNonExecutableInputOperatorBase::GetExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 29 · prototype

```
UE_API IOperator::FExecuteFunction Metasound::MetasoundInputNodePrivate::FNonExecutableInputOperatorBase::GetExecuteFunction()
```

[Разбор связанной реализации](symbols-0687.md#sym-686135)

<a id="sym-688616"></a>

## Metasound::MetasoundInputNodePrivate::FNonExecutableInputOperatorBase::GetPostExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 30 · prototype

```
UE_API IOperator::FPostExecuteFunction Metasound::MetasoundInputNodePrivate::FNonExecutableInputOperatorBase::GetPostExecuteFunction()
```

[Разбор связанной реализации](symbols-0687.md#sym-686136)

<a id="sym-688617"></a>

## Metasound::MetasoundInputNodePrivate::FNonExecutableInputOperatorBase::GetResetFunction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 31 · prototype

```
UE_API IOperator::FResetFunction Metasound::MetasoundInputNodePrivate::FNonExecutableInputOperatorBase::GetResetFunction()
```

[Разбор связанной реализации](symbols-0687.md#sym-686137)

<a id="sym-688618"></a>

## Metasound::MetasoundInputNodePrivate::FNonExecutableInputOperatorBase::FNonExecutableInputOperatorBase

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 34 · prototype

```
UE_API Metasound::MetasoundInputNodePrivate::FNonExecutableInputOperatorBase::FNonExecutableInputOperatorBase(const FVertexName & InVertexName,FAnyDataReference && InDataRef)
```

[Разбор связанной реализации](symbols-0687.md#sym-686132)

<a id="sym-688619"></a>

## Metasound::MetasoundInputNodePrivate::FNonExecutableInputPassThroughOperator::FNonExecutableInputPassThroughOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 45 · function

```
Metasound::MetasoundInputNodePrivate::FNonExecutableInputPassThroughOperator::FNonExecutableInputPassThroughOperator(const FVertexName & InVertexName,const TDataReadReference<DataType> & InDataRef)
```

AST · строки 45–48

```
46 Инициализирует — : FNonExecutableInputOperatorBase(InVertexName, FAnyDataReference{InDataRef})
47 Пустое тело функции.
```

<a id="sym-688620"></a>

## Metasound::MetasoundInputNodePrivate::FNonExecutableInputPassThroughOperator::FNonExecutableInputPassThroughOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 51 · function

```
Metasound::MetasoundInputNodePrivate::FNonExecutableInputPassThroughOperator::FNonExecutableInputPassThroughOperator(const FVertexName & InVertexName,const TDataWriteReference<DataType> & InDataRef)
```

AST · строки 51–54

```
52 Инициализирует — : FNonExecutableInputPassThroughOperator(InVertexName, TDataReadReference<DataType>(InDataRef))
53 Пустое тело функции.
```

<a id="sym-688621"></a>

## Metasound::MetasoundInputNodePrivate::TInputValueOperator::TInputValueOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 66 · function

```
Metasound::MetasoundInputNodePrivate::TInputValueOperator::TInputValueOperator(const FName & InVertexName,const TDataValueReference<DataType> & InValueRef)
```

AST · строки 66–69

```
67 Инициализирует — : FNonExecutableInputOperatorBase(InVertexName, FAnyDataReference{InValueRef})
68 Пустое тело функции.
```

<a id="sym-688622"></a>

## Metasound::MetasoundInputNodePrivate::TInputValueOperator::TInputValueOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 71 · function

```
Metasound::MetasoundInputNodePrivate::TInputValueOperator::TInputValueOperator(const FVertexName & InVertexName,const FOperatorSettings & InSettings,const FLiteral & InLiteral)
```

AST · строки 71–74

```
72 Инициализирует — : FNonExecutableInputOperatorBase(InVertexName, FAnyDataReference{TDataValueReferenceLiteralFactory<DataType>::CreateExplicitArgs(InSettings, InLiteral)})
73 Пустое тело функции.
```

<a id="sym-688623"></a>

## Metasound::MetasoundInputNodePrivate::TInputValueOperator::TInputValueOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 76 · function

```
Metasound::MetasoundInputNodePrivate::TInputValueOperator::TInputValueOperator(const FVertexName & InVertexName,const FOperatorSettings & InSettings,const FInputVertexInterfaceData & InInterfaceData)
```

AST · строки 76–79

```
77 Инициализирует — : FNonExecutableInputOperatorBase(InVertexName, FAnyDataReference{InInterfaceData.GetOrCreateDefaultDataValueReference<DataType>(InVertexName, InSettings)})
78 Пустое тело функции.
```

<a id="sym-688624"></a>

## Metasound::MetasoundInputNodePrivate::TPostExecutableInputOperator::TPostExecutableInputOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 90 · function

```
Metasound::MetasoundInputNodePrivate::TPostExecutableInputOperator::TPostExecutableInputOperator(const FVertexName & InDataReferenceName,TDataWriteReference<DataType> InValue)
```

AST · строки 90–94

```
91 Инициализирует — : DataReferenceName(InDataReferenceName) , DataRef(InValue)
93 Пустое тело функции.
```

<a id="sym-688625"></a>

## Metasound::MetasoundInputNodePrivate::TPostExecutableInputOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 96 · function

```
void Metasound::MetasoundInputNodePrivate::TPostExecutableInputOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

Передаёт управление InOutVertexData.BindVertex с аргументами DataReferenceName, DataRef. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает InOutVertexData.BindVertex(DataReferenceName, DataRef)
```

<a id="sym-688626"></a>

## Metasound::MetasoundInputNodePrivate::TPostExecutableInputOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 101 · function

```
void Metasound::MetasoundInputNodePrivate::TPostExecutableInputOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 101–104

```
103 Вызывает InOutVertexData.BindReadVertex<DataType>(DataReferenceName, DataRef)
```

<a id="sym-688627"></a>

## Metasound::MetasoundInputNodePrivate::TPostExecutableInputOperator::GetExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 106 · function

```
FExecuteFunction Metasound::MetasoundInputNodePrivate::TPostExecutableInputOperator::GetExecuteFunction()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 106–109

```
108 Возвращает nullptr
```

<a id="sym-688628"></a>

## Metasound::MetasoundInputNodePrivate::TPostExecutableInputOperator::GetPostExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 111 · function

```
FPostExecuteFunction Metasound::MetasoundInputNodePrivate::TPostExecutableInputOperator::GetPostExecuteFunction()
```

AST · строки 111–124

```
116 Если (DataRef.GetAccessType() == EDataReferenceAccessType::Write)
118   Возвращает &PostExecute
120 Иначе
122   Возвращает nullptr
```

<a id="sym-688629"></a>

## Metasound::MetasoundInputNodePrivate::TPostExecutableInputOperator::GetResetFunction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 126 · function

```
FResetFunction Metasound::MetasoundInputNodePrivate::TPostExecutableInputOperator::GetResetFunction()
```

AST · строки 126–139

```
131 Если (DataRef.GetAccessType() == EDataReferenceAccessType::Write)
133   Возвращает &NoOpReset
135 Иначе
137   Возвращает nullptr
```

<a id="sym-688630"></a>

## Metasound::MetasoundInputNodePrivate::TPostExecutableInputOperator::NoOpReset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 142 · function

```
void Metasound::MetasoundInputNodePrivate::TPostExecutableInputOperator::NoOpReset(IOperator * InOperator,const IOperator::FResetParams & InParams)
```

AST · строки 142–147

```
143 Пустое тело функции.
```

<a id="sym-688631"></a>

## Metasound::MetasoundInputNodePrivate::TPostExecutableInputOperator::PostExecute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 149 · function

```
void Metasound::MetasoundInputNodePrivate::TPostExecutableInputOperator::PostExecute(IOperator * InOperator)
```

AST · строки 149–161

```
151 Операция — using FPostExecutableInputOperator = TPostExecutableInputOperator<DataType>;
153 Объявляет — FPostExecutableInputOperator* DerivedOperator = static_cast<FPostExecutableInputOperator*>(InOperator);
154 Вызывает check(nullptr != DerivedOperator)
156 Объявляет — DataType* Value = DerivedOperator->DataRef.template GetWritableValue<DataType>();
157 Если (ensure(Value != nullptr))
159   Вызывает TPostExecutableDataType<DataType>::PostExecute(*Value)
```

<a id="sym-688632"></a>

## Metasound::MetasoundInputNodePrivate::TResetablePostExecutableInputOperator::TResetablePostExecutableInputOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 179 · function

```
Metasound::MetasoundInputNodePrivate::TResetablePostExecutableInputOperator::TResetablePostExecutableInputOperator(const FVertexName & InDataReferenceName,const FOperatorSettings & InSettings,const FLiteral & InLiteral)
```

AST · строки 179–183

```
180 Инициализирует — : TPostExecutableInputOperator<DataType>(InDataReferenceName, FDataWriteReferenceFactory::CreateExplicitArgs(InSettings, InLiteral)) , Literal(InLiteral)
182 Пустое тело функции.
```

<a id="sym-688633"></a>

## Metasound::MetasoundInputNodePrivate::TResetablePostExecutableInputOperator::TResetablePostExecutableInputOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 185 · function

```
Metasound::MetasoundInputNodePrivate::TResetablePostExecutableInputOperator::TResetablePostExecutableInputOperator(const FVertexName & InDataReferenceName,const FOperatorSettings & InSettings,const FInputVertexInterfaceData & InData)
```

AST · строки 185–190

```
186 Инициализирует — : TPostExecutableInputOperator<DataType>(InDataReferenceName, InData.GetOrCreateDefaultDataWriteReference<DataType>(InDataReferenceName, InSettings)) , Literal(InData.GetVertex(InDataReferenceName).GetDefaultLiteral())
189 Вызывает checkf(!InData.IsVertexBound(InDataReferenceName), TEXT("Vertex %s should not be bound when using TResetablePostExecutableInputOperator"), *InDataReferenceName.ToString())
```

<a id="sym-688634"></a>

## Metasound::MetasoundInputNodePrivate::TResetablePostExecutableInputOperator::GetResetFunction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 192 · function

```
IOperator::FResetFunction Metasound::MetasoundInputNodePrivate::TResetablePostExecutableInputOperator::GetResetFunction()
```

AST · строки 192–203

```
194 Если (DataRef.GetAccessType() == EDataReferenceAccessType::Write)
196   Возвращает &Reset
198 Иначе
201   Возвращает nullptr
```

<a id="sym-688635"></a>

## Metasound::MetasoundInputNodePrivate::TResetablePostExecutableInputOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 207 · function

```
void Metasound::MetasoundInputNodePrivate::TResetablePostExecutableInputOperator::Reset(IOperator * InOperator,const IOperator::FResetParams & InParams)
```

AST · строки 207–219

```
209 Операция — using FResetablePostExecutableInputOperator = TResetablePostExecutableInputOperator<DataType>;
211 Объявляет — FResetablePostExecutableInputOperator* Operator = static_cast<FResetablePostExecutableInputOperator*>(InOperator);
212 Вызывает check(nullptr != Operator)
214 Объявляет — DataType* Value = Operator->DataRef.template GetWritableValue<DataType>();
215 Если (ensure(Value != nullptr))
217   Записывает в *Value значение TDataTypeLiteralFactory<DataType>::CreateExplicitArgs(InParams.OperatorSettings, Operator->Literal)
```

<a id="sym-688636"></a>

## Metasound::MetasoundInputNodePrivate::TInputNodeOperatorFactory::CreatePassThroughDataReference

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 264 · function

```
FPassThroughDataReference Metasound::MetasoundInputNodePrivate::TInputNodeOperatorFactory::CreatePassThroughDataReference(const FAnyDataReference & InRef)
```

AST · строки 264–278

```
266 Если (bIsReferenceVertexAccess)
268   Возвращает InRef.GetDataReadReference<DataType>()
270 Иначе
270   Если (bIsValueVertexAccess)
272     Возвращает InRef.GetDataValueReference<DataType>()
274   Иначе
276     Операция — static_assert("Unsupported EVertexAccessType");
```

<a id="sym-688637"></a>

## Metasound::MetasoundInputNodePrivate::TInputNodeOperatorFactory::TInputNodeOperatorFactory

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 281 · function

```
Metasound::MetasoundInputNodePrivate::TInputNodeOperatorFactory::TInputNodeOperatorFactory(const FVertexName & InVertexName)
```

AST · строки 281–284

```
282 Инициализирует — : VertexName(InVertexName)
283 Пустое тело функции.
```

<a id="sym-688638"></a>

## Metasound::MetasoundInputNodePrivate::TInputNodeOperatorFactory::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 286 · function

```
TUniquePtr<IOperator> Metasound::MetasoundInputNodePrivate::TInputNodeOperatorFactory::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 286–307

```
288 Объявляет — using namespace MetasoundInputNodePrivate;
290 Если (const FAnyDataReference* Ref = InParams.InputData.FindDataReference(VertexName))
292   Если (bIsReferenceVertexAccess)
294     Если (EDataReferenceAccessType::Write == Ref->GetAccessType())
296       Возвращает MakeUnique<TNonOwningInputOperator<DataType, VertexAccess>>(VertexName, Ref->GetDataWriteReference<DataType>())
300   Возвращает MakeUnique<TPassThroughOperator<DataType, VertexAccess>>(VertexName, CreatePassThroughDataReference(*Ref))
302 Иначе
305   Возвращает MakeUnique<TInputOperator<DataType, VertexAccess>>(VertexName, InParams.OperatorSettings, InParams.InputData)
```

<a id="sym-688639"></a>

## Metasound::FInputNode::GetVariantName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 320 · prototype

```
FName Metasound::FInputNode::GetVariantName(EVertexAccessType InVertexAccess)
```

[Разбор связанной реализации](symbols-0687.md#sym-686138)

Комментарий исходника

```
Use Variant names to differentiate between normal input nodes and constructor
input nodes.
```

<a id="sym-688640"></a>

## Metasound::FInputNode::CreateVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 322 · prototype

```
FVertexInterface Metasound::FInputNode::CreateVertexInterface(const FVertexName & InVertexName,const FName & InDataTypeName,EVertexAccessType InVertexAccess,const FLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0687.md#sym-686139)

<a id="sym-688641"></a>

## Metasound::FInputNode::CreateDefaultVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 326 · prototype

```
UE_API FVertexInterface Metasound::FInputNode::CreateDefaultVertexInterface(const FVertexName & InVertexName,const FName & InDataTypeName,EVertexAccessType InVertexAccess,const FLiteral * InDefaultLiteral=nullptr)
```

[Разбор связанной реализации](symbols-0687.md#sym-686140)

<a id="sym-688642"></a>

## Metasound::FInputNode::FInputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 328 · prototype

```
UE_API Metasound::FInputNode::FInputNode(FOperatorFactorySharedRef InFactory,FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InClassMetadata)
```

[Разбор связанной реализации](symbols-0687.md#sym-686145)

<a id="sym-688643"></a>

## Metasound::FInputNode::GetInputDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 331 · prototype

```
UE_API FText Metasound::FInputNode::GetInputDescription()
```

[Разбор связанной реализации](symbols-0687.md#sym-686141)

<a id="sym-688644"></a>

## Metasound::FInputNode::GetNodeMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 333 · prototype

```
UE_API FNodeClassMetadata Metasound::FInputNode::GetNodeMetadata(const FVertexName & InVertexName,const FName & InDataTypeName,EVertexAccessType InVertexAccess)
```

[Разбор связанной реализации](symbols-0687.md#sym-686142)

<a id="sym-688645"></a>

## Metasound::FInputNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 334 · prototype

```
UE_API FNodeClassMetadata Metasound::FInputNode::CreateNodeClassMetadata(const FVertexName & InVertexName,const FName & InDataTypeName,EVertexAccessType InVertexAccess)
```

[Разбор связанной реализации](symbols-0687.md#sym-686143)

<a id="sym-688646"></a>

## Metasound::FInputNode::FInputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 338 · prototype

```
UE_API Metasound::FInputNode::FInputNode(FInputNodeConstructorParams && InParams,const FName & InDataTypeName,EVertexAccessType InVertexAccess,FOperatorFactorySharedRef InFactory)
```

[Разбор связанной реализации](symbols-0687.md#sym-686144)

Комментарий исходника

```
Construct a TInputNode using the TInputOperatorLiteralFactory<> and moving
InParam to the TInputOperatorLiteralFactory constructor.
```

<a id="sym-688647"></a>

## Metasound::FInputNode::GetVertexName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 342 · prototype

```
UE_API const FVertexName & Metasound::FInputNode::GetVertexName() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686146)

<a id="sym-688648"></a>

## Metasound::FInputNode::GetDefaultOperatorFactory

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 344 · prototype

```
UE_API TSharedRef<IOperatorFactory,ESPMode::ThreadSafe> Metasound::FInputNode::GetDefaultOperatorFactory() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686147)

<a id="sym-688649"></a>

## Metasound::TInputNode::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 367 · function

```
FNodeClassMetadata Metasound::TInputNode::GetNodeInfo(const FVertexName & InVertexName)
```

AST · строки 367–370

```
369 Возвращает FInputNode::CreateNodeClassMetadata(InVertexName, GetMetasoundDataTypeName<DataType>(), VertexAccess)
```

<a id="sym-688650"></a>

## Metasound::TInputNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 372 · function

```
FNodeClassMetadata Metasound::TInputNode::CreateNodeClassMetadata(const FVertexName & InVertexName)
```

AST · строки 372–375

```
374 Возвращает FInputNode::CreateNodeClassMetadata(InVertexName, GetMetasoundDataTypeName<DataType>(), VertexAccess)
```

<a id="sym-688651"></a>

## Metasound::TInputNode::TInputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 379 · function

```
Metasound::TInputNode::TInputNode(FInputNodeConstructorParams && InParams)
```

AST · строки 379–382

```
380 Инициализирует — : FInputNode(MoveTemp(InParams), GetMetasoundDataTypeName<DataType>(), VertexAccess, MakeShared<MetasoundInputNodePrivate::TInputNodeOperatorFactory<DataType, VertexAccess>>(InParams.VertexName))
381 Пустое тело функции.
```

<a id="sym-688652"></a>

## Metasound::TInputNode::TInputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundInputNode.h, строка 384 · function

```
Metasound::TInputNode::TInputNode(const FVertexName & InVertexName,FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InClassMetadata)
```

AST · строки 384–387

```
385 Инициализирует — : FInputNode(MakeShared<MetasoundInputNodePrivate::TInputNodeOperatorFactory<DataType, VertexAccess>>(InVertexName), MoveTemp(InNodeData), MoveTemp(InClassMetadata))
386 Пустое тело функции.
```

<a id="sym-688653"></a>

## Metasound::TLiteralOperator::TLiteralOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundLiteralNode.h, строка 31 · function

```
Metasound::TLiteralOperator::TLiteralOperator(TDataValueReference<DataType> InValue)
```

AST · строки 31–34

```
32 Инициализирует — : Value (InValue)
33 Пустое тело функции.
```

<a id="sym-688654"></a>

## Metasound::TLiteralOperator::~TLiteralOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundLiteralNode.h, строка 36 · prototype

```
Metasound::TLiteralOperator::~TLiteralOperator()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688655"></a>

## Metasound::TLiteralOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundLiteralNode.h, строка 38 · function

```
void Metasound::TLiteralOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-688656"></a>

## Metasound::TLiteralOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundLiteralNode.h, строка 42 · function

```
void Metasound::TLiteralOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 42–46

```
44 Объявляет — using namespace LiteralNodeNames;
45 Вызывает InVertexData.BindValueVertex(METASOUND_GET_PARAM_NAME(OutputValue), Value)
```

<a id="sym-688657"></a>

## Metasound::TExecutableLiteralOperator::TExecutableLiteralOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundLiteralNode.h, строка 65 · function

```
Metasound::TExecutableLiteralOperator::TExecutableLiteralOperator(const FOperatorSettings & InSettings,const FLiteral & InLiteral)
```

AST · строки 65–72

```
68 Инициализирует — : Literal(InLiteral) , InputValue(TDataWriteReferenceLiteralFactory<DataType>::CreateExplicitArgs(InSettings, InLiteral)) , OutputValue(TDataWriteReferenceLiteralFactory<DataType>::CreateExplicitArgs(InSettings, InLiteral))
71 Пустое тело функции.
```

<a id="sym-688658"></a>

## Metasound::TExecutableLiteralOperator::~TExecutableLiteralOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundLiteralNode.h, строка 74 · prototype

```
Metasound::TExecutableLiteralOperator::~TExecutableLiteralOperator()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688659"></a>

## Metasound::TExecutableLiteralOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundLiteralNode.h, строка 76 · function

```
void Metasound::TExecutableLiteralOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 76–78

```
77 Пустое тело функции.
```

<a id="sym-688660"></a>

## Metasound::TExecutableLiteralOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundLiteralNode.h, строка 80 · function

```
void Metasound::TExecutableLiteralOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 80–84

```
82 Объявляет — using namespace LiteralNodeNames;
83 Вызывает InVertexData.BindValueVertex(METASOUND_GET_PARAM_NAME(OutputValue), OutputValue)
```

<a id="sym-688661"></a>

## Metasound::TExecutableLiteralOperator::GetInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundLiteralNode.h, строка 86 · function

```
FDataReferenceCollection Metasound::TExecutableLiteralOperator::GetInputs() const
```

AST · строки 86–90

```
88 Объявляет — FDataReferenceCollection Inputs;
89 Возвращает Inputs
```

<a id="sym-688662"></a>

## Metasound::TExecutableLiteralOperator::GetOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundLiteralNode.h, строка 92 · function

```
FDataReferenceCollection Metasound::TExecutableLiteralOperator::GetOutputs() const
```

AST · строки 92–98

```
94 Объявляет — using namespace LiteralNodeNames;
95 Объявляет — FDataReferenceCollection Outputs;
96 Вызывает Outputs.AddDataReadReference<DataType>(METASOUND_GET_PARAM_NAME(OutputValue), OutputValue)
97 Возвращает Outputs
```

<a id="sym-688663"></a>

## Metasound::TExecutableLiteralOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundLiteralNode.h, строка 100 · function

```
void Metasound::TExecutableLiteralOperator::Execute()
```

AST · строки 100–103

```
102 Вызывает TExecutableDataType<DataType>::Execute(*InputValue, *OutputValue)
```

<a id="sym-688664"></a>

## Metasound::TExecutableLiteralOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundLiteralNode.h, строка 105 · function

```
void Metasound::TExecutableLiteralOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 105–108

```
107 Записывает в *OutputValue значение *InputValue = TDataTypeLiteralFactory<DataType>::CreateExplicitArgs(InParams.OperatorSettings, Literal)
```

<a id="sym-688665"></a>

## Metasound::TLiteralOperatorLiteralFactory::TLiteralOperatorLiteralFactory

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundLiteralNode.h, строка 125 · function

```
Metasound::TLiteralOperatorLiteralFactory::TLiteralOperatorLiteralFactory(FLiteral && InInitParam)
```

AST · строки 125–128

```
126 Инициализирует — : InitParam(MoveTemp(InInitParam))
127 Пустое тело функции.
```

<a id="sym-688666"></a>

## Metasound::TLiteralOperatorLiteralFactory::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundLiteralNode.h, строка 130 · prototype

```
TUniquePtr<IOperator> Metasound::TLiteralOperatorLiteralFactory::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0689.md#sym-688676)

<a id="sym-688667"></a>

## Metasound::TLiteralOperatorLiteralFactory::FLiteralOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundLiteralNode.h, строка 139 · function

```
void Metasound::TLiteralOperatorLiteralFactory::FLiteralOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 139–143

```
140 Пустое тело функции.
```

<a id="sym-688668"></a>

## Metasound::FLiteralNode::CreateVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundLiteralNode.h, строка 153 · prototype

```
UE_API FVertexInterface Metasound::FLiteralNode::CreateVertexInterface(const FName & InDataTypeName,EVertexAccessType InAccessType)
```

[Разбор связанной реализации](symbols-0687.md#sym-686174)

<a id="sym-688669"></a>

## Metasound::FLiteralNode::GetNodeMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundLiteralNode.h, строка 157 · prototype

```
UE_API FNodeClassMetadata Metasound::FLiteralNode::GetNodeMetadata(const FName & InDataTypeName,EVertexAccessType InAccessType)
```

[Разбор связанной реализации](symbols-0687.md#sym-686175)

<a id="sym-688670"></a>

## Metasound::FLiteralNode::FLiteralNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundLiteralNode.h, строка 159 · prototype

```
UE_API Metasound::FLiteralNode::FLiteralNode(const FVertexName & InInstanceName,const FGuid & InInstanceID,const FName & InDataTypeName,EVertexAccessType InAccessType,FOperatorFactorySharedRef InFactory)
```

[Разбор связанной реализации](symbols-0687.md#sym-686176)

<a id="sym-688671"></a>

## Metasound::FLiteralNode::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundLiteralNode.h, строка 161 · prototype

```
UE_API const FVertexInterface & Metasound::FLiteralNode::GetVertexInterface() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686177)

<a id="sym-688672"></a>

## Metasound::FLiteralNode::GetDefaultOperatorFactory

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundLiteralNode.h, строка 163 · prototype

```
UE_API TSharedRef<IOperatorFactory,ESPMode::ThreadSafe> Metasound::FLiteralNode::GetDefaultOperatorFactory() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686178)

<a id="sym-688673"></a>

## Metasound::TLiteralNode::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundLiteralNode.h, строка 185 · function

```
FVertexInterface Metasound::TLiteralNode::DeclareVertexInterface()
```

AST · строки 185–188

```
187 Возвращает CreateVertexInterface(GetMetasoundDataTypeName<DataType>(), AccessType)
```

<a id="sym-688674"></a>

## Metasound::TLiteralNode::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundLiteralNode.h, строка 190 · function

```
FNodeClassMetadata Metasound::TLiteralNode::GetNodeInfo()
```

AST · строки 190–193

```
192 Возвращает GetNodeMetadata(GetMetasoundDataTypeName<DataType>(), AccessType)
```

<a id="sym-688675"></a>

## Metasound::TLiteralNode::TLiteralNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundLiteralNode.h, строка 197 · function

```
Metasound::TLiteralNode::TLiteralNode(const FVertexName & InInstanceName,const FGuid & InInstanceID,FLiteral && InParam)
```

AST · строки 197–200

```
198 Инициализирует — : FLiteralNode(InInstanceName, InInstanceID, GetMetasoundDataTypeName<DataType>(), AccessType, MakeOperatorFactoryRef<TLiteralOperatorLiteralFactory<DataType>>(MoveTemp(InParam)))
199 Пустое тело функции.
```

<a id="sym-688676"></a>

## Metasound::TLiteralOperatorLiteralFactory::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundLiteralNode.h, строка 205 · function

```
TUniquePtr<IOperator> Metasound::TLiteralOperatorLiteralFactory::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 205–209

```
207 Объявляет — using namespace LiteralNodeNames;
208 Возвращает MakeUnique<FLiteralOperator>(METASOUND_GET_PARAM_NAME(OutputValue), InParams.OperatorSettings, InitParam)
```

<a id="sym-688677"></a>

## Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::FNodeRegistryEntryBase

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundNodeRegistrationMacro.h, строка 37 · prototype

```
UE_API Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::FNodeRegistryEntryBase(const Metasound::FNodeClassMetadata & InMetadata,const FModuleInfo & InOwningModuleInfo)
```

[Разбор связанной реализации](symbols-0687.md#sym-686179)

<a id="sym-688678"></a>

## Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::~FNodeRegistryEntryBase

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundNodeRegistrationMacro.h, строка 39 · prototype

```
Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::~FNodeRegistryEntryBase()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688679"></a>

## Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::GetFrontendClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundNodeRegistrationMacro.h, строка 41 · prototype

```
UE_API const FMetasoundFrontendClass & Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::GetFrontendClass() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686180)

<a id="sym-688680"></a>

## Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::GetImplementedInterfaces

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundNodeRegistrationMacro.h, строка 43 · prototype

```
UE_API const TSet<FMetasoundFrontendVersion> * Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::GetImplementedInterfaces() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686181)

<a id="sym-688681"></a>

## Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::GetDefaultVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundNodeRegistrationMacro.h, строка 45 · prototype

```
UE_API FVertexInterface Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::GetDefaultVertexInterface() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686182)

<a id="sym-688682"></a>

## Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::GetClassInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundNodeRegistrationMacro.h, строка 47 · prototype

```
UE_API const FClassInterface & Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::GetClassInterface() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686183)

<a id="sym-688683"></a>

## Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::CreateFrontendNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundNodeRegistrationMacro.h, строка 49 · prototype

```
UE_API TInstancedStruct<FMetaSoundFrontendNodeConfiguration> Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::CreateFrontendNodeConfiguration() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686184)

<a id="sym-688684"></a>

## Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::IsCompatibleNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundNodeRegistrationMacro.h, строка 50 · prototype

```
UE_API bool Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::IsCompatibleNodeConfiguration(TConstStructView<FMetaSoundFrontendNodeConfiguration> InNodeConfiguration) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686185)

<a id="sym-688685"></a>

## Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::GetPluginName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundNodeRegistrationMacro.h, строка 53 · prototype

```
UE_API FName Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::GetPluginName() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686187)

<a id="sym-688686"></a>

## Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::GetModuleName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundNodeRegistrationMacro.h, строка 55 · prototype

```
UE_API FName Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::GetModuleName() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686188)

<a id="sym-688687"></a>

## Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::GetNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundNodeRegistrationMacro.h, строка 60 · prototype

```
UE_API TSharedRef<const FNodeClassMetadata> Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::GetNodeClassMetadata() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686186)

<a id="sym-688688"></a>

## Metasound::Frontend::NodeRegistrationPrivate::TNodeRegistryEntryBase::CreateNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundNodeRegistrationMacro.h, строка 79 · function

```
TUniquePtr<INode> Metasound::Frontend::NodeRegistrationPrivate::TNodeRegistryEntryBase::CreateNode(FNodeData InNodeData) const
```

AST · строки 79–97

```
81 Если (std::is_constructible_v<TNodeType, ::Metasound::FNodeData, TSharedRef<const FNodeClassMetadata>>)
84   Возвращает MakeUnique<TNodeType>(MoveTemp(InNodeData), GetNodeClassMetadata())
86 Иначе
86   Если (std::is_constructible_v<TNodeType, ::Metasound::FNodeData>)
90     Возвращает MakeUnique<TNodeType>(MoveTemp(InNodeData))
92   Иначе
94     Вызывает checkNoEntry()
95     Возвращает nullptr
```

<a id="sym-688689"></a>

## Metasound::Frontend::NodeRegistrationPrivate::TNodeRegistryEntry::TNodeRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundNodeRegistrationMacro.h, строка 106 · function

```
Metasound::Frontend::NodeRegistrationPrivate::TNodeRegistryEntry::TNodeRegistryEntry(const Metasound::FNodeClassMetadata & InMetadata,const FModuleInfo & InOwningModuleInfo)
```

AST · строки 106–116

```
107 Инициализирует — : TNodeRegistryEntryBase<NodeType>(InMetadata, InOwningModuleInfo)
109 Объявляет — const Metasound::FClassInterface& ClassInterface = this->GetNodeClassMetadata()->DefaultInterface;
110 Если (ClassInterface.ContainsSubInterfaces() || ClassInterface.ContainsVariants())
112   Объявляет — constexpr bool bDerivedFromBaseConfig = std::is_base_of_v<FMetaSoundDynamicInterfaceNodeConfiguration, ConfigurationType>;
113   Вызывает ensureMsgf(bDerivedFromBaseConfig, TEXT("Node with sub-interfaces/variants must use a config deriving from FMetaSoundDynamicInterfaceNodeConfiguration"))
```

<a id="sym-688690"></a>

## Metasound::Frontend::NodeRegistrationPrivate::TNodeRegistryEntry::CreateFrontendNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundNodeRegistrationMacro.h, строка 118 · function

```
TInstancedStruct<FMetaSoundFrontendNodeConfiguration> Metasound::Frontend::NodeRegistrationPrivate::TNodeRegistryEntry::CreateFrontendNodeConfiguration() const
```

AST · строки 118–121

```
120 Возвращает TInstancedStruct<FMetaSoundFrontendNodeConfiguration>::Make<ConfigurationType>()
```

<a id="sym-688691"></a>

## Metasound::Frontend::NodeRegistrationPrivate::TNodeRegistryEntry::IsCompatibleNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundNodeRegistrationMacro.h, строка 123 · function

```
bool Metasound::Frontend::NodeRegistrationPrivate::TNodeRegistryEntry::IsCompatibleNodeConfiguration(TConstStructView<FMetaSoundFrontendNodeConfiguration> InNodeConfiguration) const
```

AST · строки 123–126

```
125 Возвращает InNodeConfiguration.GetScriptStruct() == ConfigurationType::StaticStruct()
```

<a id="sym-688692"></a>

## Metasound::Frontend::NodeRegistrationPrivate::RegisterNodeInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundNodeRegistrationMacro.h, строка 137 · prototype

```
UE_API bool Metasound::Frontend::NodeRegistrationPrivate::RegisterNodeInternal(TUniquePtr<INodeClassRegistryEntry> && InEntry)
```

[Разбор связанной реализации](symbols-0687.md#sym-686189)

<a id="sym-688693"></a>

## Metasound::Frontend::RegisterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundNodeRegistrationMacro.h, строка 141 · function

```
bool Metasound::Frontend::RegisterNode(const FNodeClassMetadata & InMetadata,const FModuleInfo & InOwningModuleInfo)
```

AST · строки 141–160

```
143 Объявляет — using namespace NodeRegistrationPrivate;
144 Если (std::is_void_v<ConfigurationType>)
149   Объявляет — const Metasound::FClassInterface& ClassInterface = InMetadata.DefaultInterface;
150   Если (ClassInterface.ContainsSubInterfaces() || ClassInterface.ContainsVariants())
152     Возвращает NodeRegistrationPrivate::RegisterNodeInternal(MakeUnique<TNodeRegistryEntry<TNodeType, FMetaSoundDynamicInterfaceNodeConfiguration>>(InMetadata, InOwningModuleInfo))
154   Возвращает NodeRegistrationPrivate::RegisterNodeInternal(MakeUnique<TNodeRegistryEntry<TNodeType, void>>(InMetadata, InOwningModuleInfo))
156 Иначе
158   Возвращает NodeRegistrationPrivate::RegisterNodeInternal(MakeUnique<TNodeRegistryEntry<TNodeType, ConfigurationType>>(InMetadata, InOwningModuleInfo))
```

<a id="sym-688694"></a>

## Metasound::Frontend::RegisterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundNodeRegistrationMacro.h, строка 165 · function

```
bool Metasound::Frontend::RegisterNode(const FNodeClassMetadata & InMetadata)
```

AST · строки 165–168

```
167 Возвращает RegisterNode<TNodeType, ConfigurationType>(InMetadata, FModuleInfo{})
```

<a id="sym-688695"></a>

## Metasound::Frontend::RegisterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundNodeRegistrationMacro.h, строка 171 · function

```
bool Metasound::Frontend::RegisterNode(const FModuleInfo & InOwningModuleInfo)
```

AST · строки 171–185

```
173 Операция — static_assert(::Metasound::TIsNodeConstructorSupported<TNodeType>::Value, "In order to be registered as a MetaSound node, the node needs to implement the following public constructor: Constructor(Metasound::FNodeData InNodeData) or Construct(Metasound::FNodeData InNodeData, TSharedRef<const FNodeClassMetadata> InMetadata)");
175 Объявляет — using namespace NodeRegistrationPrivate;
176 Если (TIsCreateNodeClassMetadataDeclared<TNodeType>::Value)
178   Возвращает RegisterNode<TNodeType, ConfigurationType>(TNodeType::CreateNodeClassMetadata(), InOwningModuleInfo)
180 Иначе
182   Операция — static_assert(sizeof(TNodeType) == 0, "Node class must implement 'static FNodeClassMetadata CreateNodeClassMetadata()'");
183   Возвращает false
```

<a id="sym-688696"></a>

## Metasound::Frontend::RegisterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundNodeRegistrationMacro.h, строка 189 · function

```
bool Metasound::Frontend::RegisterNode()
```

AST · строки 189–192

```
191 Возвращает RegisterNode<TNodeType, ConfigurationType>(FModuleInfo{})
```

<a id="sym-688697"></a>

## Metasound::Frontend::UnregisterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundNodeRegistrationMacro.h, строка 195 · prototype

```
UE_API bool Metasound::Frontend::UnregisterNode(const FNodeClassRegistryKey & InRegistryKey,const FModuleInfo & InOwningModuleInfo)
```

[Разбор связанной реализации](symbols-0687.md#sym-686190)

Комментарий исходника

```
Unregister a node using a registry key.
```

<a id="sym-688698"></a>

## Metasound::Frontend::UnregisterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundNodeRegistrationMacro.h, строка 198 · prototype

```
UE_API bool Metasound::Frontend::UnregisterNode(const FNodeClassMetadata & InMetadata,const FModuleInfo & InOwningModuleInfo)
```

[Разбор связанной реализации](symbols-0687.md#sym-686191)

Комментарий исходника

```
Unregister a node using FNodeClassMetadata.
```

<a id="sym-688699"></a>

## Metasound::Frontend::UnregisterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundNodeRegistrationMacro.h, строка 202 · function

```
bool Metasound::Frontend::UnregisterNode(const FModuleInfo & InOwningModuleInfo)
```

AST · строки 202–214

```
204 Объявляет — using namespace NodeRegistrationPrivate;
205 Если (TIsCreateNodeClassMetadataDeclared<TNodeType>::Value)
207   Возвращает UnregisterNode(FNodeClassRegistryKey{TNodeType::CreateNodeClassMetadata()}, InOwningModuleInfo)
209 Иначе
211   Операция — static_assert(sizeof(TNodeType) == 0, "Node class must implement 'static FNodeClassMetadata CreateNodeClassMetadata()'");
212   Возвращает false
```

<a id="sym-688700"></a>

## Metasound::Frontend::UnregisterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundNodeRegistrationMacro.h, строка 218 · function

```
bool Metasound::Frontend::UnregisterNode()
```

AST · строки 218–221

```
220 Возвращает UnregisterNode<TNodeType>(FModuleInfo{})
```

<a id="sym-688701"></a>

## Metasound::RegisterNodeWithFrontend

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundNodeRegistrationMacro.h, строка 228 · function

```
bool Metasound::RegisterNodeWithFrontend()
```

AST · строки 228–231

```
230 Возвращает Frontend::RegisterNode<T, ConfigurationType>()
```

<a id="sym-688702"></a>

## Metasound::RegisterNodeWithFrontend

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundNodeRegistrationMacro.h, строка 235 · function

```
bool Metasound::RegisterNodeWithFrontend(const Metasound::FNodeClassMetadata & InMetadata)
```

AST · строки 235–238

```
237 Возвращает Frontend::RegisterNode<T, ConfigurationType>(InMetadata)
```

<a id="sym-688703"></a>

## Metasound::FMissingOutputNodeInputReferenceError::FMissingOutputNodeInputReferenceError

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundOutputNode.h, строка 37 · function

```
Metasound::FMissingOutputNodeInputReferenceError::FMissingOutputNodeInputReferenceError(const INode & InNode,const FText & InDataType)
```

AST · строки 37–43

```
38 Инициализирует — : FBuildErrorBase( "MetasoundMissingOutputDataReferenceForTypeError", METASOUND_LOCTEXT_FORMAT("MissingOutputNodeInputReferenceForTypeError", "Missing required output node input reference for type {0}.", InDataType))
42 Вызывает AddNode(InNode)
```

<a id="sym-688704"></a>

## Metasound::FMissingOutputNodeInputReferenceError::FMissingOutputNodeInputReferenceError

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundOutputNode.h, строка 45 · function

```
Metasound::FMissingOutputNodeInputReferenceError::FMissingOutputNodeInputReferenceError(const INode & InNode)
```

AST · строки 45–51

```
46 Инициализирует — : FBuildErrorBase( "MetasoundMissingOutputDataReferenceError", METASOUND_LOCTEXT("MissingOutputNodeInputReferenceError", "Missing required output node input reference."))
50 Вызывает AddNode(InNode)
```

<a id="sym-688705"></a>

## Metasound::FMissingOutputNodeInputReferenceError::~FMissingOutputNodeInputReferenceError

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundOutputNode.h, строка 53 · prototype

```
Metasound::FMissingOutputNodeInputReferenceError::~FMissingOutputNodeInputReferenceError()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688706"></a>

## Metasound::FOutputNode::FOutputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundOutputNode.h, строка 59 · prototype

```
UE_API Metasound::FOutputNode::FOutputNode(const FVertexName & InVertexName,FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InClassMetadata)
```

[Разбор связанной реализации](symbols-0687.md#sym-686206)

<a id="sym-688707"></a>

## Metasound::FOutputNode::GetVariantName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundOutputNode.h, строка 61 · prototype

```
UE_API FName Metasound::FOutputNode::GetVariantName(EVertexAccessType InVertexAccessType)
```

[Разбор связанной реализации](symbols-0687.md#sym-686203)

<a id="sym-688708"></a>

## Metasound::FOutputNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundOutputNode.h, строка 62 · prototype

```
UE_API FNodeClassMetadata Metasound::FOutputNode::CreateNodeClassMetadata(const FVertexName & InVertexName,const FName & InDataTypeName,EVertexAccessType InVertexAccessType)
```

[Разбор связанной реализации](symbols-0687.md#sym-686205)

<a id="sym-688709"></a>

## Metasound::FOutputNode::CreateVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundOutputNode.h, строка 63 · prototype

```
UE_API FVertexInterface Metasound::FOutputNode::CreateVertexInterface(const FVertexName & InVertexName,const FName & InDataTypeName,EVertexAccessType InVertexAccessType)
```

[Разбор связанной реализации](symbols-0687.md#sym-686204)

<a id="sym-688710"></a>

## Metasound::FOutputNode::GetDefaultOperatorFactory

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundOutputNode.h, строка 65 · prototype

```
UE_API TSharedRef<IOperatorFactory,ESPMode::ThreadSafe> Metasound::FOutputNode::GetDefaultOperatorFactory() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686208)

<a id="sym-688711"></a>

## Metasound::FOutputNode::FOutputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundOutputNode.h, строка 68 · prototype

```
UE_API Metasound::FOutputNode::FOutputNode(const FVertexName & InVertexName,const FGuid & InInstanceID,const FVertexName & InInstanceName,const FName & InDataTypeName,EVertexAccessType InVertexAccessType)
```

[Разбор связанной реализации](symbols-0687.md#sym-686207)

<a id="sym-688712"></a>

## Metasound::TOutputNode::TOutputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundOutputNode.h, строка 79 · function

```
Metasound::TOutputNode::TOutputNode(const FVertexName & InInstanceName,const FGuid & InInstanceID,const FVertexName & InVertexName)
```

AST · строки 79–82

```
80 Инициализирует — : FOutputNode(InVertexName, InInstanceID, InInstanceName, GetMetasoundDataTypeName<DataType>(), VertexAccess)
81 Пустое тело функции.
```

<a id="sym-688713"></a>

## Metasound::TOutputNode::TOutputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundOutputNode.h, строка 84 · function

```
Metasound::TOutputNode::TOutputNode(const FVertexName & InVertexName,FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InClassMetadata)
```

AST · строки 84–87

```
85 Инициализирует — : FOutputNode(InVertexName, MoveTemp(InNodeData), MoveTemp(InClassMetadata))
86 Пустое тело функции.
```

<a id="sym-688714"></a>

## Metasound::IOutputStorage::~IOutputStorage

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundOutputStorage.h, строка 13 · prototype

```
Metasound::IOutputStorage::~IOutputStorage()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688715"></a>

## Metasound::IOutputStorage::GetDataTypeName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundOutputStorage.h, строка 15 · prototype

```
FName Metasound::IOutputStorage::GetDataTypeName() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688716"></a>

## Metasound::IOutputStorage::Clone

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundOutputStorage.h, строка 17 · prototype

```
TUniquePtr<IOutputStorage> Metasound::IOutputStorage::Clone() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688717"></a>

## Metasound::TOutputStorage::TOutputStorage

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundOutputStorage.h, строка 24 · function

```
Metasound::TOutputStorage::TOutputStorage(const DataType & InData)
```

AST · строки 24–26

```
25 Инициализирует — : Data(InData)
26 Пустое тело функции.
```

<a id="sym-688718"></a>

## Metasound::TOutputStorage::GetDataTypeName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundOutputStorage.h, строка 28 · function

```
FName Metasound::TOutputStorage::GetDataTypeName() const
```

AST · строки 28–32

```
30 Объявляет — static FName TypeName = GetMetasoundDataTypeName<DataType>();
31 Возвращает TypeName
```

<a id="sym-688719"></a>

## Metasound::TOutputStorage::Clone

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundOutputStorage.h, строка 34 · function

```
TUniquePtr<IOutputStorage> Metasound::TOutputStorage::Clone() const
```

AST · строки 34–37

```
36 Возвращает MakeUnique<TOutputStorage<DataType>>(Data)
```

<a id="sym-688720"></a>

## Metasound::TOutputStorage::Set

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundOutputStorage.h, строка 39 · function

```
void Metasound::TOutputStorage::Set(const DataType & Value)
```

Выполняет присваивание Data из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–42

```
41 Записывает в Data значение Value
```

<a id="sym-688721"></a>

## Metasound::TOutputStorage::Set

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundOutputStorage.h, строка 44 · function

```
void Metasound::TOutputStorage::Set(DataType && Value)
```

AST · строки 44–47

```
46 Записывает в Data значение MoveTemp(Value)
```

<a id="sym-688722"></a>

## Metasound::TOutputStorage::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundOutputStorage.h, строка 49 · function

```
const DataType & Metasound::TOutputStorage::Get() const
```

Границы Ctags · строки 49–52

```
51 Возвращает Data
```

<a id="sym-688723"></a>

## MetasoundParameterPackPrivate::FMetasoundParameterPackItemBase::FMetasoundParameterPackItemBase

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 25 · function

```
MetasoundParameterPackPrivate::FMetasoundParameterPackItemBase::FMetasoundParameterPackItemBase(const FName & InName,const FName & InTypeName,uint16 InNextOffset,uint16 InValueOffset)
```

AST · строки 25–30

```
26 Инициализирует — : Name(InName) , TypeName(InTypeName) , NextHeaderOffset(InNextOffset) , ValueOffset(InValueOffset)
30 Пустое тело функции.
```

<a id="sym-688724"></a>

## MetasoundParameterPackPrivate::FMetasoundParameterPackItemBase::FMetasoundParameterPackItemBase

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 31 · prototype

```
MetasoundParameterPackPrivate::FMetasoundParameterPackItemBase::FMetasoundParameterPackItemBase(const FMetasoundParameterPackItemBase & Other)
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688725"></a>

## MetasoundParameterPackPrivate::FMetasoundParameterPackItemBase::GetPayload

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 32 · function

```
void * MetasoundParameterPackPrivate::FMetasoundParameterPackItemBase::GetPayload()
```

AST · строки 32–36

```
34 Объявляет — uint8* ptr = reinterpret_cast<uint8*>(this);
35 Возвращает ptr + ValueOffset
```

<a id="sym-688726"></a>

## MetasoundParameterPackPrivate::FMetasoundParameterPackItem::FMetasoundParameterPackItem

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 59 · function

```
MetasoundParameterPackPrivate::FMetasoundParameterPackItem::FMetasoundParameterPackItem(const FName & InName,const FName & InTypeName,const T & InValue)
```

AST · строки 59–67

```
60 Инициализирует — : FMetasoundParameterPackItemBase(InName, InTypeName, SizeOfParam(InValue), offsetof(FMetasoundParameterPackItem<ThisType>, Value)) , Value(InValue)
63 Если (TIsTArray_V<T>)
65   Вызывает check(InValue.Num() <= MaxNumItems)
```

<a id="sym-688727"></a>

## MetasoundParameterPackPrivate::FMetasoundParameterPackItem::FMetasoundParameterPackItem

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 68 · prototype

```
MetasoundParameterPackPrivate::FMetasoundParameterPackItem::FMetasoundParameterPackItem(const FMetasoundParameterPackItem & Other)
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688728"></a>

## MetasoundParameterPackPrivate::FMetasoundParameterPackItem::SizeOfParam

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 71 · function

```
uint16 MetasoundParameterPackPrivate::FMetasoundParameterPackItem::SizeOfParam(const T & InValue)
```

AST · строки 71–74

```
73 Возвращает AlignArbitrary<uint16>((uint16)sizeof(ThisType), alignof(std::max_align_t))
```

<a id="sym-688729"></a>

## FMetasoundParameterPackStorage::FMetasoundParameterPackStorage

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 84 · prototype

```
FMetasoundParameterPackStorage::FMetasoundParameterPackStorage()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688730"></a>

## FMetasoundParameterPackStorage::FMetasoundParameterPackStorage

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 85 · function

```
FMetasoundParameterPackStorage::FMetasoundParameterPackStorage(const FMetasoundParameterPackStorage & Other)
```

AST · строки 85–88

```
86 Инициализирует — : Storage(Other.Storage) , StorageBytesInUse(Other.StorageBytesInUse)
88 Пустое тело функции.
```

<a id="sym-688731"></a>

## FMetasoundParameterPackStorage::FMetasoundParameterPackStorage

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 89 · function

```
FMetasoundParameterPackStorage::FMetasoundParameterPackStorage(FMetasoundParameterPackStorage && Other)
```

AST · строки 89–94

```
90 Инициализирует — : Storage(MoveTemp(Other.Storage)) , StorageBytesInUse(Other.StorageBytesInUse)
93 Записывает в Other.StorageBytesInUse значение 0
```

<a id="sym-688732"></a>

## FMetasoundParameterPackStorage::ParameterIterator::ParameterIterator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 101 · function

```
FMetasoundParameterPackStorage::ParameterIterator::ParameterIterator(uint8 * Start,uint8 * End)
```

AST · строки 101–104

```
102 Инициализирует — : CurrentNode(Start) , EndAddress(End)
104 Пустое тело функции.
```

<a id="sym-688733"></a>

## FMetasoundParameterPackStorage::ParameterIterator::operator ++

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 106 · function

```
ParameterIterator & FMetasoundParameterPackStorage::ParameterIterator::operator ++()
```

Границы Ctags · строки 106–121

```
108 Объявляет — using namespace MetasoundParameterPackPrivate;
110 Если (!CurrentNode)
112   Возвращает *this
114 Объявляет — MetasoundParameterPackPrivate::FMetasoundParameterPackItemBase * ParamAddress = reinterpret_cast<FMetasoundParameterPackItemBase*>(CurrentNode);
115 Обновляет CurrentNode операцией += с ParamAddress->NextHeaderOffset
116 Если (CurrentNode >= EndAddress)
118   Записывает в CurrentNode значение nullptr
120 Возвращает *this
```

<a id="sym-688734"></a>

## FMetasoundParameterPackStorage::ParameterIterator::operator ++

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 123 · function

```
ParameterIterator FMetasoundParameterPackStorage::ParameterIterator::operator ++(int)
```

AST · строки 123–128

```
125 Объявляет — ParameterIterator ReturnValue = *this;
126 Операция — ++*this
127 Возвращает ReturnValue
```

<a id="sym-688735"></a>

## FMetasoundParameterPackStorage::ParameterIterator::operator ==

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 130 · function

```
bool FMetasoundParameterPackStorage::ParameterIterator::operator ==(const ParameterIterator & Other) const
```

Результат определяет оператор == для левого операнда CurrentNode и правого операнда Other.CurrentNode.

AST · строки 130–133

```
132 Возвращает CurrentNode == Other.CurrentNode
```

<a id="sym-688736"></a>

## FMetasoundParameterPackStorage::ParameterIterator::operator !=

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 135 · function

```
bool FMetasoundParameterPackStorage::ParameterIterator::operator !=(const ParameterIterator & Other) const
```

Результат определяет оператор != для левого операнда CurrentNode и правого операнда Other.CurrentNode.

AST · строки 135–138

```
137 Возвращает CurrentNode != Other.CurrentNode
```

<a id="sym-688737"></a>

## FMetasoundParameterPackStorage::ParameterIterator::operator ->

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 140 · function

```
MetasoundParameterPackPrivate::FMetasoundParameterPackItemBase * FMetasoundParameterPackStorage::ParameterIterator::operator ->()
```

AST · строки 140–144

```
142 Объявляет — using namespace MetasoundParameterPackPrivate;
143 Возвращает reinterpret_cast<FMetasoundParameterPackItemBase*>(CurrentNode)
```

<a id="sym-688738"></a>

## FMetasoundParameterPackStorage::ParameterIterator::GetParameterBase

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 146 · function

```
MetasoundParameterPackPrivate::FMetasoundParameterPackItemBase * FMetasoundParameterPackStorage::ParameterIterator::GetParameterBase()
```

AST · строки 146–150

```
148 Объявляет — using namespace MetasoundParameterPackPrivate;
149 Возвращает reinterpret_cast<FMetasoundParameterPackItemBase*>(CurrentNode)
```

<a id="sym-688739"></a>

## FMetasoundParameterPackStorage::begin

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 154 · function

```
ParameterIterator FMetasoundParameterPackStorage::begin()
```

AST · строки 154–161

```
156 Если (Storage.IsEmpty())
158   Возвращает ParameterIterator(nullptr, nullptr)
160 Возвращает ParameterIterator(&Storage[0], &Storage[0] + StorageBytesInUse)
```

<a id="sym-688740"></a>

## FMetasoundParameterPackStorage::end

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 163 · function

```
ParameterIterator FMetasoundParameterPackStorage::end()
```

Возвращает результат ParameterIterator с аргументами nullptr, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает ParameterIterator(nullptr, nullptr)
```

<a id="sym-688741"></a>

## FMetasoundParameterPackStorage::FindParameter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 169 · function

```
MetasoundParameterPackPrivate::FMetasoundParameterPackItem<T,MaxNumItems> * FMetasoundParameterPackStorage::FindParameter(const FName & ParamName,const FName & InTypeName)
```

AST · строки 169–199

```
171 Объявляет — using namespace MetasoundParameterPackPrivate;
172 Если (Storage.IsEmpty())
174   Возвращает nullptr
176 Объявляет — FMetasoundParameterPackItemBase* ParamWalker = reinterpret_cast<FMetasoundParameterPackItemBase*>(&Storage[0]);
177 Объявляет — int32 StorageOffset = 0;
178 Цикл с условием — while (ParamWalker)
180   Если (ParamWalker->Name == ParamName)
182     Если (ParamWalker->TypeName == InTypeName)
184       Возвращает static_cast<FMetasoundParameterPackItem<T, MaxNumItems>*>(ParamWalker)
186     Возвращает nullptr
188   Обновляет StorageOffset операцией += с ParamWalker->NextHeaderOffset
189   Если (StorageOffset < StorageBytesInUse)
191     Записывает в ParamWalker значение reinterpret_cast<FMetasoundParameterPackItemBase*>(&Storage[StorageOffset])
193   Иначе
195     Выходит из ближайшего цикла или switch — break;
198 Возвращает nullptr
```

<a id="sym-688742"></a>

## FMetasoundParameterPackStorage::AddParameter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 203 · function

```
std::enable_if_t<!std::is_class_v<T>,T * > FMetasoundParameterPackStorage::AddParameter(const FName & Name,const FName & InTypeName,const T & InValue)
```

AST · строки 203–215

```
205 Объявляет — using namespace MetasoundParameterPackPrivate;
206 Объявляет — int32 NextParamLocation = AlignArbitrary<int32>(StorageBytesInUse, alignof(std::max_align_t));
207 Объявляет — int32 TotalStorageNeeded = NextParamLocation + FMetasoundParameterPackItem<T>::SizeOfParam(InValue);
208 Если (TotalStorageNeeded > Storage.Num())
210   Вызывает Storage.AddUninitialized(TotalStorageNeeded - Storage.Num())
212 Объявляет — FMetasoundParameterPackItem<T>* Destination = new (reinterpret_cast<FMetasoundParameterPackItem<T>*>(&Storage[NextParamLocation])) FMetasoundParameterPackItem<T>(Name, InTypeName, InValue);
213 Записывает в StorageBytesInUse значение NextParamLocation + Destination->NextHeaderOffset
214 Возвращает &Destination->Value
```

<a id="sym-688743"></a>

## FMetasoundParameterPackStorage::AddParameter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 219 · function

```
std::enable_if_t<std::is_class_v<T> &&!TIsTArray_V<T>,T * > FMetasoundParameterPackStorage::AddParameter(const FName & Name,const FName & InTypeName,const T & InValue)
```

AST · строки 219–231

```
221 Объявляет — using namespace MetasoundParameterPackPrivate;
222 Объявляет — int32 NextParamLocation = AlignArbitrary<int32>(StorageBytesInUse, alignof(std::max_align_t));
223 Объявляет — int32 TotalStorageNeeded = NextParamLocation + FMetasoundParameterPackItem<T>::SizeOfParam(InValue);
224 Если (TotalStorageNeeded > Storage.Num())
226   Вызывает Storage.AddUninitialized(TotalStorageNeeded - Storage.Num())
228 Объявляет — FMetasoundParameterPackItem<T>* Destination = new (reinterpret_cast<FMetasoundParameterPackItem<T>*>(&Storage[NextParamLocation])) FMetasoundParameterPackItem<T>(Name, InTypeName, InValue);
229 Записывает в StorageBytesInUse значение NextParamLocation + Destination->NextHeaderOffset
230 Возвращает &Destination->Value
```

<a id="sym-688744"></a>

## FMetasoundParameterPackStorage::AddArrayParameter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 235 · function

```
std::enable_if_t<std::is_class_v<T> && TIsTArray_V<T>,void> FMetasoundParameterPackStorage::AddArrayParameter(const FName & Name,const FName & InTypeName,const T & InValue)
```

AST · строки 235–247

```
237 Объявляет — using namespace MetasoundParameterPackPrivate;
238 Вызывает check(InValue.Num() <= MaxNumItems)
239 Объявляет — int32 NextParamLocation = AlignArbitrary<int32>(StorageBytesInUse, alignof(std::max_align_t));
240 Объявляет — int32 TotalStorageNeeded = NextParamLocation + FMetasoundParameterPackItem<T, MaxNumItems>::SizeOfParam(InValue);
241 Если (TotalStorageNeeded > Storage.Num())
243   Вызывает Storage.AddUninitialized(TotalStorageNeeded - Storage.Num())
245 Объявляет — FMetasoundParameterPackItem<T, MaxNumItems>* Destination = new (reinterpret_cast<FMetasoundParameterPackItem<T>*>(&Storage[NextParamLocation])) FMetasoundParameterPackItem<T, MaxNumItems>(Name, InTypeName, InValue);
246 Записывает в StorageBytesInUse значение NextParamLocation + Destination->NextHeaderOffset
```

<a id="sym-688745"></a>

## UMetasoundParameterPack::MakeMetasoundParameterPack

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 269 · prototype

```
UE_API UMetasoundParameterPack * UMetasoundParameterPack::MakeMetasoundParameterPack()
```

[Разбор связанной реализации](symbols-0687.md#sym-686213)

<a id="sym-688746"></a>

## UMetasoundParameterPack::SetBool

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 272 · prototype

```
UE_API ESetParamResult UMetasoundParameterPack::SetBool(FName ParameterName,bool InValue,bool OnlyIfExists=true)
```

[Разбор связанной реализации](symbols-0687.md#sym-686214)

<a id="sym-688747"></a>

## UMetasoundParameterPack::SetInt

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 274 · prototype

```
UE_API ESetParamResult UMetasoundParameterPack::SetInt(FName ParameterName,int32 InValue,bool OnlyIfExists=true)
```

[Разбор связанной реализации](symbols-0687.md#sym-686215)

<a id="sym-688748"></a>

## UMetasoundParameterPack::SetFloat

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 276 · prototype

```
UE_API ESetParamResult UMetasoundParameterPack::SetFloat(FName ParameterName,float InValue,bool OnlyIfExists=true)
```

[Разбор связанной реализации](symbols-0687.md#sym-686216)

<a id="sym-688749"></a>

## UMetasoundParameterPack::SetString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 278 · prototype

```
UE_API ESetParamResult UMetasoundParameterPack::SetString(FName ParameterName,const FString & InValue,bool OnlyIfExists=true)
```

[Разбор связанной реализации](symbols-0687.md#sym-686217)

<a id="sym-688750"></a>

## UMetasoundParameterPack::SetTrigger

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 280 · prototype

```
UE_API ESetParamResult UMetasoundParameterPack::SetTrigger(FName ParameterName,bool OnlyIfExists=true)
```

[Разбор связанной реализации](symbols-0687.md#sym-686218)

<a id="sym-688751"></a>

## UMetasoundParameterPack::GetBool

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 283 · prototype

```
UE_API bool UMetasoundParameterPack::GetBool(FName ParameterName,ESetParamResult & Result) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686219)

<a id="sym-688752"></a>

## UMetasoundParameterPack::GetInt

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 285 · prototype

```
UE_API int32 UMetasoundParameterPack::GetInt(FName ParameterName,ESetParamResult & Result) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686220)

<a id="sym-688753"></a>

## UMetasoundParameterPack::GetFloat

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 287 · prototype

```
UE_API float UMetasoundParameterPack::GetFloat(FName ParameterName,ESetParamResult & Result) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686221)

<a id="sym-688754"></a>

## UMetasoundParameterPack::GetString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 289 · prototype

```
UE_API FString UMetasoundParameterPack::GetString(FName ParameterName,ESetParamResult & Result) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686222)

<a id="sym-688755"></a>

## UMetasoundParameterPack::GetTrigger

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 291 · prototype

```
UE_API bool UMetasoundParameterPack::GetTrigger(FName ParameterName,ESetParamResult & Result) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686223)

<a id="sym-688756"></a>

## UMetasoundParameterPack::HasBool

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 294 · prototype

```
UE_API bool UMetasoundParameterPack::HasBool(FName ParameterName) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686229)

<a id="sym-688757"></a>

## UMetasoundParameterPack::HasInt

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 296 · prototype

```
UE_API bool UMetasoundParameterPack::HasInt(FName ParameterName) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686230)

<a id="sym-688758"></a>

## UMetasoundParameterPack::HasFloat

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 298 · prototype

```
UE_API bool UMetasoundParameterPack::HasFloat(FName ParameterName) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686231)

<a id="sym-688759"></a>

## UMetasoundParameterPack::HasString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 300 · prototype

```
UE_API bool UMetasoundParameterPack::HasString(FName ParameterName) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686232)

<a id="sym-688760"></a>

## UMetasoundParameterPack::HasTrigger

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 302 · prototype

```
UE_API bool UMetasoundParameterPack::HasTrigger(FName ParameterName) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686233)

<a id="sym-688761"></a>

## UMetasoundParameterPack::AddBoolParameter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 304 · prototype

```
UE_API void UMetasoundParameterPack::AddBoolParameter(FName Name,bool InValue)
```

[Разбор связанной реализации](symbols-0687.md#sym-686234)

<a id="sym-688762"></a>

## UMetasoundParameterPack::AddIntParameter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 305 · prototype

```
UE_API void UMetasoundParameterPack::AddIntParameter(FName Name,int32 InValue)
```

[Разбор связанной реализации](symbols-0687.md#sym-686235)

<a id="sym-688763"></a>

## UMetasoundParameterPack::AddFloatParameter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 306 · prototype

```
UE_API void UMetasoundParameterPack::AddFloatParameter(FName Name,float InValue)
```

[Разбор связанной реализации](symbols-0687.md#sym-686236)

<a id="sym-688764"></a>

## UMetasoundParameterPack::AddStringParameter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 307 · prototype

```
UE_API void UMetasoundParameterPack::AddStringParameter(FName Name,const FString & InValue)
```

[Разбор связанной реализации](symbols-0687.md#sym-686237)

<a id="sym-688765"></a>

## UMetasoundParameterPack::AddTriggerParameter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 308 · prototype

```
UE_API void UMetasoundParameterPack::AddTriggerParameter(FName Name,bool InValue=true)
```

[Разбор связанной реализации](symbols-0687.md#sym-686238)

<a id="sym-688766"></a>

## UMetasoundParameterPack::GetBoolParameterPtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 311 · prototype

```
UE_API bool * UMetasoundParameterPack::GetBoolParameterPtr(FName Name) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686224)

Комментарий исходника

```
YIKES! BEWARE: If the returned pointers are only valid until another parameter is added!
```

<a id="sym-688767"></a>

## UMetasoundParameterPack::GetIntParameterPtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 312 · prototype

```
UE_API int32 * UMetasoundParameterPack::GetIntParameterPtr(FName Name) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686225)

<a id="sym-688768"></a>

## UMetasoundParameterPack::GetFloatParameterPtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 313 · prototype

```
UE_API float * UMetasoundParameterPack::GetFloatParameterPtr(FName Name) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686226)

<a id="sym-688769"></a>

## UMetasoundParameterPack::GetStringParameterPtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 314 · prototype

```
UE_API FString * UMetasoundParameterPack::GetStringParameterPtr(FName Name) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686227)

<a id="sym-688770"></a>

## UMetasoundParameterPack::GetTriggerParameterPtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 315 · prototype

```
UE_API bool * UMetasoundParameterPack::GetTriggerParameterPtr(FName Name) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686228)

<a id="sym-688771"></a>

## UMetasoundParameterPack::SetParameter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 318 · function

```
ESetParamResult UMetasoundParameterPack::SetParameter(const FName & Name,const FName & InTypeName,const T & InValue,bool OnlyIfExists=true)
```

AST · строки 318–333

```
320 Объявляет — typename MetasoundParameterPackPrivate::TRootValueType<T>::Type* TheParam = GetParameterPtr<T>(Name, InTypeName);
321 Если (TheParam)
323   Записывает в *TheParam значение InValue
324   Возвращает ESetParamResult::Succeeded
326 Иначе
326   Если (!OnlyIfExists)
329     Вызывает AddParameter<T>(Name, InTypeName, InValue)
330     Возвращает ESetParamResult::Succeeded
332 Возвращает ESetParamResult::Failed
```

<a id="sym-688772"></a>

## UMetasoundParameterPack::SetArrayParameter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 336 · function

```
ESetParamResult UMetasoundParameterPack::SetArrayParameter(const FName & Name,const FName & InTypeName,const T & InValue,bool OnlyIfExists=true)
```

AST · строки 336–356

```
338 Операция — static_assert(TIsTArray_V<T>);
339 Если (!ensureMsgf(InValue.Num() <= MaxNumItems, TEXT("Too many items in source array \"%s\"! Max is %d."), *Name.ToString(), MaxNumItems))
341   Возвращает ESetParamResult::Failed
343 Объявляет — typename MetasoundParameterPackPrivate::TRootValueType<T, MaxNumItems>::Type* TheParam = GetParameterPtr<T,MaxNumItems>(Name, InTypeName);
344 Если (TheParam)
346   Записывает в *TheParam значение InValue
347   Возвращает ESetParamResult::Succeeded
349 Иначе
349   Если (!OnlyIfExists)
352     Вызывает AddArrayParameter<T, MaxNumItems>(Name, InTypeName, InValue)
353     Возвращает ESetParamResult::Succeeded
355 Возвращает ESetParamResult::Failed
```

<a id="sym-688773"></a>

## UMetasoundParameterPack::HasParameter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 359 · function

```
bool UMetasoundParameterPack::HasParameter(const FName & Name,const FName & InTypeName) const
```

AST · строки 359–366

```
361 Если (!ParameterStorage.IsValid())
363   Возвращает false
365 Возвращает ParameterStorage->FindParameter<T,MaxNumItems>(Name, InTypeName) != nullptr
```

<a id="sym-688774"></a>

## UMetasoundParameterPack::AddParameter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 369 · function

```
void UMetasoundParameterPack::AddParameter(const FName & Name,const FName & InTypeName,const T & InValue)
```

AST · строки 369–376

```
371 Если (!ParameterStorage.IsValid())
373   Записывает в ParameterStorage значение MakeShared<FMetasoundParameterPackStorage>()
375 Вызывает ParameterStorage->AddParameter(Name, InTypeName, InValue)
```

<a id="sym-688775"></a>

## UMetasoundParameterPack::AddArrayParameter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 379 · function

```
void UMetasoundParameterPack::AddArrayParameter(const FName & Name,const FName & InTypeName,const T & InValue)
```

AST · строки 379–386

```
381 Если (!ParameterStorage.IsValid())
383   Записывает в ParameterStorage значение MakeShared<FMetasoundParameterPackStorage>()
385 Вызывает ParameterStorage->AddArrayParameter<T,MaxNumItems>(Name, InTypeName, InValue)
```

<a id="sym-688776"></a>

## UMetasoundParameterPack::GetParameter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 389 · function

```
T UMetasoundParameterPack::GetParameter(const FName & Name,const FName & InTypeName,ESetParamResult & Result) const
```

AST · строки 389–399

```
391 Объявляет — T* TheParameter = GetParameterPtr<T>(Name, InTypeName);
392 Если (!TheParameter)
394   Записывает в Result значение ESetParamResult::Failed
395   Возвращает T()
397 Записывает в Result значение ESetParamResult::Succeeded
398 Возвращает *TheParameter
```

<a id="sym-688777"></a>

## UMetasoundParameterPack::GetParameter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 402 · function

```
void UMetasoundParameterPack::GetParameter(const FName & Name,const FName & InTypeName,TArray<typename T::ElementType> & ResultArray,ESetParamResult & Result) const
```

AST · строки 402–412

```
404 Объявляет — typename MetasoundParameterPackPrivate::TRootValueType<T, MaxNumItems>::Type* TheParameter = GetParameterPtr<T,MaxNumItems>(Name, InTypeName);
405 Если (!TheParameter)
407   Записывает в Result значение ESetParamResult::Failed
408   Завершает вызов без значения
410 Вызывает TheParameter->CopyToArray(ResultArray)
411 Записывает в Result значение ESetParamResult::Succeeded
```

<a id="sym-688778"></a>

## UMetasoundParameterPack::CreateProxyData

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 414 · prototype

```
UE_API TSharedPtr<Audio::IProxyData> UMetasoundParameterPack::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

[Разбор связанной реализации](symbols-0687.md#sym-686210)

<a id="sym-688779"></a>

## UMetasoundParameterPack::CreateSendAddressFromEnvironment

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 419 · prototype

```
UE_API Metasound::FSendAddress UMetasoundParameterPack::CreateSendAddressFromEnvironment(const Metasound::FMetasoundEnvironment & InEnvironment)
```

[Разбор связанной реализации](symbols-0687.md#sym-686211)

Комментарий исходника

```
A couple of utilities for use by MetasoundAssetBase and MetasoundGenerator to set
up the routing for parameter packs
```

<a id="sym-688780"></a>

## UMetasoundParameterPack::GetClassInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 420 · prototype

```
UE_API FMetasoundFrontendClassInput UMetasoundParameterPack::GetClassInput()
```

[Разбор связанной реализации](symbols-0687.md#sym-686212)

<a id="sym-688781"></a>

## UMetasoundParameterPack::GetParameterStorage

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 422 · prototype

```
UE_API FSharedMetasoundParameterStoragePtr UMetasoundParameterPack::GetParameterStorage() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686239)

<a id="sym-688782"></a>

## UMetasoundParameterPack::GetCopyOfParameterStorage

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 423 · prototype

```
UE_API FSharedMetasoundParameterStoragePtr UMetasoundParameterPack::GetCopyOfParameterStorage() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686240)

<a id="sym-688783"></a>

## UMetasoundParameterPack::GetParameterPtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 427 · function

```
MetasoundParameterPackPrivate::TRootValueType<T,MaxNumItems>::Type * UMetasoundParameterPack::GetParameterPtr(const FName & Name,const FName & InTypeName) const
```

AST · строки 427–439

```
429 Если (!ParameterStorage.IsValid())
431   Возвращает nullptr
433 Объявляет — auto TheParameter = ParameterStorage->FindParameter<T, MaxNumItems>(Name, InTypeName);
434 Если (!TheParameter)
436   Возвращает nullptr
438 Возвращает &TheParameter->Value
```

<a id="sym-688784"></a>

## FMetasoundParameterPackProxy::IMPL_AUDIOPROXY_CLASS

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 448 · prototype

```
FMetasoundParameterPackProxy::IMPL_AUDIOPROXY_CLASS(FMetasoundParameterPackProxy)
```

[Одноимённые определения макроса](macros.md#macro-684)

<a id="sym-688785"></a>

## FMetasoundParameterPackProxy::FMetasoundParameterPackProxy

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 450 · function

```
FMetasoundParameterPackProxy::FMetasoundParameterPackProxy(FSharedMetasoundParameterStoragePtr & Data)
```

AST · строки 450–452

```
451 Инициализирует — : ParameterStoragePtr(Data)
452 Пустое тело функции.
```

<a id="sym-688786"></a>

## FMetasoundParameterPackProxy::GetParamStorage

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 454 · function

```
FSharedMetasoundParameterStoragePtr FMetasoundParameterPackProxy::GetParamStorage()
```

AST · строки 454–457

```
456 Возвращает ParameterStoragePtr
```

<a id="sym-688787"></a>

## FMetasoundParameterStorageWrapper::FMetasoundParameterStorageWrapper

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 471 · prototype

```
FMetasoundParameterStorageWrapper::FMetasoundParameterStorageWrapper()
```

Явное объявление · строки 471–471

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688788"></a>

## FMetasoundParameterStorageWrapper::FMetasoundParameterStorageWrapper

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 472 · prototype

```
FMetasoundParameterStorageWrapper::FMetasoundParameterStorageWrapper(const FMetasoundParameterStorageWrapper &)
```

Явное объявление · строки 472–472

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688789"></a>

## FMetasoundParameterStorageWrapper::operator =

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 473 · prototype

```
FMetasoundParameterStorageWrapper & FMetasoundParameterStorageWrapper::operator =(const FMetasoundParameterStorageWrapper & Other)
```

Явное объявление · строки 473–473

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-688790"></a>

## FMetasoundParameterStorageWrapper::FMetasoundParameterStorageWrapper

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 474 · function

```
FMetasoundParameterStorageWrapper::FMetasoundParameterStorageWrapper(const TSharedPtr<Audio::IProxyData> & InInitData)
```

AST · строки 474–485

```
476 Если (InInitData.IsValid())
478   Если (InInitData->CheckTypeCast<FMetasoundParameterPackProxy>())
481     Объявляет — FMetasoundParameterPackProxy& AsParameterPack = InInitData->GetAs<FMetasoundParameterPackProxy>();
482     Записывает в ParameterStoragePtr значение AsParameterPack.GetParamStorage()
```

<a id="sym-688791"></a>

## FMetasoundParameterStorageWrapper::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 487 · function

```
FSharedMetasoundParameterStoragePtr FMetasoundParameterStorageWrapper::Get() const
```

AST · строки 487–490

```
489 Возвращает ParameterStoragePtr
```

<a id="sym-688792"></a>

## FMetasoundParameterStorageWrapper::IsPackValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 492 · function

```
bool FMetasoundParameterStorageWrapper::IsPackValid() const
```

Возвращает результат ParameterStoragePtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–495

```
494 Возвращает ParameterStoragePtr.IsValid()
```

<a id="sym-688793"></a>

## FMetasoundParameterStorageWrapper::GetPackProxy

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 497 · function

```
const FSharedMetasoundParameterStoragePtr & FMetasoundParameterStorageWrapper::GetPackProxy() const
```

Границы Ctags · строки 497–500

```
499 Возвращает ParameterStoragePtr
```

<a id="sym-688794"></a>

## FMetasoundParameterStorageWrapper::operator ->

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 502 · function

```
const FMetasoundParameterPackStorage * FMetasoundParameterStorageWrapper::operator ->() const
```

Возвращает результат ParameterStoragePtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 502–505

```
504 Возвращает ParameterStoragePtr.Get()
```

<a id="sym-688795"></a>

## FMetasoundParameterStorageWrapper::operator ->

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 507 · function

```
FMetasoundParameterPackStorage * FMetasoundParameterStorageWrapper::operator ->()
```

Возвращает результат ParameterStoragePtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 507–510

```
509 Возвращает ParameterStoragePtr.Get()
```

<a id="sym-688796"></a>

## GetTypeHash

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPack.h, строка 512 · function

```
uint32 GetTypeHash(const FMetasoundParameterStorageWrapper & InParameterStorageWrapper)
```

AST · строки 512–519

```
514 Если (InParameterStorageWrapper.IsPackValid())
516   Возвращает GetTypeHash(InParameterStorageWrapper->Storage)
518 Возвращает INDEX_NONE
```

<a id="sym-688797"></a>

## Metasound::TParamPackFixedArray::TParamPackFixedArray

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPackFixedArray.h, строка 15 · function

```
Metasound::TParamPackFixedArray::TParamPackFixedArray(const TArray<ElementType> & Other)
```

AST · строки 15–18

```
17 Записывает в *this значение Other
```

<a id="sym-688798"></a>

## Metasound::TParamPackFixedArray::operator =

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPackFixedArray.h, строка 20 · function

```
TParamPackFixedArray<ElementType,NumInlineElements> & Metasound::TParamPackFixedArray::operator =(const TArray<ElementType> & Other)
```

Границы Ctags · строки 20–29

```
22 Объявляет — int32 NumToCopy = FMath::Min(Other.Num(), NumInlineElements);
23 Цикл — for (int32 i = 0; i < NumToCopy; ++i)
25   Записывает в GetData()[i] значение Other[i]
27 Записывает в NumValidElements значение NumToCopy
28 Возвращает *this
```

<a id="sym-688799"></a>

## Metasound::TParamPackFixedArray::CopyToArray

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPackFixedArray.h, строка 31 · function

```
void Metasound::TParamPackFixedArray::CopyToArray(TArray<ElementType> & Dest) const
```

AST · строки 31–38

```
33 Вызывает Dest.Empty()
34 Цикл — for (int32 i = 0; i < NumValidElements; ++i)
36   Вызывает Dest.Add(GetData()[i])
```

<a id="sym-688800"></a>

## Metasound::TParamPackFixedArray::GetData

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPackFixedArray.h, строка 40 · function

```
const ElementType * Metasound::TParamPackFixedArray::GetData() const
```

AST · строки 40–43

```
42 Возвращает (ElementType*)InlineData
```

<a id="sym-688801"></a>

## Metasound::TParamPackFixedArray::GetData

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterPackFixedArray.h, строка 45 · function

```
ElementType * Metasound::TParamPackFixedArray::GetData()
```

AST · строки 45–48

```
47 Возвращает (ElementType*)InlineData
```

<a id="sym-688802"></a>

## Metasound::Frontend::ConvertParameterToLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterTransmitter.h, строка 26 · prototype

```
FLiteral Metasound::Frontend::ConvertParameterToLiteral(FAudioParameter && InValue)
```

[Разбор связанной реализации](symbols-0687.md#sym-686241)

<a id="sym-688803"></a>

## Metasound::Frontend::ConvertParameterToLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterTransmitter.h, строка 27 · prototype

```
FLiteral Metasound::Frontend::ConvertParameterToLiteral(const FAudioParameter & InValue)
```

[Разбор связанной реализации](symbols-0687.md#sym-686242)

<a id="sym-688804"></a>

## Metasound::Frontend::ConvertParameterToDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterTransmitter.h, строка 28 · prototype

```
FName Metasound::Frontend::ConvertParameterToDataType(EAudioParameterType InParameterType)
```

[Разбор связанной реализации](symbols-0687.md#sym-686243)

<a id="sym-688805"></a>

## Metasound::FMetaSoundParameterTransmitter::FMetaSoundParameterTransmitter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterTransmitter.h, строка 40 · prototype

```
Metasound::FMetaSoundParameterTransmitter::FMetaSoundParameterTransmitter(const FMetaSoundParameterTransmitter &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-688806"></a>

## Metasound::FMetaSoundParameterTransmitter::operator =

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterTransmitter.h, строка 41 · prototype

```
FMetaSoundParameterTransmitter & Metasound::FMetaSoundParameterTransmitter::operator =(const FMetaSoundParameterTransmitter &)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-688807"></a>

## Metasound::FMetaSoundParameterTransmitter::FInitParams::FInitParams

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterTransmitter.h, строка 91 · function

```
Metasound::FMetaSoundParameterTransmitter::FInitParams::FInitParams(const FOperatorSettings & InSettings,uint64 InInstanceID,TArray<FAudioParameter> && InDefaultParams,TArray<FName> && InValidParameterNames,TSharedPtr<TSpscQueue<FParameter>> InDataChannel)
```

AST · строки 91–98

```
92 Инициализирует — : OperatorSettings(InSettings) , InstanceID(InInstanceID) , ValidParameterNames(MoveTemp(InValidParameterNames)) , DefaultParams(MoveTemp(InDefaultParams)) , DataChannel(InDataChannel)
97 Пустое тело функции.
```

<a id="sym-688808"></a>

## Metasound::FMetaSoundParameterTransmitter::CreateSendAddressFromEnvironment

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterTransmitter.h, строка 103 · prototype

```
UE_API FSendAddress Metasound::FMetaSoundParameterTransmitter::CreateSendAddressFromEnvironment(const FMetasoundEnvironment & InEnvironment,const FVertexName & InVertexName,const FName & InTypeName)
```

[Разбор связанной реализации](symbols-0687.md#sym-686244)

Комментарий исходника

```
Creates a unique send address using the given MetaSound environment.
```

<a id="sym-688809"></a>

## Metasound::FMetaSoundParameterTransmitter::CreateSendAddressFromInstanceID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterTransmitter.h, строка 107 · prototype

```
UE_API FSendAddress Metasound::FMetaSoundParameterTransmitter::CreateSendAddressFromInstanceID(uint64 InInstanceID,const FVertexName & InVertexName,const FName & InTypeName)
```

[Разбор связанной реализации](symbols-0687.md#sym-686245)

Комментарий исходника

```
Creates a unique send address using the given InstanceID.
```

<a id="sym-688810"></a>

## Metasound::FMetaSoundParameterTransmitter::FMetaSoundParameterTransmitter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterTransmitter.h, строка 109 · prototype

```
UE_API Metasound::FMetaSoundParameterTransmitter::FMetaSoundParameterTransmitter(FMetaSoundParameterTransmitter::FInitParams && InInitParams)
```

[Разбор связанной реализации](symbols-0687.md#sym-686246)

<a id="sym-688811"></a>

## Metasound::FMetaSoundParameterTransmitter::~FMetaSoundParameterTransmitter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterTransmitter.h, строка 110 · prototype

```
Metasound::FMetaSoundParameterTransmitter::~FMetaSoundParameterTransmitter()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688812"></a>

## Metasound::FMetaSoundParameterTransmitter::AddAvailableParameter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterTransmitter.h, строка 112 · prototype

```
UE_API void Metasound::FMetaSoundParameterTransmitter::AddAvailableParameter(FName InName)
```

[Разбор связанной реализации](symbols-0687.md#sym-686247)

<a id="sym-688813"></a>

## Metasound::FMetaSoundParameterTransmitter::RemoveAvailableParameter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterTransmitter.h, строка 113 · prototype

```
UE_API void Metasound::FMetaSoundParameterTransmitter::RemoveAvailableParameter(FName InName)
```

[Разбор связанной реализации](symbols-0687.md#sym-686248)

<a id="sym-688814"></a>

## Metasound::FMetaSoundParameterTransmitter::SetParameters

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterTransmitter.h, строка 119 · prototype

```
UE_API bool Metasound::FMetaSoundParameterTransmitter::SetParameters(TArray<FAudioParameter> && InParameters)
```

[Разбор связанной реализации](symbols-0687.md#sym-686250)

Комментарий исходника

```
Sets parameters using array of AudioParameter structs

@param InParameter - Parameter to set.
```

<a id="sym-688815"></a>

## Metasound::FMetaSoundParameterTransmitter::SetParameterWithLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterTransmitter.h, строка 128 · prototype

```
UE_API bool Metasound::FMetaSoundParameterTransmitter::SetParameterWithLiteral(FName InParameterName,const FLiteral & InValue)
```

[Разбор связанной реализации](symbols-0687.md#sym-686251)

Комментарий исходника

```
Set a parameter using a literal.

@param InParameterName - Name of MetaSound instance parameter.
@param InValue - Literal value used to construct parameter value. 

@return true on success, false on failure.
```

<a id="sym-688816"></a>

## Metasound::FMetaSoundParameterTransmitter::SetVirtualizedParameters

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundParameterTransmitter.h, строка 137 · prototype

```
UE_API bool Metasound::FMetaSoundParameterTransmitter::SetVirtualizedParameters(TArray<FAudioParameter> && InParameters)
```

[Разбор связанной реализации](symbols-0687.md#sym-686249)

Комментарий исходника

```
Set parameters when virtualized

 @return true if all non trigger parameters are set on the parameter base
(trigger parameters are removed on virtualized sounds 
and parameters are not actually set on the MetaSound until realization)
```

<a id="sym-688817"></a>

## Metasound::ReceiveNodeInfo::GetClassNameForDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundReceiveNode.h, строка 33 · prototype

```
FNodeClassName Metasound::ReceiveNodeInfo::GetClassNameForDataType(const FName & InDataTypeName)
```

[Разбор связанной реализации](symbols-0687.md#sym-686252)

<a id="sym-688818"></a>

## Metasound::ReceiveNodeInfo::GetCurrentMajorVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundReceiveNode.h, строка 34 · prototype

```
int32 Metasound::ReceiveNodeInfo::GetCurrentMajorVersion()
```

[Разбор связанной реализации](symbols-0687.md#sym-686253)

<a id="sym-688819"></a>

## Metasound::ReceiveNodeInfo::GetCurrentMinorVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundReceiveNode.h, строка 35 · prototype

```
int32 Metasound::ReceiveNodeInfo::GetCurrentMinorVersion()
```

[Разбор связанной реализации](symbols-0687.md#sym-686254)

<a id="sym-688820"></a>

## Metasound::ReceiveNodePrivate::CreateNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundReceiveNode.h, строка 41 · prototype

```
UE_INTERNAL Frontend::FNodeClassRegistryKey Metasound::ReceiveNodePrivate::CreateNodeClassRegistryKey(const FName & InDataTypeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-688821"></a>

## Metasound::ReceiveNodePrivate::TReceiverOperator::TReceiverOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundReceiveNode.h, строка 46 · prototype

```
Metasound::ReceiveNodePrivate::TReceiverOperator::TReceiverOperator()
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-688822"></a>

## Metasound::ReceiveNodePrivate::TReceiverOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundReceiveNode.h, строка 49 · function

```
FVertexInterface Metasound::ReceiveNodePrivate::TReceiverOperator::DeclareVertexInterface()
```

AST · строки 49–61

```
51 Объявляет — using namespace ReceiveNodeInfo;
52 Возвращает FVertexInterface( FInputVertexInterface( TInputDataVertex<FSendAddress>(METASOUND_GET_PARAM_NAME(AddressInput), AddressInputMetadata), TInputDataVertex<TDataType>(METASOUND_GET_PARAM_NAME(DefaultDataInput), DefaultDataInputMetadata) ), FOutputVertexInterface( TOutputDataVertex<TDataType>(METASOUND_GET_PARAM_NAME(Output), OutputMetadata) ) )
```

<a id="sym-688823"></a>

## Metasound::ReceiveNodePrivate::TReceiverOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundReceiveNode.h, строка 63 · function

```
const FNodeClassMetadata & Metasound::ReceiveNodePrivate::TReceiverOperator::GetNodeInfo()
```

Границы Ctags · строки 63–90

```
65 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = ReceiveNodeInfo::GetClassNameForDataType(GetMetasoundDataTypeName<TDataType>()); Info.MajorVersion = ReceiveNodeInfo::GetCurrentMajorVersion(); Info.MinorVersion = ReceiveNodeInfo::GetCurrentMinorVersion(); Info.DisplayName = METASOUND_LOCTEXT_FORMAT("Metasound_ReceiveNodeDisplayNameFormat", "Receive {0}", GetMetasoundDataTypeDisplayText<TDataType>()); Info.Description = METASOUND_LOCTEXT("Metasound_ReceiveNodeDescription", "Receives data from a send node with the same name."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = DeclareVertexInterface(); Info.CategoryHierarchy = { METASOUND_LOCTEXT("Metasound_TransmissionNodeCategory", "Transmission") }; Info.Keywords = { }; // Then send & receive nodes do not work as expected, particularly // around multiple-consumer scenarios. Deprecate them to avoid // metasound assets from relying on send & receive nodes. EnumAddFlags(Info.AccessFlags, ENodeClassAccessFlags::Deprecated); return Info; };
87 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
89 Возвращает Info
```

<a id="sym-688824"></a>

## Metasound::ReceiveNodePrivate::TReceiverOperator::GetNodeInfo::__anon54bac5e40102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundReceiveNode.h, строка 66 · function

```
FNodeClassMetadata Metasound::ReceiveNodePrivate::TReceiverOperator::GetNodeInfo::__anon54bac5e40102()
```

Лямбда AST · строки 66–85

```
65 Захват лямбды — []
67 Объявляет — FNodeClassMetadata Info;
68 Записывает в Info.ClassName значение ReceiveNodeInfo::GetClassNameForDataType(GetMetasoundDataTypeName<TDataType>())
69 Записывает в Info.MajorVersion значение ReceiveNodeInfo::GetCurrentMajorVersion()
70 Записывает в Info.MinorVersion значение ReceiveNodeInfo::GetCurrentMinorVersion()
71 Записывает в Info.DisplayName значение METASOUND_LOCTEXT_FORMAT("Metasound_ReceiveNodeDisplayNameFormat", "Receive {0}", GetMetasoundDataTypeDisplayText<TDataType>())
72 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_ReceiveNodeDescription", "Receives data from a send node with the same name.")
73 Записывает в Info.Author значение PluginAuthor
74 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
75 Записывает в Info.DefaultInterface значение DeclareVertexInterface()
76 Записывает в Info.CategoryHierarchy значение { METASOUND_LOCTEXT("Metasound_TransmissionNodeCategory", "Transmission") }
77 Записывает в Info.Keywords значение { }
82 Вызывает EnumAddFlags(Info.AccessFlags, ENodeClassAccessFlags::Deprecated)
84 Возвращает Info
```

<a id="sym-688825"></a>

## Metasound::ReceiveNodePrivate::TReceiverOperator::TReceiverOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundReceiveNode.h, строка 92 · function

```
Metasound::ReceiveNodePrivate::TReceiverOperator::TReceiverOperator(TDataReadReference<TDataType> InInitDataRef,TDataWriteReference<TDataType> InOutDataRef,TDataReadReference<FSendAddress> InSendAddress,const FOperatorSettings & InOperatorSettings)
```

AST · строки 92–102

```
93 Инициализирует — : bHasNotReceivedData(true) , DefaultData(InInitDataRef) , OutputData(InOutDataRef) , SendAddress(InSendAddress) , CachedSendAddress(*InSendAddress) , CachedReceiverParams({InOperatorSettings}) , Receiver(nullptr)
101 Записывает в Receiver значение CreateNewReceiver()
```

<a id="sym-688826"></a>

## Metasound::ReceiveNodePrivate::TReceiverOperator::~TReceiverOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundReceiveNode.h, строка 104 · function

```
Metasound::ReceiveNodePrivate::TReceiverOperator::~TReceiverOperator()
```

Передаёт управление ResetReceiverAndCleanupChannel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает ResetReceiverAndCleanupChannel()
```

<a id="sym-688827"></a>

## Metasound::ReceiveNodePrivate::TReceiverOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundReceiveNode.h, строка 109 · function

```
void Metasound::ReceiveNodePrivate::TReceiverOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 109–114

```
111 Объявляет — using namespace ReceiveNodeInfo;
112 Вызывает InOutVertexData.BindReadVertex<TDataType>(METASOUND_GET_PARAM_NAME(DefaultDataInput), DefaultData)
113 Вызывает InOutVertexData.BindReadVertex<FSendAddress>(METASOUND_GET_PARAM_NAME(AddressInput), SendAddress)
```

<a id="sym-688828"></a>

## Metasound::ReceiveNodePrivate::TReceiverOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundReceiveNode.h, строка 116 · function

```
void Metasound::ReceiveNodePrivate::TReceiverOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 116–120

```
118 Объявляет — using namespace ReceiveNodeInfo;
119 Вызывает InOutVertexData.BindReadVertex<TDataType>(METASOUND_GET_PARAM_NAME(Output), OutputData)
```

<a id="sym-688829"></a>

## Metasound::ReceiveNodePrivate::TReceiverOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundReceiveNode.h, строка 122 · function

```
void Metasound::ReceiveNodePrivate::TReceiverOperator::Execute()
```

AST · строки 122–156

```
124 Если (*SendAddress != CachedSendAddress)
126   Вызывает ResetReceiverAndCleanupChannel()
127   Записывает в CachedSendAddress значение *SendAddress
129   Записывает в Receiver значение CreateNewReceiver()
132 Объявляет — bool bHasNewData = false;
133 Если (ensure(Receiver.IsValid()))
135   Записывает в bHasNewData значение Receiver->CanPop()
136   Если (bHasNewData)
138     Вызывает Receiver->Pop(*OutputData)
139     Записывает в bHasNotReceivedData значение false
143 Если (bHasNotReceivedData)
145   Если (std::is_copy_assignable<TDataType>::value)
147     Записывает в *OutputData значение *DefaultData
149   Записывает в bHasNewData значение true
152 Если (TExecutableDataType<TDataType>::bIsExecutable)
154   Вызывает TExecutableDataType<TDataType>::ExecuteInline(*OutputData, bHasNewData)
```

<a id="sym-688830"></a>

## Metasound::ReceiveNodePrivate::TReceiverOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundReceiveNode.h, строка 158 · function

```
void Metasound::ReceiveNodePrivate::TReceiverOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 158–165

```
160 Если (std::is_copy_assignable<TDataType>::value)
162   Записывает в *OutputData значение *DefaultData
164 Записывает в bHasNotReceivedData значение true
```

<a id="sym-688831"></a>

## Metasound::ReceiveNodePrivate::TReceiverOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundReceiveNode.h, строка 167 · function

```
TUniquePtr<IOperator> Metasound::ReceiveNodePrivate::TReceiverOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 167–184

```
169 Объявляет — using namespace ReceiveNodeInfo;
171 Объявляет — TDataReadReference<TDataType> DefaultReadRef = TDataReadReferenceFactory<TDataType>::CreateAny(InParams.OperatorSettings);
173 Если (InParams.InputData.IsVertexBound(METASOUND_GET_PARAM_NAME(DefaultDataInput)))
175   Записывает в DefaultReadRef значение InParams.InputData.GetDataReadReference<TDataType>(METASOUND_GET_PARAM_NAME(DefaultDataInput))
178 Возвращает MakeUnique<TReceiverOperator>( DefaultReadRef, TDataWriteReferenceFactory<TDataType>::CreateAny(InParams.OperatorSettings, *DefaultReadRef), InParams.InputData.GetOrCreateDefaultDataReadReference<FSendAddress>(METASOUND_GET_PARAM_NAME(AddressInput), InParams.OperatorSettings), InParams.OperatorSettings )
```

<a id="sym-688832"></a>

## Metasound::ReceiveNodePrivate::TReceiverOperator::GetSendAddressWithDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundReceiveNode.h, строка 188 · function

```
FSendAddress Metasound::ReceiveNodePrivate::TReceiverOperator::GetSendAddressWithDataType(const FSendAddress & InAddress) const
```

AST · строки 188–194

```
193 Возвращает FSendAddress{ InAddress.GetChannelName(), GetMetasoundDataTypeName<TDataType>(), InAddress.GetInstanceID() }
```

<a id="sym-688833"></a>

## Metasound::ReceiveNodePrivate::TReceiverOperator::CreateNewReceiver

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundReceiveNode.h, строка 196 · function

```
TReceiverPtr<TDataType> Metasound::ReceiveNodePrivate::TReceiverOperator::CreateNewReceiver() const
```

AST · строки 196–203

```
198 Если (ensure(SendAddress->GetDataType().IsNone() || (GetMetasoundDataTypeName<TDataType>() == SendAddress->GetDataType())))
200   Возвращает FDataTransmissionCenter::Get().RegisterNewReceiver<TDataType>(GetSendAddressWithDataType(*SendAddress), CachedReceiverParams)
202 Возвращает TReceiverPtr<TDataType>(nullptr)
```

<a id="sym-688834"></a>

## Metasound::ReceiveNodePrivate::TReceiverOperator::ResetReceiverAndCleanupChannel

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundReceiveNode.h, строка 205 · function

```
void Metasound::ReceiveNodePrivate::TReceiverOperator::ResetReceiverAndCleanupChannel()
```

AST · строки 205–209

```
207 Вызывает Receiver.Reset()
208 Вызывает FDataTransmissionCenter::Get().UnregisterDataChannelIfUnconnected(GetSendAddressWithDataType(CachedSendAddress))
```

<a id="sym-688835"></a>

## Metasound::TReceiveNode::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundReceiveNode.h, строка 232 · function

```
FVertexInterface Metasound::TReceiveNode::DeclareVertexInterface()
```

Возвращает результат FOperator::DeclareVertexInterface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает FOperator::DeclareVertexInterface()
```

<a id="sym-688836"></a>

## Metasound::TReceiveNode::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundReceiveNode.h, строка 237 · function

```
const FNodeClassMetadata & Metasound::TReceiveNode::GetNodeInfo()
```

Возвращает результат FOperator::GetNodeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 237–240

```
239 Возвращает FOperator::GetNodeInfo()
```

<a id="sym-688837"></a>

## Metasound::GetTypeHash

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 49 · prototype

```
uint32 Metasound::GetTypeHash(const Metasound::FTransmissionAddress &)
```

[Разбор связанной реализации](symbols-0689.md#sym-688862)

<a id="sym-688838"></a>

## Metasound::FTransmissionAddress::FTransmissionAddress

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 62 · prototype

```
Metasound::FTransmissionAddress::FTransmissionAddress()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688839"></a>

## Metasound::FTransmissionAddress::~FTransmissionAddress

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 63 · prototype

```
Metasound::FTransmissionAddress::~FTransmissionAddress()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688840"></a>

## Metasound::FTransmissionAddress::GetAddressType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 71 · prototype

```
FName Metasound::FTransmissionAddress::GetAddressType() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688841"></a>

## Metasound::FTransmissionAddress::operator ==

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 73 · prototype

```
UE_API bool Metasound::FTransmissionAddress::operator ==(const FTransmissionAddress & InOther) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686256)

<a id="sym-688842"></a>

## Metasound::FTransmissionAddress::operator !=

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 74 · prototype

```
UE_API bool Metasound::FTransmissionAddress::operator !=(const FTransmissionAddress & InOther) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686257)

<a id="sym-688843"></a>

## Metasound::FTransmissionAddress::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 77 · prototype

```
FName Metasound::FTransmissionAddress::GetDataType() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688844"></a>

## Metasound::FTransmissionAddress::Clone

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 80 · prototype

```
TUniquePtr<FTransmissionAddress> Metasound::FTransmissionAddress::Clone() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688845"></a>

## Metasound::FTransmissionAddress::ToString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 83 · prototype

```
FString Metasound::FTransmissionAddress::ToString() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688846"></a>

## Metasound::FTransmissionAddress::THasStaticAddressType::CheckIfStaticMemberExists

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 101 · prototype

```
std::true_type Metasound::FTransmissionAddress::THasStaticAddressType::CheckIfStaticMemberExists(int32)
```

Реализация для этой записи пока не установлена.

<a id="sym-688847"></a>

## Metasound::FTransmissionAddress::THasStaticAddressType::CheckIfStaticMemberExists

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 105 · prototype

```
std::false_type Metasound::FTransmissionAddress::THasStaticAddressType::CheckIfStaticMemberExists(...)
```

Комментарий исходника

```
SFINAE: If the static member `T::AddressType` does not exist, then this template is used.
```

<a id="sym-688848"></a>

## Metasound::FTransmissionAddress::GetHash

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 113 · prototype

```
uint32 Metasound::FTransmissionAddress::GetHash() const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688849"></a>

## Metasound::FTransmissionAddress::IsEqual

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 116 · prototype

```
bool Metasound::FTransmissionAddress::IsEqual(const FTransmissionAddress & InOther) const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688850"></a>

## Metasound::CastAddressType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 126 · function

```
const DerivedAddressType * Metasound::CastAddressType(const FTransmissionAddress & InOther)
```

AST · строки 126–140

```
131 Операция — static_assert(std::is_base_of<FTransmissionAddress, DerivedAddressType>::value, "The derived address type must be derived from FTransmissionAddress");
132 Операция — static_assert(FTransmissionAddress::THasStaticAddressType<DerivedAddressType>::Value, "The derived address type must have a static member `AddressType` to perform casts");
135 Если (InOther.GetAddressType() == DerivedAddressType::AddressType)
137   Возвращает static_cast<const DerivedAddressType*>(&InOther)
139 Возвращает nullptr
```

<a id="sym-688851"></a>

## Metasound::FSendAddress::FSendAddress

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 150 · prototype

```
Metasound::FSendAddress::FSendAddress()
```

Явное объявление · строки 150–150

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688852"></a>

## Metasound::FSendAddress::FSendAddress

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 153 · prototype

```
UE_API Metasound::FSendAddress::FSendAddress(const FString & InChannelName)
```

[Разбор связанной реализации](symbols-0687.md#sym-686258)

Комментарий исходника

```
Create an address without a data type or instance ID
```

<a id="sym-688853"></a>

## Metasound::FSendAddress::FSendAddress

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 156 · prototype

```
UE_API Metasound::FSendAddress::FSendAddress(const FName & InChannelName,const FName & InDataType,uint64 InInstanceID=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0687.md#sym-686259)

Комментарий исходника

```
Create an address with a channel name, data type and optionally an instance ID.
```

<a id="sym-688854"></a>

## Metasound::FSendAddress::GetAddressType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 158 · prototype

```
UE_API FName Metasound::FSendAddress::GetAddressType() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686260)

<a id="sym-688855"></a>

## Metasound::FSendAddress::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 159 · prototype

```
UE_API FName Metasound::FSendAddress::GetDataType() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686262)

<a id="sym-688856"></a>

## Metasound::FSendAddress::Clone

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 160 · prototype

```
UE_API TUniquePtr<FTransmissionAddress> Metasound::FSendAddress::Clone() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686261)

<a id="sym-688857"></a>

## Metasound::FSendAddress::ToString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 161 · prototype

```
UE_API FString Metasound::FSendAddress::ToString() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686265)

<a id="sym-688858"></a>

## Metasound::FSendAddress::GetChannelName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 163 · prototype

```
UE_API const FName & Metasound::FSendAddress::GetChannelName() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686263)

<a id="sym-688859"></a>

## Metasound::FSendAddress::GetInstanceID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 164 · prototype

```
UE_API uint64 Metasound::FSendAddress::GetInstanceID() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686264)

<a id="sym-688860"></a>

## Metasound::FSendAddress::GetHash

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 168 · prototype

```
UE_API uint32 Metasound::FSendAddress::GetHash() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686266)

<a id="sym-688861"></a>

## Metasound::FSendAddress::IsEqual

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 169 · prototype

```
UE_API bool Metasound::FSendAddress::IsEqual(const FTransmissionAddress & InOther) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686267)

<a id="sym-688862"></a>

## Metasound::GetTypeHash

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 178 · function

```
uint32 Metasound::GetTypeHash(const Metasound::FTransmissionAddress & InAddress)
```

Возвращает результат InAddress.GetHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает InAddress.GetHash()
```

<a id="sym-688863"></a>

## Metasound::IDataTransmissionBase::IDataTransmissionBase

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 187 · prototype

```
Metasound::IDataTransmissionBase::IDataTransmissionBase()
```

Явное объявление · строки 187–187

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-688864"></a>

## Metasound::IDataTransmissionBase::IDataTransmissionBase

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 189 · function

```
Metasound::IDataTransmissionBase::IDataTransmissionBase(FName InDataType)
```

AST · строки 189–192

```
190 Инициализирует — : DataType(InDataType)
191 Пустое тело функции.
```

<a id="sym-688865"></a>

## Metasound::IDataTransmissionBase::~IDataTransmissionBase

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 194 · prototype

```
Metasound::IDataTransmissionBase::~IDataTransmissionBase()
```

Явное объявление · строки 194–194

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688866"></a>

## Metasound::IDataTransmissionBase::CheckType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 197 · function

```
bool Metasound::IDataTransmissionBase::CheckType() const
```

AST · строки 197–201

```
199 Объявляет — FName DestinationTypeName = TSenderImplementation::GetDataTypeName();
200 Возвращает ensureAlwaysMsgf(DataType == DestinationTypeName, TEXT("Tried to downcast type %s to %s!"), *DataType.ToString(), *DestinationTypeName.ToString())
```

<a id="sym-688867"></a>

## Metasound::IDataTransmissionBase::GetAs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 204 · function

```
const TSenderImplementation & Metasound::IDataTransmissionBase::GetAs() const
```

Границы Ctags · строки 204–208

```
206 Вызывает check(CheckType<TSenderImplementation>())
207 Возвращает static_cast<TSenderImplementation&>(*this)
```

<a id="sym-688868"></a>

## Metasound::IDataTransmissionBase::GetAs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 211 · function

```
TSenderImplementation & Metasound::IDataTransmissionBase::GetAs()
```

Границы Ctags · строки 211–215

```
213 Вызывает check(CheckType<TSenderImplementation>())
214 Возвращает static_cast<TSenderImplementation&>(*this)
```

<a id="sym-688869"></a>

## Metasound::IDataTransmissionBase::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 217 · function

```
FName Metasound::IDataTransmissionBase::GetDataType() const
```

AST · строки 217–220

```
219 Возвращает DataType
```

<a id="sym-688870"></a>

## Metasound::IReceiver::IReceiver

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 234 · function

```
Metasound::IReceiver::IReceiver(TSharedPtr<IDataChannel,ESPMode::ThreadSafe> InDataChannel,FName DataType)
```

AST · строки 234–237

```
235 Инициализирует — : IDataTransmissionBase(DataType) , DataChannel(InDataChannel)
237 Пустое тело функции.
```

<a id="sym-688871"></a>

## Metasound::IReceiver::~IReceiver

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 240 · prototype

```
UE_API Metasound::IReceiver::~IReceiver()
```

[Разбор связанной реализации](symbols-0687.md#sym-686268)

<a id="sym-688872"></a>

## Metasound::ISender::ISender

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 251 · function

```
Metasound::ISender::ISender(TSharedPtr<IDataChannel,ESPMode::ThreadSafe> InDataChannel,FName DataType)
```

AST · строки 251–254

```
252 Инициализирует — : IDataTransmissionBase(DataType) , DataChannel(InDataChannel)
254 Пустое тело функции.
```

<a id="sym-688873"></a>

## Metasound::ISender::~ISender

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 256 · prototype

```
UE_API Metasound::ISender::~ISender()
```

[Разбор связанной реализации](symbols-0687.md#sym-686269)

<a id="sym-688874"></a>

## Metasound::ISender::GetPayloadID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 258 · prototype

```
int64 Metasound::ISender::GetPayloadID() const
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688875"></a>

## Metasound::ISender::PushLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 261 · prototype

```
bool Metasound::ISender::PushLiteral(const FLiteral & InLiteral)
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688876"></a>

## Metasound::IDataChannel::~IDataChannel

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 283 · prototype

```
Metasound::IDataChannel::~IDataChannel()
```

Явное объявление · строки 283–283

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688877"></a>

## Metasound::IDataChannel::IDataChannel

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 285 · function

```
Metasound::IDataChannel::IDataChannel(FName DataType)
```

AST · строки 285–287

```
286 Инициализирует — : IDataTransmissionBase(DataType)
287 Пустое тело функции.
```

<a id="sym-688878"></a>

## Metasound::IDataChannel::NewReceiver

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 289 · function

```
TUniquePtr<IReceiver> Metasound::IDataChannel::NewReceiver(const FReceiverInitParams & InitParams)
```

AST · строки 289–293

```
291 Вызывает NumAliveReceivers.Increment()
292 Возвращает ConstructNewReceiverImplementation(InitParams)
```

<a id="sym-688879"></a>

## Metasound::IDataChannel::NewSender

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 295 · function

```
TUniquePtr<ISender> Metasound::IDataChannel::NewSender(const FSenderInitParams & InitParams)
```

AST · строки 295–299

```
297 Вызывает NumAliveSenders.Increment()
298 Возвращает ConstructNewSenderImplementation(InitParams)
```

<a id="sym-688880"></a>

## Metasound::IDataChannel::GetNumActiveReceivers

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 301 · function

```
uint32 Metasound::IDataChannel::GetNumActiveReceivers() const
```

Возвращает результат NumAliveReceivers.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–304

```
303 Возвращает NumAliveReceivers.GetValue()
```

<a id="sym-688881"></a>

## Metasound::IDataChannel::GetNumActiveSenders

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 306 · function

```
uint32 Metasound::IDataChannel::GetNumActiveSenders() const
```

Возвращает результат NumAliveSenders.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–309

```
308 Возвращает NumAliveSenders.GetValue()
```

<a id="sym-688882"></a>

## Metasound::IDataChannel::GetPayloadID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 311 · function

```
int64 Metasound::IDataChannel::GetPayloadID() const
```

AST · строки 311–311

```
311 Возвращает INDEX_NONE
```

<a id="sym-688883"></a>

## Metasound::IDataChannel::CreateNewPayloadID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 312 · prototype

```
int64 Metasound::IDataChannel::CreateNewPayloadID()
```

Явное объявление · строки 312–312

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-688884"></a>

## Metasound::IDataChannel::PushOpaque

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 313 · function

```
bool Metasound::IDataChannel::PushOpaque(ISender & InSender)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 313–313

```
313 Возвращает true
```

<a id="sym-688885"></a>

## Metasound::IDataChannel::PopOpaque

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 314 · function

```
void Metasound::IDataChannel::PopOpaque(IReceiver & InReceiver)
```

Границы Ctags · строки 314–314

```
314 Пустое тело функции.
```

<a id="sym-688886"></a>

## Metasound::IDataChannel::IsEmpty

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 315 · function

```
bool Metasound::IDataChannel::IsEmpty() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 315–315

```
315 Возвращает true
```

<a id="sym-688887"></a>

## Metasound::IDataChannel::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 317 · function

```
FName Metasound::IDataChannel::GetDataType()
```

Возвращает результат FName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–317

```
317 Возвращает FName()
```

<a id="sym-688888"></a>

## Metasound::IDataChannel::PushLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 319 · function

```
bool Metasound::IDataChannel::PushLiteral(const FLiteral & InParam)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 319–319

```
319 Возвращает false
```

<a id="sym-688889"></a>

## Metasound::IDataChannel::ConstructNewReceiverImplementation

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 322 · function

```
TUniquePtr<IReceiver> Metasound::IDataChannel::ConstructNewReceiverImplementation(const FReceiverInitParams & InitParams)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 322–322

```
322 Возвращает nullptr
```

<a id="sym-688890"></a>

## Metasound::IDataChannel::ConstructNewSenderImplementation

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 323 · function

```
TUniquePtr<ISender> Metasound::IDataChannel::ConstructNewSenderImplementation(const FSenderInitParams & InitParams)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 323–323

```
323 Возвращает nullptr
```

<a id="sym-688891"></a>

## Metasound::IDataChannel::OnSenderDestroyed

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 326 · function

```
void Metasound::IDataChannel::OnSenderDestroyed()
```

AST · строки 326–330

```
328 Вызывает check(NumAliveSenders.GetValue() > 0)
329 Вызывает NumAliveSenders.Decrement()
```

<a id="sym-688892"></a>

## Metasound::IDataChannel::OnReceiverDestroyed

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 332 · function

```
void Metasound::IDataChannel::OnReceiverDestroyed()
```

AST · строки 332–336

```
334 Вызывает check(NumAliveReceivers.GetValue() > 0)
335 Вызывает NumAliveReceivers.Decrement()
```

<a id="sym-688893"></a>

## Metasound::TNonOperationalSender::Push

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 350 · function

```
bool Metasound::TNonOperationalSender::Push(const TDataType & InValue)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 350–350

```
350 Возвращает true
```

<a id="sym-688894"></a>

## Metasound::TNonOperationalReceiver::Pop

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 357 · function

```
bool Metasound::TNonOperationalReceiver::Pop(TDataType & OutValue)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 357–357

```
357 Возвращает true
```

<a id="sym-688895"></a>

## Metasound::TNonOperationalDataChannel::TNonOperationalDataChannel

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 366 · function

```
Metasound::TNonOperationalDataChannel::TNonOperationalDataChannel(const FOperatorSettings & InOperatorSettings)
```

AST · строки 366–369

```
367 Инициализирует — : IDataChannel(FName()) , PayloadIDCounter(0)
369 Пустое тело функции.
```

<a id="sym-688896"></a>

## Metasound::TNonOperationalDataChannel::PushOpaque

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 371 · function

```
bool Metasound::TNonOperationalDataChannel::PushOpaque(ISender & InSender)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 371–374

```
373 Возвращает true
```

<a id="sym-688897"></a>

## Metasound::TNonOperationalDataChannel::PopOpaque

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 376 · function

```
void Metasound::TNonOperationalDataChannel::PopOpaque(IReceiver & InReceiver)
```

AST · строки 376–379

```
377 Пустое тело функции.
```

<a id="sym-688898"></a>

## Metasound::TNonOperationalDataChannel::CreateNewPayloadID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 381 · function

```
int64 Metasound::TNonOperationalDataChannel::CreateNewPayloadID()
```

AST · строки 381–385

```
384 Возвращает PayloadIDCounter++
```

<a id="sym-688899"></a>

## Metasound::TNonOperationalDataChannel::IsEmpty

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 387 · function

```
bool Metasound::TNonOperationalDataChannel::IsEmpty() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 387–390

```
389 Возвращает true
```

<a id="sym-688900"></a>

## Metasound::TNonOperationalDataChannel::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 392 · function

```
FName Metasound::TNonOperationalDataChannel::GetDataType()
```

Возвращает результат GetDataTypeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–395

```
394 Возвращает GetDataTypeName()
```

<a id="sym-688901"></a>

## Metasound::TNonOperationalDataChannel::GetDataTypeName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 397 · function

```
FName Metasound::TNonOperationalDataChannel::GetDataTypeName()
```

AST · строки 397–400

```
399 Возвращает GetMetasoundDataTypeName<TDataType>()
```

<a id="sym-688902"></a>

## Metasound::TNonOperationalDataChannel::ConstructNewReceiverImplementation

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 403 · function

```
TUniquePtr<IReceiver> Metasound::TNonOperationalDataChannel::ConstructNewReceiverImplementation(const FReceiverInitParams & InitParams)
```

AST · строки 403–406

```
405 Возвращает TUniquePtr<IReceiver>()
```

<a id="sym-688903"></a>

## Metasound::TNonOperationalDataChannel::ConstructNewSenderImplementation

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 408 · function

```
TUniquePtr<ISender> Metasound::TNonOperationalDataChannel::ConstructNewSenderImplementation(const FSenderInitParams & InitParams)
```

AST · строки 408–411

```
410 Возвращает TUniquePtr<ISender>()
```

<a id="sym-688904"></a>

## Metasound::TSender::Push

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 429 · function

```
bool Metasound::TSender::Push(const TDataType & InElement)
```

AST · строки 429–441

```
431 Вызывает SenderBuffer.Push(InElement)
433 Если (SenderBuffer.Num() >= NumElementsToDelayBy)
435   Возвращает PushToDataChannel()
437 Иначе
439   Возвращает true
```

<a id="sym-688905"></a>

## Metasound::TSender::PushLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 443 · function

```
bool Metasound::TSender::PushLiteral(const FLiteral & InLiteral)
```

AST · строки 443–458

```
445 Если (!TLiteralTraits<TDataType>::IsParsable(InLiteral))
447   Если (bMessageDataTypeError)
449     Вызывает UE_LOGF(LogMetaSound, Error, "Failed to send data. Data type [TypeName:%ls] cannot be parsed from literal [Literal:%ls].", *GetMetasoundDataTypeString<TDataType>(), *LexToString(InLiteral))
450     Записывает в bMessageDataTypeError значение false
452   Возвращает false
454 Иначе
456   Возвращает TSender<TDataType>::Push(TDataTypeLiteralFactory<TDataType>::CreateExplicitArgs(Params.OperatorSettings, InLiteral))
```

<a id="sym-688906"></a>

## Metasound::TSender::SetDelay

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 461 · function

```
bool Metasound::TSender::SetDelay(float InSeconds)
```

AST · строки 461–466

```
463 Записывает в Params.DelayTimeInSeconds значение InSeconds
464 Вызывает SenderBuffer.SetCapacity(2)
465 Возвращает true
```

<a id="sym-688907"></a>

## Metasound::TSender::GetDataTypeName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 468 · function

```
FName Metasound::TSender::GetDataTypeName()
```

AST · строки 468–471

```
470 Возвращает GetMetasoundDataTypeName<TDataType>()
```

<a id="sym-688908"></a>

## Metasound::TSender::TSender

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 473 · function

```
Metasound::TSender::TSender(const FSenderInitParams & InitParams,TSharedPtr<IDataChannel,ESPMode::ThreadSafe> InDataChannel)
```

AST · строки 473–478

```
474 Инициализирует — : ISender(InDataChannel, GetDataTypeName()) , Params(InitParams)
477 Вызывает SetDelay(InitParams.DelayTimeInSeconds)
```

<a id="sym-688909"></a>

## Metasound::TSender::GetPayloadID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 480 · function

```
int64 Metasound::TSender::GetPayloadID() const
```

AST · строки 480–483

```
482 Возвращает PayloadID
```

<a id="sym-688910"></a>

## Metasound::TSender::RetrievePayload

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 485 · function

```
TDataType Metasound::TSender::RetrievePayload()
```

AST · строки 485–489

```
487 Вызывает check(Payload.IsValid())
488 Возвращает MoveTempIfPossible(*Payload)
```

<a id="sym-688911"></a>

## Metasound::TSender::PushToDataChannel

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 492 · function

```
bool Metasound::TSender::PushToDataChannel()
```

AST · строки 492–505

```
494 Записывает в PayloadID значение DataChannel->CreateNewPayloadID()
495 Если (!Payload.IsValid())
497   Записывает в Payload значение MakeUnique<TDataType>(SenderBuffer.Pop())
499 Иначе
501   Записывает в *Payload значение SenderBuffer.Pop()
504 Возвращает DataChannel->PushOpaque(*this)
```

<a id="sym-688912"></a>

## Metasound::TReceiver::CanPop

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 529 · function

```
bool Metasound::TReceiver::CanPop() const
```

AST · строки 529–542

```
531 Если (DataChannel->GetPayloadID() == LastPayloadID)
533   Возвращает false
536 Если (DataChannel->IsEmpty())
538   Возвращает false
541 Возвращает true
```

<a id="sym-688913"></a>

## Metasound::TReceiver::Pop

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 545 · function

```
bool Metasound::TReceiver::Pop(TDataType & OutValue)
```

AST · строки 545–559

```
547 Вызывает DataChannel->PopOpaque(*this)
549 Если (std::is_copy_assignable<TDataType>::value)
551   Вызывает check(Payload.IsValid())
552   Записывает в OutValue значение *Payload
553   Возвращает true
555 Иначе
557   Возвращает false
```

<a id="sym-688914"></a>

## Metasound::TReceiver::GetDataTypeName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 561 · function

```
FName Metasound::TReceiver::GetDataTypeName()
```

AST · строки 561–564

```
563 Возвращает GetMetasoundDataTypeName<TDataType>()
```

<a id="sym-688915"></a>

## Metasound::TReceiver::TReceiver

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 566 · function

```
Metasound::TReceiver::TReceiver(const FReceiverInitParams & InitParams,TSharedPtr<IDataChannel,ESPMode::ThreadSafe> InDataChannel)
```

AST · строки 566–570

```
567 Инициализирует — : IReceiver(InDataChannel, GetDataTypeName()) , OperatorSettings(InitParams.OperatorSettings)
569 Пустое тело функции.
```

<a id="sym-688916"></a>

## Metasound::TReceiver::PushPayload

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 572 · function

```
void Metasound::TReceiver::PushPayload(int64 InPayloadID,const TDataType & InDataPayload)
```

AST · строки 572–589

```
575 Если (InPayloadID == LastPayloadID)
577   Завершает вызов без значения
580 Записывает в LastPayloadID значение InPayloadID
581 Если (!Payload.IsValid())
583   Записывает в Payload значение MakeUnique<TDataType>(InDataPayload)
585 Иначе
587   Записывает в *Payload значение InDataPayload
```

<a id="sym-688917"></a>

## Metasound::TCopyableDataChannel::TCopyableDataChannel

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 605 · function

```
Metasound::TCopyableDataChannel::TCopyableDataChannel(const FOperatorSettings & InOperatorSettings)
```

AST · строки 605–609

```
606 Инициализирует — : IDataChannel(GetDataTypeName()) , OperatorSettings(InOperatorSettings) , PayloadIDCounter(0)
609 Пустое тело функции.
```

<a id="sym-688918"></a>

## Metasound::TCopyableDataChannel::GetPayloadID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 611 · function

```
int64 Metasound::TCopyableDataChannel::GetPayloadID() const
```

AST · строки 611–614

```
613 Возвращает PayloadID
```

<a id="sym-688919"></a>

## Metasound::TCopyableDataChannel::CreateNewPayloadID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 616 · function

```
int64 Metasound::TCopyableDataChannel::CreateNewPayloadID()
```

AST · строки 616–620

```
619 Возвращает PayloadIDCounter++
```

<a id="sym-688920"></a>

## Metasound::TCopyableDataChannel::PushOpaque

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 622 · function

```
bool Metasound::TCopyableDataChannel::PushOpaque(ISender & InSender)
```

AST · строки 622–640

```
624 Объявляет — TSender<TDataType>& CastSender = InSender.GetAs<TSender<TDataType>>();
627 Объявляет — FScopeLock ScopeLock(&AtomicDataLock);
628 Записывает в PayloadID значение InSender.GetPayloadID()
629 Если (!AtomicData.IsValid())
631   Записывает в AtomicData значение MakeUnique<TDataType>(CastSender.RetrievePayload())
633 Иначе
635   Записывает в *AtomicData значение CastSender.RetrievePayload()
639 Возвращает true
```

<a id="sym-688921"></a>

## Metasound::TCopyableDataChannel::PopOpaque

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 642 · function

```
void Metasound::TCopyableDataChannel::PopOpaque(IReceiver & InReceiver)
```

AST · строки 642–651

```
644 Объявляет — TReceiver<TDataType>& CastReceiver = InReceiver.GetAs<TReceiver<TDataType>>();
646 Объявляет — FScopeLock ScopeLock(&AtomicDataLock);
647 Если (AtomicData.IsValid())
649   Вызывает CastReceiver.PushPayload(PayloadID, *AtomicData)
```

<a id="sym-688922"></a>

## Metasound::TCopyableDataChannel::IsEmpty

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 653 · function

```
bool Metasound::TCopyableDataChannel::IsEmpty() const
```

AST · строки 653–656

```
655 Возвращает !AtomicData.IsValid()
```

<a id="sym-688923"></a>

## Metasound::TCopyableDataChannel::GetDataTypeName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 658 · function

```
FName Metasound::TCopyableDataChannel::GetDataTypeName()
```

AST · строки 658–661

```
660 Возвращает GetMetasoundDataTypeName<TDataType>()
```

<a id="sym-688924"></a>

## Metasound::TCopyableDataChannel::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 663 · function

```
FName Metasound::TCopyableDataChannel::GetDataType()
```

Возвращает результат GetDataTypeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 663–666

```
665 Возвращает GetDataTypeName()
```

<a id="sym-688925"></a>

## Metasound::TCopyableDataChannel::PushLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 668 · function

```
bool Metasound::TCopyableDataChannel::PushLiteral(const FLiteral & InParam)
```

AST · строки 668–690

```
670 Если (TLiteralTraits<TDataType>::IsParsable(InParam))
672   Объявляет — TDataType DataToPush = TDataTypeLiteralFactory<TDataType>::CreateExplicitArgs(OperatorSettings, InParam);
674   Объявляет — FScopeLock ScopeLock(&AtomicDataLock);
675   Если (!AtomicData.IsValid())
677     Записывает в AtomicData значение MakeUnique<TDataType>(DataToPush)
679   Иначе
681     Записывает в *AtomicData значение DataToPush
684   Возвращает true
686 Иначе
688   Возвращает false
```

<a id="sym-688926"></a>

## Metasound::TCopyableDataChannel::ConstructNewReceiverImplementation

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 693 · function

```
TUniquePtr<IReceiver> Metasound::TCopyableDataChannel::ConstructNewReceiverImplementation(const FReceiverInitParams & InitParams)
```

AST · строки 693–696

```
695 Возвращает TUniquePtr<IReceiver>(new TReceiver<TDataType>(InitParams, this->AsShared()))
```

<a id="sym-688927"></a>

## Metasound::TCopyableDataChannel::ConstructNewSenderImplementation

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 698 · function

```
TUniquePtr<ISender> Metasound::TCopyableDataChannel::ConstructNewSenderImplementation(const FSenderInitParams & InitParams)
```

AST · строки 698–701

```
700 Возвращает TUniquePtr<ISender>(new TSender<TDataType>(InitParams, this->AsShared()))
```

<a id="sym-688928"></a>

## Metasound::TAudioSender::Push

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 725 · function

```
bool Metasound::TAudioSender::Push(const TDataType & InElement)
```

AST · строки 725–746

```
727 Объявляет — const int32 NumChannelsToPush = InElement.GetNumChannels();
728 Вызывает check(NumChannelsToPush <= MaxChannels)
730 Объявляет — const TArrayView<const FAudioBufferReadRef> InputBuffers = InElement.GetBuffers();
732 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannelsToPush; ChannelIndex++)
734   Объявляет — const FAudioBuffer& ChannelBuffer = *InputBuffers[ChannelIndex];
735   Вызывает DelayLines[ChannelIndex].Push(ChannelBuffer.GetData(), ChannelBuffer.Num())
737   Если (DelayLines[ChannelIndex].Num() > DelayTimeInFrames)
739     Объявляет — Audio::FAlignedFloatBuffer& IntermediateBuffer = IntermediaryBuffers[ChannelIndex];
740     Вызывает DelayLines[ChannelIndex].Pop(IntermediateBuffer.GetData(), IntermediateBuffer.Num())
741     Вызывает DataChannelInputs[ChannelIndex].PushAudio(IntermediateBuffer.GetData(), IntermediateBuffer.Num())
745 Возвращает true
```

<a id="sym-688929"></a>

## Metasound::TAudioSender::GetPayloadID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 748 · function

```
int64 Metasound::TAudioSender::GetPayloadID() const
```

AST · строки 748–751

```
750 Возвращает INDEX_NONE
```

<a id="sym-688930"></a>

## Metasound::TAudioSender::PushLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 753 · function

```
bool Metasound::TAudioSender::PushLiteral(const FLiteral & InLiteral)
```

AST · строки 753–757

```
755 Вызывает ensureMsgf(false, TEXT("Cannot push literal to audio format"))
756 Возвращает false
```

<a id="sym-688931"></a>

## Metasound::TAudioSender::SetDelay

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 760 · function

```
bool Metasound::TAudioSender::SetDelay(float InSeconds)
```

AST · строки 760–782

```
762 Записывает в Params.DelayTimeInSeconds значение InSeconds
763 Записывает в DelayTimeInFrames значение FMath::Min<int32>(Params.DelayTimeInSeconds * Params.OperatorSettings.GetSampleRate(), Params.OperatorSettings.GetNumFramesPerBlock())
765 Если (DelayTimeInFrames >= DelayLines[0].Num())
767   Объявляет — int32 NumSamplesToBuffer = DelayTimeInFrames * BufferResizeThreshold;
768   Вызывает DelayLines.Reset()
769   Вызывает IntermediaryBuffers.Reset()
772   Цикл — for (int32 Index = 0; Index < MaxChannels; Index++)
774     Вызывает DelayLines.Emplace(NumSamplesToBuffer)
775     Объявляет — Audio::FAlignedFloatBuffer BufferForChannel;
776     Вызывает BufferForChannel.AddZeroed(Params.OperatorSettings.GetNumFramesPerBlock())
777     Вызывает IntermediaryBuffers.Add(MoveTemp(BufferForChannel))
781 Возвращает true
```

<a id="sym-688932"></a>

## Metasound::TAudioSender::GetDataTypeName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 784 · function

```
FName Metasound::TAudioSender::GetDataTypeName()
```

AST · строки 784–787

```
786 Возвращает GetMetasoundDataTypeName<TDataType>()
```

<a id="sym-688933"></a>

## Metasound::TAudioSender::TAudioSender

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 789 · function

```
Metasound::TAudioSender::TAudioSender(const FSenderInitParams & InitParams,TSharedPtr<IDataChannel,ESPMode::ThreadSafe> InDataChannel,TArray<Audio::FPatchInput> && Inputs)
```

AST · строки 789–795

```
790 Инициализирует — : ISender(InDataChannel, GetDataTypeName()) , DataChannelInputs(MoveTemp(Inputs)) , Params(InitParams)
794 Вызывает SetDelay(InitParams.DelayTimeInSeconds)
```

<a id="sym-688934"></a>

## Metasound::TAudioReceiver::CanPop

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 817 · function

```
bool Metasound::TAudioReceiver::CanPop() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 817–822

```
821 Возвращает true
```

<a id="sym-688935"></a>

## Metasound::TAudioReceiver::Pop

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 824 · function

```
bool Metasound::TAudioReceiver::Pop(TDataType & OutElement)
```

AST · строки 824–840

```
826 Объявляет — const int32 NumChannelsToPop = OutElement.GetNumChannels();
827 Вызывает check(NumChannelsToPop <= MaxChannels)
829 Вызывает DataChannel->PopOpaque(*this)
831 Объявляет — TArrayView<const FAudioBufferWriteRef> OutputBuffers = OutElement.GetBuffers();
833 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannelsToPop; ChannelIndex++)
835   Объявляет — FAudioBuffer& OutBuffer = *OutputBuffers[ChannelIndex];
836   Вызывает DataChannelOutputs[ChannelIndex]->PopAudio(OutBuffer.GetData(), OutBuffer.Num(), false)
839 Возвращает true
```

<a id="sym-688936"></a>

## Metasound::TAudioReceiver::GetDataTypeName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 842 · function

```
FName Metasound::TAudioReceiver::GetDataTypeName()
```

AST · строки 842–845

```
844 Возвращает GetMetasoundDataTypeName<TDataType>()
```

<a id="sym-688937"></a>

## Metasound::TAudioReceiver::TAudioReceiver

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 847 · function

```
Metasound::TAudioReceiver::TAudioReceiver(const FReceiverInitParams & InitParams,TSharedPtr<IDataChannel,ESPMode::ThreadSafe> InDataChannel,TArray<Audio::FPatchOutputStrongPtr> && Outputs)
```

AST · строки 847–852

```
848 Инициализирует — : IReceiver(InDataChannel, GetDataTypeName()) , DataChannelOutputs(MoveTemp(Outputs)) , Params(InitParams)
851 Пустое тело функции.
```

<a id="sym-688938"></a>

## Metasound::TAudioDataChannel::TAudioDataChannel

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 867 · function

```
Metasound::TAudioDataChannel::TAudioDataChannel(const FOperatorSettings & InOperatorSettings)
```

AST · строки 867–872

```
868 Инициализирует — : IDataChannel(GetDataTypeName()) , PayloadIDCounter(0)
871 Вызывает AudioBuses.AddDefaulted(MaxChannels)
```

<a id="sym-688939"></a>

## Metasound::TAudioDataChannel::PushOpaque

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 874 · function

```
bool Metasound::TAudioDataChannel::PushOpaque(ISender & InSender)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 874–877

```
876 Возвращает true
```

<a id="sym-688940"></a>

## Metasound::TAudioDataChannel::PopOpaque

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 879 · function

```
void Metasound::TAudioDataChannel::PopOpaque(IReceiver & InReceiver)
```

AST · строки 879–885

```
881 Перебор — for (Audio::FPatchMixerSplitter& Bus : AudioBuses)
883   Вызывает Bus.ProcessAudio()
```

<a id="sym-688941"></a>

## Metasound::TAudioDataChannel::CreateNewPayloadID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 887 · function

```
int64 Metasound::TAudioDataChannel::CreateNewPayloadID()
```

AST · строки 887–891

```
890 Возвращает PayloadIDCounter++
```

<a id="sym-688942"></a>

## Metasound::TAudioDataChannel::IsEmpty

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 893 · function

```
bool Metasound::TAudioDataChannel::IsEmpty() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 893–896

```
895 Возвращает false
```

<a id="sym-688943"></a>

## Metasound::TAudioDataChannel::GetDataTypeName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 898 · function

```
FName Metasound::TAudioDataChannel::GetDataTypeName()
```

AST · строки 898–901

```
900 Возвращает GetMetasoundDataTypeName<TDataType>()
```

<a id="sym-688944"></a>

## Metasound::TAudioDataChannel::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 903 · function

```
FName Metasound::TAudioDataChannel::GetDataType()
```

Возвращает результат GetDataTypeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 903–906

```
905 Возвращает GetDataTypeName()
```

<a id="sym-688945"></a>

## Metasound::TAudioDataChannel::ConstructNewReceiverImplementation

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 909 · function

```
TUniquePtr<IReceiver> Metasound::TAudioDataChannel::ConstructNewReceiverImplementation(const FReceiverInitParams & InitParams)
```

AST · строки 909–918

```
911 Объявляет — TArray<Audio::FPatchOutputStrongPtr> Outputs;
912 Перебор — for (Audio::FPatchMixerSplitter& Bus : AudioBuses)
914   Вызывает Outputs.Add(Bus.AddNewOutput(8096, 1.0f))
917 Возвращает TUniquePtr<IReceiver>(new TAudioReceiver<TDataType>(InitParams, this->AsShared(), MoveTemp(Outputs)))
```

<a id="sym-688946"></a>

## Metasound::TAudioDataChannel::ConstructNewSenderImplementation

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 920 · function

```
TUniquePtr<ISender> Metasound::TAudioDataChannel::ConstructNewSenderImplementation(const FSenderInitParams & InitParams)
```

AST · строки 920–929

```
922 Объявляет — TArray<Audio::FPatchInput> Inputs;
923 Перебор — for (Audio::FPatchMixerSplitter& Bus : AudioBuses)
925   Вызывает Inputs.Add(Bus.AddNewInput(8096, 1.0f))
928 Возвращает TUniquePtr<ISender>(new TAudioSender<TDataType>(InitParams, this->AsShared(), MoveTemp(Inputs)))
```

<a id="sym-688947"></a>

## Metasound::MakeDataChannel

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 948 · function

```
TSharedRef<IDataChannel,ESPMode::ThreadSafe> Metasound::MakeDataChannel(const FOperatorSettings & InSettings)
```

AST · строки 948–951

```
950 Возвращает MakeShareable(new TCopyableDataChannel<TDataType>(InSettings))
```

<a id="sym-688948"></a>

## Metasound::MakeDataChannel

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 954 · function

```
TSharedRef<IDataChannel,ESPMode::ThreadSafe> Metasound::MakeDataChannel(const FOperatorSettings & InSettings)
```

AST · строки 954–957

```
956 Возвращает MakeShareable(new TAudioDataChannel<TDataType>(InSettings))
```

<a id="sym-688949"></a>

## Metasound::MakeDataChannel

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 960 · function

```
TSharedRef<IDataChannel,ESPMode::ThreadSafe> Metasound::MakeDataChannel(const FOperatorSettings & InSettings)
```

AST · строки 960–963

```
962 Возвращает MakeShareable(new TNonOperationalDataChannel<TDataType>(InSettings))
```

<a id="sym-688950"></a>

## Metasound::Downcast

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 969 · function

```
TSenderPtr<TDataType> Metasound::Downcast(TUniquePtr<ISender> && InPtr)
```

AST · строки 969–973

```
971 Вызывает checkf(InPtr->CheckType<TAudioSender<TDataType>>(), TEXT("Tried to downcast an ISender of type %s to a TSender of type %s!"), *(InPtr->GetDataType().ToString()), *(TAudioSender<TDataType>::GetDataTypeName().ToString()))
972 Возвращает TSenderPtr<TDataType>(static_cast<TAudioSender<TDataType>*>(InPtr.Release()))
```

<a id="sym-688951"></a>

## Metasound::Downcast

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 977 · function

```
TSenderPtr<TDataType> Metasound::Downcast(TUniquePtr<ISender> && InPtr)
```

AST · строки 977–981

```
979 Вызывает checkf(InPtr->CheckType<TSender<TDataType>>(), TEXT("Tried to downcast an ISender of type %s to a TSender of type %s!"), *(InPtr->GetDataType().ToString()), *(TSender<TDataType>::GetDataTypeName().ToString()))
980 Возвращает TSenderPtr<TDataType>(static_cast<TSender<TDataType>*>(InPtr.Release()))
```

<a id="sym-688952"></a>

## Metasound::Downcast

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 985 · function

```
TSenderPtr<TDataType> Metasound::Downcast(TUniquePtr<ISender> && InPtr)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 985–988

```
987 Возвращает nullptr
```

<a id="sym-688953"></a>

## Metasound::Downcast

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 992 · function

```
TReceiverPtr<TDataType> Metasound::Downcast(TUniquePtr<IReceiver> && InPtr)
```

AST · строки 992–996

```
994 Вызывает checkf(InPtr->CheckType<TAudioReceiver<TDataType>>(), TEXT("Tried to downcast an IReceiver of type %s to a TSender of type %s!"), *(InPtr->GetDataType().ToString()), *(TAudioReceiver<TDataType>::GetDataTypeName().ToString()))
995 Возвращает TReceiverPtr<TDataType>(static_cast<TAudioReceiver<TDataType>*>(InPtr.Release()))
```

<a id="sym-688954"></a>

## Metasound::Downcast

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1000 · function

```
TReceiverPtr<TDataType> Metasound::Downcast(TUniquePtr<IReceiver> && InPtr)
```

AST · строки 1000–1004

```
1002 Вызывает checkf(InPtr->CheckType<TReceiver<TDataType>>(), TEXT("Tried to downcast an IReceiver of type %s to a TSender of type %s!"), *(InPtr->GetDataType().ToString()), *(TReceiver<TDataType>::GetDataTypeName().ToString()))
1003 Возвращает TReceiverPtr<TDataType>(static_cast<TReceiver<TDataType>*>(InPtr.Release()))
```

<a id="sym-688955"></a>

## Metasound::Downcast

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1008 · function

```
TReceiverPtr<TDataType> Metasound::Downcast(TUniquePtr<IReceiver> && InPtr)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1008–1011

```
1010 Возвращает nullptr
```

<a id="sym-688956"></a>

## Metasound::FAddressRouter::FindDataChannel

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1019 · prototype

```
UE_API TSharedPtr<IDataChannel,ESPMode::ThreadSafe> Metasound::FAddressRouter::FindDataChannel(const FTransmissionAddress & InAddress)
```

[Разбор связанной реализации](symbols-0687.md#sym-686277)

<a id="sym-688957"></a>

## Metasound::FAddressRouter::GetDataChannel

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1020 · prototype

```
UE_API TSharedPtr<IDataChannel,ESPMode::ThreadSafe> Metasound::FAddressRouter::GetDataChannel(const FTransmissionAddress & InAddress,const FOperatorSettings & InOperatorSettings)
```

[Разбор связанной реализации](symbols-0687.md#sym-686278)

<a id="sym-688958"></a>

## Metasound::FAddressRouter::RegisterNewSender

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1022 · prototype

```
UE_API TUniquePtr<ISender> Metasound::FAddressRouter::RegisterNewSender(const FTransmissionAddress & InAddress,const FSenderInitParams & InitParams)
```

[Разбор связанной реализации](symbols-0687.md#sym-686279)

<a id="sym-688959"></a>

## Metasound::FAddressRouter::RegisterNewReceiver

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1023 · prototype

```
UE_API TUniquePtr<IReceiver> Metasound::FAddressRouter::RegisterNewReceiver(const FTransmissionAddress & InAddress,const FReceiverInitParams & InitParams)
```

[Разбор связанной реализации](symbols-0687.md#sym-686283)

<a id="sym-688960"></a>

## Metasound::FAddressRouter::RegisterNewReceiver

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1026 · function

```
TReceiverPtr<TDataType> Metasound::FAddressRouter::RegisterNewReceiver(const FTransmissionAddress & InAddress,const FReceiverInitParams & InitParams)
```

AST · строки 1026–1037

```
1028 Объявляет — TReceiverPtr<TDataType> Receiver;
1030 Объявляет — TUniquePtr<IReceiver> ReceiverBase = RegisterNewReceiver(InAddress, InitParams);
1031 Если (ReceiverBase.IsValid())
1033   Записывает в Receiver значение Downcast<TDataType>(MoveTemp(ReceiverBase))
1036 Возвращает Receiver
```

<a id="sym-688961"></a>

## Metasound::FAddressRouter::RegisterNewSender

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1040 · function

```
TSenderPtr<TDataType> Metasound::FAddressRouter::RegisterNewSender(const FTransmissionAddress & InAddress,const FSenderInitParams & InitParams)
```

AST · строки 1040–1051

```
1042 Объявляет — TSenderPtr<TDataType> Sender;
1043 Объявляет — TUniquePtr<ISender> SenderBase = RegisterNewSender(InAddress, InitParams);
1045 Если (SenderBase.IsValid())
1047   Записывает в Sender значение Downcast<TDataType>(MoveTemp(SenderBase))
1050 Возвращает Sender
```

<a id="sym-688962"></a>

## Metasound::FAddressRouter::PushLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1054 · prototype

```
UE_API bool Metasound::FAddressRouter::PushLiteral(const FName & InDataTypeName,const FName & InChannelName,const FLiteral & InParam)
```

[Разбор связанной реализации](symbols-0687.md#sym-686280)

<a id="sym-688963"></a>

## Metasound::FAddressRouter::UnregisterDataChannel

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1056 · prototype

```
UE_API bool Metasound::FAddressRouter::UnregisterDataChannel(const FTransmissionAddress & InAddress)
```

[Разбор связанной реализации](symbols-0687.md#sym-686281)

<a id="sym-688964"></a>

## Metasound::FAddressRouter::UnregisterDataChannelIfUnconnected

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1057 · prototype

```
UE_API bool Metasound::FAddressRouter::UnregisterDataChannelIfUnconnected(const FTransmissionAddress & InAddress)
```

[Разбор связанной реализации](symbols-0687.md#sym-686282)

<a id="sym-688965"></a>

## Metasound::FAddressRouter::FAddressRouter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1059 · prototype

```
UE_API Metasound::FAddressRouter::FAddressRouter(const FAddressRouter & Other)
```

[Разбор связанной реализации](symbols-0687.md#sym-686276)

<a id="sym-688966"></a>

## Metasound::FAddressRouter::FAddressRouter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1060 · prototype

```
Metasound::FAddressRouter::FAddressRouter()
```

Явное объявление · строки 1060–1060

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688967"></a>

## Metasound::FAddressRouter::FTransmissionAddressKey::FTransmissionAddressKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1070 · prototype

```
Metasound::FAddressRouter::FTransmissionAddressKey::FTransmissionAddressKey(const FTransmissionAddress & InCopy)
```

[Разбор связанной реализации](symbols-0687.md#sym-686284)

<a id="sym-688968"></a>

## Metasound::FAddressRouter::FTransmissionAddressKey::FTransmissionAddressKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1071 · prototype

```
Metasound::FAddressRouter::FTransmissionAddressKey::FTransmissionAddressKey(const FTransmissionAddressKey & InCopy)
```

[Разбор связанной реализации](symbols-0687.md#sym-686285)

<a id="sym-688969"></a>

## Metasound::FAddressRouter::FTransmissionAddressKey::FTransmissionAddressKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1072 · prototype

```
Metasound::FAddressRouter::FTransmissionAddressKey::FTransmissionAddressKey(TUniquePtr<FTransmissionAddress> && InImpl)
```

[Разбор связанной реализации](symbols-0687.md#sym-686286)

<a id="sym-688970"></a>

## Metasound::FAddressRouter::FTransmissionAddressKey::~FTransmissionAddressKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1073 · prototype

```
Metasound::FAddressRouter::FTransmissionAddressKey::~FTransmissionAddressKey()
```

Явное объявление · строки 1073–1073

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688971"></a>

## Metasound::FAddressRouter::FTransmissionAddressKey::operator =

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1075 · prototype

```
FTransmissionAddressKey & Metasound::FAddressRouter::FTransmissionAddressKey::operator =(const FTransmissionAddress & InOther)
```

[Разбор связанной реализации](symbols-0687.md#sym-686287)

<a id="sym-688972"></a>

## Metasound::FAddressRouter::FTransmissionAddressKey::GetAddressType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1076 · prototype

```
FName Metasound::FAddressRouter::FTransmissionAddressKey::GetAddressType() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686288)

<a id="sym-688973"></a>

## Metasound::FAddressRouter::FTransmissionAddressKey::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1077 · prototype

```
FName Metasound::FAddressRouter::FTransmissionAddressKey::GetDataType() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686289)

<a id="sym-688974"></a>

## Metasound::FAddressRouter::FTransmissionAddressKey::Clone

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1078 · prototype

```
TUniquePtr<FTransmissionAddress> Metasound::FAddressRouter::FTransmissionAddressKey::Clone() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686290)

<a id="sym-688975"></a>

## Metasound::FAddressRouter::FTransmissionAddressKey::ToString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1079 · prototype

```
FString Metasound::FAddressRouter::FTransmissionAddressKey::ToString() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686291)

<a id="sym-688976"></a>

## Metasound::FAddressRouter::FTransmissionAddressKey::GetHash

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1082 · prototype

```
uint32 Metasound::FAddressRouter::FTransmissionAddressKey::GetHash() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686292)

<a id="sym-688977"></a>

## Metasound::FAddressRouter::FTransmissionAddressKey::IsEqual

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1083 · prototype

```
bool Metasound::FAddressRouter::FTransmissionAddressKey::IsEqual(const FTransmissionAddress & InOther) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686293)

<a id="sym-688978"></a>

## Metasound::FDataTransmissionCenter::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1100 · prototype

```
UE_API FDataTransmissionCenter & Metasound::FDataTransmissionCenter::Get()
```

[Разбор связанной реализации](symbols-0687.md#sym-686270)

Комментарий исходника

```
Returns the universal router.
```

<a id="sym-688979"></a>

## Metasound::FDataTransmissionCenter::RegisterNewSender

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1104 · prototype

```
UE_API TUniquePtr<ISender> Metasound::FDataTransmissionCenter::RegisterNewSender(const FTransmissionAddress & InAddress,const FSenderInitParams & InitParams)
```

[Разбор связанной реализации](symbols-0687.md#sym-686271)

Комментарий исходника

```
Creates a new object to push data to an address.
Returns a new sender, or nullptr if registration failed.
```

<a id="sym-688980"></a>

## Metasound::FDataTransmissionCenter::RegisterNewSender

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1109 · function

```
TSenderPtr<TDataType> Metasound::FDataTransmissionCenter::RegisterNewSender(const FTransmissionAddress & InAddress,const FSenderInitParams & InitParams)
```

AST · строки 1109–1120

```
1111 Объявляет — TSenderPtr<TDataType> Sender;
1112 Объявляет — TUniquePtr<ISender> SenderBase = RegisterNewSender(InAddress, InitParams);
1114 Если (SenderBase.IsValid())
1116   Записывает в Sender значение Downcast<TDataType>(MoveTemp(SenderBase))
1119 Возвращает Sender
```

<a id="sym-688981"></a>

## Metasound::FDataTransmissionCenter::RegisterNewReceiver

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1124 · prototype

```
UE_API TUniquePtr<IReceiver> Metasound::FDataTransmissionCenter::RegisterNewReceiver(const FTransmissionAddress & InAddress,const FReceiverInitParams & InitParams)
```

[Разбор связанной реализации](symbols-0687.md#sym-686272)

Комментарий исходника

```
Registers a new object to poll data from an address.
Returns a new receiver, or nullptr if registration failed.
```

<a id="sym-688982"></a>

## Metasound::FDataTransmissionCenter::RegisterNewReceiver

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1129 · function

```
TReceiverPtr<TDataType> Metasound::FDataTransmissionCenter::RegisterNewReceiver(const FTransmissionAddress & InAddress,const FReceiverInitParams & InitParams)
```

AST · строки 1129–1140

```
1131 Объявляет — TReceiverPtr<TDataType> Receiver;
1132 Объявляет — TUniquePtr<IReceiver> ReceiverBase = RegisterNewReceiver(InAddress, InitParams);
1134 Если (ReceiverBase.IsValid())
1136   Записывает в Receiver значение Downcast<TDataType>(MoveTemp(ReceiverBase))
1139 Возвращает Receiver
```

<a id="sym-688983"></a>

## Metasound::FDataTransmissionCenter::UnregisterDataChannel

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1143 · prototype

```
UE_API bool Metasound::FDataTransmissionCenter::UnregisterDataChannel(const FTransmissionAddress & InAddress)
```

[Разбор связанной реализации](symbols-0687.md#sym-686273)

Комментарий исходника

```
Unregisters DataChannel irrespective of number of receivers or senders still active.
```

<a id="sym-688984"></a>

## Metasound::FDataTransmissionCenter::UnregisterDataChannelIfUnconnected

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1146 · prototype

```
UE_API bool Metasound::FDataTransmissionCenter::UnregisterDataChannelIfUnconnected(const FTransmissionAddress & InAddress)
```

[Разбор связанной реализации](symbols-0687.md#sym-686274)

Комментарий исходника

```
Unregister a data channel if there are no senders or receivers
```

<a id="sym-688985"></a>

## Metasound::FDataTransmissionCenter::PushLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1151 · prototype

```
UE_API bool Metasound::FDataTransmissionCenter::PushLiteral(FName DataTypeName,FName GlobalChannelName,const FLiteral & InParam)
```

[Разбор связанной реализации](symbols-0687.md#sym-686275)

Комментарий исходника

```
Pushes a literal parameter to a specific data channel in the global router.
returns false if the literal type isn't supported.
```

<a id="sym-688986"></a>

## Metasound::FDataTransmissionCenter::FDataTransmissionCenter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundRouter.h, строка 1157 · prototype

```
Metasound::FDataTransmissionCenter::FDataTransmissionCenter()
```

Явное объявление · строки 1157–1157

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-688987"></a>

## Metasound::SendNodePrivate::CreateVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundSendNode.h, строка 31 · prototype

```
UE_INTERNAL FVertexInterface Metasound::SendNodePrivate::CreateVertexInterface(const FName & InDataTypeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-688988"></a>

## Metasound::SendNodePrivate::CreateNodeClassName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundSendNode.h, строка 34 · prototype

```
UE_INTERNAL FNodeClassName Metasound::SendNodePrivate::CreateNodeClassName(const FName & InDataTypeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-688989"></a>

## Metasound::SendNodePrivate::CreateNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundSendNode.h, строка 37 · prototype

```
UE_INTERNAL Frontend::FNodeClassRegistryKey Metasound::SendNodePrivate::CreateNodeClassRegistryKey(const FName & InDataTypeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-688990"></a>

## Metasound::SendNodePrivate::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundSendNode.h, строка 40 · prototype

```
UE_INTERNAL FNodeClassMetadata Metasound::SendNodePrivate::CreateNodeClassMetadata(const FName & InDataTypeName,const FText & InDataTypeDisplayText)
```

Реализация для этой записи пока не установлена.

<a id="sym-688991"></a>

## Metasound::SendNodePrivate::GetSendInputName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundSendNode.h, строка 43 · prototype

```
UE_INTERNAL const FName & Metasound::SendNodePrivate::GetSendInputName(const FName & InDataTypeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-688992"></a>

## Metasound::SendNodePrivate::TSendOperator::TSendOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundSendNode.h, строка 51 · function

```
Metasound::SendNodePrivate::TSendOperator::TSendOperator(TDataReadReference<TDataType> InInputData,TDataReadReference<FSendAddress> InSendAddress,const FOperatorSettings & InOperatorSettings)
```

AST · строки 51–59

```
52 Инициализирует — : InputData(InInputData) , SendAddress(InSendAddress) , CachedSendAddress(*InSendAddress) , CachedSenderParams({InOperatorSettings, 0.0f}) , Sender(nullptr)
58 Записывает в Sender значение CreateNewSender()
```

<a id="sym-688993"></a>

## Metasound::SendNodePrivate::TSendOperator::~TSendOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundSendNode.h, строка 61 · function

```
Metasound::SendNodePrivate::TSendOperator::~TSendOperator()
```

Передаёт управление ResetSenderAndCleanupChannel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает ResetSenderAndCleanupChannel()
```

<a id="sym-688994"></a>

## Metasound::SendNodePrivate::TSendOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundSendNode.h, строка 66 · function

```
void Metasound::SendNodePrivate::TSendOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 66–73

```
68 Объявляет — using namespace SendVertexNames;
69 Объявляет — using namespace SendNodePrivate;
71 Вызывает InOutVertexData.BindReadVertex<FSendAddress>(METASOUND_GET_PARAM_NAME(AddressInput), SendAddress)
72 Вызывает InOutVertexData.BindReadVertex<TDataType>(GetSendInputName(GetMetasoundDataTypeName<TDataType>()), InputData)
```

<a id="sym-688995"></a>

## Metasound::SendNodePrivate::TSendOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundSendNode.h, строка 75 · function

```
void Metasound::SendNodePrivate::TSendOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-688996"></a>

## Metasound::SendNodePrivate::TSendOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundSendNode.h, строка 79 · function

```
void Metasound::SendNodePrivate::TSendOperator::Execute()
```

AST · строки 79–90

```
81 Если (*SendAddress != CachedSendAddress)
83   Вызывает ResetSenderAndCleanupChannel()
84   Записывает в CachedSendAddress значение *SendAddress
85   Записывает в Sender значение CreateNewSender()
86   Вызывает check(Sender.IsValid())
89 Вызывает Sender->Push(*InputData)
```

<a id="sym-688997"></a>

## Metasound::SendNodePrivate::TSendOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundSendNode.h, строка 92 · function

```
void Metasound::SendNodePrivate::TSendOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 92–98

```
94 Вызывает ResetSenderAndCleanupChannel()
95 Записывает в CachedSendAddress значение *SendAddress
96 Записывает в Sender значение CreateNewSender()
97 Вызывает check(Sender.IsValid())
```

<a id="sym-688998"></a>

## Metasound::SendNodePrivate::TSendOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundSendNode.h, строка 100 · function

```
FVertexInterface Metasound::SendNodePrivate::TSendOperator::DeclareVertexInterface()
```

AST · строки 100–103

```
102 Возвращает CreateVertexInterface(GetMetasoundDataTypeName<TDataType>())
```

<a id="sym-688999"></a>

## Metasound::SendNodePrivate::TSendOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundSendNode.h, строка 105 · function

```
const FNodeClassMetadata & Metasound::SendNodePrivate::TSendOperator::GetNodeInfo()
```

Границы Ctags · строки 105–109

```
107 Объявляет — static const FNodeClassMetadata Info = CreateNodeClassMetadata(GetMetasoundDataTypeName<TDataType>(), GetMetasoundDataTypeDisplayText<TDataType>());
108 Возвращает Info
```

<a id="sym-689000"></a>

## Metasound::SendNodePrivate::TSendOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundSendNode.h, строка 111 · function

```
TUniquePtr<IOperator> Metasound::SendNodePrivate::TSendOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 111–129

```
113 Объявляет — using namespace SendVertexNames;
114 Объявляет — using namespace SendNodePrivate;
116 Если (InParams.InputData.IsVertexBound(GetSendInputName(GetMetasoundDataTypeName<TDataType>())))
118   Возвращает MakeUnique<SendNodePrivate::TSendOperator<TDataType>>( InParams.InputData.GetOrCreateDefaultDataReadReference<TDataType>(GetSendInputName(GetMetasoundDataTypeName<TDataType>()), InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultDataReadReference<FSendAddress>(METASOUND_GET_PARAM_NAME(AddressInput), InParams.OperatorSettings), InParams.OperatorSettings )
124 Иначе
127   Возвращает MakeUnique<FNoOpOperator>()
```

